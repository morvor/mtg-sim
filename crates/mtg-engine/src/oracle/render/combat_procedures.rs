//! Wordings of the combat procedures and rules of `oracle/patterns/combat_procedures.rs`:
//! "[that player] has another opponent who isn't being attacked", "can't attack a player
//! unless that player [did] during their last turn", "This turn and next turn, [restrictions]".

use super::*;

impl Renderer<'_> {
    /// "that player has another opponent who isn't being attacked".
    pub(crate) fn combat_procedure_condition(&mut self, c: &Condition) -> Option<String> {
        let Condition::PlayerMatches(PlayerRef::Each(f), PlayerFilter::Any) = c else {
            return None;
        };
        let want = crate::oracle::patterns::combat_procedures::other_opponents_not_attacked(
            PlayerRef::AttackingPlayer,
        );
        (format!("{f:?}") == format!("{want:?}"))
            .then(|| "that player has another opponent who isn't being attacked".to_string())
    }

    /// "[did A] or [did B] during their last turn" of the condition about the iterated
    /// player ([`crate::oracle::patterns::combat_procedures::did_during_their_last_turn`]).
    pub(crate) fn did_during_their_last_turn(&mut self, c: &Condition) -> Option<String> {
        let one = |c: &Condition| -> Option<&'static str> {
            let Condition::Compare(
                Value::EventsDuring(
                    HistoryWindow::PlayersLastTurn(PlayerRef::Iterated),
                    t,
                    Tally::Events,
                ),
                Cmp::Ge,
                Value::Const(1),
            ) = c
            else {
                return None;
            };
            match t.as_ref() {
                TriggerCond::CastSpell {
                    who: PlayerRel::Iterated,
                    filter: Filter::Any,
                } => Some("cast a spell"),
                TriggerCond::PutOntoBattlefield {
                    who: PlayerRel::Iterated,
                    what: Filter::And(v),
                } if matches!(v.as_slice(), [Filter::Permanent, Filter::Not(t)] if matches!(t.as_ref(), Filter::Token)) => {
                    Some("put a nontoken permanent onto the battlefield")
                }
                _ => None,
            }
        };
        let acts: Vec<&str> = match c {
            Condition::Or(v) => v.iter().map(one).collect::<Option<_>>()?,
            c => vec![one(c)?],
        };
        Some(format!("{} during their last turn", acts.join(" or ")))
    }

    /// "This turn and next turn, creatures can't attack, and players and permanents can't
    /// be the targets of spells or activated abilities.": restrictions that all last this
    /// turn and next turn, said once at the front.
    pub(crate) fn restrictions_this_turn_and_next(&mut self, v: &[Effect]) -> Option<String> {
        let mut rs: Vec<&Restriction> = Vec::new();
        for e in v {
            match e {
                Effect::AddRestriction {
                    restriction,
                    duration: Duration::ThisTurnAndNextTurn,
                } => rs.push(restriction),
                _ => return None,
            }
        }
        let mut clauses: Vec<String> = Vec::new();
        let mut i = 0;
        while i < rs.len() {
            match (rs[i], rs.get(i + 1)) {
                (
                    Restriction::PlayerCantBeTargeted {
                        who: PlayerFilter::Any,
                        by: TargetRestriction::SpellsOrActivatedAbilities,
                    },
                    Some(Restriction::CantBeTargeted {
                        what: Filter::Permanent,
                        by: TargetRestriction::SpellsOrActivatedAbilities,
                    }),
                ) => {
                    clauses.push(
                        "players and permanents can't be the targets of spells or activated abilities"
                            .into(),
                    );
                    i += 2;
                }
                (r, _) => {
                    clauses.push(self.restriction(r).trim_end_matches('.').to_string());
                    i += 1;
                }
            }
        }
        let body = match clauses.as_slice() {
            [] => return None,
            [a] => a.clone(),
            [init @ .., last] => format!("{}, and {last}", init.join(", ")),
        };
        Some(format!("this turn and next turn, {body}"))
    }
}
