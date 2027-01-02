//! Conditions and other terms of the abilities compiled by work item
//! compile-manual-triggers-memory (formerly hand-written): "if it wasn't put onto the
//! battlefield with this ability" (`oracle/patterns/with_this_ability.rs`), "while you're
//! activating a craft ability" (`oracle/patterns/while_activating_craft.rs`), ...

use super::*;

impl Renderer<'_> {
    /// [`TriggerCond::StateOf`]: "a creature has four or more fuse counters on it" (the
    /// state a filter says, as a clause).
    pub(crate) fn state_of_event(&mut self, f: &Filter) -> (String, String) {
        let parts: Vec<Filter> = match f {
            Filter::And(v) => v.clone(),
            other => vec![other.clone()],
        };
        let (counts, rest): (Vec<Filter>, Vec<Filter>) = parts
            .into_iter()
            .partition(|x| matches!(x, Filter::CounterCount(Some(_), Cmp::Ge, _)));
        if let [Filter::CounterCount(Some(k), Cmp::Ge, n)] = counts.as_slice() {
            if let Value::Const(n) = n.as_ref() {
                let noun = self.noun_det(&Filter::and(rest), super::nouns::Det::A);
                let c = counter_name(k);
                return (
                    noun,
                    format!("has {} or more {} on it", number_word(*n), plural(&c)),
                );
            }
        }
        let g = self.gap(format!("TriggerCond::StateOf({f:?})"));
        (String::new(), g)
    }

    /// The trigger event, if it's one this module words: (subject, verb phrase).
    pub(crate) fn triggers_memory_event(&mut self, t: &TriggerCond) -> Option<(String, String)> {
        let TriggerCond::Where { trigger, cond } = t else {
            return None;
        };
        // "Whenever another creature becomes the target of an ability of a land you control
        // named Labyrinth of Skophos" (`oracle/patterns/target_of_ability_of.rs`).
        if let (
            TriggerCond::BecomesTarget {
                filter,
                by: PlayerRel::Any,
            },
            Condition::SelMatches(Sel::TriggerSpell, Filter::AbilityFrom(sf)),
        ) = (trigger.as_ref(), cond)
        {
            let o = self.noun_det(filter, super::nouns::Det::A);
            let s = self.noun_det(sf, super::nouns::Det::A);
            return Some((o, format!("becomes the target of an ability of {s}")));
        }
        // "When the chosen player draws a card with the chosen name"
        // (`oracle/patterns/chosen_player_draws.rs`).
        if let (
            TriggerCond::Draws { who },
            Condition::SelMatches(Sel::TriggerLki, Filter::ChosenName),
        ) = (trigger.as_ref(), cond)
        {
            let w = match who {
                PlayerRel::Chosen => "the chosen player".to_string(),
                other => self.rel_subject(*other),
            };
            return Some((w, "draws a card with the chosen name".into()));
        }
        // "When ~ is exiled from the battlefield while you're activating a craft ability"
        // (`oracle/patterns/while_activating_craft.rs`).
        if matches!(cond, Condition::Custom(n)
            if n == crate::oracle::patterns::while_activating_craft::ACTIVATING_CRAFT)
        {
            let e = self.trigger_text(trigger);
            let e = e
                .strip_prefix("whenever ")
                .or_else(|| e.strip_prefix("when "))
                .unwrap_or(&e);
            let e = e.replace(" is put into exile from ", " is exiled from ");
            return Some((
                String::new(),
                format!("{e} while you're activating a craft ability"),
            ));
        }
        None
    }

    /// The replacement effect, if it's one this module words: "If ~ would untap during
    /// your untap step, [instructions] instead. If you do, [instructions]."
    /// (`oracle/patterns/untap_instead_if_you_do.rs`), "If [a permanent] would untap during
    /// its controller's untap step, [instructions] instead." (`replacements_5`).
    pub(crate) fn triggers_memory_replacement(&mut self, def: &ReplacementDef) -> Option<String> {
        let (ReplacementEvent::UntapDuringUntapStep(f), ReplacementAction::Instead(e)) =
            (&def.event, &def.action)
        else {
            return None;
        };
        let saved = self.other_salient;
        // "it" in the instructions is the permanent (another one than the source, unless
        // it's the source itself).
        self.other_salient = !matches!(f, Filter::Source);
        let out = if matches!(f, Filter::Source) {
            let me = self.me();
            match e.as_ref() {
                Effect::Seq(v) => match v.as_slice() {
                    [first, Effect::If {
                        cond: Condition::PrevHappened,
                        then,
                        otherwise,
                    }] if matches!(otherwise.as_ref(), Effect::Noop) => {
                        let a = self.effect(first);
                        let b = self.effect(then);
                        Some(format!(
                            "if {me} would untap during your untap step, {a} instead. If you do, {b}"
                        ))
                    }
                    _ => None,
                },
                e => {
                    let a = self.effect(e);
                    Some(format!(
                        "if {me} would untap during your untap step, {a} instead"
                    ))
                }
            }
        } else {
            let f = match f {
                Filter::And(v) => Filter::and(
                    v.iter()
                        .filter(|x| !matches!(x, Filter::Permanent))
                        .cloned()
                        .collect(),
                ),
                other => other.clone(),
            };
            let n = self.noun_det(&f, super::nouns::Det::A);
            let a = self.effect(e);
            Some(format!(
                "if {n} would untap during its controller's untap step, {a} instead"
            ))
        };
        self.other_salient = saved;
        out
    }

    /// The instruction, if it's one this module words.
    pub(crate) fn triggers_memory_effect(&mut self, e: &Effect) -> Option<String> {
        if let Some(s) = self.reveal_contest_change_targets(e) {
            return Some(s);
        }
        // "If it doesn't have \"[ability],\" it gains that ability."
        // (`oracle/patterns/has_quoted_ability.rs`).
        if let Effect::If {
            cond: Condition::Not(c),
            then,
            otherwise,
        } = e
        {
            if let (
                Condition::SelMatches(it, Filter::HasAbilityText(_)),
                Effect::Modify { what, mods, .. },
                Effect::Noop,
            ) = (c.as_ref(), then.as_ref(), otherwise.as_ref())
            {
                if let [Modification::AddAbility(a)] = mods.as_slice() {
                    if format!("{it:?}") == format!("{what:?}") {
                        let w = self.sel(it, super::players::Case::Subj);
                        let q = self.nested_ability(a);
                        let q = q.trim_end_matches('.');
                        return Some(format!(
                            "if {w} doesn't have \"{q},\" {w} gains that ability"
                        ));
                    }
                }
            }
        }
        None
    }

    /// "each player reveals the top card of their library. The player who reveals the card
    /// with the greatest mana value may change the target or targets. If two or more cards
    /// are tied for greatest, the target or targets remain unchanged. Changing targets this
    /// way doesn't trigger abilities of permanents named ~." (Psychic Battle;
    /// `oracle/patterns/change_chosen_targets.rs`).
    fn reveal_contest_change_targets(&mut self, e: &Effect) -> Option<String> {
        use crate::oracle::patterns::per_player_results_6::{COMPARED, GREATEST};
        let Effect::Seq(v) = e else {
            return None;
        };
        let [Effect::StoreValue {
            var,
            value: Value::Const(1),
        }, inner] = v.as_slice()
        else {
            return None;
        };
        if *var != crate::kw::put_onto_stack::QUIET_TARGET_CHANGES {
            return None;
        }
        let Effect::Seq(steps) = inner else {
            return None;
        };
        let [Effect::Custom(reveal), Effect::Store { var: c, .. }, Effect::Store { var: g, .. }, Effect::If {
            cond: Condition::Compare(Value::CountSel(winners), Cmp::Eq, Value::Const(1)),
            then,
            otherwise,
        }] = steps.as_slice()
        else {
            return None;
        };
        if reveal != crate::kw::parley::REVEAL_TOPS
            || *c != COMPARED
            || *g != GREATEST
            || !matches!(winners.as_ref(), Sel::Var(x) if *x == GREATEST)
            || !matches!(otherwise.as_ref(), Effect::Noop)
        {
            return None;
        }
        let Effect::ForEachPlayer {
            who: PlayerRef::Var(w),
            effect,
        } = then.as_ref()
        else {
            return None;
        };
        let Effect::ChangeTargets {
            what: Sel::TriggerSpell,
            who: PlayerRef::Iterated,
            how: TargetChange::Any,
            to: None,
        } = effect.as_ref()
        else {
            return None;
        };
        if *w != GREATEST {
            return None;
        }
        let me = self.me();
        Some(format!(
            "each player reveals the top card of their library. The player who reveals the card with the greatest mana value may change the target or targets. If two or more cards are tied for greatest, the target or targets remain unchanged. Changing targets this way doesn't trigger abilities of permanents named {me}"
        ))
    }

    /// "[exile ... until ...]. When an exiled card enters under your control this way,
    /// [effect]" (Lagrella, the Magpie; `oracle/patterns/enters_this_way.rs`).
    pub(crate) fn exiled_enters_this_way(&mut self, v: &[Effect]) -> Option<(String, usize)> {
        use crate::oracle::patterns::enters_this_way::{enters_this_way, EXILED_THIS_WAY};
        let [exile @ Effect::ExileUntil { .. }, Effect::Store {
            var,
            sel: Sel::Var(it),
        }, Effect::DelayedTrigger {
            trigger,
            body,
            once: true,
        }, ..] = v
        else {
            return None;
        };
        if *var != EXILED_THIS_WAY
            || *it != vars::IT
            || format!("{trigger:?}") != format!("{:?}", enters_this_way())
        {
            return None;
        }
        let first = self.effect(exile);
        let b = self.reflexive_body(body);
        Some((
            format!(
                "{first}. When an exiled card enters under your control this way, {}",
                super::effects::lower_first(&b)
            ),
            3,
        ))
    }

    /// [a player chosen with the targets, instructions]: "Put up to four target basic land
    /// cards from a player's graveyard on top of their library in any order. That player
    /// draws a card ..." (`oracle/patterns/player_chosen_with_targets.rs`): the chosen
    /// player is "a player" in the targets' description and "that player" afterwards.
    pub(crate) fn player_chosen_with_targets(&mut self, v: &[Effect]) -> Option<(String, usize)> {
        let [Effect::Custom(n), rest @ ..] = v else {
            return None;
        };
        if n != crate::oracle::patterns::player_chosen_with_targets::CHOOSE || rest.is_empty() {
            return None;
        }
        let s = self.seq(rest);
        let s = s
            .replacen(
                " in the chosen player's graveyard",
                " from a player's graveyard",
                1,
            )
            .replace("the chosen {alt:opponent|player}", "that player")
            .replace(
                " on top of their owners' library",
                " on top of their library",
            );
        Some((s, v.len()))
    }

    /// "choose target artifact a player controls and target artifact card in that player's
    /// graveyard. If both targets are still legal as this ability resolves, that player
    /// simultaneously sacrifices the artifact and returns the artifact card to the
    /// battlefield" (Goblin Welder; `oracle/patterns/swap_artifact_with_card.rs`).
    pub(crate) fn swap_artifact_with_card(&mut self) -> Option<String> {
        let [a, b] = self.targets.as_slice() else {
            return None;
        };
        let (TargetKind::Object(pf), TargetKind::Object(Filter::And(cf))) = (&a.what, &b.what)
        else {
            return None;
        };
        let (place, card): (Vec<Filter>, Vec<Filter>) =
            (cf.iter().cloned()).partition(|f| matches!(f, Filter::InZone(ZoneKind::Graveyard)));
        let one = |t: &TargetSpec| {
            matches!((&t.min, &t.max), (Value::Const(1), Value::Const(1)))
                && t.chosen_by.is_none()
                && !t.chosen_by_opponent
        };
        if place.is_empty()
            || !(one(a) && one(b))
            || !matches!(b.related_to, Some((0, TargetGroup::SameController)))
        {
            return None;
        }
        let (pf, card) = (pf.clone(), Filter::and(card));
        let p = self.noun(&pf, Num::One);
        let c = self.noun(&card, Num::One);
        for x in self.introduced.iter_mut() {
            *x = true;
        }
        Some(format!(
            "choose target {p} a player controls and target {c} in that player's graveyard. If both targets are still legal as this ability resolves, that player simultaneously sacrifices the {p} and returns the {c} to the battlefield"
        ))
    }

    /// "[exile ...]. For as long as any of those cards remain exiled, at the beginning of
    /// each player's upkeep, that player returns one of the exiled cards they own to the
    /// battlefield." (Dimensional Breach; `oracle/patterns/remain_exiled_upkeeps.rs`).
    pub(crate) fn exiled_return_each_upkeep(&mut self, v: &[Effect]) -> Option<(String, usize)> {
        use crate::oracle::patterns::remain_exiled_upkeeps::{
            each_upkeep_while_exiled, return_one, EXILED,
        };
        let [exile @ Effect::Exile { .. }, Effect::Store {
            var,
            sel: Sel::Var(it),
        }, Effect::DelayedTrigger {
            trigger,
            body,
            once: false,
        }, ..] = v
        else {
            return None;
        };
        if *var != EXILED
            || *it != vars::IT
            || format!("{trigger:?}") != format!("{:?}", each_upkeep_while_exiled())
            || format!("{:?}", body.effect) != format!("{:?}", return_one())
        {
            return None;
        }
        let first = self.effect(exile);
        Some((
            format!(
                "{first}. For as long as any of those cards remain exiled, at the beginning of each player's upkeep, that player returns one of the exiled cards they own to the battlefield"
            ),
            3,
        ))
    }

    /// "counter target spell if it would destroy a land you control" (Equinox;
    /// `oracle/patterns/counter_if_it_would_destroy.rs`).
    pub(crate) fn counter_if_it_would_destroy(&mut self, v: &[Effect]) -> Option<(String, usize)> {
        use crate::oracle::patterns::counter_if_it_would_destroy::{DESTROYED, WOULD_DESTROY};
        let [Effect::Custom(n), Effect::If {
            cond: Condition::Exists(Filter::And(parts)),
            then,
            otherwise,
        }, ..] = v
        else {
            return None;
        };
        let slot: u8 = n.strip_prefix(WOULD_DESTROY)?.parse().ok()?;
        let Effect::CounterSpell {
            what: Sel::Target(t),
        } = then.as_ref()
        else {
            return None;
        };
        if *t != slot || !matches!(otherwise.as_ref(), Effect::Noop) {
            return None;
        }
        let [Filter::In(d), f @ ..] = parts.as_slice() else {
            return None;
        };
        if !matches!(d.as_ref(), Sel::Var(x) if *x == DESTROYED) {
            return None;
        }
        let f = Filter::and(
            f.iter()
                .filter(|x| !matches!(x, Filter::Permanent))
                .cloned()
                .collect(),
        );
        let target = self.target_phrase(slot);
        if let Some(i) = self.introduced.get_mut(slot as usize) {
            *i = true;
        }
        let n = self.noun_det(&f, super::nouns::Det::A);
        Some((format!("counter {target} if it would destroy {n}"), 2))
    }

    /// "[player] reveals their hand, then discards each card with the same name as a card
    /// spliced onto that spell" (Minamo's Meddling; `oracle/patterns/spliced_onto.rs`).
    pub(crate) fn reveal_then_discard_spliced(&mut self, v: &[Effect]) -> Option<(String, usize)> {
        let [Effect::AsPlayer {
            who: a,
            effect: reveal,
        }, Effect::AsPlayer {
            who: b,
            effect: discard,
        }, ..] = v
        else {
            return None;
        };
        if format!("{a:?}") != format!("{b:?}")
            || !matches!(
                reveal.as_ref(),
                Effect::RevealHand {
                    who: PlayerRef::You
                }
            )
        {
            return None;
        }
        // (The discard may be followed by the record of how many cards it discarded.)
        let discard = match discard.as_ref() {
            Effect::Seq(w) => w.first()?,
            d => d,
        };
        let Effect::Discard {
            who: PlayerRef::You,
            random: false,
            filter: Filter::And(parts),
            ..
        } = discard
        else {
            return None;
        };
        let [Filter::SameNameAs(s), Filter::Card] = parts.as_slice() else {
            return None;
        };
        let Sel::SplicedOnto(spell) = s.as_ref() else {
            return None;
        };
        // "That spell's controller": the controller of the spell the instruction before
        // named.
        let w = match a {
            PlayerRef::ControllerOf(x) if format!("{x:?}") == format!("{spell:?}") => {
                "that spell's controller".to_string()
            }
            other => self.player(other, super::players::Case::Subj),
        };
        let sp = self.sel(spell, super::players::Case::Obj);
        let sp = if sp == "it" {
            "that spell".to_string()
        } else {
            sp
        };
        Some((
            format!(
                "{w} reveals their hand, then discards each card with the same name as a card spliced onto {sp}"
            ),
            2,
        ))
    }

    /// The condition, if it's one this module words.
    pub(crate) fn triggers_memory_condition(&mut self, c: &Condition) -> Option<String> {
        let key = format!("{c:?}");
        if key
            == format!(
                "{:?}",
                crate::oracle::patterns::with_this_ability::not_put_with_this_ability()
            )
        {
            return Some("it wasn't put onto the battlefield with this ability".into());
        }
        // "you own a card named ~ in exile, in your hand, in your graveyard, and on the
        // battlefield" (`oracle/patterns/own_named_in_zones.rs`).
        if let Condition::And(v) = c {
            if v.len() >= 3 {
                if let Some(zones) = v
                    .iter()
                    .map(|x| self.own_named_in(x))
                    .collect::<Option<Vec<(String, &'static str)>>>()
                {
                    let name = &zones[0].0;
                    if zones.iter().all(|(n, _)| n == name) {
                        let mut list: Vec<String> =
                            zones.iter().map(|(_, z)| z.to_string()).collect();
                        let last = list.pop().unwrap_or_default();
                        return Some(format!(
                            "you own a card named {name} {}, and {last}",
                            list.join(", ")
                        ));
                    }
                }
            }
        }
        None
    }

    /// "you own a card named [name] in [zone]": the name and the zone's words.
    fn own_named_in(&mut self, c: &Condition) -> Option<(String, &'static str)> {
        let Condition::Exists(Filter::And(parts)) = c else {
            return None;
        };
        let mut name = None;
        let mut zone = None;
        for p in parts {
            match p {
                Filter::Card | Filter::OwnedBy(PlayerRel::You) => {}
                Filter::Named(n) => name = Some(n.clone()),
                Filter::InZone(z) => zone = Some(*z),
                _ => return None,
            }
        }
        let n = name?;
        let n = if n == self.info.name {
            "~".to_string()
        } else {
            n.to_string()
        };
        let z = match zone? {
            ZoneKind::Exile => "in exile",
            ZoneKind::Hand => "in your hand",
            ZoneKind::Graveyard => "in your graveyard",
            ZoneKind::Battlefield => "on the battlefield",
            _ => return None,
        };
        Some((n, z))
    }
}
