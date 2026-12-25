//! Static and replacement abilities worded another way than the general renderer does
//! (`patterns/statics_7.rs`).

use super::nouns::Det;
use super::*;
use crate::oracle::patterns::statics_other_zones::NOT_ON_BATTLEFIELD;

/// "They're not attacking or blocking" (The Muckslinger Gang).
fn not_in_combat(f: &Filter) -> bool {
    matches!(f, Filter::Not(x) if matches!(x.as_ref(), Filter::Or(v)
        if matches!(v.as_slice(), [Filter::Attacking, Filter::Blocking])))
}

impl Renderer<'_> {
    /// The static ability, if it's one of those.
    pub(crate) fn statics_7(&mut self, s: &StaticAbility) -> Option<String> {
        if let Some(l) = self.granted_beam_me_up(s) {
            return Some(l);
        }
        if s.condition.is_some() {
            return None;
        }
        match &s.effect {
            StaticEffect::Continuous { affected, mods } => self
                .while_not_in_combat(affected, mods)
                .or_else(|| self.for_every_first(affected, mods))
                .or_else(|| self.spells_and_cards_elsewhere(affected, mods)),
            // "You can't sacrifice Treasure tokens": a player sacrifices only permanents
            // they control (CR 701.21a).
            StaticEffect::Restriction(Restriction::CantBeSacrificed(Filter::And(v))) => {
                let mine = |f: &Filter| matches!(f, Filter::ControlledBy(PlayerRel::You));
                let owned = |f: &Filter| matches!(f, Filter::OwnedBy(_) | Filter::Not(_));
                if !v.iter().any(mine) || v.iter().any(owned) {
                    return None;
                }
                let kind = Filter::and(v.iter().filter(|f| !mine(f)).cloned().collect());
                let n = self.noun(&kind, Num::Many);
                Some(format!(
                    "{{alt:You can't sacrifice {n}|{n} you control can't be sacrificed}}."
                ))
            }
            StaticEffect::Replacement(def) => self
                .replacement_7(def)
                .or_else(|| self.enter_with_counters_for_each_already(def)),
            _ => None,
        }
    }

    /// "Each other creature you control gets +3/+3 as long as it's not attacking or
    /// blocking."
    fn while_not_in_combat(&mut self, f: &Filter, mods: &[Modification]) -> Option<String> {
        let Filter::And(v) = f else {
            return None;
        };
        if v.iter().filter(|x| not_in_combat(x)).count() != 1 {
            return None;
        }
        let rest = Filter::and(v.iter().filter(|x| !not_in_combat(x)).cloned().collect());
        let n = self.noun_det(&rest, Det::Each);
        let vp = self.mods_vp(mods, false);
        Some(format!(
            "{n} {vp} as long as it's not attacking or blocking."
        ))
    }

    /// "For every seven Foods you control, Squirrels you control get +3/+3."
    fn for_every_first(&mut self, f: &Filter, mods: &[Modification]) -> Option<String> {
        let [Modification::ModifyPT(Value::Mul(..), Value::Mul(..))] = mods else {
            return None;
        };
        if matches!(f, Filter::Source | Filter::AttachedToSource | Filter::In(_)) {
            return None;
        }
        let vp = self.mods_vp(mods, false);
        let (pt, every) = vp.split_once(" for every ")?;
        if vp.contains(['{', '\n']) {
            return None;
        }
        let subj = self.affected_subject(f);
        let does = super::statics::plural_vp(pt);
        Some(format!(
            "{{alt:{subj} {does} for every {every}|For every {every}, {subj} {does}}}."
        ))
    }

    /// "Creature spells you control and creature cards you own in any zone other than the
    /// battlefield or the stack get +3/+3."
    fn spells_and_cards_elsewhere(&mut self, f: &Filter, mods: &[Modification]) -> Option<String> {
        let Filter::Or(alts) = f else {
            return None;
        };
        let (spells, cards) = alts.split_first()?;
        let Filter::And(sv) = spells else {
            return None;
        };
        if !sv.iter().any(|x| matches!(x, Filter::Spell))
            || !sv
                .iter()
                .any(|x| matches!(x, Filter::ControlledBy(PlayerRel::You)))
        {
            return None;
        }
        // One kind of card you own, in each zone but the two.
        let mut kind: Option<Filter> = None;
        let mut zones = Vec::new();
        for c in cards {
            let Filter::And(v) = c else {
                return None;
            };
            let zone = v.iter().find_map(|x| match x {
                Filter::InZone(z) => Some(*z),
                _ => None,
            })?;
            zones.push(zone);
            if !v
                .iter()
                .any(|x| matches!(x, Filter::OwnedBy(PlayerRel::You)))
            {
                return None;
            }
            let mut rest = v.clone();
            rest.retain(|x| !matches!(x, Filter::InZone(_) | Filter::OwnedBy(_)));
            let rest = Filter::and(rest);
            if format!("{:?}", kind.get_or_insert_with(|| rest.clone())) != format!("{rest:?}") {
                return None;
            }
        }
        let all = NOT_ON_BATTLEFIELD.iter().filter(|z| **z != ZoneKind::Stack);
        if zones.len() != all.clone().count() || !all.clone().all(|z| zones.contains(z)) {
            return None;
        }
        let mut sv = sv.clone();
        sv.retain(|x| !matches!(x, Filter::Spell | Filter::ControlledBy(_)));
        let spells = self.spell_noun_plural(&Filter::and(sv));
        let cards = self.noun(&kind?, Num::Many);
        let vp = self.mods_vp(mods, false);
        let does = super::statics::plural_vp(&vp);
        Some(format!(
            "{spells} you control and {cards} you own in any zone other than the battlefield or the stack {does}."
        ))
    }

    fn replacement_7(&mut self, def: &ReplacementDef) -> Option<String> {
        use ReplacementAction as A;
        match (&def.event, &def.action) {
            // "If you would create one or more tokens, you may create that many Clue tokens
            // instead."
            (ReplacementEvent::CreateTokens(PlayerFilter::You), A::TokensInstead { spec })
                if def.optional =>
            {
                let (d, tail) = self.token_desc(spec);
                Some(format!("If you would create one or more tokens, you may create that many {d} tokens{tail} instead."))
            }
            // "Each nontoken creature you control that wasn't cast from your hand enters
            // with two additional +1/+1 counters on it."
            (ReplacementEvent::EntersBattlefield(f), A::AsEnters(e)) => match e.as_ref() {
                Effect::If {
                    cond: Condition::Not(c),
                    then,
                    otherwise,
                } if matches!(otherwise.as_ref(), Effect::Noop) && cast_from_your_hand(c) => {
                    let Effect::EnterWithCounters {
                        kind,
                        n: Value::Const(n),
                    } = then.as_ref()
                    else {
                        return None;
                    };
                    let who = self.noun_det(f, Det::Each);
                    let k = counter_name(kind);
                    let c = if *n == 1 {
                        format!("an additional {k}")
                    } else {
                        format!("{} additional {}", number_word(*n), plural(&k))
                    };
                    Some(format!(
                        "{who} that wasn't cast from your hand enters with {c} on it."
                    ))
                }
                // Joined to the ability it's part of (`joined_lines.rs`).
                Effect::EnterCopyExtra {
                    only_if: None,
                    mods,
                    effect,
                } if mods.is_empty()
                    && matches!(effect.as_ref(), Effect::EnterWithCounters { kind, n: Value::Const(1) }
                        if kind.as_str() == EACH_KIND_ON_COPIED) =>
                {
                    Some(format!("{SAME_COUNTERS}."))
                }
                _ => None,
            },
            _ => None,
        }
    }
}

/// "If you do, ..." after "You may have ~ enter as a copy of ..." (Dominion Saboteur).
const SAME_COUNTERS: &str = "If you do, it enters with additional counters on it equal to the same number and kinds of counters the copied permanent has on it";

/// The ability "You may have ~ enter as a copy of ... . If you do, it enters with additional
/// counters ..." is one paragraph.
pub(super) fn join_copied_counters(a: &str, b: &str) -> Option<String> {
    (a.contains("ou may have ~ enter as a copy of ") && b == SAME_COUNTERS)
        .then(|| format!("{a}. {b}."))
}

/// It's your card and was cast from a hand: yours.
fn cast_from_your_hand(c: &Condition) -> bool {
    matches!(c, Condition::And(v) if matches!(
        v.as_slice(),
        [
            Condition::CastFrom(ZoneKind::Hand),
            Condition::SelMatches(Sel::This, Filter::OwnedBy(PlayerRel::You))
        ]
    ))
}
