//! The stack (CR 405): creating stack objects for abilities, choosing modes and
//! targets (CR 601.2b–d, 603.3c–d, 115), checking target legality, and resolving the
//! top object (CR 608).

use crate::ability::*;
use crate::decision::{Answer, Decision};
use crate::eval::Ctx;
use crate::events::{Event, MoveCause};
use crate::game::*;
use crate::keywords::KeywordKind;
use crate::object::*;
use crate::once_each_turn::{self, OnceAction};
use crate::replacement::*;
use crate::target_costs::TargetCosts;
use crate::target_groups::target_types;
use crate::target_rules::Targeting;
use crate::types::*;
use smol_str::SmolStr;

/// Key in [`StackInfo::chosen_values`] recording the opponent who made a choice for the
/// stack object (CR 601.7, 602.3); "that player" in its text refers to them.
pub const CHOOSER_KEY: u16 = u16::MAX;

/// Creates an ability object on top of the stack (CR 113.1b, 602.2a, 603.3a).
pub fn create_stack_ability(
    g: &mut Game,
    source: ObjectId,
    controller: PlayerId,
    ability: Ability,
    kind: StackKind,
    event: Option<EventInfo>,
    source_lki: Option<Box<Characteristics>>,
) -> ObjectId {
    // CR 602.2a, 603.3: the ability on the stack has the text of the ability that created
    // it and no other characteristics (its name here is only a label for logs).
    let src_name = g.obj(source).chars.name.clone();
    let chars = Characteristics {
        name: SmolStr::new(format!("{} ability", src_name)),
        rules_text: std::sync::Arc::from(ability.text.as_str()),
        ..Default::default()
    };
    let mut obj = GameObject::new(
        ObjectId(0),
        ObjKind::StackAbility,
        g.obj(source).owner,
        Zone::Stack,
        chars,
    );
    obj.controller = controller;
    obj.base_controller = controller;
    obj.stack = Some(Box::new(StackInfo {
        kind,
        chosen: vec![],
        x: None,
        cast: CastInfo::default(),
        event,
        source_lki: source_lki.or_else(|| Some(Box::new(g.obj(source).chars.clone()))),
        chosen_values: Default::default(),
        source_attached_to: g.obj(source).attached_to,
        window: Default::default(),
    }));
    let _ = ability;
    let id = ObjectId(g.objects.len() as u32);
    obj.id = id;
    obj.timestamp = g.new_timestamp();
    g.objects.push(obj);
    g.stack.push(id);
    g.dirty = true;
    id
}

impl Game {
    /// The body (targets/effect/modes) of a stack object.
    pub fn stack_body(&self, id: ObjectId) -> Body {
        let o = self.obj(id);
        match o.stack.as_deref().map(|s| &s.kind) {
            Some(StackKind::Activated { ability, .. }) => match &ability.kind {
                AbilityKind::Activated(a) => a.body.clone(),
                _ => Body::default(),
            },
            Some(StackKind::Triggered { ability, .. }) => match &ability.kind {
                AbilityKind::Triggered(t) => t.body.clone(),
                _ => Body::default(),
            },
            Some(StackKind::Spell) => {
                let mut body = self.spell_body(id);
                // CR 303.4a: an Aura spell targets what it will enchant (as when it was
                // cast), e.g. for choosing new targets for a copy of it.
                if o.chars.has_subtype("Aura") && body.targets.is_empty() && !o.face_down {
                    if let Some(spec) = crate::attach::aura_target_spec(&o.chars) {
                        body.targets.push(spec);
                    }
                }
                body
            }
            None => Body::default(),
        }
    }

    /// The combined spell ability of a spell (CR 113.3a): the Spell abilities of its
    /// current characteristics. For fused split spells, both halves in order.
    pub fn spell_body(&self, id: ObjectId) -> Body {
        let o = self.obj(id);
        let mut bodies: Vec<Body> = o
            .chars
            .abilities
            .iter()
            .filter_map(|a| match &a.kind {
                AbilityKind::Spell(s) => Some(s.body.clone()),
                _ => None,
            })
            .collect();
        match bodies.len() {
            0 => Body::default(),
            1 => bodies.pop().unwrap(),
            _ => {
                // Multiple spell abilities (e.g. fused halves): concatenate target slots
                // and effects. Target slot indices of later bodies are offset.
                let mut out = Body::default();
                let mut effects = Vec::new();
                for b in bodies {
                    let offset = out.targets.len() as u8;
                    out.targets.extend(b.targets.clone());
                    effects.push(crate::oracle::offset_targets(&b.effect, offset));
                    if b.modal.is_some() && out.modal.is_none() {
                        out.modal = b.modal;
                    }
                }
                // Each spell ability's instructions stay apart from the others'.
                out.effect = crate::trigger_timing::join_instructions(effects);
                out
            }
        }
    }

    /// Chooses modes and targets for a stack object as it's put on the stack. Returns
    /// false if a required choice can't be made (e.g. no legal targets).
    pub fn choose_modes_and_targets(&mut self, id: ObjectId, body: &Body, ctx: &mut Ctx) -> bool {
        self.choose_spell_modes_and_targets(id, body, ctx, None)
    }

