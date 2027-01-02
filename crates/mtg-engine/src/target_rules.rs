//! Targets (CR 115): what a spell or ability targets (CR 115.9) and changing targets or
//! choosing new targets (CR 115.7, 115.8).

use crate::ability::*;
use crate::decision::{Answer, Decision};
use crate::eval::{Ctx, View};
use crate::events::Event;
use crate::game::Game;
use crate::object::*;
use crate::types::*;

/// The targets of a stack object, one entry per time an object or player was chosen as a
/// target (CR 115.9a).
fn target_instances(g: &Game, id: ObjectId) -> Vec<Entity> {
    g.obj(id)
        .stack
        .as_deref()
        .map(|si| {
            si.chosen
                .iter()
                .flat_map(|cm| cm.targets.iter().flatten().copied())
                .collect()
        })
        .unwrap_or_default()
}

/// A target that's still where it's expected to be: an object that hasn't changed zones,
/// or a player still in the game (CR 115.9b).
fn still_there(g: &Game, e: Entity) -> bool {
    match e {
        Entity::Object(o) => g.is_live(o),
        Entity::Player(p) => g.player(p).in_game(),
    }
}

/// Whether a target is an object the text describes ("a spell that targets a creature",
/// "whenever a creature you control becomes the target of a spell"): a description with a card
/// type or subtype but no zone, and without the word "card" or "spell", means a permanent (CR
/// 109.2), not a creature card in a graveyard or a creature spell. So does "a commander you
/// control" (CR 903.3d).
pub(crate) fn described_object(g: &Game, id: ObjectId, f: &Filter, ctx: &Ctx) -> bool {
    fn mentions(f: &Filter, what: fn(&Filter) -> bool) -> bool {
        match f {
            Filter::And(v) | Filter::Or(v) => v.iter().any(|x| mentions(x, what)),
            f => what(f),
        }
    }
    if let Filter::Or(alternatives) = f {
        return alternatives.iter().any(|x| described_object(g, id, x, ctx));
    }
    let typed = |f: &Filter| matches!(f, Filter::Type(_) | Filter::Subtype(_) | Filter::Commander);
    let elsewhere = |f: &Filter| {
        f.zone().is_some() || matches!(f, Filter::Card | Filter::PermanentCard | Filter::In(_))
    };
    if mentions(f, typed) && !mentions(f, elsewhere) && g.obj(id).zone != Zone::Battlefield {
        return false;
    }
    g.matches(id, f, ctx)
}

pub(crate) fn target_matches(
    g: &Game,
    e: Entity,
    objects: &Option<Filter>,
    players: &Option<PlayerFilter>,
    ctx: &Ctx,
) -> bool {
    still_there(g, e)
        && match e {
            Entity::Object(o) => objects
                .as_ref()
                .is_some_and(|f| described_object(g, o, f, ctx)),
            Entity::Player(p) => players
                .as_ref()
                .is_some_and(|f| g.player_filter_matches(f, p, ctx)),
        }
}

/// Whether the stack object `id` matches a [`TargetsFilter`] (CR 115.9).
pub fn stack_targets_match(g: &Game, id: ObjectId, tf: &TargetsFilter, ctx: &Ctx) -> bool {
    if g.obj(id).zone != Zone::Stack {
        return false;
    }
    let all = target_instances(g, id);
    match tf {
        // CR 115.9a: instances chosen, even ones that are no longer legal, each counted.
        TargetsFilter::Count(n) => all.len() as u32 == *n,
        // CR 115.9b: the current state of its targets; targets that left are ignored.
        TargetsFilter::Targets { objects, players } => all
            .iter()
            .any(|e| target_matches(g, *e, objects, players, ctx)),
        // CR 115.9c: the number of different objects or players chosen as its targets.
        TargetsFilter::Only { objects, players } => {
            let mut distinct = all.clone();
            distinct.sort();
            distinct.dedup();
            distinct.len() == 1 && target_matches(g, distinct[0], objects, players, ctx)
        }
    }
}

/// One place a target was chosen: (chosen mode index, target slot, position in slot).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Instance {
    cm: usize,
    slot: usize,
    pos: usize,
}

