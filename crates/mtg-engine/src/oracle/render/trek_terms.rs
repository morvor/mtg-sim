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
            .or_else(|| self.put_with_counters_by_type(v))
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
            ..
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
        let [Effect::Store {
            var: vars::DUG_CHOSEN,
            sel:
                Sel::Choose {
                    chooser: PlayerRef::You,
                    filter,
                    count: Value::Const(1),
                    up_to: false,
                    ..
                },
        }, Effect::KeywordAction {
            action: KeywordAction::Assimilate,
            who: PlayerRef::You,
            what,
            ..
        }, rest @ ..] = v
        else {
            return None;
        };
        let f = without(filter, 2, |f| {
            is_in(f, vars::DUG) || matches!(f, Filter::InZone(ZoneKind::Library))
        })?;
        if !is_var(what, vars::DUG_CHOSEN) {
            return None;
        }
        let cards = self.noun(&f, Num::Many);
        let s = format!("assimilate one of the {cards} revealed this way");
        // The others, to the bottom of each owner's library.
        if let Some(Effect::DigStep(step)) = rest.first() {
            if let DigStep::Rest {
                from: Sel::All(Filter::And(from)),
                to,
            } = step.as_ref()
            {
                let others = matches!(from.as_slice(), [a, b]
                    if is_in(a, vars::DUG) && is_not_in(b, vars::DUG_CHOSEN));
                let bottom = Destination {
                    position: LibraryPosition::BottomRandom,
                    ..Destination::library_top()
                };
                if others && format!("{to:?}") == format!("{bottom:?}") {
                    return Some((
                        format!(
                            "{s}. Then each opponent puts the other cards they revealed this way on the bottom of their library in a random order"
                        ),
                        3,
                    ));
                }
            }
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

    /// "put a creature or Spacecraft card from your hand onto the battlefield. It enters with X
    /// additional +1/+1 counters on it if it's a creature and X additional charge counters on
    /// it if it's a Spacecraft, where X is [value]": the card chosen, an entering effect for
    /// each kind it may be, then the move.
    fn put_with_counters_by_type(&mut self, v: &[Effect]) -> Option<(String, usize)> {
        let [Effect::Store {
            var,
            sel:
                Sel::Choose {
                    chooser: PlayerRef::You,
                    filter,
                    count: Value::Const(1),
                    up_to: false,
                    ..
                },
        }, rest @ ..] = v
        else {
            return None;
        };
        let k = rest
            .iter()
            .take_while(|e| matches!(e, Effect::AddReplacement { .. }))
            .count();
        let Some(Effect::Move { what, to }) = rest.get(k) else {
            return None;
        };
        let mine = Destination {
            controller: Some(PlayerRef::You),
            ..Destination::battlefield()
        };
        if k < 2 || !is_var(what, *var) || format!("{to:?}") != format!("{mine:?}") {
            return None;
        }
        let card = without(filter, 2, |x| {
            matches!(
                x,
                Filter::InZone(ZoneKind::Hand) | Filter::OwnedBy(PlayerRel::You)
            )
        })?;
        let mut amount: Option<Value> = None;
        let mut each = Vec::new();
        for e in &rest[..k] {
            let Effect::AddReplacement {
                def,
                duration: Duration::EndOfTurn,
                ..
            } = e
            else {
                return None;
            };
            let (
                ReplacementEvent::EntersBattlefield(f),
                ReplacementAction::EnterWithCounters(kind, n),
            ) = (&def.event, &def.action)
            else {
                return None;
            };
            if amount
                .as_ref()
                .is_some_and(|a| format!("{a:?}") != format!("{n:?}"))
            {
                return None;
            }
            amount = Some(n.clone());
            let ty = self.noun_det(&without(f, 1, |x| is_in(x, *var))?, Det::A);
            each.push(format!(
                "X additional {} on it if it's {ty}",
                plural(&counter_name(kind))
            ));
        }
        let card = self.noun_det(&card, Det::A);
        let n = self.value(&amount?);
        Some((
            format!(
                "put {card} from your hand onto the battlefield. It enters with {}, where X is {n}",
                each.join(" and ")
            ),
            k + 2,
        ))
    }

    /// Conditions: "you control five or more differently named lands" (CR 201.2b); "if you
    /// draw three or more cards this way"; "if that card is still on top of your library".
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
            Value::CountSel(s) => {
                let Sel::Matching(among, f) = s.as_ref() else {
                    return None;
                };
                match (among.as_ref(), f) {
                    (
                        Sel::Var(crate::draw_rules::DRAWN_THIS_WAY),
                        Filter::OwnedBy(PlayerRel::You),
                    ) => Some(format!(
                        "you draw {} or more cards this way",
                        number_word(*n)
                    )),
                    (Sel::TopOfLibrary(PlayerRef::You, Value::Const(1)), f)
                        if *n == 1 && is_in(f, vars::DUG) =>
                    {
                        Some("that card is still on top of your library".into())
                    }
                    _ => None,
                }
            }
            _ => None,
        }
    }

    /// "Draw a card for every five creature types among ...".
    /// "You may cast that card without paying its mana cost if that spell's mana value is less
    /// than or equal to the number of ...".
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
            Effect::CastCard {
                who: PlayerRef::You,
                what: Sel::All(Filter::And(v)),
                free: true,
                optional: true,
            } => {
                let [it, Filter::InZone(_), Filter::ManaValue(Cmp::Le, n)] = v.as_slice() else {
                    return None;
                };
                if !is_in(it, vars::IT) || !matches!(n.as_ref(), Value::DistinctNames(_)) {
                    return None;
                }
                let n = self.value(n);
                Some(format!(
                    "you may cast that card without paying its mana cost if that spell's mana value is less than or equal to {n}"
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
        if k.kind != KeywordKind::BeamMeUp || k.cost.is_some() {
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
