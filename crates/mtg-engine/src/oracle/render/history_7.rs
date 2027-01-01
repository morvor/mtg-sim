//! Wordings of the cards of the `cards7-history` work item (`oracle/patterns/history_7.rs`,
//! `oracle/patterns/history_7_grants.rs`). Each is said only of the exact form that means it.

use super::nouns::Det;
use super::*;
use crate::kw::hand_graveyard_actions::PUT_THERE_THIS_TURN;
use crate::kw::history_7 as h7;
use crate::kw::trigger_events as te;
use crate::random_acts as random;

/// The zone name of [`PUT_THERE_THIS_TURN`] put into words as another player's library: only in
/// what's rendered here, never compiled.
pub(super) const THEIR_LIBRARY: &str = "their library";

/// The condition's name, if it's implemented in code.
fn custom(c: &Condition) -> Option<&str> {
    match c {
        Condition::Custom(n) => Some(n.as_str()),
        _ => None,
    }
}

/// The parts of a filter, and the filter without those `f` picks out; `None` if it picks none.
fn without(filter: &Filter, f: impl Fn(&Filter) -> bool) -> Option<Filter> {
    let Filter::And(v) = filter else { return None };
    let rest: Vec<Filter> = v.iter().filter(|x| !f(x)).cloned().collect();
    (rest.len() < v.len()).then(|| Filter::and(rest))
}

/// "exactly 1", "2 or more".
fn exactly(cmp: Cmp, n: i32) -> Option<String> {
    Some(match cmp {
        Cmp::Eq => format!("exactly {}", number_word(n)),
        Cmp::Ge => format!("{} or more", number_word(n)),
        _ => return None,
    })
}