fn specs_for<'a>(body: &'a Body, cm: &ChosenMode) -> &'a [TargetSpec] {
    match (cm.mode, &body.modal) {
        (Some(m), Some(modal)) => modal.modes.get(m).map(|x| &x.targets[..]).unwrap_or(&[]),
        _ => &body.targets,
    }
}

fn spec_of<'a>(body: &'a Body, chosen: &[ChosenMode], i: Instance) -> Option<&'a TargetSpec> {
    let specs = specs_for(body, &chosen[i.cm]);
    specs.get(i.slot.min(specs.len().saturating_sub(1)))
}

fn entity_at(chosen: &[ChosenMode], i: Instance) -> Entity {
    chosen[i.cm].targets[i.slot][i.pos]
}

/// What the spell or ability already targets as its targets are changed: an object or player
/// that was its target for another instance of the word "target" doesn't become its target
/// again.
fn already_targets(orig: &[ChosenMode], instances: &[Instance]) -> Vec<Entity> {
    instances.iter().map(|i| entity_at(orig, *i)).collect()
}

/// The context a target at `i` is evaluated in: its mode's targets, and for a target
/// chosen for a player ("target creature that player controls"), that player.
fn ctx_at(g: &Game, id: ObjectId, chosen: &[ChosenMode], i: Instance) -> Ctx {
    let cm = &chosen[i.cm];
    let mut ctx = g.stack_ctx(id);
    ctx.targets = cm.targets.clone();
    if let Some(p) = cm.target_players.get(i.slot).and_then(|v| v.get(i.pos)) {
        ctx.iter_player = Some(*p);
    }
    ctx
}

/// The card types the targets of `new`, changed from those of `old`, stand for ("one target
/// card of each card type", [`crate::target_groups::target_types`]).
fn retype(g: &Game, body: &Body, new: &mut ChosenMode, old: &ChosenMode) {
    let specs = specs_for(body, old);
    new.target_types = crate::target_groups::target_types(g, specs, &new.targets, Some(old));
}

/// Whether the target at `i` is legal given the whole set of targets `chosen`: legal for
/// its slot (CR 115.2, 115.4, 115.5), different from the other targets chosen for the
/// same instance of the word "target" (CR 115.3) and from the slots it must differ from
/// ("another target"), and with the relationships its slot requires with the other
/// targets ("from a single graveyard", "with the same controller", "each mode must
/// target a different player").
fn legal_at(g: &Game, id: ObjectId, body: &Body, chosen: &[ChosenMode], i: Instance) -> bool {
    let Some(spec) = spec_of(body, chosen, i) else {
        return false;
    };
    let e = entity_at(chosen, i);
    if e == Entity::Object(id) {
        return false;
    }
    let cm = &chosen[i.cm];
    if cm.targets[i.slot]
        .iter()
        .enumerate()
        .any(|(k, x)| k != i.pos && *x == e)
    {
        return false;
    }
    if spec
        .distinct_from
        .iter()
        .any(|d| cm.targets.get(*d as usize).is_some_and(|v| v.contains(&e)))
    {
        return false;
    }
    let ctx = ctx_at(g, id, chosen, i);
    // Targets that must have a relationship with each other ("from a single graveyard").
    let for_type = cm.target_types.get(i.slot).and_then(|v| v.get(i.pos));
    if !crate::target_groups::has_its_card_type(g, e, for_type.copied()) {
        return false;
    }
    if let Some(grp) = &spec.together {
        if for_type.is_none() && !crate::target_groups::group_ok(g, grp, &cm.targets[i.slot], &ctx)
        {
            return false;
        }
    }
    // Targets that must be related to another slot's ("with the same controller"), in
    // either direction.
    if !crate::target_groups::related_ok(g, spec, &cm.targets[i.slot], &cm.targets, &ctx) {
        return false;
    }
    let specs = specs_for(body, cm);
    let later_unrelated = specs.iter().enumerate().any(|(k, s)| {
        s.related_to
            .as_ref()
            .is_some_and(|(j, _)| *j as usize == i.slot)
            && cm.targets.get(k).is_some_and(|theirs| {
                !crate::target_groups::related_ok(g, s, theirs, &cm.targets, &ctx)
            })
    });
    if later_unrelated {
        return false;
    }
    // "Each mode must target a different player".
    if body.modal.as_ref().is_some_and(|m| m.different_players)
        && !crate::mode_players::players_distinct(chosen)
    {
        return false;
    }
    g.is_legal_target(spec, e, &ctx, id)
}

