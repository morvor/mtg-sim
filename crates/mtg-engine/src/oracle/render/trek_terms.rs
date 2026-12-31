//! Wordings of `oracle/patterns/trek_7.rs`: instructions that refer to cards the earlier ones
//! revealed, exiled, chose or copied, and counts of names, creature types and dilemmas.

use super::nouns::Det;
use super::*;
use crate::granted_by::GRANTER;
use crate::keywords::KeywordKind;
use crate::oracle::patterns::trek_7::CHOSEN_CARDS;

fn is_var(s: &Sel, var: Var) -> bool {
    matches!(s, Sel::Var(v) if *v == var)
}

/// "In [these cards]" as a part of a filter.
fn is_in(f: &Filter, var: Var) -> bool {
    matches!(f, Filter::In(s) if is_var(s, var))
}

fn is_not_in(f: &Filter, var: Var) -> bool {
    matches!(f, Filter::Not(x) if is_in(x, var))
}

/// The filter without the parts `drop` picks; None unless it picks exactly `n`.
fn without(f: &Filter, n: usize, drop: impl Fn(&Filter) -> bool) -> Option<Filter> {
    let Filter::And(v) = f else {
        return None;
    };
    if v.iter().filter(|x| drop(x)).count() != n {
        return None;
    }
    Some(Filter::and(
        v.iter().filter(|x| !drop(x)).cloned().collect(),
    ))
}

fn trimmed(s: &str) -> &str {
    s.trim_end_matches('.')
}

