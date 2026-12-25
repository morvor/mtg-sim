//! Wordings of the cards of the `cards7-review` work item: a group of counters or tokens the
//! text has just named ("remove those counters", "create two of those tokens instead"), the
//! kind of permanent sacrificed ("if you sacrificed a Klingon this way"), a card exiled from a
//! hand just looked at ("you may exile a nonland card from it"), and "the rest" of cards
//! exiled from another player's library.

use super::*;

impl Renderer<'_> {
    /// Whether `s` is a target chosen as more than one object ("up to two target cards").
    pub(crate) fn several_targets(&self, s: &Sel) -> bool {
        matches!(s, Sel::Target(i) if self
            .targets
            .get(usize::from(*i))
            .is_some_and(|t| !matches!(t.max, Value::Const(1))))
    }

    /// Conditional instructions.
    pub(crate) fn cards7_if(
        &mut self,
        cond: &Condition,
        then: &Effect,
        otherwise: &Effect,
        trigger_body: bool,
    ) -> Option<String> {
        if matches!(otherwise, Effect::Noop) {
            return self.remove_those_counters(cond, then, trigger_body);
        }
        // "Create a 1/1 Borg token. If ..., create two of those tokens instead."
        let n = more_of_those_tokens(then, otherwise)?;
        let o = self.effect(otherwise);
        let c = self.condition(cond);
        let t = self.effect(then);
        Some(format!(
            "{o}. If {c}, {{alt:{t}|create {n} of those tokens}} instead"
        ))
    }

    /// "If there are three or more promotion counters on ~, remove those counters": all the
    /// counters the condition counts.
    fn remove_those_counters(
        &mut self,
        cond: &Condition,
        then: &Effect,
        trigger_body: bool,
    ) -> Option<String> {
        let Condition::Compare(counted @ Value::CountersOn(on, those), Cmp::Ge, Value::Const(k)) =
            cond
        else {
            return None;
        };
        let (remove, more) = match then {
            Effect::Seq(v) => v.split_first()?,
            e => (e, &[] as &[Effect]),
        };
        let Effect::RemoveCounters {
            what,
            kind,
            n: n @ Value::CountersOn(..),
        } = remove
        else {
            return None;
        };
        // (A triggered ability's first clause says its condition after the instruction, see
        // `if_effect_inner`.)
        if trigger_body
            || *k < 2
            || kind != those
            || format!("{what:?}") != format!("{on:?}")
            || format!("{n:?}") != format!("{counted:?}")
        {
            return None;
        }
        let c = self.condition(cond);
        let r = self.effect(remove);
        let those = format!("{{alt:{r}|remove those counters|remove them}}");
        if more.is_empty() {
            return Some(format!("{{alt:if {c}, {those}|{r} if {c}}}"));
        }
        let rest = self.effect(&Effect::Seq(more.to_vec()));
        Some(format!("if {c}, {those}. {rest}"))
    }

    /// Conditions.
    pub(crate) fn cards7_condition(&mut self, c: &Condition) -> Option<String> {
        // "If you sacrificed a Klingon this way" (what was sacrificed for the cost).
        if let Condition::Compare(Value::CountSel(s), Cmp::Ge, Value::Const(1)) = c {
            if let Sel::Matching(x, f) = s.as_ref() {
                if matches!(x.as_ref(), Sel::Var(vars::SACRIFICED)) {
                    let n = self.noun_det(f, nouns::Det::A);
                    return Some(format!("you sacrificed {n} this way"));
                }
            }
        }
        None
    }

    /// Instructions said together or about an earlier one: (the text, how many instructions).
    pub(crate) fn cards7_seq(&mut self, v: &[Effect], i: usize) -> Option<(String, usize)> {
        // "Whenever you discard one or more land cards, you may exile one of them from your
        // graveyard."
        if let Effect::May {
            who: PlayerRef::You,
            effect,
        } = &v[i]
        {
            // What follows is about the exiled card ("put that card onto the battlefield"),
            // not about all the discarded ones.
            let about_all = v
                .get(i + 1)
                .is_some_and(|e| format!("{e:?}").contains("TriggerObjects"));
            if !about_all && one_of_them_exiled(effect) {
                return Some(("you may exile one of them from your graveyard".into(), 1));
            }
        }
        // "Look at target opponent's hand. You may exile a nonland card from it."
        if let [Effect::Store {
            sel:
                Sel::Choose {
                    chooser: PlayerRef::You,
                    up_to: true,
                    count: Value::Const(1),
                    ..
                },
            var,
        }, exile @ Effect::Exile {
            what: Sel::Var(w),
            face_down: false,
            ..
        }, ..] = &v[i..]
        {
            let looked = i > 0 && matches!(v[i - 1], Effect::LookAtHand { .. });
            if looked && var == w {
                let mut probe = self.clone();
                let one = probe.effect(&v[i]);
                let card = one
                    .strip_prefix("{alt:choose up to one ")
                    .and_then(|r| r.split_once('|'))
                    .map(|(card, _)| with_article(card));
                let s = self.effect(&v[i]);
                let e = self.effect(exile);
                return Some(match card {
                    Some(card) => (format!("{{alt:{s}. {e}|you may exile {card}}}"), 2),
                    None => (format!("{s}. {e}"), 2),
                });
            }
        }
        // "That player exiles that many cards from the top of their library" (the amount of
        // the event, noted before that player acts, and used only here).
        if let [Effect::StoreValue {
            value: Value::EventAmount,
            var,
        }, Effect::AsPlayer { who, effect }, rest @ ..] = &v[i..]
        {
            if let Effect::Exile {
                what: Sel::TopOfLibrary(PlayerRef::You, n @ Value::Var(_)),
                face_down: false,
                link,
            } = effect.as_ref()
            {
                let var = format!("{:?}", Value::Var(*var));
                if format!("{n:?}") == var && !format!("{rest:?}").contains(&var) {
                    let e = Effect::AsPlayer {
                        who: who.clone(),
                        effect: Box::new(Effect::Exile {
                            what: Sel::TopOfLibrary(PlayerRef::You, Value::EventAmount),
                            face_down: false,
                            link: *link,
                        }),
                    };
                    return Some((self.effect(&e), 2));
                }
            }
        }
        // "... They put the rest on the bottom in a random order": the player whose library
        // the cards came from (the order is random, so who does it changes nothing).
        if matches!(&v[i], Effect::DigStep(d) if matches!(**d, DigStep::Rest { .. })) {
            let theirs = v[..i].iter().any(
                |e| matches!(e, Effect::RevealUntil { who, .. } if !matches!(who, PlayerRef::You)),
            );
            if theirs {
                let s = self.effect(&v[i]);
                return Some((format!("{{opt:they}} {s}"), 1));
            }
        }
        None
    }

    /// "Then that player puts the rest on the bottom of their library in a random order",
    /// after a cast from among the cards they exiled (`v[i]` is the move): the exiled cards
    /// that weren't cast.
    pub(crate) fn exiled_rest_after_cast(
        &mut self,
        v: &[Effect],
        i: usize,
    ) -> Option<(String, usize)> {
        let e = match v.get(i)? {
            Effect::AsPlayer { effect, .. } => effect.as_ref(),
            e => e,
        };
        let Effect::Move {
            what: Sel::All(Filter::And(parts)),
            to,
        } = e
        else {
            return None;
        };
        let [Filter::In(g), Filter::InZone(ZoneKind::Exile)] = parts.as_slice() else {
            return None;
        };
        let Sel::Var(x) = g.as_ref() else {
            return None;
        };
        if i == 0
            || cast_from_among::cast_group(&v[i - 1]) != Some(*x)
            || to.zone != ZoneKind::Library
            || !matches!(to.position, LibraryPosition::BottomRandom)
            || to.controller.is_some()
        {
            return None;
        }
        let rest = "the rest on the bottom of";
        Some((
            match v.get(i)? {
                Effect::AsPlayer { who, .. } => {
                    let p = self.player(who, players::Case::Subj);
                    format!("{p} puts {rest} their library in a random order")
                }
                _ => format!("put {rest} your library in a random order"),
            },
            1,
        ))
    }
}

