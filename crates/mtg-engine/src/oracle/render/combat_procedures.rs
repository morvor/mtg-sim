//! Wordings of the combat procedures and rules of `oracle/patterns/combat_procedures.rs`:
//! "[that player] has another opponent who isn't being attacked", "can't attack a player
//! unless that player [did] during their last turn", "This turn and next turn, [restrictions]".

use super::*;

/// [`Effect::LeftRightPiles`]'s wording.
pub(crate) const LEFT_RIGHT_PILES: &str = "each defending player divides all creatures without flying they control into a \"left\" pile and a \"right\" pile. Then, for each attacking creature you control, choose \"left\" or \"right.\" That creature can't be blocked this combat except by creatures with flying and creatures in a pile with the chosen label";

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

    /// The instructions of `oracle/patterns/combat_procedures.rs` worded as a whole.
    pub(crate) fn combat_procedure_effect(&mut self, e: &Effect) -> Option<String> {
        match e {
            Effect::SwapBlocks {
                attackers: true, ..
            } => Some(
                "if each of those creatures could be blocked by all creatures that the other is blocked by, each creature that's blocking exactly one of those attacking creatures stops blocking it and is blocking the other attacking creature"
                    .into(),
            ),
            Effect::SwapBlocks {
                attackers: false, ..
            } => Some(
                "if each of those creatures could block all creatures that the other is blocking, remove both of them from combat. Each one then blocks all creatures the other was blocking"
                    .into(),
            ),
            Effect::LeftRightPiles => Some(LEFT_RIGHT_PILES.into()),
            Effect::DealDamageDividedAmong {
                source: Sel::Target(_),
                among: Sel::All(Filter::And(v)),
                ..
            } => {
                let st = v.iter().find_map(|f| match f {
                    Filter::Subtype(st) => Some(st.to_string()),
                    _ => None,
                })?;
                let n = super::plural(&st);
                Some(format!(
                    "that creature deals damage equal to its power divided as its controller chooses among any number of those {n}"
                ))
            }
            // "you may have defending player activate a mana ability of each land they
            // control and lose all unspent mana".
            Effect::May {
                who: PlayerRef::You,
                effect,
            } => match effect.as_ref() {
                Effect::Seq(v) => match v.as_slice() {
                    [Effect::ActivateManaAbilities {
                        who: PlayerRef::DefendingPlayer,
                        filter: Filter::Type(crate::types::CardType::Land),
                    }, Effect::LoseUnspentMana {
                        who: PlayerRef::DefendingPlayer,
                        to: None,
                    }] => Some(
                        "you may have defending player activate a mana ability of each land they control and lose all unspent mana"
                            .into(),
                    ),
                    _ => None,
                },
                _ => None,
            },
            Effect::ChooseAttackedBy {
                attacker: PlayerRef::TriggerPlayer,
                store,
            } if *store == vars::CHOSEN_ATTACKED => Some(
                "choose a player or planeswalker {alt:that opponent|that player} is attacking"
                    .into(),
            ),
            Effect::BecomeAttacking {
                what: Sel::This,
                target,
            } if *target == vars::CHOSEN_ATTACKED => {
                let me = self.me();
                Some(format!("{me} is attacking that player or planeswalker"))
            }
            Effect::ForEach {
                sel: Sel::Target(i),
                var,
                effect,
            } if *var == vars::EACH_ATTACKER => {
                let Effect::PayOptional {
                    cost: b,
                    then: none,
                    otherwise: inner,
                    ..
                } = effect.as_ref()
                else {
                    return None;
                };
                let Effect::PayOptional {
                    cost: a,
                    then: y,
                    otherwise: x,
                    ..
                } = inner.as_ref()
                else {
                    return None;
                };
                if !matches!(none.as_ref(), Effect::Noop) || self.targets.get(*i as usize).is_none()
                {
                    return None;
                }
                let a = format!("{}", a.mana.as_ref()?);
                let b = format!("{}", b.mana.as_ref()?);
                let x = self.about_each_attacker(x);
                let y = self.about_each_attacker(y);
                Some(format!(
                    "for each of those creatures, its controller may pay {a} or {b}. If that player doesn't, {x}. If that player pays only {a}, {y}"
                ))
            }
            _ => None,
        }
    }

    /// An instruction about "that creature" (each of the creatures of "for each of those
    /// creatures, ..."): "destroy that creature at end of combat", "prevent all combat
    /// damage that would be dealt to and dealt by that creature this combat".
    fn about_each_attacker(&mut self, e: &Effect) -> String {
        let each = |s: &Sel| matches!(s, Sel::Var(v) if *v == vars::EACH_ATTACKER);
        let each_f = |f: &Filter| matches!(f, Filter::In(s) if each(s));
        match e {
            Effect::DelayedTrigger {
                trigger:
                    TriggerCond::BeginningOf {
                        step: TriggerStep::EndOfCombat,
                        whose: PlayerRel::Any,
                    },
                body,
                once: true,
            } if matches!(&body.effect, Effect::Destroy { what, no_regen: false } if each(what)) => {
                "destroy that creature at end of combat".into()
            }
            Effect::Seq(v) => match v.as_slice() {
                [Effect::AddReplacement {
                    def:
                        ReplacementDef {
                            event:
                                ReplacementEvent::Damage {
                                    source: Filter::Any,
                                    to_players: None,
                                    to_objects: Some(to),
                                    combat_only: true,
                                },
                            action: ReplacementAction::Prevent,
                            ..
                        },
                    duration: Duration::EndOfCombat,
                    uses: None,
                }, Effect::AddReplacement {
                    def:
                        ReplacementDef {
                            event:
                                ReplacementEvent::Damage {
                                    source: by,
                                    to_players: Some(PlayerFilter::Any),
                                    to_objects: Some(Filter::Any),
                                    combat_only: true,
                                },
                            action: ReplacementAction::Prevent,
                            ..
                        },
                    duration: Duration::EndOfCombat,
                    uses: None,
                }] if each_f(to) && each_f(by) => {
                    "prevent all combat damage that would be dealt to and dealt by that creature this combat".into()
                }
                _ => self.effect(e),
            },
            _ => self.effect(e),
        }
    }
}