impl Renderer<'_> {
    /// Whole effects.
    pub(crate) fn history7_effect(&mut self, e: &Effect) -> Option<String> {
        match e {
            Effect::Custom(n) => {
                let n = h7::set_x_n(n)?;
                Some(format!("have the value of X become {n}"))
            }
            // "For each opponent, put a creature card from that player's graveyard that was
            // put there from their library this turn onto the battlefield."
            Effect::ForEachPlayer { who, effect } => {
                let Effect::Move {
                    what:
                        Sel::Choose {
                            chooser,
                            filter,
                            count,
                            up_to,
                            store,
                        },
                    to,
                } = effect.as_ref()
                else {
                    return None;
                };
                let library = format!("{PUT_THERE_THIS_TURN}library");
                let there = |f: &Filter| matches!(f, Filter::Custom(n) if *n == library);
                let Filter::And(v) = filter else { return None };
                if !v
                    .iter()
                    .any(|f| matches!(f, Filter::OwnedBy(PlayerRel::Iterated)))
                {
                    return None;
                }
                let mut f = without(filter, there)?;
                if let Filter::And(v) = &mut f {
                    v.push(Filter::Custom(
                        format!("{PUT_THERE_THIS_TURN}{THEIR_LIBRARY}").into(),
                    ));
                }
                Some(self.effect(&Effect::ForEachPlayer {
                    who: who.clone(),
                    effect: Box::new(Effect::Move {
                        what: Sel::Choose {
                            chooser: chooser.clone(),
                            filter: f,
                            count: count.clone(),
                            up_to: *up_to,
                            store: *store,
                        },
                        to: to.clone(),
                    }),
                }))
            }
            // "You may play those cards": the cards the ability triggered on that are still
            // in exile.
            Effect::GrantPlayPermission {
                who,
                what: Sel::Matching(s, Filter::InZone(ZoneKind::Exile)),
                duration,
                free: false,
            } if matches!(s.as_ref(), Sel::TriggerObjects)
                && matches!(duration, Duration::UntilEndOfYourNextTurn) =>
            {
                let p = self.player(who, super::players::Case::Subj);
                let verb = self.permission_verb();
                (p == "you")
                    .then(|| format!("you may {verb} those cards until the end of your next turn"))
            }
            _ => None,
        }
    }

    /// Instructions of a sequence put into words together, and how many.
    pub(crate) fn history7_seq(&mut self, v: &[Effect], i: usize) -> Option<(String, usize)> {
        if let Some(s) = self.if_you_put_counters_on_creatures(v, i) {
            return Some((s, 1));
        }
        self.next_of_two_kinds(&v[i..])
            .or_else(|| self.while_they_have_a_counter(&v[i..]))
    }

    /// "If you put two or more +1/+1 counters on creatures this way, ...", after the
    /// instruction that puts them.
    fn if_you_put_counters_on_creatures(&mut self, v: &[Effect], i: usize) -> Option<String> {
        let Effect::If {
            cond: Condition::Compare(Value::Var(how_many), Cmp::Ge, Value::Const(n)),
            then,
            otherwise,
        } = &v[i]
        else {
            return None;
        };
        let Effect::AddCounters {
            what: Sel::All(on),
            kind,
            ..
        } = v.get(i.checked_sub(1)?)?
        else {
            return None;
        };
        // (Every permanent the counters went on is a creature.)
        let creature = |f: &Filter| matches!(f, Filter::Type(CardType::Creature));
        if !(creature(on) || matches!(on, Filter::And(v) if v.iter().any(creature)))
            || *how_many != crate::kw::counters_put_this_way::HOW_MANY
            || !matches!(otherwise.as_ref(), Effect::Noop)
        {
            return None;
        }
        let t = self.effect(then);
        Some(format!(
            "if you put {} or more {kind} counters on creatures this way, {t}",
            number_word(*n)
        ))
    }

    /// "The next artifact creature spell and the next Spacecraft spell you cast this turn have
    /// undaunted."
    fn next_of_two_kinds(&mut self, v: &[Effect]) -> Option<(String, usize)> {
        let [first @ Effect::NextSpell {
            mods: m1,
            expires: e1,
            ..
        }, Effect::NextSpell {
            filter,
            mods,
            expires,
        }, ..] = v
        else {
            return None;
        };
        let with_it = |f: &Filter| matches!(f, Filter::Custom(n) if n == crate::next_spell::SAME_AS_THE_ONE_BEFORE);
        let second = without(filter, with_it)?;
        if format!("{m1:?}{e1:?}") != format!("{mods:?}{expires:?}") {
            return None;
        }
        let a = self.effect(first);
        let b = self.effect(&Effect::NextSpell {
            filter: second,
            mods: mods.clone(),
            expires: expires.clone(),
        });
        let (a, has) = a.split_once(" you cast this turn has ")?;
        let (b, has2) = b.split_once(" you cast this turn has ")?;
        (has == has2).then(|| (format!("{a} and {b} you cast this turn have {has}"), 2))
    }

    /// "For as long as they have a contract counter, when they lose the game, for each artifact
    /// and creature they controlled, create a token that's a copy of it."
    fn while_they_have_a_counter(&mut self, v: &[Effect]) -> Option<(String, usize)> {
        let [Effect::Store {
            var,
            sel: Sel::Players(PlayerRef::TriggerPlayer),
        }, Effect::DelayedTrigger {
            trigger: TriggerCond::ForAsLongAs(event, lasting),
            body,
            once: true,
        }, ..] = v
        else {
            return None;
        };
        let theirs = |p: &PlayerRef| matches!(p, PlayerRef::Var(x) if x == var);
        let Condition::PlayerMatches(who, PlayerFilter::Counters(kind, Cmp::Ge, n)) = lasting
        else {
            return None;
        };
        let TriggerCond::Where {
            trigger,
            cond: Condition::PlayerMatches(PlayerRef::TriggerPlayer, PlayerFilter::Ref(loser)),
        } = event.as_ref()
        else {
            return None;
        };
        let TriggerCond::Custom(name) = trigger.as_ref() else {
            return None;
        };
        let what = h7::loses_controlling_what(name)?;
        let Effect::CreateTokenCopy {
            of: Sel::TriggerObjects,
            count: Value::Const(1),
            controller: PlayerRef::You,
            tapped: false,
            attacking: false,
            mods,
        } = &body.effect
        else {
            return None;
        };
        let plain = mods.is_empty() && body.targets.is_empty() && body.modal.is_none();
        if !plain || !theirs(who) || !theirs(loser) || !matches!(n.as_ref(), Value::Const(1)) {
            return None;
        }
        let kinds: Vec<Filter> = match what {
            Filter::Or(v) => v,
            f => vec![f],
        };
        let kinds: Vec<String> = kinds.iter().map(|f| self.noun(f, Num::One)).collect();
        Some((
            format!(
                "for as long as they have {}, when they lose the game, for each {} they controlled, create a token that's a copy of it",
                with_article(&counter_name(kind)),
                kinds.join(" and ")
            ),
            2,
        ))
    }

    /// Conditions.
    pub(crate) fn history7_condition(&mut self, c: &Condition) -> Option<String> {
        match c {
            // "You control a Whale and haven't begun an extra turn this game".
            Condition::And(v) => {
                let [first, second @ Condition::Not(_)] = v.as_slice() else {
                    return None;
                };
                let b = self.history7_condition(second)?;
                let a = self.condition(first);
                let b = match b.strip_prefix("you ") {
                    Some(r) if a.starts_with("you ") => r.to_string(),
                    _ => b,
                };
                Some(format!("{a} and {b}"))
            }
            Condition::Not(c) => (custom(c)? == h7::BEGUN_AN_EXTRA_TURN)
                .then(|| "you haven't begun an extra turn this game".into()),
            c => {
                let n = custom(c)?;
                Some(match n {
                    h7::FIRST_SPELL_THIS_GAME => {
                        "~ is the first spell you've cast this game".into()
                    }
                    h7::SHARE_A_CARD_TYPE => "all cards exiled with ~ share a card type".into(),
                    h7::BEGUN_AN_EXTRA_TURN => "you've begun an extra turn this game".into(),
                    h7::WAS_HELPED => "another player spent mana to cast it".into(),
                    _ => format!(
                        "at least one permanent or player was dealt exactly {} of that damage",
                        number_word(h7::dealt_of_that_damage_n(n)?)
                    ),
                })
            }
        }
    }

    /// "That player" of Yume's second ability: the one who spent mana to cast the spell.
    pub(crate) fn history7_player(&self, p: &PlayerRef) -> Option<String> {
        let PlayerRef::Each(PlayerFilter::History(c)) = p else {
            return None;
        };
        (custom(c)? == h7::HELPED).then(|| "that player".into())
    }

    /// "[a creature] that you've put a counter on this turn".
    pub(crate) fn history7_filter(&mut self, c: &Condition) -> Option<String> {
        let Condition::Compare(Value::EventsThisTurn(t, Tally::Events), Cmp::Ge, Value::Const(1)) =
            c
        else {
            return None;
        };
        let TriggerCond::CountersPutBy {
            who: PlayerRel::You,
            on_objects: Some(Filter::In(s)),
            on_players: None,
            kind,
            each: false,
        } = t.as_ref()
        else {
            return None;
        };
        if !matches!(s.as_ref(), Sel::Var(vars::TESTED)) {
            return None;
        }
        let what = match kind {
            Some(k) => with_article(&counter_name(k)),
            None => "a counter".into(),
        };
        Some(format!("that you've put {what} on this turn"))
    }

    /// The (subject, verb phrase) of trigger events.
    pub(crate) fn history7_event(
        &mut self,
        t: &TriggerCond,
        det: &Det,
    ) -> Option<(String, String)> {
        match t {
            TriggerCond::PlayerAction { name, who } => {
                let vp = match name.as_str() {
                    random::DISCARDED_AT_RANDOM => "discard one or more cards at random",
                    random::TARGETS_AT_RANDOM => {
                        "{alt:select|choose} one or more targets at random"
                    }
                    random::MODES_AT_RANDOM => "{alt:choose|select} one or more modes at random",
                    _ => return None,
                };
                Some((self.rel_subject(*who), vp.into()))
            }
            TriggerCond::Batched {
                trigger,
                per: BatchPer::Batch,
            } => match trigger.as_ref() {
                TriggerCond::FlipCoin(who) => {
                    Some((self.rel_subject(*who), "flip one or more coins".into()))
                }
                _ => None,
            },
            TriggerCond::Batched {
                trigger,
                per: BatchPer::Player,
            } => self.exiled_from_a_library(trigger),
            // "An opponent activates an ability of a source with the chosen name": in any
            // zone.
            TriggerCond::AbilityActivated {
                who,
                source: Filter::ChosenName,
                include_mana: true,
            } => Some((
                self.rel_subject(*who),
                "activate an ability of a source with the chosen name".into(),
            )),
            TriggerCond::Where { trigger, cond } => self.history7_where(trigger, cond, det),
            _ => None,
        }
    }

    fn history7_where(
        &mut self,
        trigger: &TriggerCond,
        cond: &Condition,
        det: &Det,
    ) -> Option<(String, String)> {
        match (trigger, cond) {
            // "You lose exactly 1 life", "a spell or ability you control causes you to lose
            // exactly 1 life".
            (
                TriggerCond::LosesLife { who },
                Condition::Compare(Value::EventAmount, cmp, Value::Const(n)),
            ) => {
                let amount = exactly(*cmp, *n)?;
                Some((self.rel_subject(*who), format!("lose {amount} life")))
            }
            (TriggerCond::LosesLife { who }, Condition::And(v)) => {
                let [cause, Condition::Compare(Value::EventAmount, cmp, Value::Const(n))] =
                    v.as_slice()
                else {
                    return None;
                };
                let amount = exactly(*cmp, *n)?;
                let cause = cause_words(cause)?;
                let w = self.rel_subject(*who);
                Some((cause.into(), format!("causes {w} to lose {amount} life")))
            }
            // "A source you control deals exactly 1 damage to you".
            (
                TriggerCond::DealsDamage { .. },
                Condition::Compare(Value::EventAmount, Cmp::Eq, Value::Const(n)),
            ) => {
                let (subj, vp) = self.trigger_event_parts(trigger);
                let rest = vp.strip_prefix("deals ")?;
                Some((subj, format!("deals exactly {} {rest}", number_word(*n))))
            }
            // "~ deals combat damage to a player who doesn't have a contract counter".
            (
                TriggerCond::DealsDamage { .. },
                Condition::PlayerMatches(
                    PlayerRef::TriggerPlayer,
                    PlayerFilter::Counters(kind, cmp @ (Cmp::Lt | Cmp::Ge), n),
                ),
            ) if matches!(n.as_ref(), Value::Const(1)) => {
                let (subj, vp) = self.trigger_event_parts(trigger);
                let has = if matches!(cmp, Cmp::Ge) {
                    "has"
                } else {
                    "doesn't have"
                };
                let what = with_article(&counter_name(kind));
                (vp.ends_with(" to a player") && matches!(det, Det::A))
                    .then(|| (subj, format!("{vp} who {has} {what}")))
            }
            _ => None,
        }
    }

    /// "A spell or ability you control causes one or more cards to be exiled from an opponent's
    /// library".
    fn exiled_from_a_library(&mut self, t: &TriggerCond) -> Option<(String, String)> {
        let TriggerCond::Where { trigger, cond } = t else {
            return None;
        };
        let TriggerCond::ZoneChange {
            filter,
            from: Some(ZoneKind::Library),
            to: Some(ZoneKind::Exile),
        } = trigger.as_ref()
        else {
            return None;
        };
        let cause = cause_words(cond)?;
        let Filter::And(v) = filter else { return None };
        let whose = v.iter().find_map(|f| match f {
            Filter::OwnedBy(PlayerRel::Opponent) => Some("an opponent's"),
            Filter::OwnedBy(PlayerRel::You) => Some("your"),
            Filter::OwnedBy(PlayerRel::Any) => Some("a player's"),
            _ => None,
        })?;
        let what = without(filter, |f| matches!(f, Filter::OwnedBy(_)))?;
        let n = self.noun(&what, Num::Many);
        Some((
            cause.into(),
            format!("causes one or more {n} to be exiled from {whose} library"),
        ))
    }
}

