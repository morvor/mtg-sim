//! Results "this way" (round 5):
//!
//! * "If damage would be dealt to ~ while it has a +1/+1 counter on it, prevent that damage
//!   and remove that many +1/+1 counters from it. When one or more counters are removed
//!   from ~ this way, it deals that much damage to any target." (Magma Pummeler): a
//!   reflexive triggered ability (CR 603.12) of the instruction that removed the counters;
//!   it triggers if one or more were removed, and "that much" is the amount the
//!   instruction removed counters for (the prevented damage: with fewer counters than
//!   that, all of them are removed and "it will still deal that much damage", Magma
//!   Pummeler's ruling).
//! * "At the beginning of the next end step, return each of them to the battlefield under
//!   its owner's control. Each of them enters with an additional +1/+1 counter on it if
//!   it's a creature and an additional loyalty counter on it if it's a planeswalker."
//!   (Semester's End): replacement effects of the returning instruction on how those
//!   objects enter (CR 614.1c, 122.6), each kind of counter for each object that would
//!   enter as a permanent of that type (CR 614.12); the objects return together.
//! * "Each opponent mills two cards. When one or more cards are milled this way, exile
//!   target ..." (Saruman of Many Colors): a reflexive triggered ability (CR 603.12) that
//!   triggers if the mill instruction milled at least one such card (CR 701.17).
//!   Likewise "When you put one or more Equipment onto the battlefield this way, you may
//!   attach one of them to a Samurai you control." (Gilgamesh, Master-at-Arms) after an
//!   instruction putting cards onto the battlefield: "them" are those permanents.
//! * "If you gain control of a creature this way, tap it, and it's attacking that player."
//!   (Midnight Crusader Shuttle), after "you gain control of a creature of your choice that
//!   player controls": only if you control the chosen creature now; "it's attacking that
//!   player" states that it's attacking (CR 508.4, `kw/attacking_this_way.rs`).
//! * "For each +1/+1 counter you put on a creature this way, remove a +1/+1 counter from
//!   that creature at the beginning of the next cleanup step." (Bounty of the Hunt) after a
//!   distribution of counters: a delayed triggered ability (CR 603.7) for the counters the
//!   distribution put on each object (`kw/counters_put_this_way.rs`).
//! * "Whenever enchanted creature blocks or becomes blocked by a creature with toughness 3
//!   or less, destroy the other creature at end of combat. At the beginning of the next end
//!   step, if that creature was destroyed this way, put a +1/+1 counter on the first
//!   creature." (Infinite Authority): the first creature is the enchanted creature as the
//!   ability triggered (its ruling: moving the Aura afterward doesn't matter); the second
//!   delayed triggered ability exists only if the first one destroyed the other creature
//!   (CR 603.7c), so it's created as that one resolves, for the same end step.

use super::FollowupPattern;
use crate::ability::*;
use crate::oracle::effects::{parse_effect_text, Builder};
use crate::oracle::phrases::end;
use crate::types::CounterKind;

/// Whether the last instruction of `e` removes counters from the source.
fn removes_own_counters(e: &Effect) -> bool {
    match e {
        Effect::Seq(v) => v.last().is_some_and(removes_own_counters),
        Effect::RemoveCounters {
            what: Sel::This, ..
        } => true,
        _ => false,
    }
}

