//! Wordings of the cards of the `cards7-combat` work item (`oracle/patterns/combat_7.rs`).
//! Each is said only of the exact form that means it.

use super::players::Case;
use super::*;
use crate::ability::*;
use crate::kw::attach_each::{ATTACHING, ATTACH_TO_PLAYER};
use crate::kw::reselect_attack::RESELECT_TARGET;

/// What an Aura token enchants ("player", "creature"), by its enchant ability.
pub(crate) fn token_enchants(spec: &TokenSpec) -> Option<String> {
    let k = spec.abilities.iter().find_map(|a| match &a.kind {
        AbilityKind::Keyword(k) if k.kind == crate::keywords::KeywordKind::Enchant => Some(k),
        _ => None,
    })?;
    // "Enchant player" and "enchant opponent" have no filter of objects.
    (k.filter.is_none() && spec.subtypes.iter().any(|s| s.as_str() == "Aura"))
        .then(|| "player".to_string())
}

/// The player whose creatures, whatever they are as the rule applies, `f` is.
fn creatures_of(f: &Filter) -> Option<&PlayerRef> {
    match f {
        Filter::And(v) => match v.as_slice() {
            [Filter::Type(CardType::Creature), Filter::ControlledByPlayer(p)] => Some(p),
            _ => None,
        },
        _ => None,
    }
}

/// The player effects that together say "until your next turn, you gain protection from
/// everything and your life total can't change" (CR 119.3-119.5: a total changes only by
/// life gained or lost).
fn protected_and_life_fixed(e: &Effect) -> bool {
    let Effect::Seq(v) = e else { return false };
    let mut parts = Vec::new();
    for e in v {
        match e {
            Effect::Seq(inner) => parts.extend(inner),
            e => parts.push(e),
        }
    }
    let has = |f: fn(&Effect) -> bool| parts.iter().filter(|e| f(e)).count() == 1;
    parts.len() == 3
        && has(|e| {
            matches!(
                e,
                Effect::AddPlayerEffect {
                    who: PlayerRef::You,
                    effect: PlayerModification::ProtectionFrom(Filter::Any),
                    duration: Duration::UntilYourNextTurn,
                }
            )
        })
        && has(|e| {
            matches!(
                e,
                Effect::AddRestriction {
                    restriction: Restriction::CantGainLife(PlayerFilter::You),
                    duration: Duration::UntilYourNextTurn,
                }
            )
        })
        && has(|e| {
            matches!(
                e,
                Effect::AddRestriction {
                    restriction: Restriction::CantLoseLife(PlayerFilter::You),
                    duration: Duration::UntilYourNextTurn,
                }
            )
        })
}

impl Renderer<'_> {
    /// Whole effects.
    pub(crate) fn combat7_effect(&mut self, e: &Effect) -> Option<String> {
        match e {
            // "Until that player's next turn, they gain protection from everything and their
            // life total can't change."
            Effect::AsPlayer {
                who: who @ PlayerRef::Target(i),
                effect,
            } if protected_and_life_fixed(effect) => {
                let whose = self.player(who, Case::Poss);
                self.they_target = Some(*i);
                Some(format!(
                    "until {whose} next turn, they gain protection from everything and their life total can't change"
                ))
            }
            Effect::CreateTokenAttached {
                spec,
                count: Value::Const(1),
                controller: PlayerRef::You,
                to,
            } => self.attached_named_token(spec, to),
            // "Choose [A] and [B]. You may have the chosen creatures fight each other."
            Effect::May {
                who: PlayerRef::You,
                effect,
            } => {
                let Effect::Fight {
                    a: a @ Sel::Target(x),
                    b: b @ Sel::Target(y),
                } = effect.as_ref()
                else {
                    return None;
                };
                let new = |i: u8| self.introduced.get(i as usize) == Some(&false);
                if x == y || !new(*x) || !new(*y) {
                    return None;
                }
                let a = self.sel(a, Case::Subj);
                let b = self.sel(b, Case::Obj);
                Some(format!(
                    "{{alt:choose {a} and {b}. you may have {{alt:the chosen|those}} creatures fight each other|you may have {a} fight {b}}}"
                ))
            }
            // "They can't attack this turn" about a player: a rule for whatever creatures
            // they control as it applies.
            Effect::AddRestriction {
                restriction: Restriction::CantAttack(f),
                duration: Duration::EndOfTurn,
            } => {
                let who = creatures_of(f)?;
                if !matches!(who, PlayerRef::TriggerPlayer) {
                    return None;
                }
                let who = self.player(who, Case::Subj);
                Some(format!(
                    "{{alt:creatures {who} controls|{who}}} can't attack this turn"
                ))
            }
            // "For each of them, you may reselect which player or permanent that creature is
            // attacking."
            Effect::Custom(n) if n.starts_with(RESELECT_TARGET) => {
                let i: u8 = n[RESELECT_TARGET.len()..].parse().ok()?;
                let many = !matches!(self.targets.get(i as usize)?.max, Value::Const(1));
                (many && self.introduced[i as usize]).then(|| {
                    "for each of them, you may reselect which player or permanent that creature is attacking".into()
                })
            }
            // "Each of those creatures has "..." for as long as it has an odor counter on
            // it": the targets chosen one for each opponent.
            Effect::Modify {
                what: what @ Sel::Target(i),
                mods,
                duration: duration @ Duration::WhileAffectedHasCounter(_),
            } if self.introduced.get(*i as usize) == Some(&true)
                && self.targets[*i as usize].per_player.is_some() =>
            {
                let s = self.modify_effect(what, mods, duration);
                Some(match s.strip_prefix("it {alt:gains|has} ") {
                    Some(r) => format!("each of those creatures {{alt:gains|has}} {r}"),
                    None => s,
                })
            }
            _ => None,
        }
    }

    /// Instructions said together: (the text, how many instructions). "For each Aura attached
    /// to you, attach it to an opponent of your choice."
    pub(crate) fn combat7_seq(&mut self, v: &[Effect]) -> Option<(String, usize)> {
        let [Effect::Store {
            var: ATTACHING,
            sel: Sel::All(f),
        }, Effect::Custom(n), ..] = v
        else {
            return None;
        };
        let to = match n.strip_prefix(ATTACH_TO_PLAYER)? {
            "opponent" => "an opponent",
            "player" => "a player",
            _ => return None,
        };
        let what = self.noun(f, Num::One);
        Some((
            format!("for each {what}, attach it to {to} of your choice"),
            2,
        ))
    }

    /// "Create a legendary black Aura Curse enchantment token named ~'s Curse attached to
    /// target opponent. The token has enchant player and "..."": the text a token is
    /// created with, in the same sentence or the next (CR 111.3).
    fn attached_named_token(&mut self, spec: &TokenSpec, to: &Sel) -> Option<String> {
        if spec.name.is_empty() || spec.abilities.is_empty() {
            return None;
        }
        let (head, tail) = self.token_desc(spec);
        let (name, text) = tail.strip_prefix(" named ")?.split_once(" with ")?;
        let token = format!("{} token", with_article(&head));
        let to = self.sel(to, Case::Obj);
        Some(format!(
            "create {{alt:{name}, {token} with {text} attached to {to}|{token} named {name} with {text} attached to {to}|{token} named {name} attached to {to}. the token has {text}}}"
        ))
    }
}