/// A mana's spell filter without "this turn", and whether it said so.
pub(super) fn this_turn_only(f: &Filter) -> (Filter, bool) {
    match without(f, |x| matches!(x, Filter::Custom(n) if n == h7::THIS_TURN)) {
        Some(rest) => (rest, true),
        None => (f.clone(), false),
    }
}

/// "A spell or ability you control", as what caused an event.
fn cause_words(c: &Condition) -> Option<&'static str> {
    Some(match custom(c)? {
        te::CAUSED_BY_YOURS => "a spell or ability you control",
        te::CAUSED_BY_OPPONENTS => "a spell or ability an opponent controls",
        te::CAUSED_BY_SPELL_OR_ABILITY => "a spell or ability",
        _ => return None,
    })
}

/// "The first spell you cast during each of your turns has assist. When you cast that spell, if
/// another player spent mana to cast it, you and that player each draw a card.": the static
/// ability and the triggered one, both about the first spell of your turn.
pub(super) fn join_first_spell(a: &str, b: &str) -> Option<String> {
    let kw = a.strip_prefix("During your turn, the first spell you cast each turn ")?;
    let kw = kw
        .strip_prefix("have ")
        .or_else(|| kw.strip_prefix("has "))?;
    let then =
        b.strip_prefix("Whenever you cast your first spell each turn during your turn, if ")?;
    then.starts_with("another player spent mana to cast it, ")
        .then(|| {
            format!("The first spell you cast during each of your turns has {kw}. When you cast that spell, if {then}.")
        })
}