/// "When one or more counters are removed from ~ this way, it deals that much damage to
/// any target." after an instruction removing counters from ~.
fn when_counters_removed_this_way(l: &str, prev: &mut Effect, b: &mut Builder) -> bool {
    let l = end(l);
    let Some(r) = l.strip_prefix("when one or more ") else {
        return false;
    };
    let Some((what, effect)) = r.split_once(" are removed from ~ this way, ") else {
        return false;
    };
    // Any counters, or the kind the instruction removes ("+1/+1 counters").
    let kind_ok = what == "counters"
        || what
            .strip_suffix(" counters")
            .is_some_and(|k| matches!(prev_kind(prev), Some(Some(pk)) if pk.as_str() == k));
    if !kind_ok || !removes_own_counters(prev) {
        return false;
    }
    // In a replacement's instructions "that much" has already been read as X, the
    // amount of the event (`replacement_grammar::instructions`); the amount the counters
    // were removed for is that X too.
    let effect = effect
        .replace("that much damage", "x damage")
        .replace("that many", "x");
    let mut sub = Builder::new(b.ctx);
    sub.in_trigger = true;
    sub.it = Sel::This;
    sub.it_player = b.it_player.clone();
    let body = super::value_grammar::with_x_defined(true, || parse_effect_text(&effect, &mut sub));
    let Some(body) = body else {
        return false;
    };
    let Some(amount) = prev_amount(prev) else {
        return false;
    };
    // Whether the instruction removed any (its result, CR 608.2c).
    let reflexive = Effect::If {
        cond: Condition::Compare(Value::Prev, Cmp::Ge, Value::c(1)),
        then: Box::new(Effect::seq(vec![
            Effect::SetX { value: amount },
            Effect::Reflexive {
                body: Box::new(Body {
                    targets: sub.targets,
                    effect: body,
                    modal: None,
                }),
            },
        ])),
        otherwise: Box::new(Effect::Noop),
    };
    append(prev, reflexive);
    true
}

/// The counter kind the last instruction of `e` removes.
fn prev_kind(e: &Effect) -> Option<Option<CounterKind>> {
    match e {
        Effect::Seq(v) => v.last().and_then(prev_kind),
        Effect::RemoveCounters { kind, .. } => Some(kind.clone()),
        _ => None,
    }
}

/// The amount the last instruction of `e` removes counters for ("remove that many").
fn prev_amount(e: &Effect) -> Option<Value> {
    match e {
        Effect::Seq(v) => v.last().and_then(prev_amount),
        Effect::RemoveCounters { n, .. } => Some(n.clone()),
        _ => None,
    }
}

/// Adds `e` after the instructions of `prev`.
fn append(prev: &mut Effect, e: Effect) {
    let old = std::mem::take(prev);
    *prev = Effect::seq(vec![old, e]);
}

inventory::submit! { FollowupPattern { name: "results 5: when one or more counters are removed from ~ this way", priority: 0, apply: when_counters_removed_this_way } }

/// One "an additional [kind] counter on it if it's a [type]" part, or "X additional [kind]
/// counters on it if it's a [type]" where the sentence defines X as `x`.
fn conditional_counter(s: &str, x: Option<&Value>) -> Option<(CounterKind, Value, Filter)> {
    let (n, r, noun) = match (s.trim().strip_prefix("an additional "), x) {
        (Some(r), None) => (Value::c(1), r, "counter"),
        (None, Some(x)) => (
            x.clone(),
            s.trim().strip_prefix("x additional ")?,
            "counters",
        ),
        _ => return None,
    };
    let (kind, r) = crate::oracle::costs::counter_kind(r)?;
    let r = r.trim_start().strip_prefix(noun)?;
    let r = r.strip_prefix(" on it if it's ")?;
    let r = r.strip_prefix("a ").or_else(|| r.strip_prefix("an "))?;
    let (f, false, tail) = crate::oracle::phrases::parse_object_phrase(r)? else {
        return None;
    };
    if !end(tail).is_empty() {
        return None;
    }
    Some((kind, n, f))
}

/// The card chosen to be put onto the battlefield, for the effects on how it enters.
const PUT: Var = vars::USER + 60201;