/// How many tokens `then` creates of the same kind as `otherwise` does ("two of those
/// tokens"), if that's all they differ in.
fn more_of_those_tokens(then: &Effect, otherwise: &Effect) -> Option<String> {
    let one = |e: &Effect| -> Option<(Value, String)> {
        let mut e = e.clone();
        let n = match &mut e {
            Effect::CreateToken { count, .. } | Effect::CreateTokenCopy { count, .. } => {
                std::mem::replace(count, Value::Const(1))
            }
            _ => return None,
        };
        Some((n, format!("{e:?}")))
    };
    let ((n, a), (_, b)) = (one(then)?, one(otherwise)?);
    if a != b {
        return None;
    }
    match n {
        Value::Const(k) if k > 1 => Some(number_word(k)),
        Value::X => Some("X".into()),
        _ => None,
    }
}

/// Choosing one of the trigger's cards in your graveyard and exiling it.
fn one_of_them_exiled(e: &Effect) -> bool {
    let Effect::Seq(v) = e else { return false };
    let [Effect::Store {
        sel:
            Sel::Choose {
                chooser: PlayerRef::You,
                filter: Filter::And(f),
                count: Value::Const(1),
                up_to: false,
                ..
            },
        var,
    }, Effect::Exile {
        what: Sel::Matching(x, g),
        face_down: false,
        ..
    }] = v.as_slice()
    else {
        return false;
    };
    let them = matches!(f.as_slice(), [Filter::In(s), Filter::InZone(ZoneKind::Graveyard)]
        if matches!(s.as_ref(), Sel::TriggerObjects));
    let yours = matches!(g, Filter::And(g) if matches!(g.as_slice(),
        [Filter::InZone(ZoneKind::Graveyard), Filter::OwnedBy(PlayerRel::You)]));
    them && yours && matches!(x.as_ref(), Sel::Var(y) if y == var)
}