impl Renderer<'_> {
    /// Consecutive instructions said together, and how many of them.
    pub(crate) fn trek_seq(&mut self, v: &[Effect]) -> Option<(String, usize)> {
        self.exile_the_assimilated(v)
            .or_else(|| self.cast_the_copies(v))
            .or_else(|| self.play_the_chosen_cards(v))
            .or_else(|| self.assimilate_one_revealed(v))
            .or_else(|| self.return_all_other(v))
    }

    /// "Exile the Borg assimilated with ~, then return it to the battlefield under its owner's
    /// control.": the permanents linked to ~ (CR 701.72c). Cards an ability exiled aren't
    /// permanents, so on the battlefield only assimilated ones are.
    fn exile_the_assimilated(&mut self, v: &[Effect]) -> Option<(String, usize)> {
        let [Effect::Exile {
            what: Sel::All(Filter::And(f)),
            face_down: false,
            link: false,
        }, Effect::Move { what, to }, ..] = v
        else {
            return None;
        };
        let linked = matches!(f.as_slice(), [Filter::In(s), Filter::InZone(ZoneKind::Battlefield)]
            if matches!(s.as_ref(), Sel::Linked));
        let owners = PlayerRef::OwnerOf(Box::new(Sel::Var(vars::IT)));
        let expected = Destination {
            controller: Some(owners),
            ..Destination::battlefield()
        };
        if !linked || !is_var(what, vars::IT) || format!("{to:?}") != format!("{expected:?}") {
            return None;
        }
        let me = self.me();
        Some((
            format!(
                "exile the Borg assimilated with {me}, then return it to the battlefield under its owner's control"
            ),
            2,
        ))
    }

    /// "Copy that card for each [thing]. You may cast the copies without paying their mana
    /// costs.": the copies collected as they're made, then each cast or not.
    fn cast_the_copies(&mut self, v: &[Effect]) -> Option<(String, usize)> {
        let [Effect::Store {
            var: a,
            sel: Sel::Union(none),
        }, repeat @ Effect::Repeat { effect, .. }, Effect::Store {
            var: vars::CREATED,
            sel: Sel::Var(b),
        }, Effect::May {
            who: PlayerRef::You,
            effect: cast,
        }, ..] = v
        else {
            return None;
        };
        let Effect::Seq(copying) = effect.as_ref() else {
            return None;
        };
        let collected = matches!(copying.as_slice(), [Effect::CopyCard { named: None, .. }, Effect::Store { var, .. }]
            if var == a);
        let Effect::CastCard {
            who: PlayerRef::You,
            what,
            free,
            ..
        } = cast.as_ref()
        else {
            return None;
        };
        if !none.is_empty() || a != b || !collected || !is_var(what, vars::CREATED) {
            return None;
        }
        let copy = self.effect(repeat);
        let free = if *free {
            " without paying their mana costs"
        } else {
            ""
        };
        Some((
            format!("{}. You may cast the copies{free}", trimmed(&copy)),
            4,
        ))
    }

    /// "For each opponent, choose a [card] that player owns exiled this way. You may play the
    /// chosen cards for as long as they remain exiled."
    fn play_the_chosen_cards(&mut self, v: &[Effect]) -> Option<(String, usize)> {
        let [Effect::Store {
            var: CHOSEN_CARDS,
            sel: Sel::Union(none),
        }, Effect::ForEachPlayer {
            who: PlayerRef::EachOpponent,
            effect,
        }, Effect::Store {
            var: vars::IT,
            sel: Sel::Var(CHOSEN_CARDS),
        }, play, ..] = v
        else {
            return None;
        };
        let Effect::Store {
            var: CHOSEN_CARDS,
            sel: Sel::Union(chosen),
        } = effect.as_ref()
        else {
            return None;
        };
        let [Sel::Var(CHOSEN_CARDS), Sel::Choose {
            chooser: PlayerRef::You,
            filter,
            count: Value::Const(1),
            up_to: false,
            store: None,
        }] = chosen.as_slice()
        else {
            return None;
        };
        let what = without(filter, 3, |f| {
            is_in(f, vars::IT)
                || matches!(
                    f,
                    Filter::InZone(ZoneKind::Exile) | Filter::OwnedBy(PlayerRel::Iterated)
                )
        })?;
        if !none.is_empty() {
            return None;
        }
        let what = self.noun_det(&what, Det::A);
        let play = match play {
            Effect::WithPlayTerms { terms, effect }
                if format!("{terms:?}") == format!("{:?}", PlayTerms::default()) =>
            {
                effect.as_ref()
            }
            e => e,
        };
        // The permission lasts as long as the cards remain exiled (CR 400.7).
        let Effect::GrantPlayPermission {
            who: PlayerRef::You,
            what: allowed,
            duration: Duration::Permanent,
            free: false,
        } = play
        else {
            return None;
        };
        if !is_var(allowed, vars::IT) {
            return None;
        }
        Some((
            format!(
                "for each opponent, choose {what} that player owns exiled this way. You may play the chosen cards for as long as they remain exiled"
            ),
            4,
        ))
    }

    /// "Each opponent reveals cards ... Assimilate one of the [cards] revealed this way. Then
    /// each opponent puts the other cards they revealed this way on the bottom of their
    /// library in a random order."
    fn assimilate_one_revealed(&mut self, v: &[Effect]) -> Option<(String, usize)> {
        let [reveal @ Effect::RevealUntil { who, .. }, Effect::KeywordAction {
            action: KeywordAction::Assimilate,
            who: PlayerRef::You,
            what:
                Sel::Choose {
                    chooser: PlayerRef::You,
                    filter,
                    count: Value::Const(1),
                    up_to: false,
                    store: None,
                },
            n: Value::Const(1),
        }, rest @ ..] = v
        else {
            return None;
        };
        let f = without(filter, 2, |f| {
            is_in(f, vars::DUG) || matches!(f, Filter::InZone(ZoneKind::Library))
        })?;
        let revealed = self.effect(reveal);
        let cards = self.noun(&f, Num::Many);
        let s = format!(
            "{}. Assimilate one of the {cards} revealed this way",
            trimmed(&revealed)
        );
        // The others, to the bottom of each owner's library.
        let bottom = Destination {
            position: LibraryPosition::BottomRandom,
            ..Destination::library_top()
        };
        let others = matches!(who, PlayerRef::EachOpponent)
            && rest.first().is_some_and(|e| {
                matches!(e, Effect::DigStep(step)
                    if matches!(step.as_ref(), DigStep::Rest { from, to }
                        if is_var(from, vars::DUG) && format!("{to:?}") == format!("{bottom:?}")))
            });
        if others {
            return Some((
                format!(
                    "{s}. Then each opponent puts the other cards they revealed this way on the bottom of their library in a random order"
                ),
                3,
            ));
        }
        Some((s, 2))
    }

    /// "You may sacrifice a [permanent]. If you do, return all other [cards] from your
    /// graveyard to the battlefield.": all but the card just sacrificed.
    fn return_all_other(&mut self, v: &[Effect]) -> Option<(String, usize)> {
        let [may @ Effect::May {
            who: PlayerRef::You,
            effect,
        }, Effect::If {
            cond: Condition::PrevHappened,
            then,
            otherwise,
        }, ..] = v
        else {
            return None;
        };
        let (Effect::Sacrifice { .. }, Effect::Noop) = (effect.as_ref(), otherwise.as_ref()) else {
            return None;
        };
        let Effect::Move {
            what: Sel::All(f),
            to,
        } = then.as_ref()
        else {
            return None;
        };
        let all = without(f, 1, |x| is_not_in(x, vars::IT))?;
        let kinds = without(&all, 2, |x| {
            matches!(
                x,
                Filter::InZone(ZoneKind::Graveyard) | Filter::OwnedBy(PlayerRel::You)
            )
        })?;
        let mut expected = Destination {
            controller: Some(PlayerRef::You),
            ..Destination::battlefield()
        };
        expected.tapped = to.tapped;
        if format!("{to:?}") != format!("{expected:?}") {
            return None;
        }
        let cards = match &kinds {
            // "Klingon and Warrior creature cards": the kinds, then what they share.
            Filter::Or(v) if v.len() == 2 => {
                let a = self.noun(&v[0], Num::Many);
                let b = self.noun(&v[1], Num::Many);
                match (a.split_once(' '), b.split_once(' ')) {
                    (Some((x, s)), Some((y, t))) if s == t => format!("{x} and {y} {s}"),
                    _ => format!("{a} and {b}"),
                }
            }
            f => self.noun(f, Num::Many),
        };
        let s = self.effect(may);
        let tapped = if to.tapped { " tapped" } else { "" };
        Some((
            format!(
                "{}. If you do, return all other {cards} from your graveyard to the battlefield{tapped}",
                trimmed(&s)
            ),
            2,
        ))
    }

    /// Conditions: "you control five or more differently named lands" (CR 201.2b); "if that
    /// card is still on top of your library".
    pub(crate) fn trek_condition(&mut self, c: &Condition) -> Option<String> {
        let Condition::Compare(value, Cmp::Ge, Value::Const(n)) = c else {
            return None;
        };
        match value {
            Value::DistinctNames(f) => {
                let f = without(f, 1, |x| matches!(x, Filter::ControlledBy(PlayerRel::You)))?;
                let what = self.noun(&f, Num::Many);
                Some(format!(
                    "you control {} or more differently named {what}",
                    number_word(*n)
                ))
            }
            Value::CountSel(s) => match s.as_ref() {
                Sel::Matching(among, f)
                    if *n == 1
                        && is_in(f, vars::DUG)
                        && matches!(
                            among.as_ref(),
                            Sel::TopOfLibrary(PlayerRef::You, Value::Const(1))
                        ) =>
                {
                    Some("that card is still on top of your library".into())
                }
                _ => None,
            },
            _ => None,
        }
    }

    /// "Draw a card for every five creature types among ...".
    /// "You may cast that card without paying its mana cost if that spell's mana value is less
    /// than or equal to the number of ..." ([`free_cast_by_mana_value`]).
    pub(crate) fn trek_effect(&mut self, e: &Effect) -> Option<String> {
        match e {
            Effect::Draw {
                who: PlayerRef::You,
                n: Value::Div(v, n, false),
            } if *n > 2 => {
                let v = self.value(v);
                let things = v.strip_prefix("the number of ")?;
                Some(format!(
                    "draw a card for every {} {things}",
                    number_word(*n)
                ))
            }
            Effect::CastCard { .. } => {
                let (cmp, n) = free_cast_by_mana_value(e)?;
                // "... if it's a spell with lesser mana value" (Rashmi, Eternities Crafter): than
                // the spell that was cast.
                let than_that_spell = matches!((cmp, n), (Cmp::Lt, Value::ManaValueOf(s))
                    if matches!(s.as_ref(), Sel::TriggerSpell));
                let n = self.value(n);
                let q = super::nouns::cmp_phrase(cmp, &n);
                let q = match than_that_spell {
                    true => "it's a spell with lesser mana value".to_string(),
                    false => format!("{{alt:that spell's mana value is|the spell's mana value is|it's a spell with mana value}} {q}"),
                };
                Some(format!(
                    "you may cast that card without paying its mana cost if {q}"
                ))
            }
            // With no duration (CR 611.2a).
            Effect::Modify {
                what: Sel::This,
                mods,
                duration: Duration::Permanent,
            } => {
                let [Modification::SetPT(Some(p), Some(t))] = mods.as_slice() else {
                    return None;
                };
                let (p, t) = (self.value(p), self.value(t));
                let me = self.me();
                Some(format!(
                    "{{alt:{me} has base power and toughness {p}/{t}|{me}'s base power and toughness become {p}/{t}}}"
                ))
            }
            _ => None,
        }
    }

    /// "The number of dilemmas you've faced this turn" (CR 700.17).
    pub(crate) fn dilemmas_faced(&mut self, s: &Sel) -> Option<String> {
        let Sel::ThisTurn(t) = s else {
            return None;
        };
        let TriggerCond::PlayerAction { name, who } = t.as_ref() else {
            return None;
        };
        if name != crate::kw::dilemma::FACED_DILEMMA {
            return None;
        }
        Some(match who {
            PlayerRel::You => "the number of dilemmas you've faced this turn".into(),
            _ => {
                let w = self.rel_subject(*who);
                format!("the number of dilemmas {w} has faced this turn")
            }
        })
    }

    /// "During your main phase, each card in your graveyard has beam me up. The beam me up cost
    /// is equal to that spell's mana cost. ~ can't be beamed up to cast a spell this way."
    pub(crate) fn granted_beam_me_up(&mut self, s: &StaticAbility) -> Option<String> {
        let StaticEffect::Continuous { affected, mods } = &s.effect else {
            return None;
        };
        let [Modification::AddKeyword(k)] = mods.as_slice() else {
            return None;
        };
        let plain = k.n.is_none() && k.costs.is_empty() && k.x.is_none();
        if k.kind != KeywordKind::BeamMeUp
            || k.cost.is_some()
            || !plain
            || s.zone != FunctionZone::Battlefield
        {
            return None;
        }
        let excluded = match &k.filter {
            None => "",
            Some(Filter::Not(f)) if matches!(f.as_ref(), Filter::Custom(n) if n == GRANTER) => {
                ". ~ can't be beamed up to cast a spell this way"
            }
            Some(_) => return None,
        };
        let when = match &s.condition {
            None => String::new(),
            Some(c) => match self.condition(c).as_str() {
                "it's your main phase" => "during your main phase, ".to_string(),
                c => format!("as long as {c}, "),
            },
        };
        let cards = self.noun_det(affected, Det::Each);
        Some(format!(
            "{when}{cards} has beam me up. The beam me up cost is equal to that spell's mana cost{excluded}."
        ))
    }

    /// "Faeries you control enter with an additional +1/+1 counter on them for each creature
    /// type among non-Borg creatures you already control.": what is counted is on the
    /// battlefield before they enter (CR 614.12).
    pub(crate) fn enter_with_counters_for_each_already(
        &mut self,
        def: &ReplacementDef,
    ) -> Option<String> {
        let (
            ReplacementEvent::EntersBattlefield(f),
            ReplacementAction::EnterWithCounters(kind, n @ Value::DistinctAmong(_, among)),
        ) = (&def.event, &def.action)
        else {
            return None;
        };
        if def.optional || def.self_replacement {
            return None;
        }
        let Sel::All(counted) = among.as_ref() else {
            return None;
        };
        let mine = |f: &Filter| matches!(f, Filter::ControlledBy(PlayerRel::You));
        without(counted, 1, mine)?;
        let who = self.noun(f, Num::Many);
        let n = self.value(n);
        let things = n
            .strip_prefix("the number of ")?
            .strip_suffix(" you control")?;
        Some(format!(
            "{who} enter with X additional {} on them, where X is the number of {things} you {{opt:already}} control",
            plural(&counter_name(kind))
        ))
    }
}

/// "You may cast that card without paying its mana cost if that spell's mana value is ...", of a
/// card the ability just revealed or exiled: how the mana value of the spell compares with what.
pub(super) fn free_cast_by_mana_value(e: &Effect) -> Option<(Cmp, &Value)> {
    let Effect::CastCard {
        who: PlayerRef::You,
        what: Sel::All(Filter::And(v)),
        free: true,
        optional: true,
    } = e
    else {
        return None;
    };
    // (Just revealed or exiled there: "that card" anywhere else is another one.)
    let ([it, Filter::InZone(zone), Filter::ManaValue(cmp, n)]
    | [it, Filter::InZone(zone), Filter::Card, Filter::ManaValue(cmp, n)]) = v.as_slice()
    else {
        return None;
    };
    if !matches!(zone, ZoneKind::Library | ZoneKind::Exile) || !matches!(cmp, Cmp::Le | Cmp::Lt) {
        return None;
    }
    is_in(it, vars::IT).then_some((*cmp, n.as_ref()))
}