/// The last move onto the battlefield of `e`, through sequences, an optional instruction and
/// the body of a delayed triggered ability that `e` ends with.
fn last_battlefield_move(e: &mut Effect) -> Option<&mut Effect> {
    match e {
        Effect::Move { to, .. } if to.zone == ZoneKind::Battlefield => Some(e),
        // (What records the move's result follows it.)
        Effect::Seq(v) => v
            .iter_mut()
            .rev()
            .find(|e| !matches!(e, Effect::Store { .. }))
            .and_then(last_battlefield_move),
        Effect::May { effect, .. } => last_battlefield_move(effect),
        Effect::DelayedTrigger { body, .. } => last_battlefield_move(&mut body.effect),
        _ => None,
    }
}

/// "Each of them enters with an additional +1/+1 counter on it if it's a creature and an
/// additional loyalty counter on it if it's a planeswalker." after a move onto the
/// battlefield. "It enters with X additional +1/+1 counters on it if it's a creature and X
/// additional charge counters on it if it's a Spacecraft, where X is [value]." (Chief
/// Montgomery Scott) after "you may put a [card] from your hand onto the battlefield": each
/// condition is judged on the permanent as it would exist on the battlefield without the
/// counters it enters with (register `entering-counters-dont-count-as-it-enters`).
fn each_enters_with_if(l: &str, prev: &mut Effect, b: &mut Builder) -> bool {
    let l = end(l);
    let Some(r) = ["each of them enters with ", "it enters with "]
        .iter()
        .find_map(|p| l.strip_prefix(p))
    else {
        return false;
    };
    let (r, x) = match r.split_once(", where x is ") {
        Some((r, x)) => {
            let targets = b.targets.len();
            match crate::oracle::statics::parse_value_phrase(x, b) {
                Some((v, rest)) if end(&rest).is_empty() && b.targets.len() == targets => {
                    (r, Some(v))
                }
                _ => return false,
            }
        }
        None => (r, None),
    };
    let mut parts = Vec::new();
    for part in r.split(" and ") {
        match conditional_counter(part, x.as_ref()) {
            Some(x) => parts.push(x),
            None => return false,
        }
    }
    let Some(mv) = last_battlefield_move(prev) else {
        return false;
    };
    let Effect::Move { what, .. } = &mut *mv else {
        return false;
    };
    // A card chosen as it's moved is chosen first.
    let mut steps: Vec<Effect> = Vec::new();
    if matches!(what, Sel::Choose { .. }) {
        steps.push(Effect::Store {
            var: PUT,
            sel: std::mem::replace(what, Sel::Var(PUT)),
        });
    }
    let moved = what.clone();
    steps.extend(
        parts
            .into_iter()
            .map(|(kind, n, f)| Effect::AddReplacement {
                def: ReplacementDef {
                    event: ReplacementEvent::EntersBattlefield(Filter::and(vec![
                        Filter::In(Box::new(moved.clone())),
                        f,
                    ])),
                    action: ReplacementAction::EnterWithCounters(kind, n),
                    self_replacement: false,
                    optional: false,
                },
                duration: Duration::EndOfTurn,
                uses: None,
            }),
    );
    let old = std::mem::take(mv);
    steps.push(old);
    *mv = Effect::seq(steps);
    true
}

inventory::submit! { FollowupPattern { name: "results 5: each of them enters with an additional counter if it's a [type]", priority: 0, apply: each_enters_with_if } }

/// Whether the last instruction of `e` mills cards.
fn mills(e: &Effect) -> bool {
    match e {
        Effect::Seq(v) => v.last().is_some_and(mills),
        Effect::Mill { .. } => true,
        _ => false,
    }
}