/// Changes the targets of the spell or ability `id` as `chooser` chooses (CR 115.7).
/// With `forced`, a changed target must become that object or player. Modes and the
/// division of damage or counters are kept (CR 115.7f, 115.8). Returns true if any target
/// changed.
pub fn change_targets(
    g: &mut Game,
    chooser: PlayerId,
    id: ObjectId,
    how: TargetChange,
    forced: Option<Entity>,
) -> bool {
    change_targets_among(g, chooser, id, how, forced.map(|f| vec![f]).as_deref())
}

/// [`change_targets`] where each new target must be one of `allowed`, if given: "change
/// the target to this creature", "change that spell's target to another creature", "The
/// new target must be a player" (CR 115.7: a further restriction on the new targets).
pub fn change_targets_among(
    g: &mut Game,
    chooser: PlayerId,
    id: ObjectId,
    how: TargetChange,
    forced: Option<&[Entity]>,
) -> bool {
    // The differential harness's record of the change (inert unless recording).
    let exported = if crate::stack_export::recording() {
        export_change_begin(g, id, how, forced)
    } else {
        None
    };
    let changed = change_targets_among_inner(g, chooser, id, how, forced);
    if let Some(rec) = exported {
        crate::stack_export::change_end(g, rec, id, changed);
    }
    changed
}

/// What [`change_targets_among`] starts from, for the differential harness
/// (`stack_export`): for each target (every mode, slot and position, in order), whether it
/// was legal before the change and the new targets that are legal by themselves (those that
/// no legal final set of targets includes aren't offered).
fn export_change_begin(
    g: &mut Game,
    id: ObjectId,
    how: TargetChange,
    forced: Option<&[Entity]>,
) -> Option<crate::stack_export::ChangeRec> {
    if !g.is_live(id) || g.obj(id).zone != Zone::Stack {
        return None;
    }
    if g.dirty {
        g.recompute();
    }
    let body = g.stack_body(id);
    let orig: Vec<ChosenMode> = g.obj(id).stack.as_deref()?.chosen.clone();
    let mut legal_before = Vec::new();
    let mut alternatives = Vec::new();
    for (cm, m) in orig.iter().enumerate() {
        for (slot, v) in m.targets.iter().enumerate() {
            for pos in 0..v.len() {
                let i = Instance { cm, slot, pos };
                legal_before.push(legal_at(g, id, &body, &orig, i));
                let alts = match spec_of(&body, &orig, i) {
                    Some(spec) => {
                        let ctx = ctx_at(g, id, &orig, i);
                        let original = entity_at(&orig, i);
                        g.legal_target_candidates(spec, &ctx, id)
                            .into_iter()
                            .filter(|c| *c != original && *c != Entity::Object(id))
                            .filter(|c| forced.is_none_or(|f| f.contains(c)))
                            .collect()
                    }
                    None => vec![],
                };
                alternatives.push(alts);
            }
        }
    }
    crate::stack_export::change_begin(g, id, &body, how, forced, legal_before, alternatives)
}