    /// [`Self::choose_modes_and_targets`] of a spell being cast, whose modes may have costs
    /// to be paid with the others announced for it (`cost_choices::Announcing`).
    pub(crate) fn choose_spell_modes_and_targets(
        &mut self,
        id: ObjectId,
        body: &Body,
        ctx: &mut Ctx,
        costs: Option<(&crate::cost_choices::Announcing<'_>, &Cost)>,
    ) -> bool {
        let ok = self.choose_modes_and_targets_inner(id, body, ctx, costs);
        // The differential harness's record of the announcement (inert unless recording).
        if crate::stack_export::recording() {
            crate::stack_export::announced(self, id, body, ctx, ok);
        }
        ok
    }

    fn choose_modes_and_targets_inner(
        &mut self,
        id: ObjectId,
        body: &Body,
        ctx: &mut Ctx,
        costs: Option<(&crate::cost_choices::Announcing<'_>, &Cost)>,
    ) -> bool {
        let controller = ctx.controller;
        // Choices made with the targets that their legality depends on (CR 601.2c).
        if !crate::kw::choose_with_targets(self, id, body, ctx, costs) {
            return false;
        }
        // What must be among the targets, and the context before any of them is chosen.
        let required = crate::must_target::required(self, controller, id);
        let before = (!required.is_empty()).then(|| ctx.clone());
        let mut chosen: Vec<ChosenMode> = Vec::new();
        let target_costs: Option<TargetCosts<'_>>;
        if let Some(modal) = &body.modal {
            let min = self.eval_value(&modal.min, ctx).max(0) as u32;
            let max = self.eval_value(&modal.max, ctx).max(min as i64) as u32;
            let modes: Vec<String> = modal.modes.iter().map(|m| m.text.clone()).collect();
            // Only modes with legal targets can be chosen (CR 700.2a). No mode, or too few, can
            // be chosen: nobody is asked; the spell can't be cast and a triggered ability is
            // removed from the stack (CR 700.2a, 700.2b).
            let Some((available, most)) =
                crate::mode_players::choosable(self, modal, ctx, id, (id, None))
            else {
                return false;
            };
            // Those offered: modes whose costs could be paid too (CR 118.3, 700.2h).
            // (Another player who chooses them doesn't pay for them.)
            let (offered, most, together) = costs
                .filter(|_| !matches!(modal.chooser, ModeChooser::Opponent))
                .and_then(|(a, extra)| {
                    a.payable_modes(self, extra, modal, &available, (min, most), ctx)
                })
                .unwrap_or_else(|| (available.clone(), most, None));
            let random = match &modal.chooser {
                ModeChooser::Random => true,
                ModeChooser::RandomUnless(c) => !self.eval_cond(c, ctx),
                _ => false,
            };
            let picks: Vec<usize> = if random {
                // A mode that can't be chosen (no legal targets) can't be chosen at random.
                if available.is_empty() {
                    vec![]
                } else {
                    let k = self.random_range(0, available.len() as u32 - 1) as usize;
                    vec![available[k]]
                }
            } else {
                let chooser = if matches!(modal.chooser, ModeChooser::Opponent) {
                    // CR 601.7, 602.3: an opponent chooses the mode when the controller
                    // normally would; the controller decides which opponent (601.7a).
                    let o = self.deciding_opponent(controller, id, ctx);
                    if let Some(si) = self.objects[id.0 as usize].stack.as_mut() {
                        si.chosen_values.insert(CHOOSER_KEY, o.0 as i64);
                    }
                    o
                } else {
                    controller
                };
                let ans = self.ask(
                    chooser,
                    Decision::ChooseModes {
                        source: id,
                        modes: modes.clone(),
                        // "You may choose two": or none.
                        min: if modal.optional { 0 } else { min },
                        max: if most < min { 0 } else { most },
                        allow_repeat: modal.allow_repeat,
                        available: offered.clone(),
                        pawprint_budget: match modal.chooser {
                            ModeChooser::Pawprints(budget) => Some(budget),
                            _ => None,
                        },
                        combinations: together.clone(),
                    },
                );
                // (Modes that weren't offered as they can't be paid for can be answered: the
                // casting is then illegal and is reversed, CR 601.2h, 734.1.)
                let valid = |v: &Vec<usize>| {
                    let mut s = v.clone();
                    s.sort_unstable();
                    let distinct = modal.allow_repeat || s.windows(2).all(|w| w[0] != w[1]);
                    (modal.optional && v.is_empty())
                        || v.len() as u32 >= min
                        && v.len() as u32 <= max
                        && distinct
                        && v.iter().all(|i| available.contains(i))
                        && match modal.chooser {
                            // CR 700.2i: at most that many pawprints' worth of modes.
                            ModeChooser::Pawprints(budget) => {
                                v.iter().map(|i| modal.modes[*i].pawprints()).sum::<u32>() <= budget
                            }
                            _ => true,
                        }
                        // "Each mode must target a different player": a different player
                        // for each mode.
                        && (!modal.different_players
                            || crate::mode_players::matchable(
                                &crate::mode_players::sets_for(self, modal, v, ctx, id),
                                &[],
                            ))
                };
                match (ans, &together) {
                    (Answer::Indices(v), _) if valid(&v) => v,
                    // The fewest modes that can be paid for together, one at least.
                    (_, Some(sets)) if !sets.is_empty() => {
                        let some = sets.iter().find(|s| !s.is_empty());
                        some.unwrap_or(&sets[0]).clone()
                    }
                    _ => {
                        // At least one mode when one can be chosen, never more than
                        // the maximum ("choose up to X" with X = 0 chooses none, CR
                        // 700.2b).
                        let want = min.max(1).min(max) as usize;
                        let mut v: Vec<usize> = Vec::new();
                        for m in offered.iter().copied() {
                            if v.len() >= want {
                                break;
                            }
                            v.push(m);
                            if modal.different_players
                                && !crate::mode_players::matchable(
                                    &crate::mode_players::sets_for(self, modal, &v, ctx, id),
                                    &[],
                                )
                            {
                                v.pop();
                            }
                        }
                        // "You may choose the same mode more than once": the available
                        // modes again, in order, up to the minimum.
                        if modal.allow_repeat && !modal.different_players && !v.is_empty() {
                            let mut i = 0;
                            while (v.len() as u32) < min {
                                v.push(offered[i % offered.len()]);
                                i += 1;
                            }
                        }
                        if modal.optional && (v.len() as u32) < min {
                            v.clear();
                        }
                        v
                    }
                }
            };
            // The differential harness's record of the modes chosen (inert unless recording).
            crate::stack_export::modes_picked(id, &picks);
            if (picks.len() as u32) < min && !(modal.optional && picks.is_empty()) {
                return false;
            }
            // CR 700.2b: a modal triggered ability with no mode chosen is removed from the
            // stack.
            let triggered = self.objects[id.0 as usize]
                .stack
                .as_ref()
                .is_some_and(|s| matches!(s.kind, StackKind::Triggered { .. }));
            if picks.is_empty() && triggered {
                return false;
            }
            let mut picks = picks;
            // CR 700.2: modes are performed in the order printed.
            picks.sort_unstable();
            crate::modal_history::record(self, id, &modal.chooser, &picks);
            // CR 700.17: the player who chose the modes faced a dilemma, the controller
            // choosing at random included (register `who-faces-a-dilemma`).
            if !picks.is_empty() {
                let chose = match modal.chooser {
                    ModeChooser::Opponent => self.objects[id.0 as usize]
                        .stack
                        .as_ref()
                        .and_then(|s| s.chosen_values.get(&CHOOSER_KEY))
                        .map(|p| PlayerId(*p as u8))
                        .unwrap_or(controller),
                    _ => controller,
                };
                crate::kw::dilemma::faced(self, chose, id);
            }
            // "Each mode must target a different player": the players each mode may
            // target, given those the earlier modes target.
            let player_sets = if modal.different_players {
                crate::mode_players::sets_for(self, modal, &picks, ctx, id)
            } else {
                vec![]
            };
            target_costs = costs.and_then(|(a, extra)| {
                let slots = |m: &usize| (Some(*m), modal.modes[*m].targets.clone());
                let modes = picks.iter().map(slots).collect();
                TargetCosts::new(self, a, extra, Some(modal), modes)
            });
            let slots = |m: &usize| &modal.modes[*m].targets[..];
            let slots: Vec<&[TargetSpec]> = picks.iter().map(slots).collect();
            for (k, m) in picks.into_iter().enumerate() {
                let mode = &modal.modes[m];
                // (A mode that targets no player isn't restricted.)
                let only = player_sets.get(k).and_then(|s| s.as_ref()).map(|_| {
                    let used = crate::mode_players::targeted_players(&chosen);
                    crate::mode_players::allowed_for(&player_sets, k, &used)
                });
                let Some((targets, target_players)) = self.choose_targets_for(
                    &mode.targets,
                    ctx,
                    id,
                    only.as_deref(),
                    target_costs.as_ref().map(|c| (c, &chosen[..])),
                    &crate::must_target::Choosing {
                        required: &required,
                        modes: &slots,
                        earlier: &chosen,
                    },
                ) else {
                    return false;
                };
                chosen.push(ChosenMode {
                    mode: Some(m),
                    targets,
                    target_players,
                    ..Default::default()
                });
            }
        } else {
            target_costs = costs
                .filter(|_| !body.targets.is_empty())
                .and_then(|(a, extra)| {
                    TargetCosts::new(self, a, extra, None, vec![(None, body.targets.clone())])
                });
            let costs = target_costs.as_ref().map(|c| (c, &[][..]));
            let choosing = crate::must_target::Choosing {
                required: &required,
                modes: &[&body.targets],
                earlier: &[],
            };
            let Some((targets, target_players)) =
                self.choose_targets_for(&body.targets, ctx, id, None, costs, &choosing)
            else {
                return false;
            };
            chosen.push(ChosenMode {
                mode: None,
                targets,
                target_players,
                ..Default::default()
            });
        }
        let specs: Vec<&[TargetSpec]> = chosen
            .iter()
            .map(|cm| match (cm.mode, &body.modal) {
                (Some(m), Some(modal)) => &modal.modes[m].targets[..],
                _ => &body.targets[..],
            })
            .collect();
        if let Some(before) = before {
            let costs = target_costs.as_ref();
            self.obey_must_target(&required, &specs, &mut chosen, &before, ctx, id, costs);
        }
        // CR 601.2d: how what's divided is divided, once every target is chosen.
        for (specs, cm) in specs.iter().zip(&mut chosen) {
            cm.target_types = target_types(self, specs, &cm.targets, None);
            ctx.targets = cm.targets.clone();
            cm.divided = self.choose_divisions(specs, &cm.targets, ctx, id);
        }
        // Targets become targets: "becomes the target" triggers (CR 601.2c, 603.3d).
        let mut became: Vec<Entity> = Vec::new();
        for cm in &chosen {
            for slot in &cm.targets {
                for t in slot {
                    if !became.contains(t) {
                        became.push(*t);
                    }
                }
            }
        }
        if let Some(si) = self.objects[id.0 as usize].stack.as_mut() {
            si.chosen = chosen;
        }
        for t in became {
            self.emit(Event::BecameTarget {
                target: t,
                by: id,
                controller,
            });
        }
        true
    }

    /// Whether every required target slot has enough legal choices. Slots required only
    /// if some choice is made (e.g. a kicker cost is paid, CR 601.2c) are optional here.
    pub fn targets_possible(&self, specs: &[TargetSpec], ctx: &Ctx, stack_obj: ObjectId) -> bool {
        self.each_slot_possible(specs, ctx, stack_obj)
            && self.distinct_slots_possible(
                specs,
                &(0..specs.len()).collect::<Vec<_>>(),
                &[],
                ctx,
                stack_obj,
            )
    }

    /// The required targets of the slots among `slots` as they're chosen (a minimum above
    /// zero, not depending on a choice): a part for each slot, with its legal targets, or
    /// for a slot chosen for each player, a part for each player it requires targets for,
    /// with that player's (`per_player_targets`; CR 601.2c).
    fn required_parts(
        &self,
        specs: &[TargetSpec],
        slots: &[usize],
        ctx: &Ctx,
        stack_obj: ObjectId,
    ) -> Vec<crate::target_groups::TargetPart> {
        let mut out = Vec::new();
        for i in slots {
            let s = &specs[*i];
            if s.condition.is_some() {
                continue;
            }
            if s.per_player.is_some() {
                for p in crate::per_player_targets::players_for(self, s, ctx) {
                    let pctx = crate::per_player_targets::ctx_for(ctx, p);
                    let min = self.target_min(s, &pctx);
                    if min > 0 {
                        out.push(crate::target_groups::TargetPart {
                            slot: *i,
                            cands: self.legal_target_candidates(s, &pctx, stack_obj),
                            min,
                        });
                    }
                }
                continue;
            }
            let min = self.target_min(s, ctx);
            if min > 0 {
                out.push(crate::target_groups::TargetPart {
                    slot: *i,
                    cands: self.legal_target_candidates(s, ctx, stack_obj),
                    min,
                });
            }
        }
        out
    }

    /// Whether the required slots among `slots` can all get their minimum number of
    /// targets with different instances of "target" that must be different objects
    /// ("another target", "a third target") getting different ones (CR 115.3), given the
    /// targets already `chosen` for other slots.
    fn distinct_slots_possible(
        &self,
        specs: &[TargetSpec],
        slots: &[usize],
        chosen: &[Vec<Entity>],
        ctx: &Ctx,
        stack_obj: ObjectId,
    ) -> bool {
        if specs.iter().all(|s| s.distinct_from.is_empty()) {
            return true;
        }
        // A slot about the target of an earlier one not chosen yet ("target creature an
        // opponent controls deals damage ... to another target creature that player
        // controls", Mutiny): possible with some legal target of that one.
        let first = slots.iter().copied().find(|j| {
            let later = |i: &&usize| **i > *j && mentions_target(&specs[**i], *j);
            let s = &specs[*j];
            slots.iter().any(|i| later(&i))
                && s.condition.is_none()
                && s.per_player.is_none()
                && self.target_min(s, ctx) == 1
        });
        if let Some(j) = first {
            let rest: Vec<usize> = slots.iter().copied().filter(|i| *i != j).collect();
            let mut c2 = ctx.clone();
            c2.targets = chosen.to_vec();
            let cands = self.legal_target_candidates(&specs[j], &c2, stack_obj);
            return cands.into_iter().any(|c| {
                let mut chosen = chosen.to_vec();
                chosen.resize(specs.len().max(chosen.len()), vec![]);
                let taken = |k: usize| chosen[k].contains(&c);
                if (0..specs.len())
                    .any(|k| crate::target_groups::must_differ(specs, j, k) && taken(k))
                {
                    return false;
                }
                chosen[j] = vec![c];
                self.distinct_slots_possible(specs, &rest, &chosen, ctx, stack_obj)
            });
        }
        // The later slots' choices may depend on the targets already chosen ("another
        // target creature that player controls").
        let mut c2 = ctx.clone();
        if !chosen.is_empty() {
            c2.targets = chosen.to_vec();
        }
        let parts = self.required_parts(specs, slots, &c2, stack_obj);
        crate::target_groups::distinct_parts_possible(specs, &parts, chosen)
    }

    /// [`Self::targets_possible`] if no optional additional cost is paid: "if this spell was
    /// kicked, instead ..." leaves the spell the targets it has if it wasn't.
    pub(crate) fn targets_possible_unpaid(
        &self,
        specs: &[TargetSpec],
        ctx: &Ctx,
        stack_obj: ObjectId,
    ) -> bool {
        let unpaid = |s: &TargetSpec| {
            let mut s = s.clone();
            s.condition = s.condition.filter(
                |c| !matches!(c, Condition::Not(c) if matches!(**c, Condition::CostPaid(_))),
            );
            s
        };
        let specs: Vec<TargetSpec> = specs.iter().map(unpaid).collect();
        self.targets_possible(&specs, ctx, stack_obj)
    }

    fn each_slot_possible(&self, specs: &[TargetSpec], ctx: &Ctx, stack_obj: ObjectId) -> bool {
        specs.iter().enumerate().all(|(i, s)| {
            let Some(c) = &s.condition else {
                return self.slot_possible(specs, i, ctx, stack_obj);
            };
            // One of two slots is always required ("Choose target creature with mana value 3
            // or less. If this spell was kicked, instead choose target creature": one if it
            // isn't kicked, one if it is).
            let other = specs[i + 1..]
                .iter()
                .position(|o| o.condition.as_ref().is_some_and(|d| opposite(c, d)));
            other.is_none_or(|j| {
                self.slot_possible(specs, i, ctx, stack_obj)
                    || self.slot_possible(specs, i + 1 + j, ctx, stack_obj)
            })
        })
    }

    /// Whether the slot has enough legal choices, once it's required.
    fn slot_possible(
        &self,
        specs: &[TargetSpec],
        i: usize,
        ctx: &Ctx,
        stack_obj: ObjectId,
    ) -> bool {
        let s = &specs[i];
        {
            // Targets chosen for each player: each player the phrase names needs the
            // targets the slot requires for them (`per_player_targets`).
            if s.per_player.is_some() {
                return crate::per_player_targets::possible(self, s, ctx, stack_obj);
            }
            let min = self.target_min(s, ctx);
            // CR 601.2d: each target of a divided amount gets at least one of it, so a fixed
            // amount can't be divided among more targets ("8 damage divided as you choose
            // among X target creatures": X can't be greater than 8).
            if s.divide
                .as_ref()
                .and_then(|d| d.as_const())
                .is_some_and(|total| min as i64 > total.max(0) as i64)
            {
                return false;
            }
            min == 0 || {
                let cands = if s.chosen_by_opponent && ctx.chosen_player.is_none() {
                    // The opponent who'll choose isn't chosen yet ("target creature of an
                    // opponent's choice they control"): possible with some opponent.
                    crate::multiplayer::range::opponents_to_choose(self, ctx.controller)
                        .into_iter()
                        .map(|o| {
                            let mut c = ctx.clone();
                            c.chosen_player = Some(o);
                            self.legal_target_candidates(s, &c, stack_obj)
                        })
                        .max_by_key(|v| v.len())
                        .unwrap_or_default()
                } else {
                    self.legal_target_candidates(s, ctx, stack_obj)
                };
                // A slot about the player chosen as an earlier target ("Choose target
                // opponent ... Destroy target creature that player controls"), before any
                // target is chosen: possible with some legal target of that slot.
                let cands = if cands.len() < min && ctx.targets.is_empty() {
                    self.candidates_with_earlier_target(specs, i, ctx, stack_obj)
                        .unwrap_or(cands)
                } else {
                    cands
                };
                cands.len() >= min
                    && s.together.as_ref().is_none_or(|grp| {
                        crate::target_groups::find_group(self, grp, &cands, min, ctx).is_some()
                    })
                    && self.related_partner_possible(specs, s, &cands, ctx, stack_obj)
            }
        }
    }

    /// The candidates for slot `i` whose description refers to the target chosen for an
    /// earlier slot `j` ("target creature that player controls", "target nonland permanent
    /// an opponent controls with equal or lesser mana value"), with the earlier slot's
    /// legal target that gives the most of them; None if it doesn't refer to one.
    fn candidates_with_earlier_target(
        &self,
        specs: &[TargetSpec],
        i: usize,
        ctx: &Ctx,
        stack_obj: ObjectId,
    ) -> Option<Vec<Entity>> {
        let j = (0..i).find(|j| mentions_target(&specs[i], *j))?;
        self.legal_target_candidates(&specs[j], ctx, stack_obj)
            .into_iter()
            .map(|p| {
                let mut c = ctx.clone();
                c.targets = vec![vec![]; j + 1];
                c.targets[j] = vec![p];
                self.legal_target_candidates(&specs[i], &c, stack_obj)
            })
            .max_by_key(|v| v.len())
    }

    /// The fewest targets a slot requires: its minimum, but never more than its maximum
    /// ("X target creatures" with X = 0 has no targets, CR 601.2c).
    pub fn target_min(&self, s: &TargetSpec, ctx: &Ctx) -> usize {
        let max = self.eval_value(&s.max, ctx).max(0);
        self.eval_value(&s.min, ctx).max(0).min(max) as usize
    }

    /// The most targets the slot may have: its maximum, and no more than what's divided among
    /// them (each gets at least 1, CR 601.2d), unless the costs set that amount.
    pub(crate) fn target_most(&self, s: &TargetSpec, ctx: &Ctx) -> usize {
        let max = self.eval_value(&s.max, ctx).max(0) as usize;
        match &s.divide {
            Some(d) if !amount_awaits_costs(d, ctx) => {
                max.min(self.eval_value(d, ctx).max(0) as usize)
            }
            _ => max,
        }
    }

    /// For a slot whose targets must be related to those of an earlier, required slot
    /// ("another target creature with the same controller"): whether some legal target
    /// of that slot has a candidate of this one to go with.
    fn related_partner_possible(
        &self,
        specs: &[TargetSpec],
        s: &TargetSpec,
        cands: &[Entity],
        ctx: &Ctx,
        stack_obj: ObjectId,
    ) -> bool {
        let Some((j, grp)) = &s.related_to else {
            return true;
        };
        let Some(other) = specs.get(*j as usize) else {
            return true;
        };
        if self.target_min(other, ctx) == 0 || other.condition.is_some() {
            return true;
        }
        let distinct = s.distinct_from.contains(j);
        self.legal_target_candidates(other, ctx, stack_obj)
            .iter()
            .any(|c| {
                cands.iter().any(|d| {
                    !(distinct && c == d)
                        && crate::target_groups::group_ok(self, grp, &[*c, *d], ctx)
                })
            })
    }

    /// The opponent who makes a choice that "an opponent" makes while a spell or ability
    /// is put on the stack: the controller decides which one (CR 601.7a, 602.3a).
    /// Remembered for the stack object, so every such choice is made by the same player.
    pub fn deciding_opponent(
        &mut self,
        controller: PlayerId,
        id: ObjectId,
        ctx: &mut Ctx,
    ) -> PlayerId {
        // A player who left the game can't make the choice: another opponent does
        // (CR 800.4g).
        if let Some(p) = ctx.chosen_player {
            if self.are_opponents(controller, p) && self.player(p).in_game() {
                return p;
            }
        }
        // CR 801.5a, 801.5c: an opponent within the controller's range of influence, or
        // else the closest opponent to their left.
        // The controller picks which (`choosing_opponent`).
        let opps = crate::multiplayer::range::opponents_to_choose(self, controller);
        let p = crate::choosing_opponent::pick(
            self,
            controller,
            Some(id),
            &opps,
            crate::choosing_opponent::PROMPT,
            false,
        )
        .unwrap_or(controller);
        ctx.chosen_player = Some(p);
        p
    }

    /// All legal choices for a target slot (CR 115).
    pub fn legal_target_candidates(
        &self,
        spec: &TargetSpec,
        ctx: &Ctx,
        stack_obj: ObjectId,
    ) -> Vec<Entity> {
        // Each candidate is judged as a target (see `Ctx::target_legality`).
        if !ctx.target_legality {
            let mut c = ctx.clone();
            c.target_legality = true;
            return self.legal_target_candidates(spec, &c, stack_obj);
        }
        let mut out = Vec::new();
        match &spec.what {
            TargetKind::Object(f) => {
                for z in target_zones(f) {
                    for o in self.objects_in_zone_kind(z) {
                        if self.is_legal_target(spec, Entity::Object(o), ctx, stack_obj) {
                            out.push(Entity::Object(o));
                        }
                    }
                }
            }
            TargetKind::Spell(_) | TargetKind::Ability(_) | TargetKind::SpellOrAbility(_) => {
                for o in self.stack.clone() {
                    if o != stack_obj
                        && self.is_legal_target(spec, Entity::Object(o), ctx, stack_obj)
                    {
                        out.push(Entity::Object(o));
                    }
                }
                // "target spell or permanent" (e.g. Moonlace).
                if let TargetKind::Spell(f) = &spec.what {
                    if filter_allows_permanent(f) {
                        for o in self.permanent_ids() {
                            if self.is_legal_target(spec, Entity::Object(o), ctx, stack_obj) {
                                out.push(Entity::Object(o));
                            }
                        }
                    }
                }
            }
            TargetKind::Player(_) => {
                for p in self.players_in_game() {
                    if self.is_legal_target(spec, Entity::Player(p), ctx, stack_obj) {
                        out.push(Entity::Player(p));
                    }
                }
            }
            TargetKind::AnyTarget | TargetKind::ObjectOrPlayer(..) => {
                for o in self.permanent_ids() {
                    if self.is_legal_target(spec, Entity::Object(o), ctx, stack_obj) {
                        out.push(Entity::Object(o));
                    }
                }
                for p in self.players_in_game() {
                    if self.is_legal_target(spec, Entity::Player(p), ctx, stack_obj) {
                        out.push(Entity::Player(p));
                    }
                }
            }
        }
        out
    }

    /// Whether `e` is a legal target for the slot (CR 115.4, 702.11 hexproof,
    /// 702.18 shroud, 702.16 protection).
    pub fn is_legal_target(
        &self,
        spec: &TargetSpec,
        e: Entity,
        ctx: &Ctx,
        stack_obj: ObjectId,
    ) -> bool {
        // Whether it's a legal target is a question about the game as it is now, however
        // the target is chosen or checked (CR 601.2c, 603.3d, 608.2b, 115.7, 707.10c-e):
        // see `Ctx::target_legality`.
        if !ctx.target_legality {
            let mut c = ctx.clone();
            c.target_legality = true;
            return self.is_legal_target(spec, e, &c, stack_obj);
        }
        // A target chosen for each player, with no particular player meant: legal if
        // it's legal for one of them.
        if spec.per_player.is_some() && ctx.iter_player.is_none() {
            return crate::per_player_targets::legal_for_any_player(self, spec, e, ctx, stack_obj);
        }
        // CR 115.5: a spell or ability on the stack is an illegal target for itself (a
        // filter that reaches the stack, "target spell, nonland permanent, or card in a
        // graveyard", would otherwise find it).
        if e == Entity::Object(stack_obj)
            && self
                .try_obj(stack_obj)
                .is_some_and(|o| o.zone == Zone::Stack)
        {
            return false;
        }
        let source_obj = if self.is_live(stack_obj) {
            Some(stack_obj)
        } else {
            ctx.source
        };
        if !self.target_description_matches(spec, e, ctx) {
            return false;
        }
        let by = Targeting::of(self, stack_obj, ctx.casting_card);
        match e {
            Entity::Player(p) => {
                !self.player_untargetable_by(p, ctx.controller, source_obj, by)
                    && !crate::kw::target_forbidden(self, spec, e, source_obj)
            }
            Entity::Object(o) => {
                !self.object_untargetable_by(o, ctx.controller, source_obj, by)
                    && !crate::kw::target_forbidden(self, spec, e, source_obj)
                    && !crate::game_rules::target_forbidden(self, spec, e, source_obj)
            }
        }
    }

    /// Whether `e` fits the description of the target slot (the kind of target, its zone
    /// and its filter: CR 115.2, 115.4), before hexproof, shroud, protection and "can't
    /// be the target" restrictions are considered (see [`Game::is_legal_target`]).
    pub(crate) fn target_description_matches(
        &self,
        spec: &TargetSpec,
        e: Entity,
        ctx: &Ctx,
    ) -> bool {
        match e {
            Entity::Player(p) => {
                if !self.player(p).in_game() {
                    return false;
                }
                match &spec.what {
                    TargetKind::Player(f) => self.player_filter_matches(f, p, ctx),
                    TargetKind::AnyTarget => true,
                    TargetKind::ObjectOrPlayer(_, f) => self.player_filter_matches(f, p, ctx),
                    _ => false,
                }
            }
            Entity::Object(o) => {
                if !self.is_live(o) || ctx.casting_card == Some(o) {
                    return false;
                }
                let ob = self.obj(o);
                if ob.phased_out {
                    return false;
                }
                match &spec.what {
                    TargetKind::Object(f) => {
                        ob.zone.kind().is_some_and(|z| target_zones(f).contains(&z))
                            && self.matches(o, f, ctx)
                    }
                    TargetKind::AnyTarget => {
                        ob.zone == Zone::Battlefield
                            && (ob.is_creature()
                                || ob.is(CardType::Planeswalker)
                                || ob.is(CardType::Battle))
                    }
                    TargetKind::ObjectOrPlayer(f, _) => {
                        ob.zone == Zone::Battlefield && self.matches(o, f, ctx)
                    }
                    TargetKind::Spell(f) => {
                        (ob.is_spell()
                            || (ob.zone == Zone::Battlefield && filter_allows_permanent(f)))
                            && self.matches(o, f, ctx)
                    }
                    TargetKind::Ability(f) => ob.is_stack_ability() && self.matches(o, f, ctx),
                    TargetKind::SpellOrAbility(f) => {
                        ob.zone == Zone::Stack && self.matches(o, f, ctx)
                    }
                    TargetKind::Player(_) => false,
                }
            }
        }
    }

    /// [`Self::object_untargetable_by`] for `source`: the spell or ability on the stack, a card
    /// taken for a spell being cast, or a permanent, for an activated ability of its.
    pub fn object_untargetable(&self, o: ObjectId, by: PlayerId, source: Option<ObjectId>) -> bool {
        self.object_untargetable_by(o, by, source, self.targeting_of(source))
    }

    /// [`Self::player_untargetable_by`], likewise.
    pub fn player_untargetable(&self, p: PlayerId, by: PlayerId, source: Option<ObjectId>) -> bool {
        self.player_untargetable_by(p, by, source, self.targeting_of(source))
    }

    fn targeting_of(&self, source: Option<ObjectId>) -> Targeting {
        let Some(s) = source else {
            return Targeting::Activated;
        };
        let card = self.obj(s).zone != Zone::Battlefield;
        Targeting::of(self, s, card.then_some(s))
    }

    /// Hexproof, shroud, protection and "can't be the target" restrictions on objects, for a
    /// spell or ability of `by`: its object on the stack, or `source`'s, not yet there, and
    /// which it is.
    pub fn object_untargetable_by(
        &self,
        o: ObjectId,
        by: PlayerId,
        source: Option<ObjectId>,
        targeting: Targeting,
    ) -> bool {
        // CR 801.4: objects outside the controller's range of influence can't be targeted.
        if !crate::multiplayer::range::sees_object(self, by, source, o) {
            return true;
        }
        let ob = self.obj(o);
        // Hexproof, shroud and protection are abilities of permanents: a spell with them
        // on the stack can still be targeted (CR 113.6, 702.11b, 702.16b, 702.18a).
        if ob.zone == Zone::Battlefield {
            let c = &ob.chars;
            // CR 702.18a shroud
            if c.has_keyword(KeywordKind::Shroud)
                && !crate::prohibitions::targetable_as_though_no(self, o, by, KeywordKind::Shroud)
            {
                return true;
            }
            // CR 702.11b hexproof (and "hexproof from", 702.11d). An ability's qualities
            // are those of its source (CR 113.7), except a quality naming the kind of
            // ability ("hexproof from activated and triggered abilities").
            // CR 702.11e: "as though it didn't have hexproof" covers hexproof from too.
            let ignore_hexproof =
                crate::kw::hexproof::hexproof_ignored(self, Entity::Object(o), by)
                    || crate::prohibitions::targetable_as_though_no(
                        self,
                        o,
                        by,
                        KeywordKind::Hexproof,
                    );
            for kw in c.keywords_of(KeywordKind::Hexproof) {
                if self.are_opponents(by, ob.controller) && !ignore_hexproof {
                    match &kw.filter {
                        None => return true,
                        Some(f) => {
                            if let Some(s) = source {
                                if crate::kw::hexproof::quality_stops(self, f, o, s, targeting) {
                                    return true;
                                }
                            }
                        }
                    }
                }
            }
            // CR 702.16b protection: can't be the target of spells/abilities from sources with the quality.
            if let Some(s) = source {
                if self.protected_from(o, s) {
                    return true;
                }
            }
        }
        // Static and resolved "can't be the target" restrictions.
        let check = |r: &Restriction, rs: Option<ObjectId>, rc: PlayerId| -> bool {
            if let Restriction::CantBeTargeted { what, by: tr } = r {
                // CR 109.2: a restriction about "creatures you control" is about permanents;
                // a creature spell on the stack or a creature card in a graveyard isn't one
                // of them (Autumn's Veil doesn't stop Counterspell from targeting your
                // creature spell, Dense Foliage's "Creatures can't be the targets of
                // spells" doesn't stop Raise Dead), while one about spells, or about cards
                // in graveyards (Dennick, Pious Apprentice, CR 109.2a), is.
                if ob.zone != Zone::Battlefield
                    && !matches!(what, Filter::Source | Filter::Any)
                    && !ob
                        .zone
                        .kind()
                        .is_some_and(|z| target_zones(what).contains(&z))
                {
                    return false;
                }
                if !self.matches(o, what, &Ctx::new(rs, rc)) {
                    return false;
                }
                match tr {
                    TargetRestriction::Any => true,
                    TargetRestriction::SpellsOrActivatedAbilities => {
                        targeting != Targeting::Triggered
                    }
                    TargetRestriction::Opponents => self.are_opponents(by, rc),
                    TargetRestriction::Sources(f) => source
                        .is_some_and(|s| targeting.source_matches(self, s, f, &Ctx::new(rs, rc))),
                    TargetRestriction::OpponentsSources(f) => {
                        self.are_opponents(by, rc)
                            && source.is_some_and(|s| {
                                targeting.source_matches(self, s, f, &Ctx::new(rs, rc))
                            })
                    }
                }
            } else {
                false
            }
        };
        self.statics
            .restrictions
            .iter()
            .any(|(s, c, r)| check(r, Some(*s), *c))
            || self.rule_effects.iter().any(|e| {
                e.objects.as_ref().is_none_or(|v| v.contains(&o))
                    && check(&e.restriction, e.source, e.controller)
            })
    }

    /// The same for players.
    pub fn player_untargetable_by(
        &self,
        p: PlayerId,
        by: PlayerId,
        source: Option<ObjectId>,
        targeting: Targeting,
    ) -> bool {
        // CR 801.4: players outside the controller's range of influence can't be targeted.
        if !crate::multiplayer::range::sees_player(self, by, source, p) {
            return true;
        }
        let pl = self.player(p);
        for m in &pl.mods {
            match m {
                PlayerModification::Shroud => return true,
                PlayerModification::Hexproof
                    if self.are_opponents(by, p)
                        && !crate::kw::hexproof::hexproof_ignored(self, Entity::Player(p), by) =>
                {
                    return true
                }
                PlayerModification::HexproofFrom(f)
                    if self.are_opponents(by, p)
                        && !crate::kw::hexproof::hexproof_ignored(self, Entity::Player(p), by) =>
                {
                    if let Some(s) = source {
                        if self.matches(self.ability_source_of(s), f, &Ctx::new(None, p)) {
                            return true;
                        }
                    }
                }
                PlayerModification::ProtectionFrom(f) => {
                    if let Some(s) = source {
                        if self.matches(self.ability_source_of(s), f, &Ctx::new(None, p)) {
                            return true;
                        }
                    }
                }
                _ => {}
            }
        }
        let check = |r: &Restriction, rs: Option<ObjectId>, rc: PlayerId| -> bool {
            if let Restriction::PlayerCantBeTargeted { who, by: tr } = r {
                if !self.player_filter_matches(who, p, &Ctx::new(rs, rc)) {
                    return false;
                }
                match tr {
                    TargetRestriction::Any => true,
                    TargetRestriction::SpellsOrActivatedAbilities => {
                        targeting != Targeting::Triggered
                    }
                    TargetRestriction::Opponents => self.are_opponents(by, p),
                    TargetRestriction::Sources(f) => source
                        .is_some_and(|s| targeting.source_matches(self, s, f, &Ctx::new(rs, rc))),
                    TargetRestriction::OpponentsSources(f) => {
                        self.are_opponents(by, rc)
                            && source.is_some_and(|s| {
                                targeting.source_matches(self, s, f, &Ctx::new(rs, rc))
                            })
                    }
                }
            } else {
                false
            }
        };
        self.statics
            .restrictions
            .iter()
            .any(|(s, c, r)| check(r, Some(*s), *c))
            || self
                .rule_effects
                .iter()
                .any(|e| check(&e.restriction, e.source, e.controller))
    }

    /// For an activated or triggered ability on the stack, the object that is its source
    /// (its last known information if it has left its zone); otherwise the object itself.
    pub fn ability_source_of(&self, id: ObjectId) -> ObjectId {
        match self.obj(id).stack.as_deref().map(|s| &s.kind) {
            Some(StackKind::Activated { source: s, .. })
            | Some(StackKind::Triggered { source: s, .. }) => *s,
            _ => id,
        }
    }

    /// Whether permanent/object `o` has protection from `source` (CR 702.16).
    pub fn protected_from(&self, o: ObjectId, source: ObjectId) -> bool {
        let ob = self.obj(o);
        let src_ctx = Ctx::new(Some(o), ob.controller);
        // For abilities on the stack, the source of the ability is its source object.
        let src = self.ability_source_of(source);
        ob.chars
            .keywords_of(KeywordKind::Protection)
            .any(|k| match &k.filter {
                None => true,
                Some(f) => self.matches(src, f, &src_ctx),
            })
    }

    /// Asks the controller to choose targets for each slot. Returns None if impossible.
    /// `only_players`, if given, are the only players that may be chosen as targets ("each
    /// mode must target a different player", see `mode_players`). `costs`: the costs of a spell
    /// being cast that depend on its targets, with the modes before this one. `choosing`: what
    /// must be among the targets. Returns the targets per slot and, for slots chosen for each
    /// player, the player each target is for.
    #[allow(clippy::type_complexity)]
    fn choose_targets_for(
        &mut self,
        specs: &[TargetSpec],
        ctx: &mut Ctx,
        stack_obj: ObjectId,
        only_players: Option<&[PlayerId]>,
        costs: Option<(&TargetCosts<'_>, &[ChosenMode])>,
        choosing: &crate::must_target::Choosing<'_>,
    ) -> Option<(Vec<Vec<Entity>>, Vec<Vec<PlayerId>>)> {
        let mut out: Vec<Vec<Entity>> = vec![vec![]; specs.len()];
        let mut players: Vec<Vec<PlayerId>> = vec![vec![]; specs.len()];
        // CR 601.7b: when the controller and an opponent both choose targets, the
        // controller chooses first.
        let by_other = |s: &TargetSpec| s.chosen_by_opponent || s.chosen_by.is_some();
        let order: Vec<usize> = (0..specs.len())
            .filter(|i| !by_other(&specs[*i]))
            .chain((0..specs.len()).filter(|i| by_other(&specs[*i])))
            .collect();
        // Whether an earlier slot's "of an opponent's choice" has had its opponent chosen.
        let mut opponent_chosen = false;
        for (pos, &i) in order.iter().enumerate() {
            let spec = &specs[i];
            ctx.targets = out.clone();
            // CR 601.2c: a target required only if some choice was made (e.g. a kicker
            // cost was paid) isn't required otherwise.
            if let Some(c) = &spec.condition {
                if !self.eval_cond(c, ctx) {
                    continue;
                }
            }
            let chooser = if spec.chosen_by_opponent {
                // Each "of an opponent's choice" is a choice of its own: the controller
                // decides which opponent makes each one, the same opponent or another (CR
                // 601.7a; Volcanic Offering's rulings), so a later slot's opponent isn't
                // an earlier slot's by default.
                if opponent_chosen {
                    ctx.chosen_player = None;
                }
                opponent_chosen = true;
                let o = self.deciding_opponent(ctx.controller, stack_obj, ctx);
                // Kept for the targets' legality as it resolves (CR 608.2b).
                if let Some(si) = self.objects[stack_obj.0 as usize].stack.as_mut() {
                    si.chosen_values.insert(CHOOSER_KEY, o.0 as i64);
                }
                // "An opponent chooses target creature they control": the target's
                // description can refer to the opponent choosing it.
                ctx.chosen_player = Some(o);
                o
            } else if let Some(who) = &spec.chosen_by {
                // "target ... of their choice": that player chooses (CR 601.2c).
                self.eval_player(who, ctx).unwrap_or(ctx.controller)
            } else {
                ctx.controller
            };
            // "For each opponent, ... [up to one] target creature that player controls": a
            // player without the targets the slot requires leaves the spell or ability
            // without its required targets (CR 601.2c, 603.3d).
            if spec.per_player.is_some() {
                let exclude: Vec<Entity> = spec
                    .distinct_from
                    .iter()
                    .filter_map(|d| out.get(*d as usize))
                    .flatten()
                    .copied()
                    .collect();
                // A target that would leave a later instance of "target" that must be a
                // different object without enough choices isn't one to choose (CR 115.3).
                let later: Vec<usize> = order[pos + 1..]
                    .iter()
                    .copied()
                    .filter(|k| {
                        specs[*k].distinct_from.contains(&(i as u8))
                            || spec.distinct_from.contains(&(*k as u8))
                    })
                    .collect();
                let base = out.clone();
                let keeps = |g: &Game, mine: &[Entity]| {
                    later.is_empty() || {
                        let mut chosen = base.clone();
                        chosen[i] = mine.to_vec();
                        g.distinct_slots_possible(specs, &later, &chosen, ctx, stack_obj)
                    }
                };
                let at = (&out[..], i, &order[pos + 1..]);
                let needed = match choosing.required.is_empty() {
                    true => vec![],
                    false => {
                        let c = crate::per_player_targets::candidates(self, spec, ctx, stack_obj);
                        match choosing.best(self, &c, at, ctx, stack_obj) {
                            (best, true) => best,
                            _ => vec![],
                        }
                    }
                };
                let (t, ps) = crate::per_player_targets::choose(
                    self, spec, ctx, stack_obj, chooser, &exclude, &keeps, &needed,
                )?;
                out[i] = t;
                players[i] = ps;
                continue;
            }
            let mut cands = self.legal_target_candidates(spec, ctx, stack_obj);
            // CR 801.5a: another player choosing the targets chooses among those within
            // their own range of influence too.
            if chooser != ctx.controller {
                cands.retain(|c| crate::multiplayer::range::entity_in_range(self, chooser, *c));
            }
            // "another target": exclude entities chosen in the listed slots.
            for d in &spec.distinct_from {
                if let Some(prev) = out.get(*d as usize) {
                    cands.retain(|c| !prev.contains(c));
                }
            }
            if let Some(allowed) = only_players {
                cands.retain(|c| c.player().is_none_or(|p| allowed.contains(&p)));
            }
            // Targets that must be related to an earlier slot's ("another target creature
            // with the same controller").
            if spec.related_to.is_some() {
                cands.retain(|c| crate::target_groups::related_ok(self, spec, &[*c], &out, ctx));
            }
            let mut spec_max = self.eval_value(&spec.max, ctx).max(0) as u32;
            // CR 601.2c: the number of targets is announced, then they're chosen: "X
            // target creatures" is exactly X of them, never more than the maximum.
            let min = self.target_min(spec, ctx) as u32;
            // CR 601.2d: damage divided among the targets gives each at least 1, so there
            // are never more targets than the amount ("8 damage divided as you choose
            // among X target creatures" can't have nine targets).
            // (An amount the costs will set isn't known yet: see `divide_before_costs`.)
            if let Some(d) = spec
                .divide
                .as_ref()
                .filter(|d| !amount_awaits_costs(d, ctx))
            {
                let total = self.eval_value(d, ctx).max(0) as u32;
                if min > total {
                    return None;
                }
                spec_max = spec_max.min(total.max(min));
            }
            // A target that would leave a later instance of "target" that must be a
            // different object without enough choices isn't one to choose (CR 115.3). For
            // a slot of several targets too: a set with that target would leave the later
            // instance fewer choices still.
            if spec_max >= 1 {
                let later: Vec<usize> = order[pos + 1..].to_vec();
                if later.iter().any(|k| {
                    specs[*k].distinct_from.contains(&(i as u8))
                        || spec.distinct_from.contains(&(*k as u8))
                }) {
                    let base = out.clone();
                    cands.retain(|c| {
                        let mut chosen = base.clone();
                        chosen[i] = vec![*c];
                        self.distinct_slots_possible(specs, &later, &chosen, ctx, stack_obj)
                    });
                }
            }
            // A later slot whose targets must be related to this one's ("another target
            // creature with the same controller"), or whose description refers to this
            // one's target ("target nonland permanent an opponent controls with equal or
            // lesser mana value", Puca's Mischief), needs one to go with each target
            // chosen here: the targets are chosen so that, as a set, they meet every
            // targeting condition (CR 601.2c), so a target that leaves a required later
            // instance of "target" nothing legal isn't one to choose.
            let partners: Vec<usize> = order[pos + 1..]
                .iter()
                .copied()
                .filter(|k| {
                    let s = &specs[*k];
                    (s.related_to.as_ref().is_some_and(|(j, _)| *j as usize == i)
                        || mentions_target(s, i))
                        && s.condition.is_none()
                        && s.per_player.is_none()
                        && self.target_min(s, ctx) > 0
                })
                .collect();
            if !partners.is_empty() {
                let base = out.clone();
                cands.retain(|c| {
                    partners.iter().all(|k| {
                        let s = &specs[*k];
                        let mut c2 = ctx.clone();
                        c2.targets = base.clone();
                        c2.targets[i] = vec![*c];
                        let distinct = s.distinct_from.contains(&(i as u8));
                        self.legal_target_candidates(s, &c2, stack_obj)
                            .into_iter()
                            .any(|d| {
                                !(distinct && d == *c)
                                    && crate::target_groups::related_ok(
                                        self,
                                        s,
                                        &[d],
                                        &c2.targets,
                                        &c2,
                                    )
                            })
                    })
                });
            }
            if (cands.len() as u32) < min {
                return None;
            }
            // Those the spell could be paid for with, for a cost that depends on the targets.
            // (Those that must go together are listed in an order that doesn't depend on seats: a
            // default answer takes the first ones listed.)
            if spec.together.is_some() {
                self.sort_apnap(&mut cands);
            }
            let legal = cands.clone();
            let mut min = min;
            let mut narrowed = None;
            if let Some((costs, earlier)) = costs.filter(|_| {
                chooser == ctx.controller && !spec.random && spec_max > 0 && !cands.is_empty()
            }) {
                let at = crate::target_costs::At {
                    earlier,
                    slot: i,
                    later: &order[pos + 1..],
                    chosen: &out,
                };
                let ctx = &*ctx;
                if let Some(o) = costs.payable_targets(self, ctx, &at, &cands, min, spec_max) {
                    narrowed = Some(Narrowed {
                        legal: &legal,
                        min,
                        max: spec_max,
                        first: o.first,
                    });
                    (cands, min, spec_max) = (o.cands, o.min, o.max);
                }
            }
            // Where an object has to be chosen as a target (`must_target`): one at least, if this
            // slot needs one for it (`needed`); those that go with it first, as a default answer
            // takes the first ones listed; and nothing else where there's room for only one.
            let mut needed: Vec<Entity> = vec![];
            if spec_max > 0 && !choosing.required.is_empty() {
                let at = (&out[..], i, &order[pos + 1..]);
                let (mut best, one) = choosing.best(self, &cands, at, ctx, stack_obj);
                if one {
                    min = min.max(1);
                    needed.clone_from(&best);
                }
                if spec_max > 1 {
                    cands.retain(|c| !best.contains(c));
                    best.append(&mut cands);
                }
                cands = best;
            }
            // Targets that must have a relationship with each other: a group of the
            // required size must exist, and a candidate that no legal group includes isn't
            // one to choose (CR 601.2c), nor one that goes with no object that must be.
            if let Some(grp) = &spec.together {
                use crate::target_groups::{find_group, retain_choosable, retain_choosable_with};
                let (least, most) = (min as usize, spec_max as usize);
                find_group(self, grp, &cands, least, ctx)?;
                retain_choosable(self, grp, &mut cands, least, most, ctx);
                retain_choosable_with(self, grp, &mut cands, &needed, (least, most), ctx);
            }
            // As many as can be chosen together ("with different names").
            let max = spec_max.min(cands.len() as u32);
            let most = crate::target_groups::most_of(
                self,
                spec.together.as_slice(),
                &cands,
                max as usize,
                ctx,
            ) as u32;
            let picked = if most == 0 {
                vec![]
            } else if spec.random {
                // "target ... chosen at random": nobody chooses.
                use rand::seq::SliceRandom;
                let mut v = cands.clone();
                self.sort_apnap(&mut v);
                v.shuffle(&mut self.rng);
                v.truncate(most as usize);
                v
            } else {
                self.ask_targets(
                    chooser,
                    stack_obj,
                    &spec.text,
                    cands.clone(),
                    min,
                    (most, max),
                    narrowed,
                )
            };
            out[i] = match &spec.together {
                // Targets that don't go together: those that can be part of a group that
                // does stay, and the player chooses the rest of it.
                Some(grp) => crate::target_groups::fit(
                    self,
                    grp,
                    picked,
                    &cands,
                    min as usize,
                    ctx,
                    &mut |g, mut c, lo, hi| {
                        if spec.random {
                            use rand::seq::SliceRandom;
                            c.shuffle(&mut g.rng);
                            c.truncate(hi as usize);
                            return c;
                        }
                        g.ask_targets(chooser, stack_obj, &spec.text, c, lo, (hi, hi), None)
                    },
                )?,
                None => picked,
            };
            crate::defending_player::choose_with_targets(self, spec, &out[i], ctx, stack_obj);
        }
        ctx.targets = out.clone();
        if players.iter().all(|v| v.is_empty()) {
            players.clear();
        }
        Some((out, players))
    }

    /// Asks `chooser` for `min` to `most` of the candidates as targets of `stack_obj`: as
    /// many as can go together. An answer of more, up to `max`, is returned as it is, for
    /// the caller to fit (as `ask_entities_together` does); any other answer is replaced by
    /// the first ones listed (at least one, if any must be chosen). `legal`: the legal targets
    /// when only some are offered, as the spell couldn't be paid for with the others. Those can
    /// be answered too: the casting is then illegal and is reversed (CR 601.2h, 734.1).
    #[allow(clippy::too_many_arguments)]
    fn ask_targets(
        &mut self,
        chooser: PlayerId,
        stack_obj: ObjectId,
        text: &str,
        cands: Vec<Entity>,
        min: u32,
        (most, max): (u32, u32),
        legal: Option<Narrowed<'_>>,
    ) -> Vec<Entity> {
        let from = |v: &[Entity], of: &[Entity], lo: u32, hi: u32| {
            (lo..=hi).contains(&(v.len() as u32)) && v.iter().all(|e| of.contains(e)) && distinct(v)
        };
        let answer = self.ask(
            chooser,
            Decision::ChooseTargets {
                source: stack_obj,
                text: text.to_string(),
                candidates: cands.clone(),
                min,
                max: most,
            },
        );
        match answer {
            Answer::Entities(v)
                if from(&v, &cands, min, max)
                    || (legal.as_ref()).is_some_and(|l| from(&v, l.legal, l.min, l.max)) =>
            {
                v
            }
            _ if legal.is_some() => legal.map(|l| l.first).unwrap_or_default(),
            _ => cands.into_iter().take(min as usize).collect(),
        }
    }

    /// Has the targets `chosen` for the modes with the slots `specs` obey as many as they can
    /// of the effects that say that an object must be chosen as a target (CR 601.2c,
    /// `must_target`): the player's other targets stay as far as they're legal with it. Of
    /// several ways, the first one the spell can be paid for with, that has as many targets as
    /// were chosen and changes only one target if there is one. (`before`: the context before any
    /// target was chosen.)
    #[allow(clippy::too_many_arguments)]
    fn obey_must_target(
        &mut self,
        required: &crate::must_target::Required,
        specs: &[&[TargetSpec]],
        chosen: &mut [ChosenMode],
        before: &Ctx,
        ctx: &mut Ctx,
        id: ObjectId,
        costs: Option<&TargetCosts<'_>>,
    ) {
        let mut targets: Vec<Vec<Vec<Entity>>> = chosen.iter().map(|m| m.targets.clone()).collect();
        let mut replaced = false;
        for _ in 0..required.len() {
            let ways = crate::must_target::ways(self, required, specs, &targets, before, id);
            let mut best: Option<((bool, bool, usize), crate::must_target::Way)> = None;
            for w in ways {
                let unpaid = costs.is_some_and(|c| !c.payable(self, &w.targets));
                let key = (unpaid, w.renumbered, w.others.len());
                if best.as_ref().is_none_or(|(k, _)| key < *k) {
                    best = Some((key, w));
                }
            }
            let Some((_, way)) = best else {
                break;
            };
            let k = way.at.0;
            let old = std::mem::replace(&mut targets, way.targets.clone());
            // The player chooses the others that go with it.
            if !way.others.is_empty() {
                targets[k] = self.choose_targets_with(specs[k], &old[k], &way, before, id);
            }
            replaced = true;
        }
        if !replaced {
            return;
        }
        for ((cm, t), specs) in chosen.iter_mut().zip(targets).zip(specs) {
            // Whom those chosen for each player are for.
            let mut ctx = before.clone();
            ctx.targets = t.clone();
            for (i, spec) in specs.iter().enumerate() {
                if spec.per_player.is_none() || cm.targets[i] == t[i] {
                    continue;
                }
                let players = crate::per_player_targets::players_of(self, spec, &t[i], &ctx, id);
                cm.target_players.resize(specs.len(), vec![]);
                cm.target_players[i] = players.unwrap_or_default();
            }
            cm.targets = t;
        }
        // (The defending player is the one with whom the targets chosen in the end are legal.)
        let slots: Vec<TargetSpec> = specs.iter().flat_map(|s| s.iter().cloned()).collect();
        let out: Vec<Vec<Entity>> = chosen.iter().flat_map(|m| m.targets.clone()).collect();
        let defender = crate::defending_player::chosen(before);
        crate::defending_player::choose_again(self, &slots, &out, defender, ctx, id);
    }

    /// The targets of a mode with the slots `specs`, those of `way` with the ones that had to
    /// be replaced chosen by the player; `old`: those they had chosen before.
    fn choose_targets_with(
        &mut self,
        specs: &[TargetSpec],
        old: &[Vec<Entity>],
        way: &crate::must_target::Way,
        before: &Ctx,
        id: ObjectId,
    ) -> Vec<Vec<Entity>> {
        let chooser = before.controller;
        let (k, i) = way.at;
        let mut mode = way.targets[k].clone();
        let mut others = way.others.clone();
        if let (true, Some(grp)) = (others.contains(&i), &specs[i].together) {
            let mut slots = old.to_vec();
            slots[i..].iter_mut().for_each(Vec::clear);
            let cands = crate::must_target::legal_for(self, specs, &slots, i, before, id);
            let mut ctx = before.clone();
            ctx.targets = slots;
            let n = mode[i].len();
            let text = &specs[i].text;
            let v = crate::target_groups::including(
                self,
                grp,
                way.with,
                &old[i],
                &cands,
                (n, n),
                &ctx,
                &mut |g, c, lo, hi| g.ask_targets(chooser, id, text, c, lo, (hi, hi), None),
            );
            if let Some(v) = v {
                let mut with = old.to_vec();
                with[i] = v;
                if let Some((m, o)) =
                    crate::must_target::made_legal(self, specs, with, i, before, id)
                {
                    (mode, others) = (m, o);
                }
            }
        }
        for j in others.into_iter().filter(|j| *j != i) {
            let mut slots = mode.clone();
            slots[j].clear();
            let legal = crate::must_target::legal_for(self, specs, &slots, j, before, id);
            let (kept, more): (Vec<Entity>, Vec<Entity>) =
                legal.into_iter().partition(|e| old[j].contains(e));
            let need = mode[j].len().saturating_sub(kept.len()) as u32;
            if need == 0 || more.len() as u32 <= need {
                continue;
            }
            let text = &specs[j].text;
            let v = self.ask_targets(chooser, id, text, more, need, (need, need), None);
            slots[j] = kept.into_iter().chain(v).collect();
            let made = crate::must_target::made_legal(self, specs, slots.clone(), j, before, id);
            if made.is_some_and(|(_, changed)| changed.is_empty()) {
                mode = slots;
            }
        }
        mode
    }

    fn choose_divisions(
        &mut self,
        specs: &[TargetSpec],
        targets: &[Vec<Entity>],
        ctx: &Ctx,
        stack_obj: ObjectId,
    ) -> Vec<Vec<u32>> {
        let mut out = Vec::new();
        for (spec, slot) in specs.iter().zip(targets.iter()) {
            match &spec.divide {
                // An amount set by what a cost will pay for ("that Equipment's mana
                // value"): divided once what will pay for it is chosen (`divide_before_costs`,
                // `divide_after_costs`).
                Some(total) if !slot.is_empty() && amount_awaits_costs(total, ctx) => {
                    out.push(vec![]);
                }
                Some(total) if !slot.is_empty() => {
                    let mut total = self.eval_value(total, ctx).max(0) as u32;
                    let n = slot.len() as u32;
                    // "Distribute up to N counters among ...": how many is chosen first,
                    // at least one for each target (CR 601.2d).
                    if spec.divide_up_to && total > n {
                        let ans = self.ask(
                            ctx.controller,
                            Decision::ChooseNumber {
                                source: Some(stack_obj),
                                prompt: "Choose how many to distribute".into(),
                                min: n as i64,
                                max: total as i64,
                            },
                        );
                        if let Answer::Number(k) = ans {
                            if k >= n as i64 && k <= total as i64 {
                                total = k as u32;
                            }
                        }
                    }
                    let default = {
                        let mut v = vec![total / n.max(1); slot.len()];
                        let rem = total - (total / n.max(1)) * n;
                        for x in v.iter_mut().take(rem as usize) {
                            *x += 1;
                        }
                        v
                    };
                    let ans = self.ask(
                        ctx.controller,
                        Decision::Divide {
                            source: stack_obj,
                            total,
                            recipients: slot.clone(),
                            min_each: 1,
                        },
                    );
                    let div = match ans {
                        Answer::Numbers(v)
                            if v.len() == slot.len()
                                && v.iter().all(|x| *x >= 1)
                                && crate::decision::checked_sum(&v) == Some(total as i64) =>
                        {
                            v.into_iter().map(|x| x as u32).collect()
                        }
                        _ => default,
                    };
                    out.push(div);
                }
                _ => out.push(vec![]),
            }
        }
        out
    }

    /// Divides an amount set by the Equipment (or other object) a cost of the ability `id`
    /// will unattach ("{3}, Unattach an Equipment from ~: He deals damage equal to that
    /// Equipment's mana value divided as you choose among one, two, or three targets."),
    /// before costs are paid (CR 601.2d): its controller chooses now which one they'll
    /// unattach (CR 601.5), one whose amount gives each target at least one, and is held
    /// to it: the cost part in `cost` that unattaches an object now unattaches that one.
    pub(crate) fn divide_before_costs(
        &mut self,
        id: ObjectId,
        cost: &mut Cost,
        ctx: &Ctx,
    ) -> Result<(), crate::casting::Illegal> {
        if self.undivided(id).is_empty() {
            return Ok(());
        }
        let unattached = cost.parts.iter_mut().find_map(|c| match c {
            CostPart::Effect(e) => match &mut **e {
                Effect::Unattach { what } if matches!(what, Sel::Choose { .. }) => Some(what),
                _ => None,
            },
            _ => None,
        });
        let Some(what) = unattached else {
            return Ok(());
        };
        let Sel::Choose { filter, .. } = &*what else {
            return Ok(());
        };
        let known = |g: &Game, o: ObjectId| {
            let from = g.obj(o).attached_to.into_iter().collect();
            [
                (crate::zones::COST_UNATTACHED, vec![Entity::Object(o)]),
                (crate::zones::COST_UNATTACHED_FROM, from),
            ]
        };
        let enough: Vec<ObjectId> = self
            .battlefield
            .iter()
            .copied()
            .filter(|o| self.matches(*o, filter, ctx))
            .filter(|o| self.can_divide_with(id, &known(self, *o)))
            .collect();
        if enough.is_empty() {
            return Err(crate::casting::Illegal(
                "nothing to unattach gives each target at least one (CR 601.2d)".into(),
            ));
        }
        let prompt = "Choose what to unattach to pay the cost";
        let chosen = self.ask_objects(ctx.controller, Some(id), prompt, enough, 1, 1);
        let Some(o) = chosen.first().copied() else {
            return Ok(());
        };
        *what = Sel::All(Filter::and(vec![filter.clone(), Filter::Objects(vec![o])]));
        let vars = known(self, o);
        self.divide_pending(id, &vars)
    }

    /// The slots of the spell or ability `id` whose amounts were left undivided as its
    /// targets were chosen, because what its costs pay sets them: (chosen mode's index in
    /// `StackInfo::chosen`, target slot, amount, the slot's specification).
    fn undivided(&self, id: ObjectId) -> Vec<(usize, usize, TargetSpec)> {
        let Some(si) = self.obj(id).stack.as_deref() else {
            return vec![];
        };
        let body = self.stack_body(id);
        let mut out = Vec::new();
        for (k, cm) in si.chosen.iter().enumerate() {
            let specs: &[TargetSpec] = match (cm.mode, &body.modal) {
                (Some(m), Some(modal)) => modal.modes.get(m).map_or(&[], |x| &x.targets),
                _ => &body.targets,
            };
            // Only the slots left undivided (the others were divided as their targets
            // were chosen).
            for (i, spec) in specs.iter().enumerate() {
                if spec.divide.is_some()
                    && cm.targets.get(i).is_some_and(|t| !t.is_empty())
                    && cm.divided.get(i).is_none_or(|d| d.is_empty())
                {
                    out.push((k, i, spec.clone()));
                }
            }
        }
        out
    }

    /// Whether each undivided amount of `id`, with `vars` what its costs pay, gives each of
    /// its targets at least one (CR 601.2d).
    fn can_divide_with(&self, id: ObjectId, vars: &[(Var, Vec<Entity>)]) -> bool {
        let Some(si) = self.obj(id).stack.as_deref() else {
            return true;
        };
        let mut ctx = self.stack_ctx(id);
        ctx.vars.extend(vars.iter().cloned());
        self.undivided(id).iter().all(|(k, i, spec)| {
            ctx.targets = si.chosen[*k].targets.clone();
            let total = spec
                .divide
                .as_ref()
                .map_or(0, |v| self.eval_value(v, &ctx).max(0) as usize);
            total >= ctx.targets[*i].len()
        })
    }

    /// Divides the amounts a spell or ability left undivided as its targets were chosen
    /// because what its costs pay set them, right after the costs are paid, for a cost
    /// whose objects aren't chosen earlier ([`Game::divide_before_costs`]; interpretation
    /// `division-names-the-cost-payment-first`).
    pub(crate) fn divide_after_costs(
        &mut self,
        id: ObjectId,
    ) -> Result<(), crate::casting::Illegal> {
        self.divide_pending(id, &[])
    }

    /// Announces the division of the amounts of `id` left undivided, with `vars` what its
    /// costs pay beyond what's recorded already. Each target must receive at least one (CR
    /// 601.2d): with an amount smaller than the number of targets, the division can't be
    /// announced, so casting or activating the spell or ability this way is illegal, and
    /// it's reversed (CR 601.2, 734).
    fn divide_pending(
        &mut self,
        id: ObjectId,
        vars: &[(Var, Vec<Entity>)],
    ) -> Result<(), crate::casting::Illegal> {
        for (k, i, spec) in self.undivided(id) {
            let mut ctx = self.stack_ctx(id);
            ctx.vars.extend(vars.iter().cloned());
            let targets = match self.obj(id).stack.as_deref() {
                Some(si) => si.chosen[k].targets.clone(),
                None => return Ok(()),
            };
            ctx.targets = targets.clone();
            let n = targets[i].len();
            let total = spec
                .divide
                .as_ref()
                .map_or(0, |v| self.eval_value(v, &ctx).max(0) as usize);
            if total < n {
                return Err(crate::casting::Illegal(format!(
                    "{total} can't be divided among {n} targets, at least one each \
                     (CR 601.2d)"
                )));
            }
            let d = self
                .choose_divisions(
                    std::slice::from_ref(&spec),
                    std::slice::from_ref(&targets[i]),
                    &ctx,
                    id,
                )
                .pop()
                .unwrap_or_default();
            if let Some(si) = self.objects[id.0 as usize].stack.as_mut() {
                let slot = &mut si.chosen[k].divided;
                if slot.len() <= i {
                    slot.resize(i + 1, vec![]);
                }
                slot[i] = d;
            }
        }
        Ok(())
    }

    // ------------------------------------------------------------------
    // Resolution (CR 608)
    // ------------------------------------------------------------------

    /// Resolves the top object of the stack.
    pub fn resolve_top(&mut self) {
        let Some(&top) = self.stack.last() else {
            return;
        };
        if self.dirty {
            self.recompute();
        }
        let is_spell = matches!(
            self.obj(top).stack.as_deref().map(|s| &s.kind),
            Some(StackKind::Spell)
        );
        self.log(|g| format!("Resolving {}", g.describe(top)));
        // CR 117.2e: no player has priority while a spell or ability is resolving.
        let priority = self.turn.priority.take();
        let outer = self.resolving.replace(top);
        crate::duration_windows::resolution_begins(self, top);
        let exported = crate::stack_export::resolve_begin(self, top);
        if is_spell {
            self.resolve_spell(top);
        } else {
            self.resolve_ability(top);
        }
        self.turn.priority = priority;
        self.flush_events();
        crate::stack_export::resolve_end(self, exported);
        self.resolving = outer;
        // CR 104.6, 728: the resolved effect restarted the game.
        crate::restart::restart_if_requested(self);
    }

    /// Builds the resolution context for a stack object.
    pub fn stack_ctx(&self, id: ObjectId) -> Ctx {
        let o = self.obj(id);
        let si = o.stack.as_deref().expect("stack object without stack info");
        let (source, ability_uid, link) = match &si.kind {
            StackKind::Spell => (Some(id), 0, 0),
            StackKind::Activated { source, ability } | StackKind::Triggered { source, ability } => {
                (Some(*source), ability.uid, ability.link)
            }
        };
        let mut ctx = self.saved_ctx.get(&id).cloned().unwrap_or_default();
        ctx.source = source;
        ctx.controller = o.controller;
        ctx.stack_obj = Some(id);
        // A resolving spell or ability performs its own effects (CR 609.1), whatever
        // context created it.
        ctx.paying_cost = false;
        ctx.cost_of = None;
        ctx.cause = None;
        ctx.x = si.x.unwrap_or(ctx.x);
        // "When you cast this spell, ... X ...": the X of the spell as it is now (CR 107.3e,
        // 107.3i), or as it last existed on the stack if it has left it (CR 608.2h): an
        // effect may have changed it since the ability triggered (Unbound Flourishing's
        // ruling: "you choose whether to double the value of X before or after that ability
        // resolves"). A spell that left the stack keeps its last stack information.
        if let StackKind::Triggered { source, ability } = &si.kind {
            let cast_self = matches!(&ability.kind, AbilityKind::Triggered(tr)
                if matches!(tr.trigger, TriggerCond::CastSpell { filter: Filter::Source, .. }));
            if cast_self && self.obj(*source).zone == Zone::Stack {
                if let Some(x) = self.obj(*source).stack.as_deref().and_then(|s| s.x) {
                    ctx.x = x;
                }
            }
        }
        ctx.event = si.event.clone().or(ctx.event);
        // An ability's "if it was kicked", "if you cast it from your hand" etc. refer to how
        // its source was cast.
        ctx.cast = match &si.kind {
            StackKind::Spell => Some(si.cast.clone()),
            _ => ctx
                .cast
                .or_else(|| source.and_then(|s| self.obj(s).cast.as_deref().cloned())),
        };
        ctx.ability_uid = ability_uid;
        ctx.link = link;
        ctx.source_lki = si.source_lki.clone();
        if let Some(p) = si.chosen_values.get(&CHOOSER_KEY) {
            ctx.chosen_player = Some(PlayerId(*p as u8));
        }
        crate::defending_player::chosen_before(si, &mut ctx);
        ctx
    }

    /// Re-checks targets (CR 608.2b). Returns (chosen modes with only legal targets, any
    /// target existed, all targets illegal).
    fn recheck_targets(&self, id: ObjectId, body: &Body, ctx: &Ctx) -> (Vec<ChosenMode>, bool) {
        let si = self.obj(id).stack.as_deref().unwrap();
        let mut any_target = false;
        let mut any_legal = false;
        let mut out = Vec::new();
        for cm in &si.chosen {
            let specs: &[TargetSpec] = match (cm.mode, &body.modal) {
                (Some(m), Some(modal)) => &modal.modes[m].targets,
                _ => &body.targets,
            };
            let mut new_targets = Vec::new();
            let mut new_divided = cm.divided.clone();
            let mut c2 = ctx.clone();
            c2.targets = cm.targets.clone();
            c2.target_legality = true;
            for (i, slot) in cm.targets.iter().enumerate() {
                let Some(spec) = specs.get(i.min(specs.len().saturating_sub(1))) else {
                    new_targets.push(slot.clone());
                    continue;
                };
                // Requirements that apply only as the target is chosen aren't rechecked.
                let relaxed = crate::target_rules::relaxed_on_resolution(spec);
                let spec = relaxed.as_ref().unwrap_or(spec);
                let mut legal = Vec::new();
                let mut legal_div = Vec::new();
                for (j, t) in slot.iter().enumerate() {
                    any_target = true;
                    // A target chosen for a player ("target creature that player
                    // controls") must still be legal for that player.
                    let for_player = cm.target_players.get(i).and_then(|v| v.get(j));
                    let ok = match for_player {
                        Some(p) => self.is_legal_target(
                            spec,
                            *t,
                            &crate::per_player_targets::ctx_for(&c2, *p),
                            id,
                        ),
                        None => self.is_legal_target(spec, *t, &c2, id),
                    };
                    let for_type = cm.target_types.get(i).and_then(|v| v.get(j));
                    let ok =
                        ok && crate::target_groups::has_its_card_type(self, *t, for_type.copied());
                    if ok {
                        legal.push(*t);
                        if let Some(d) = cm.divided.get(i).and_then(|d| d.get(j)) {
                            legal_div.push(*d);
                        }
                    }
                }
                // Targets that must have a relationship with each other no longer have
                // it: they're all illegal (CR 608.2b). Which are compared depends on the
                // relationship (see `target_groups`).
                if let Some(grp) = &spec.together {
                    if !crate::target_groups::holds_on_resolution(self, grp, slot, &legal, &c2) {
                        legal.clear();
                        legal_div.clear();
                    }
                }
                // Targets that must be related to another slot's no longer are: neither
                // slot's targets are legal ("if the two target creatures aren't controlled
                // by the same player when the ability resolves, the ability does nothing").
                let unrelated = |k: usize| {
                    specs.get(k).is_some_and(|s| {
                        cm.targets.get(k).is_some_and(|mine| {
                            !crate::target_groups::related_ok(self, s, mine, &cm.targets, &c2)
                        })
                    })
                };
                let related_from_later = (0..cm.targets.len()).any(|k| {
                    specs
                        .get(k)
                        .and_then(|s| s.related_to.as_ref())
                        .is_some_and(|(j, _)| *j as usize == i)
                        && unrelated(k)
                });
                if unrelated(i) || related_from_later {
                    legal.clear();
                    legal_div.clear();
                }
                any_legal |= !legal.is_empty();
                // CR 608.2b: damage divided onto an illegal target isn't dealt; keep the
                // remaining divisions aligned with the remaining targets.
                if let Some(d) = new_divided.get_mut(i) {
                    if !d.is_empty() {
                        *d = legal_div;
                    }
                }
                new_targets.push(legal);
            }
            // The players the remaining targets were chosen for, still aligned with them.
            let target_players = cm
                .target_players
                .iter()
                .enumerate()
                .map(|(i, ps)| {
                    let kept = new_targets.get(i).map(Vec::as_slice).unwrap_or(&[]);
                    cm.targets
                        .get(i)
                        .map(|orig| {
                            orig.iter()
                                .zip(ps.iter())
                                .filter(|(t, _)| kept.contains(t))
                                .map(|(_, p)| *p)
                                .collect()
                        })
                        .unwrap_or_default()
                })
                .collect();
            out.push(ChosenMode {
                mode: cm.mode,
                targets: new_targets,
                divided: new_divided,
                target_players,
                target_types: vec![],
            });
        }
        (out, any_target && !any_legal)
    }

    fn resolve_ability(&mut self, id: ObjectId) {
        let body = self.stack_body(id);
        let mut ctx = self.stack_ctx(id);
        let si = self.obj(id).stack.as_deref().unwrap().clone();
        let (src, uid) = match &si.kind {
            StackKind::Triggered { source, ability } | StackKind::Activated { source, ability } => {
                (*source, ability.uid)
            }
            _ => (ObjectId(0), 0),
        };
        // CR 608.2a: intervening "if".
        if let StackKind::Triggered { ability, .. } = &si.kind {
            if let AbilityKind::Triggered(t) = &ability.kind {
                if let Some(c) = &t.intervening_if {
                    // The source as it last existed: an Aura whose enchanted permanent
                    // left the battlefield first wasn't enchanting anything. (A trigger on
                    // that permanent leaving looks back in time, CR 603.10a.)
                    let detach = !matches!(
                        t.trigger,
                        TriggerCond::LeavesBattlefield(_) | TriggerCond::Dies(_)
                    ) && crate::attach::attached_to_nothing(self, src);
                    // (What it was last attached to too, which `Sel::AttachedTo` reads for a
                    // source that left after becoming unattached, CR 701.3d.)
                    let saved = if detach {
                        let o = &mut self.objects[src.0 as usize];
                        (o.attached_to.take(), o.last_attached_to.take())
                    } else {
                        (None, None)
                    };
                    let holds = self.eval_cond(c, &ctx);
                    if detach {
                        let o = &mut self.objects[src.0 as usize];
                        o.attached_to = saved.0;
                        o.last_attached_to = saved.1;
                    }
                    if !holds {
                        self.remove_from_stack(id);
                        return;
                    }
                }
            }
        }
        let (chosen, all_illegal) = self.recheck_targets(id, &body, &ctx);
        crate::stack_export::rechecked(self, id, &body, &ctx, &chosen);
        if all_illegal && !crate::game_rules::resolves_despite_illegal_targets(&body) {
            // CR 608.2b: doesn't resolve.
            self.remove_from_stack(id);
            return;
        }
        // CR 603.7h: count the resolutions of this ability this turn (this one included).
        *self.objects[src.0 as usize]
            .triggers_this_turn
            .entry(uid | crate::triggers::turn_keys::RESOLVED)
            .or_insert(0) += 1;
        let trig = match &si.kind {
            StackKind::Triggered { ability, .. } => match &ability.kind {
                AbilityKind::Triggered(t) => Some(t.clone()),
                _ => None,
            },
            _ => None,
        };
        // CR 603.6e: an Aura's ability that triggers on the enchanted permanent leaving the
        // battlefield can find the new object the Aura card became in its owner's
        // graveyard.
        if let Some(t) = &trig {
            let about_enchanted = match &t.trigger {
                TriggerCond::LeavesBattlefield(f) | TriggerCond::Dies(f) => {
                    filter_mentions_attached(f)
                }
                _ => false,
            };
            // The object the Aura card became when it was put there — not a later one,
            // if it has left the graveyard since (CR 400.7).
            let now = self.obj(src).next.unwrap_or(src);
            if about_enchanted
                && now != src
                && self.obj(src).chars.has_subtype("Aura")
                && matches!(self.obj(now).zone, Zone::Graveyard(_))
            {
                ctx.source = Some(now);
            }
        }
        // CR 603.2h: once the action has been taken this turn, other instances of the
        // ability already on the stack do nothing as they resolve.
        let once = trig
            .as_ref()
            .is_some_and(|t| t.do_once_per_turn)
            .then_some(OnceAction::new(src, uid, ctx.controller));
        if !once.is_some_and(|a| once_each_turn::taken(self, a)) {
            ctx.offer_taken = None;
            ctx.once_action = once;
            self.exec_chosen(&body, &chosen, &mut ctx);
            // An action it doesn't offer, but performs.
            if once.is_some() && ctx.offer_taken.is_none() {
                let done = ctx.prev_happened;
                once_each_turn::offered(self, &mut ctx, done);
            }
        }
        if let StackKind::Triggered { ability, .. } | StackKind::Activated { ability, .. } =
            &si.kind
        {
            let name = si
                .source_lki
                .as_ref()
                .map_or(&self.obj(src).chars.name, |c| &c.name);
            crate::structure::record(ability, name, "resolved");
        }
        // The last instruction's events are checked for triggers before the ability
        // leaves the stack (CR 603.2, 608.2n).
        self.action_boundary();
        // CR 608.2n: the ability ceases to exist.
        self.remove_from_stack(id);
        // CR 608.2p: then abilities that trigger when it resolves trigger.
        let controller = self.obj(id).controller;
        self.emit(Event::AbilityResolved {
            ability: id,
            source: src,
            controller,
        });
    }

    /// Executes a body's effect(s) for the chosen modes.
    pub fn exec_chosen(&mut self, body: &Body, chosen: &[ChosenMode], ctx: &mut Ctx) {
        // CR 805.9: which active player "the active player" refers to.
        crate::teams::choose_active_player(self, body, chosen, ctx);
        for cm in chosen {
            // A body without targets of its own created by another ability (a reflexive
            // or delayed triggered ability, CR 603.12, 603.7c) refers to the targets of
            // the ability that created it ("When you do, destroy that permanent").
            let own_targets =
                !(body.targets.is_empty() && body.modal.is_none()) || !cm.targets.is_empty();
            if own_targets {
                ctx.targets = cm.targets.clone();
                ctx.divided = cm.divided.clone();
            }
            let effect = match (cm.mode, &body.modal) {
                (Some(m), Some(modal)) => modal.modes[m].effect.clone(),
                _ => body.effect.clone(),
            };
            self.exec(&effect, ctx);
        }
        // A modal spell's other spell abilities (the paragraph after the modes: "Then
        // return a creature card ..." of Blood on the Snow, Thermal Flux's delayed draw)
        // are performed once, after the chosen modes (CR 608.2c). `spell_body` combines
        // them into the effect of the modal body, whose own effect is nothing.
        if body.modal.is_some() && !matches!(body.effect, Effect::Noop) && !chosen.is_empty() {
            let effect = body.effect.clone();
            self.exec(&effect, ctx);
        }
    }

    /// CR 608.3g: static abilities of a resolving permanent spell that function on the
    /// stack and create delayed triggered abilities create them as it enters. "It" is the
    /// new permanent.
    fn delayed_triggers_as_enters(&mut self, spell: &GameObject, new: ObjectId) {
        for a in &spell.chars.abilities {
            let AbilityKind::Static(s) = &a.kind else {
                continue;
            };
            let StaticEffect::DelayedTriggerAsEnters {
                condition,
                trigger,
                body,
            } = &s.effect
            else {
                continue;
            };
            let mut ctx = Ctx::new(Some(new), spell.controller);
            ctx.cast = spell.stack.as_deref().map(|si| si.cast.clone());
            if let Some(c) = condition {
                let mut sctx = ctx.clone();
                sctx.source = Some(spell.id);
                if !self.eval_cond(c, &sctx) {
                    continue;
                }
            }
            ctx.set_var(vars::IT, vec![Entity::Object(new)]);
            let id = self.new_effect_id();
            self.delayed_triggers.push(crate::game::DelayedTrigger {
                id,
                source: Some(new),
                controller: spell.controller,
                trigger: trigger.clone(),
                body: body.clone(),
                once: true,
                ctx,
                created_turn: self.turn.number,
                created_step: Some(self.turn.step),
                created_steps: self.turn.step_log.len(),
                for_rest_of_game: false,
                performer: None,
            });
        }
    }

    pub(crate) fn remove_from_stack(&mut self, id: ObjectId) {
        self.stack.retain(|x| *x != id);
        let o = &mut self.objects[id.0 as usize];
        if o.kind == ObjKind::StackAbility {
            o.zone = Zone::Nowhere;
            // CR 603.8: a state trigger can trigger again once it has left the stack
            // (resolved, been countered, or otherwise removed).
            self.state_trigger_gone(id);
        }
        self.saved_ctx.remove(&id);
        self.dirty = true;
    }

    fn resolve_spell(&mut self, id: ObjectId) {
        let o = self.obj(id).clone();
        let controller = o.controller;
        let is_permanent = o.chars.is_permanent_type();
        let mut body = self.spell_body(id);
        // CR 303.4a / 608.3b: an Aura spell's target is what it will enchant, as when it
        // was cast.
        if o.chars.has_subtype("Aura") && body.targets.is_empty() && !o.face_down {
            if let Some(spec) = crate::attach::aura_target_spec(&o.chars) {
                body.targets.push(spec);
            }
        }
        let mut ctx = self.stack_ctx(id);
        let (chosen, all_illegal) = self.recheck_targets(id, &body, &ctx);
        crate::stack_export::rechecked(self, id, &body, &ctx, &chosen);
        let si = o.stack.as_deref().unwrap().clone();
        if is_permanent {
            // CR 608.3
            let mut etb = EtbInfo {
                cast: Some(si.cast.clone()),
                ..Default::default()
            };
            // The permanent's controller by default is the player who put the spell on the
            // stack; an effect that gave another player control of the spell keeps
            // applying to the permanent (CR 110.2b, 112.4).
            etb.controller = Some(o.base_controller);
            if o.face_down {
                etb.face_down = Some(match &si.cast.method {
                    CastMethod::FaceDown(k) => *k,
                    _ => KeywordKind::Morph,
                });
            }
            if matches!(o.face, FaceState::Back) {
                etb.face = Some(FaceState::Back);
            }
            let is_aura = o.chars.has_subtype("Aura");
            let bestowed = si.cast.paid.iter().any(|p| p == "bestow");
            if is_aura && !body.targets.is_empty()
                || (is_aura && si.chosen.iter().any(|c| !c.targets.is_empty()))
            {
                let target = chosen
                    .first()
                    .and_then(|c| c.targets.first())
                    .and_then(|v| v.first())
                    .copied();
                match target {
                    Some(t) => etb.attach_to = Some(t),
                    None if all_illegal && bestowed => {
                        // CR 702.103e: becomes a creature spell and resolves.
                        crate::keyword_impls::unbestow_on_stack(self, id);
                    }
                    None if all_illegal => {
                        // CR 608.3b: doesn't resolve.
                        self.counter_or_fizzle(id, MoveCause::Resolve);
                        return;
                    }
                    None => {}
                }
            } else if all_illegal && !crate::keyword_impls::is_mutating(self, id) {
                self.counter_or_fizzle(id, MoveCause::Resolve);
                return;
            }
            if crate::keyword_impls::is_mutating(self, id) && !all_illegal {
                crate::keyword_impls::resolve_mutate(self, id);
                return;
            }
            if let Some(dest) = crate::kw::permanent_resolved_destination(self, id) {
                // A keyword puts the resolving permanent spell somewhere else instead
                // (e.g. rebound on a creature spell, CR 702.88a; buyback on
                // a permanent spell, which goes to its owner's hand, CR 702.27a).
                let moved = self.move_object_ev(MoveEv {
                    obj: id,
                    to: dest.0,
                    pos: dest.1,
                    cause: MoveCause::Resolve,
                    by: Some(controller),
                    etb: EtbInfo::default(),
                    source: None,
                });
                if let Some(new) = moved {
                    crate::kw::after_spell_resolved(self, id, new);
                }
                self.emit(Event::SpellResolved { spell: id });
                return;
            }
            crate::kw::before_permanent_enters(self, id);
            crate::kw::permanent_spell_etb(self, id, &mut etb);
            let copy = o.kind == ObjKind::SpellCopy || o.kind == ObjKind::CardCopy;
            if copy {
                // CR 608.3f: a copy of a permanent spell becomes a token.
                self.objects[id.0 as usize].kind = ObjKind::Token;
            }
            let res = self.move_object_ev(MoveEv {
                obj: id,
                to: Zone::Battlefield,
                pos: LibraryPosition::Top,
                cause: MoveCause::Resolve,
                by: Some(controller),
                etb,
                source: None,
            });
            if res.is_none() && self.is_live(id) {
                // CR 608.3e: can't be put onto the battlefield → graveyard.
                let owner = o.owner;
                self.move_object(
                    id,
                    Zone::Graveyard(owner),
                    MoveCause::Resolve,
                    Some(controller),
                );
            }
            if let Some(new) = res {
                // CR 607.2q: cards exiled to pay its cost are exiled with the permanent.
                for c in &si.cast.cost_objects {
                    let now = self.current(*c);
                    if self.is_live(now) && self.obj(now).zone == Zone::Exile {
                        self.objects[new.0 as usize]
                            .linked
                            .entry(0)
                            .or_default()
                            .push(now);
                    }
                }
                self.delayed_triggers_as_enters(&o, new);
                crate::keyword_impls::after_permanent_spell_resolves(self, id, new);
            }
            self.emit(Event::SpellResolved { spell: id });
            return;
        }
        // Instant or sorcery (CR 608.2).
        if all_illegal {
            self.counter_or_fizzle(id, MoveCause::Resolve);
            return;
        }
        self.exec_chosen(&body, &chosen, &mut ctx);
        // The last instruction's events are checked for triggers before the spell leaves
        // the stack (CR 603.2, 608.2n).
        self.action_boundary();
        for a in &o.chars.abilities {
            if matches!(a.kind, AbilityKind::Spell(_)) {
                crate::structure::record(a, &o.chars.name, "resolved");
            }
        }
        // CR 608.2n: put into owner's graveyard (or wherever a replacement sends it).
        if self.is_live(id) && self.obj(id).zone == Zone::Stack {
            let (dest, declined) =
                crate::keyword_impls::choose_resolved_spell_destination(self, id);
            let moved = self.move_object_ev(MoveEv {
                obj: id,
                to: dest.0,
                pos: dest.1,
                cause: MoveCause::Resolve,
                by: Some(controller),
                etb: EtbInfo::default(),
                source: None,
            });
            // The keyword's replacement effect (e.g. rebound's delayed trigger) happens
            // only if it was applied.
            if let (Some(new), false) = (moved, declined) {
                crate::keyword_impls::after_spell_resolved(self, id, new);
            }
        }
        self.emit(Event::SpellResolved { spell: id });
    }

    /// Removes a spell that failed to resolve (or was countered) to its owner's graveyard,
    /// honoring replacement effects (e.g. flashback exile). Abilities just leave the stack.
    pub fn counter_or_fizzle(&mut self, id: ObjectId, cause: MoveCause) {
        let o = self.obj(id);
        if o.kind == ObjKind::StackAbility {
            self.remove_from_stack(id);
            return;
        }
        let owner = o.owner;
        // CR 701.6a: a countered spell is put into its owner's graveyard, and the
        // replacement effects that would modify that event apply to it as to any other
        // (CR 616.1): a self-replacement effect of the effect countering it first ("if
        // that spell is countered this way, exile it with three time counters on it
        // instead", CR 616.1a), and among the others, in the order the spell's controller
        // chooses, the effect of how it was cast: flashback's "exile this card instead of
        // putting it anywhere else any time it would leave the stack" is a static ability
        // of the card (CR 702.34a), not part of a spell's effect (CR 614.15), so Rest in
        // Peace's or Dauthi Voidwalker's may be applied first
        // (`leaving-the-stack-exile-among-other-replacements`).
        self.move_object_ev(MoveEv {
            obj: id,
            to: Zone::Graveyard(owner),
            pos: LibraryPosition::Top,
            cause,
            by: None,
            etb: EtbInfo::default(),
            source: None,
        });
        // (See `Game::countered_card_enters_as_a_new_object`.)
        if let Some(spell) = self.zones.countered_spell.take() {
            let o = &mut self.objects[id.0 as usize];
            o.controller = spell.controller;
            o.chars = spell.chars;
            o.copiable = spell.copiable;
            o.stack = spell.stack;
            o.choices = spell.choices;
            o.linked_choices = spell.linked_choices;
        }
    }

    /// The card of a countered spell that an effect puts onto the battlefield instead of into
    /// a graveyard (Desertion) isn't the permanent that spell would have become: the spell
    /// didn't resolve (CR 701.6a), and the card is a new object (CR 400.7). From here on, the
    /// effects on the spell don't apply to it (CR 110.2b, 400.7a), nor what an effect says of
    /// the permanent the spell becomes ("that creature enters with a finality counter on
    /// it"); it wasn't cast (Desertion's ruling), and nothing was paid or chosen for it (CR
    /// 400.7d, 607.2d). The spell itself keeps all this as last known information, which
    /// `Game::counter_or_fizzle` gives back to it once the card has moved.
    pub(crate) fn countered_card_enters_as_a_new_object(&mut self, id: ObjectId) {
        self.zones.countered_spell = Some(Box::new(self.obj(id).clone()));
        for e in self.effects.iter_mut() {
            if let Affected::Objects(v) = &mut e.affected {
                v.retain(|x| *x != id);
            }
        }
        for r in self.replacements.iter_mut() {
            if let Some(v) = &mut r.objects {
                v.retain(|x| *x != id);
            }
        }
        let o = &mut self.objects[id.0 as usize];
        if let Some(si) = o.stack.as_deref_mut() {
            si.cast = CastInfo::default();
        }
        o.choices = Default::default();
        // (A choice made before the game began follows the card, CR 607.2p.)
        o.linked_choices.retain(|link, _| *link == PREGAME_LINK);
        self.dirty = true;
        self.recompute();
    }

    /// Counters a spell or ability (CR 701.6) by the spell or ability `by` (its
    /// controller's). Returns false if it can't be countered.
    pub fn counter(&mut self, id: ObjectId, by: Option<ObjectId>) -> bool {
        let cause = crate::event_causes::Cause::of_source(self, by);
        self.counter_by(id, cause)
    }

    /// Counters a spell or ability (CR 701.6); `cause` is the spell or ability countering
    /// it, which the countered event records ("a creature spell you cast this turn was
    /// countered by a spell or ability an opponent controlled"). Returns false if it can't
    /// be countered.
    pub fn counter_by(&mut self, id: ObjectId, cause: crate::event_causes::Cause) -> bool {
        if !self.is_live(id) || self.obj(id).zone != Zone::Stack {
            return false;
        }
        if self.cant_be_countered(id)
            || crate::game_rules::cant_be_countered_by(self, id, cause.obj)
        {
            return false;
        }
        // A replacement of the counter event itself ("If a spell or ability you control
        // would counter a spell, instead exile that spell ...", CR 614.1a): the spell
        // isn't countered.
        if self.obj(id).kind != ObjKind::StackAbility
            && crate::counter_replacement::replace(self, id, cause)
        {
            return false;
        }
        self.counter_or_fizzle(id, MoveCause::Counter);
        self.emit(Event::Countered {
            what: id,
            cause: cause.obj,
            by: cause.by,
        });
        true
    }

    pub fn cant_be_countered(&self, id: ObjectId) -> bool {
        // CR 603.1a: "This ability can't be countered."
        if let Some(StackKind::Triggered { ability, .. }) =
            self.obj(id).stack.as_deref().map(|s| &s.kind)
        {
            if matches!(&ability.kind, AbilityKind::Triggered(t) if t.cant_be_countered) {
                return true;
            }
        }
        self.statics.restrictions.iter().any(|(s, c, r)| match r {
            Restriction::CantBeCountered(f) => self.matches(id, f, &Ctx::new(Some(*s), *c)),
            _ => false,
        }) || self.rule_effects.iter().any(|e| match &e.restriction {
            Restriction::CantBeCountered(f) => {
                e.objects.as_ref().is_none_or(|v| v.contains(&id))
                    && self.matches(id, f, &Ctx::new(e.source, e.controller))
            }
            _ => false,
        })
    }
}

/// Whether a spell-target filter explicitly allows permanents too ("target spell or
/// permanent" compiles to `Or([Spell, Permanent])`, and in "target spell or creature",
/// `Or([Spell, Type(Creature)])`, the alternative that isn't a spell is a creature
/// permanent), also under a qualifier the alternatives share ("up to one other target
/// creature or spell", Aang, Swift Savior: `And([Or([Type(Creature), Spell]), Other])`):
/// each part of an `And` that mentions a spell must allow a permanent. Alternatives none of
/// which is a spell describe the spell itself (a "target artifact or creature spell"
/// filter written `Or([Type(Artifact), Type(Creature)])`, leaving the spell to the target
/// kind, CR 109.2b): they allow a permanent only by saying "permanent".
pub(crate) fn filter_allows_permanent(f: &Filter) -> bool {
    fn mentions_spell(f: &Filter) -> bool {
        match f {
            Filter::Spell => true,
            Filter::And(v) | Filter::Or(v) => v.iter().any(mentions_spell),
            _ => false,
        }
    }
    match f {
        Filter::Permanent => true,
        Filter::Or(v) if v.iter().any(mentions_spell) => v
            .iter()
            .any(|x| !mentions_spell(x) || filter_allows_permanent(x)),
        Filter::And(v) if v.iter().any(mentions_spell) => v
            .iter()
            .filter(|x| mentions_spell(x))
            .all(filter_allows_permanent),
        Filter::Or(v) | Filter::And(v) => v.iter().any(filter_allows_permanent),
        _ => false,
    }
}

/// Whether a filter refers to the object the source is attached to ("enchanted creature").
fn filter_mentions_attached(f: &Filter) -> bool {
    match f {
        Filter::AttachedToSource => true,
        Filter::And(v) | Filter::Or(v) => v.iter().any(filter_mentions_attached),
        _ => false,
    }
}

/// Whether the description of target slot `spec` refers to the target chosen for slot
/// `j` ("that player", "with equal or lesser mana value": `Sel::Target(j)`; "that player or
/// that planeswalker's controller", Searing Blaze: `PlayerRel::TargetOrController(j)`).
pub(crate) fn mentions_target(spec: &TargetSpec, j: usize) -> bool {
    let what = format!("{:?}", spec.what);
    what.contains(&format!("Target({j})")) || what.contains(&format!("TargetOrController({j})"))
}

/// The targets offered for a slot are fewer than the legal ones (`target_costs`).
struct Narrowed<'a> {
    /// The legal targets, and how many of them could be chosen.
    legal: &'a [Entity],
    min: u32,
    max: u32,
    /// The default answer: some with which the spell can be paid for.
    first: Vec<Entity>,
}

fn distinct(v: &[Entity]) -> bool {
    let mut s = v.to_vec();
    s.sort();
    s.windows(2).all(|w| w[0] != w[1])
}

/// The zones the objects a target filter describes are in (the battlefield unless it says
/// otherwise): each alternative's own zone for "target creatures from the battlefield
/// and/or creature cards from graveyards".
pub(crate) fn target_zones(f: &Filter) -> Vec<ZoneKind> {
    let one = |f: &Filter| f.zone().unwrap_or(ZoneKind::Battlefield);
    // Objects an earlier instruction acted on, wherever that put them ("up to one target
    // creature card exiled this way"): the public zones they can be in.
    let among_selected = |f: &Filter| match f {
        Filter::In(_) => true,
        Filter::And(v) => v.iter().any(|x| matches!(x, Filter::In(_))),
        _ => false,
    };
    if f.zone().is_none() && among_selected(f) {
        return vec![ZoneKind::Battlefield, ZoneKind::Graveyard, ZoneKind::Exile];
    }
    match f {
        Filter::Or(parts) if !parts.is_empty() && parts.iter().all(|p| p.zone().is_some()) => {
            let mut zones: Vec<ZoneKind> = Vec::new();
            for p in parts {
                let z = one(p);
                if !zones.contains(&z) {
                    zones.push(z);
                }
            }
            zones
        }
        _ => vec![one(f)],
    }
}

/// Whether an amount to divide refers to an object or number the costs record ("the
/// sacrificed artifact's mana value", "that Equipment's mana value") that isn't recorded
/// yet: it's divided once what will pay them is chosen (`Game::divide_before_costs`), or
/// after they're paid (`Game::divide_after_costs`).
pub(crate) fn amount_awaits_costs(v: &Value, ctx: &Ctx) -> bool {
    let cost_vars = [
        vars::SACRIFICED,
        crate::zones::COST_UNATTACHED,
        crate::zones::COST_UNATTACHED_FROM,
    ];
    let Ok(json) = serde_json::to_string(v) else {
        return false;
    };
    cost_vars.iter().any(|var| {
        json.contains(&format!("{{\"Var\":{var}}}"))
            && !ctx.vars.contains_key(var)
            && !ctx.nums.contains_key(var)
    })
}

/// Whether one condition is "not" the other, so that exactly one of them holds.
fn opposite(a: &Condition, b: &Condition) -> bool {
    let not = |x: &Condition, y: &Condition| matches!(x, Condition::Not(z) if format!("{z:?}") == format!("{y:?}"));
    not(a, b) || not(b, a)
}