/// "When one or more [cards] are milled this way, [effect]" after a mill instruction.
fn when_milled_this_way(l: &str, prev: &mut Effect, b: &mut Builder) -> bool {
    let l = end(l);
    let Some(r) = l.strip_prefix("when one or more ") else {
        return false;
    };
    let Some((what, effect)) = r.split_once(" are milled this way, ") else {
        return false;
    };
    if !mills(prev) {
        return false;
    }
    let q = match what {
        "cards" => None,
        w => {
            let Some(q) = super::card_flow_search::card_filter(w, b) else {
                return false;
            };
            Some(q)
        }
    };
    // The reflexive ability as "When you do, [effect]" reads it, with its own targets.
    let Some(mut e) = crate::oracle::effects::parse_sentence(&format!("when you do, {effect}"), b)
    else {
        return false;
    };
    let Effect::If { cond, .. } = &mut e else {
        return false;
    };
    let milled = match q {
        None => Sel::Var(vars::IT),
        Some(f) => Sel::Matching(Box::new(Sel::Var(vars::IT)), f),
    };
    *cond = Condition::Compare(Value::CountSel(Box::new(milled)), Cmp::Ge, Value::c(1));
    append(prev, e);
    true
}

inventory::submit! { FollowupPattern { name: "results 5: when one or more cards are milled this way", priority: 0, apply: when_milled_this_way } }

/// The reflexive ability `e` ends with, if it's a [`when_milled_this_way`] one.
fn milled_reflexive(e: &mut Effect) -> Option<&mut Body> {
    match e {
        Effect::Seq(v) => v.last_mut().and_then(milled_reflexive),
        Effect::If {
            cond: Condition::Compare(Value::CountSel(x), Cmp::Ge, Value::Const(1)),
            then,
            otherwise,
        } if matches!(**otherwise, Effect::Noop)
            && matches!(x.as_ref(), Sel::Var(vars::IT) | Sel::Matching(..)) =>
        {
            match &mut **then {
                Effect::Reflexive { body } => Some(body),
                _ => None,
            }
        }
        _ => None,
    }
}

/// "Copy the exiled card. You may cast the copy without paying its mana cost." after
/// "When one or more cards are milled this way, exile target ...": the rest of the
/// reflexive ability (as after "When you do, ...").
fn continues_milled_reflexive(l: &str, prev: &mut Effect, b: &mut Builder) -> bool {
    let Some(body) = milled_reflexive(prev) else {
        return false;
    };
    if body.modal.is_some() {
        return false;
    }
    let mut sub = Builder::new(b.ctx);
    sub.in_trigger = true;
    sub.it = Sel::Var(vars::IT);
    sub.it_player = b.it_player.clone();
    sub.sentences = 1;
    sub.targets = body.targets.clone();
    if crate::oracle_ext::apply_followup_ext(l, &mut body.effect, &mut sub) {
        body.targets = sub.targets;
        return true;
    }
    let Some(e) = crate::oracle::effects::parse_sentence(l, &mut sub) else {
        return false;
    };
    body.targets = sub.targets;
    let old = std::mem::take(&mut body.effect);
    body.effect = Effect::seq(vec![old, e]);
    true
}

inventory::submit! { FollowupPattern { name: "results 5: the rest of a reflexive ability for cards milled this way", priority: 0, apply: continues_milled_reflexive } }

/// Whether the last instruction of `e` puts cards onto the battlefield (a dig's selection
/// or a move).
fn puts_onto_battlefield(e: &Effect) -> bool {
    match e {
        Effect::Seq(v) => v.last().is_some_and(puts_onto_battlefield),
        Effect::Dig { take_to, .. } => take_to.zone == ZoneKind::Battlefield,
        Effect::Move { to, .. } => to.zone == ZoneKind::Battlefield,
        Effect::May { effect, .. } => puts_onto_battlefield(effect),
        _ => false,
    }
}