fn change_targets_among_inner(
    g: &mut Game,
    chooser: PlayerId,
    id: ObjectId,
    how: TargetChange,
    forced: Option<&[Entity]>,
) -> bool {
    if !g.is_live(id) || g.obj(id).zone != Zone::Stack {
        return false;
    }
    if g.dirty {
        g.recompute();
    }
    let body = g.stack_body(id);
    let orig: Vec<ChosenMode> = g.obj(id).stack.as_deref().unwrap().chosen.clone();
    let instances: Vec<Instance> =
        orig.iter()
            .enumerate()
            .flat_map(|(cm, m)| {
                m.targets.iter().enumerate().flat_map(move |(slot, v)| {
                    (0..v.len()).map(move |pos| Instance { cm, slot, pos })
                })
            })
            .collect();
    if instances.is_empty() {
        return false;
    }
    let legal_before: Vec<bool> = instances
        .iter()
        .map(|i| legal_at(g, id, &body, &orig, *i))
        .collect();
    let mut cur = orig.clone();
    // The new targets instance `k` may be changed to: another object or player that is
    // legal for its slot (CR 115.7a), or the forced one. Only the final set is evaluated
    // (CR 115.7e), so a target that stays or changes later rules nothing out; one that no
    // legal final set includes isn't offered: a target already chosen anew for the same
    // instance of "target" (CR 115.3), or one that can't go with those ("from a single
    // graveyard"). ("Another target" of another instance is only checked at the end.)
    let alternatives = |g: &Game, cur: &[ChosenMode], k: usize| -> Vec<Entity> {
        let i = instances[k];
        let Some(spec) = spec_of(&body, cur, i) else {
            return vec![];
        };
        let ctx = ctx_at(g, id, cur, i);
        let original = entity_at(&orig, i);
        let legal: Vec<Entity> = g
            .legal_target_candidates(spec, &ctx, id)
            .into_iter()
            .filter(|c| *c != Entity::Object(id))
            .filter(|c| forced.is_none_or(|f| f.contains(c)))
            .collect();
        // The slot's targets that won't change any more, and those that may.
        let slot = &cur[i.cm].targets[i.slot];
        let (before, after) = (&slot[..i.pos], &slot[i.pos + 1..]);
        let (settled, open) = match how {
            TargetChange::One => ([before, after].concat(), vec![]),
            _ => (before.to_vec(), after.to_vec()),
        };
        legal
            .iter()
            .copied()
            .filter(|c| *c != original && !settled.contains(c))
            .filter(|c| {
                spec.together.as_ref().is_none_or(|grp| {
                    let set = [&settled[..], &[*c]].concat();
                    let pool = [&open[..], &legal].concat();
                    crate::target_groups::can_complete(g, grp, &set, &pool, slot.len(), &ctx)
                })
            })
            .collect()
    };
    let ask_new = |g: &mut Game,
                   cur: &[ChosenMode],
                   k: usize,
                   cands: Vec<Entity>,
                   optional: bool|
     -> Option<Entity> {
        if cands.is_empty() {
            return None;
        }
        // Default: a candidate that isn't already a target for the same word "target".
        let i = instances[k];
        let default = cands
            .iter()
            .copied()
            .find(|c| !cur[i.cm].targets[i.slot].contains(c))
            .unwrap_or(cands[0]);
        let ans = g.ask(
            chooser,
            Decision::ChooseTargets {
                source: id,
                text: format!(
                    "New target instead of {}",
                    crate::prompts::entity(g, chooser, entity_at(&orig, instances[k]))
                ),
                candidates: cands.clone(),
                min: if optional { 0 } else { 1 },
                max: 1,
            },
        );
        match ans {
            Answer::Entities(v) if v.len() == 1 && cands.contains(&v[0]) => Some(v[0]),
            Answer::Entities(v) if v.is_empty() && optional => None,
            _ if optional && forced.is_none() => None,
            _ => Some(default),
        }
    };
    match how {
        TargetChange::All => {
            // CR 115.7a: each target changes to another legal target, or none change.
            for k in 0..instances.len() {
                let cands = alternatives(g, &cur, k);
                let Some(e) = ask_new(g, &cur, k, cands, false) else {
                    return false;
                };
                let i = instances[k];
                cur[i.cm].targets[i.slot][i.pos] = e;
            }
        }
        TargetChange::One => {
            // CR 115.7b: only one of the targets may be changed.
            let options: Vec<usize> = (0..instances.len())
                .filter(|k| !alternatives(g, &cur, *k).is_empty())
                .collect();
            let k = match options.len() {
                0 => return false,
                1 => options[0],
                _ => {
                    let labels = options
                        .iter()
                        .map(|k| entity_at(&orig, instances[*k]))
                        .map(|e| format!("Change {}", crate::prompts::entity(g, chooser, e)))
                        .collect();
                    let pick = g.ask_option(chooser, Some(id), "Change which target?", labels);
                    options[pick.min(options.len() - 1)]
                }
            };
            let cands = alternatives(g, &cur, k);
            let Some(e) = ask_new(g, &cur, k, cands, false) else {
                return false;
            };
            let i = instances[k];
            cur[i.cm].targets[i.slot][i.pos] = e;
        }
        TargetChange::Any | TargetChange::ChooseNew => {
            // CR 115.7c, 115.7d: any number of targets may be changed; the rest stay,
            // even if they're illegal.
            for k in 0..instances.len() {
                let cands = alternatives(g, &cur, k);
                if let Some(e) = ask_new(g, &cur, k, cands, true) {
                    let i = instances[k];
                    cur[i.cm].targets[i.slot][i.pos] = e;
                }
            }
        }
    }
    crate::stack_export::change_attempt(&cur);
    for (new, old) in cur.iter_mut().zip(&orig) {
        retype(g, &body, new, old);
    }
    // CR 115.7e: only the final set of targets is evaluated.
    let final_ok = instances.iter().enumerate().all(|(j, i)| {
        let changed = entity_at(&cur, *i) != entity_at(&orig, *i);
        if changed {
            legal_at(g, id, &body, &cur, *i)
        } else {
            !legal_before[j] || legal_at(g, id, &body, &cur, *i)
        }
    });
    let new_targets: Vec<Entity> = instances
        .iter()
        .filter(|i| entity_at(&cur, **i) != entity_at(&orig, **i))
        .map(|i| entity_at(&cur, *i))
        .collect();
    if !final_ok || new_targets.is_empty() {
        return false;
    }
    let controller = g.obj(id).controller;
    if let Some(si) = g.objects[id.0 as usize].stack.as_mut() {
        si.chosen = cur;
    }
    g.log(|_| format!("the targets of {id} are changed"));
    let mut seen: Vec<Entity> = already_targets(&orig, &instances);
    for t in new_targets {
        if !seen.contains(&t) {
            seen.push(t);
            g.emit(Event::BecameTarget {
                target: t,
                by: id,
                controller,
            });
        }
    }
    true
}