/// "When you put one or more [permanents] onto the battlefield this way, [effect]".
fn when_put_onto_battlefield_this_way(l: &str, prev: &mut Effect, b: &mut Builder) -> bool {
    let l = end(l);
    let Some(r) = l.strip_prefix("when you put one or more ") else {
        return false;
    };
    let Some((what, effect)) = r.split_once(" onto the battlefield this way, ") else {
        return false;
    };
    if !puts_onto_battlefield(prev) {
        return false;
    }
    let Some((f, _, tail)) = crate::oracle::phrases::parse_object_phrase(what) else {
        return false;
    };
    if !tail.trim().is_empty() {
        return false;
    }
    let Some(mut e) = crate::oracle::effects::parse_sentence(&format!("when you do, {effect}"), b)
    else {
        return false;
    };
    let Effect::If { cond, .. } = &mut e else {
        return false;
    };
    let put = Sel::Matching(
        Box::new(Sel::Var(vars::IT)),
        Filter::and(vec![f, Filter::InZone(ZoneKind::Battlefield)]),
    );
    *cond = Condition::Compare(Value::CountSel(Box::new(put)), Cmp::Ge, Value::c(1));
    append(prev, e);
    true
}

inventory::submit! { FollowupPattern { name: "results 5: when you put one or more [permanents] onto the battlefield this way", priority: 0, apply: when_put_onto_battlefield_this_way } }

/// "If you gain control of a creature this way, [instructions][, and it's attacking that
/// player]."
fn if_you_gain_control_this_way(l: &str, prev: &mut Effect, b: &mut Builder) -> bool {
    let gained_var = super::choices_4::GAINED;
    let l = end(l);
    let Some(r) = l.strip_prefix("if you gain control of ") else {
        return false;
    };
    let Some((what, rest)) = r.split_once(" this way, ") else {
        return false;
    };
    let what = what
        .strip_prefix("a ")
        .or_else(|| what.strip_prefix("an "))
        .unwrap_or(what);
    let Some((f, false, tail)) = crate::oracle::phrases::parse_object_phrase(what) else {
        return false;
    };
    if !tail.trim().is_empty() || !format!("{prev:?}").contains(&format!("Var({gained_var})")) {
        return false;
    }
    let gained = Sel::Matching(
        Box::new(Sel::Var(gained_var)),
        Filter::and(vec![f, Filter::ControlledBy(PlayerRel::You)]),
    );
    let (instr, attacking) = match rest.strip_suffix(", and it's attacking that player") {
        Some(x) => (x, true),
        None => (rest, false),
    };
    let saved = (b.it.clone(), b.targets.len());
    b.it = gained.clone();
    let e = crate::oracle::effects::parse_clause(instr, b);
    b.it = saved.0;
    let Some(e) = e.filter(|_| b.targets.len() == saved.1) else {
        b.targets.truncate(saved.1);
        return false;
    };
    let mut then = vec![e];
    if attacking {
        // "that player": the player the text named, the defending player after
        // "defending player faces a villainous choice".
        let who = if !super::oracle_hardening_referents::is_no_player_referent(&b.it_player) {
            b.it_player.clone()
        } else if crate::oracle::raw_text()
            .to_lowercase()
            .contains("defending player faces")
        {
            PlayerRef::DefendingPlayer
        } else {
            return false;
        };
        let Some(a) = crate::kw::attacking_this_way::attacking_effect(gained_var, &who) else {
            return false;
        };
        then.push(a);
    }
    append(
        prev,
        Effect::If {
            cond: Condition::SelNonEmpty(gained),
            then: Box::new(Effect::seq(then)),
            otherwise: Box::new(Effect::Noop),
        },
    );
    true
}

inventory::submit! { FollowupPattern { name: "results 5: if you gain control of a creature this way", priority: 0, apply: if_you_gain_control_this_way } }