/// "Reselect its target at random" (Grip of Chaos), "reselect the targets at random for
/// the spell and the copy. The new targets can't be you or a permanent you control."
/// (Chef's Kiss): each target of the spell or ability `id` (each instance of the word
/// "target", CR 115.9a) is chosen again at random among all its legal targets, which may
/// include the original one, except those in `except`. A target with no such legal target
/// stays unchanged (CR 115.7d). Only the final set of targets is evaluated (CR 115.7e):
/// if a later choice makes an earlier new target illegal, or makes a target that stayed
/// and was legal illegal (CR 115.7d), nothing changes. Modes and the division of damage
/// or counters are kept (CR 115.7f). A target reselected as the one it was is unchanged:
/// it doesn't become a target again (interpretation `random-reselection-same-target`).
/// Returns true if a target changed.
/// `selected` goes up by the number of targets selected at random, changed or not.
pub fn reselect_at_random(
    g: &mut Game,
    id: ObjectId,
    except: &[Entity],
    selected: &mut usize,
) -> bool {
    if !g.is_live(id) || g.obj(id).zone != Zone::Stack {
        return false;
    }
    if g.dirty {
        g.recompute();
    }
    let body = g.stack_body(id);
    let Some(orig) = g.obj(id).stack.as_deref().map(|si| si.chosen.clone()) else {
        return false;
    };
    let instances: Vec<Instance> =
        orig.iter()
            .enumerate()
            .flat_map(|(cm, m)| {
                m.targets.iter().enumerate().flat_map(move |(slot, v)| {
                    (0..v.len()).map(move |pos| Instance { cm, slot, pos })
                })
            })
            .collect();
    let legal_before: Vec<bool> = instances
        .iter()
        .map(|i| legal_at(g, id, &body, &orig, *i))
        .collect();
    let mut cur = orig.clone();
    for i in &instances {
        let Some(spec) = spec_of(&body, &cur, *i) else {
            continue;
        };
        let ctx = ctx_at(g, id, &cur, *i);
        let mut cands: Vec<Entity> = g
            .legal_target_candidates(spec, &ctx, id)
            .into_iter()
            .filter(|c| *c != Entity::Object(id) && !except.contains(c))
            .filter(|c| {
                let mut trial = cur.clone();
                trial[i.cm].targets[i.slot][i.pos] = *c;
                retype(g, &body, &mut trial[i.cm], &orig[i.cm]);
                legal_at(g, id, &body, &trial, *i)
            })
            .collect();
        if cands.is_empty() {
            continue;
        }
        g.sort_apnap(&mut cands);
        let k = g.random_range(0, cands.len() as u32 - 1) as usize;
        *selected += 1;
        cur[i.cm].targets[i.slot][i.pos] = cands[k];
        retype(g, &body, &mut cur[i.cm], &orig[i.cm]);
    }
    let changed: Vec<Instance> = instances
        .iter()
        .copied()
        .filter(|i| entity_at(&cur, *i) != entity_at(&orig, *i))
        .collect();
    // CR 115.7d, 115.7e: the new targets are legal and leave no target that stayed and
    // was legal illegal, in the final set.
    let final_ok = instances.iter().enumerate().all(|(j, i)| {
        let legal = legal_at(g, id, &body, &cur, *i);
        if changed.contains(i) {
            legal
        } else {
            !legal_before[j] || legal
        }
    });
    if changed.is_empty() || !final_ok {
        return false;
    }
    let controller = g.obj(id).controller;
    if let Some(si) = g.objects[id.0 as usize].stack.as_mut() {
        si.chosen = cur.clone();
    }
    g.log(|_| format!("the targets of {id} are reselected at random"));
    let mut seen = already_targets(&orig, &instances);
    for i in changed {
        let t = entity_at(&cur, i);
        if !seen.contains(&t) {
            seen.push(t);
            g.emit(Event::BecameTarget {
                target: t,
                by: id,
                controller,
            });
        }
    }
    true
}

/// The target requirements checked again as a spell or ability resolves (CR 608.2b):
/// requirements on a target player that apply only as the target is chosen
/// ([`PlayerFilter::AsChosen`], "as you activate this ability") are dropped. `None` when
/// the spec has none.
pub fn relaxed_on_resolution(spec: &TargetSpec) -> Option<TargetSpec> {
    fn relax(f: &PlayerFilter) -> Option<PlayerFilter> {
        match f {
            PlayerFilter::AsChosen(_) => Some(PlayerFilter::Any),
            PlayerFilter::And(v) => {
                let r: Vec<Option<PlayerFilter>> = v.iter().map(relax).collect();
                r.iter().any(|x| x.is_some()).then(|| {
                    PlayerFilter::And(
                        r.into_iter()
                            .zip(v)
                            .map(|(x, o)| x.unwrap_or_else(|| o.clone()))
                            .collect(),
                    )
                })
            }
            _ => None,
        }
    }
    /// Object requirements that apply only as the target is chosen ([`Filter::AsChosen`]).
    fn relax_obj(f: &Filter) -> Option<Filter> {
        match f {
            Filter::AsChosen(_) => Some(Filter::Any),
            Filter::And(v) => {
                let r: Vec<Option<Filter>> = v.iter().map(relax_obj).collect();
                r.iter().any(|x| x.is_some()).then(|| {
                    Filter::And(
                        r.into_iter()
                            .zip(v)
                            .map(|(x, o)| x.unwrap_or_else(|| o.clone()))
                            .collect(),
                    )
                })
            }
            _ => None,
        }
    }
    let what = match &spec.what {
        TargetKind::Player(f) => TargetKind::Player(relax(f)?),
        TargetKind::ObjectOrPlayer(o, f) => match (relax_obj(o), relax(f)) {
            (None, None) => return None,
            (a, b) => TargetKind::ObjectOrPlayer(
                a.unwrap_or_else(|| o.clone()),
                b.unwrap_or_else(|| f.clone()),
            ),
        },
        TargetKind::Object(o) => TargetKind::Object(relax_obj(o)?),
        _ => return None,
    };
    Some(TargetSpec {
        what,
        ..spec.clone()
    })
}