/// "For each [kind] counter you put on a [noun] this way, remove a [kind] counter from that
/// [noun] at the beginning of the next cleanup step [end step]." after "distribute ...
/// counters".
fn for_each_counter_put_this_way(l: &str, prev: &mut Effect, _b: &mut Builder) -> bool {
    let l = end(l);
    let Some(r) = l.strip_prefix("for each ") else {
        return false;
    };
    let Some((kind, r)) = r.split_once(" counter you put on ") else {
        return false;
    };
    let Some((noun, r)) = r.split_once(" this way, remove a ") else {
        return false;
    };
    let Some(noun) = noun.strip_prefix("a ").or_else(|| noun.strip_prefix("an ")) else {
        return false;
    };
    // "at the beginning of the next cleanup step" (Bounty of the Hunt), "... end step"
    // (Shambling Swarm).
    let Some(step) = [
        ("cleanup step", TriggerStep::Cleanup),
        ("end step", TriggerStep::End),
    ]
    .into_iter()
    .find_map(|(w, s)| {
        (r == format!("{kind} counter from that {noun} at the beginning of the next {w}"))
            .then_some(s)
    }) else {
        return false;
    };
    if noun.contains(' ') {
        return false;
    }
    let divided = format!("{prev:?}");
    let marker = format!("{}", crate::counter_rules::DIVIDED_COUNTERS);
    if !divided.contains(&marker) || !divided.contains(&format!(":{kind}\"")) {
        return false;
    }
    let delayed = Effect::DelayedTrigger {
        trigger: TriggerCond::BeginningOf {
            step,
            whose: PlayerRel::Any,
        },
        body: Box::new(Body {
            targets: vec![],
            effect: crate::kw::counters_put_this_way::remove_per_put(
                crate::kw::counters_put_this_way::PUT_THIS_WAY,
                kind,
            ),
            modal: None,
        }),
        once: true,
    };
    append(prev, delayed);
    true
}

inventory::submit! { FollowupPattern { name: "results 5: for each counter you put on a creature this way, remove one at the next cleanup", priority: 0, apply: for_each_counter_put_this_way } }

/// The creature the trigger event named besides the trigger object ("the first creature").
const FIRST: Var = vars::USER + 14_540;

/// "At the beginning of the next end step, if that creature was destroyed this way, put a
/// +1/+1 counter on the first creature." after "destroy the other creature at end of
/// combat".
fn if_destroyed_this_way_later(l: &str, prev: &mut Effect, b: &mut Builder) -> bool {
    let l = end(l);
    let Some(instr) = l.strip_prefix(
        "at the beginning of the next end step, if that creature was destroyed this way, ",
    ) else {
        return false;
    };
    if !b.in_trigger || !instr.contains("the first creature") {
        return false;
    }
    let Effect::Seq(v) = prev else {
        return false;
    };
    let [Effect::Store {
        var,
        sel: Sel::TriggerObject,
    }, Effect::DelayedTrigger { body, .. }] = v.as_mut_slice()
    else {
        return false;
    };
    if !matches!(&body.effect, Effect::Destroy { what: Sel::Var(x), .. } if x == var) {
        return false;
    }
    let mut sub = Builder::new(b.ctx);
    sub.in_trigger = true;
    sub.named
        .push(("the first creature".into(), Sel::Var(FIRST)));
    let Some(e) = crate::oracle::effects::parse_sentence(instr, &mut sub) else {
        return false;
    };
    if !sub.targets.is_empty() {
        return false;
    }
    let destroyed = crate::kw::value_results::DESTROYED;
    let later = Effect::If {
        cond: Condition::SelNonEmpty(Sel::Var(destroyed)),
        then: Box::new(Effect::DelayedTrigger {
            trigger: TriggerCond::BeginningOf {
                step: TriggerStep::End,
                whose: PlayerRel::Any,
            },
            body: Box::new(Body {
                targets: vec![],
                effect: e,
                modal: None,
            }),
            once: true,
        }),
        otherwise: Box::new(Effect::Noop),
    };
    let old = std::mem::take(&mut body.effect);
    body.effect = Effect::seq(vec![old, later]);
    v.insert(
        0,
        Effect::Store {
            var: FIRST,
            sel: Sel::TriggerOtherObject,
        },
    );
    true
}

inventory::submit! { FollowupPattern { name: "results 5: at the next end step, if that creature was destroyed this way", priority: 0, apply: if_destroyed_this_way_later } }