/// Whether what is choosing targets, the spell or ability `item`, is what a "can't be the
/// target of [...]" restriction describes ([`TargetRestriction::Sources`]): "black spells",
/// "abilities from artifact sources". An ability's qualities are its source's (CR 113.7),
/// but whether it's a spell or an ability is its own: a triggered ability of a spell on the
/// stack ("When you cast this spell, destroy target permanent") is an ability, not a spell
/// (CR 112.1, 113.3c, 113.7a).
pub(crate) fn chooser_matches(g: &Game, item: ObjectId, f: &Filter, ctx: &Ctx) -> bool {
    fn ability(g: &Game, src: ObjectId, f: &Filter, ctx: &Ctx) -> bool {
        match f {
            Filter::Spell | Filter::SpellOnStack => false,
            Filter::Not(x) => !ability(g, src, x, ctx),
            Filter::And(v) => v.iter().all(|x| ability(g, src, x, ctx)),
            Filter::Or(v) => v.iter().any(|x| ability(g, src, x, ctx)),
            f => g.matches(src, f, ctx),
        }
    }
    let src = g.ability_source_of(item);
    if src == item {
        g.matches(item, f, ctx)
    } else {
        // (A source out of range of the restriction's controller fits nothing, CR 801.)
        g.matches(src, &Filter::Any, ctx) && ability(g, src, f, ctx)
    }
}

/// The card `card`, only considered for casting, seen as the spell it would be: with the
/// characteristics `chars`, controlled by the player `by` who would cast it (CR 112.2, 601.3e).
struct AsSpell<'c> {
    card: ObjectId,
    chars: &'c Characteristics,
    by: PlayerId,
}

impl View for AsSpell<'_> {
    fn chars<'a>(&'a self, g: &'a Game, id: ObjectId) -> &'a Characteristics {
        if id == self.card {
            self.chars
        } else {
            &g.obj(id).chars
        }
    }
    fn controller(&self, g: &Game, id: ObjectId) -> PlayerId {
        self.controller_override(id).unwrap_or(g.obj(id).controller)
    }
    fn controller_override(&self, id: ObjectId) -> Option<PlayerId> {
        (id == self.card).then_some(self.by)
    }
}

/// Whether the source `source` of the spell or ability choosing targets in `choosing` is what
/// `f` describes, as `of` sees it: "protection from white", "can't be the target of blue
/// spells" (CR 702.16b). For an ability it's the object the ability comes from. A card that's
/// only considered for casting is judged as the spell it would be (CR 601.3e). `restricts`:
/// `f` is of a "can't be the target of [...]" restriction, which says whether it's about spells
/// or abilities ([`chooser_matches`]); protection from a quality is from both.
pub(crate) fn source_is(
    g: &Game,
    source: ObjectId,
    f: &Filter,
    of: &Ctx,
    choosing: &Ctx,
    restricts: bool,
) -> bool {
    // ("abilities": not spells.)
    fn of_a_spell(f: &Filter) -> Filter {
        match f {
            Filter::And(v) => Filter::And(v.iter().map(of_a_spell).collect()),
            Filter::Or(v) => Filter::Or(v.iter().map(of_a_spell).collect()),
            Filter::Not(f) => Filter::Not(Box::new(of_a_spell(f))),
            f => crate::casting::as_spell_filter(f),
        }
    }
    match &choosing.casting_as {
        Some(chars) if choosing.casting_card == Some(source) => {
            let (card, by) = (source, choosing.controller);
            g.matches_view(&AsSpell { card, chars, by }, card, &of_a_spell(f), of)
        }
        _ if restricts => chooser_matches(g, source, f, of),
        _ => g.matches(g.ability_source_of(source), f, of),
    }
}

/// Whether what is choosing targets in `choosing`, `id`, is a spell or an activated ability,
/// not a triggered ability ("can't be the targets of spells or activated abilities",
/// [`TargetRestriction::SpellsOrActivatedAbilities`]; CR 113.3b–c), or would be.
pub(crate) fn is_spell_or_activated(g: &Game, id: ObjectId, choosing: &Ctx) -> bool {
    choosing.activating
        || choosing.casting_card == Some(id)
        || g.try_obj(id)
            .and_then(|o| o.stack.as_deref())
            .is_some_and(|si| !matches!(si.kind, StackKind::Triggered { .. }))
}
