//! "Put that card onto the battlefield and the rest into your graveyard" (CR 608.2c, 608.2f):
//! one verb is one action, so all the cards move at the same time, as one event
//! ([`Effect::OneMove`]); a repeated verb ("put that card onto the battlefield and put all
//! other cards revealed this way into your graveyard": Gamekeeper, Avenging Druid), "then",
//! or a separate sentence is a second action, done after the first (register
//! `dig-chosen-then-rest-separate-moves`: Mark Gottlieb, rules manager, on Oath of Druids: "the
//! last sentence has one instance of the word "puts," meaning all the putting is a single
//! simultaneous action"). So a Dragon Breath revealed with Oath of Druids is in the graveyard
//! as the creature enters and triggers; one revealed with Gamekeeper isn't.
//!
//! The many Oracle patterns that read these texts compile the two halves as two
//! instructions, whatever the wording. [`join`] is the one place that looks at the wording:
//! it wraps the halves of a one-verb text in [`Effect::OneMove`] once the ability is read.
//! While one is performed ([`run`]), the moves are only recorded ([`recorded`]), then done
//! in one [`Game::move_objects`].
//!
//! A card that stays in its library while it's rearranged there doesn't change zones (CR
//! 400.7), so with a library as one of the destinations of cards looked at or revealed there
//! is only one zone change either way, and [`Effect::Dig`] and [`Effect::RevealUntil`] stay
//! as they are.

use crate::ability::*;
use crate::eval::Ctx;
use crate::game::Game;
use crate::object::Zone;
use crate::replacement::MoveEv;
use crate::types::*;
use serde_json::Value as J;
use std::collections::HashMap;

/// The moves of an [`Effect::OneMove`] being performed.
#[derive(Clone, Debug, Default)]
pub struct OneMove {
    moves: Vec<MoveEv>,
    /// The objects last asked about, and the zone they were to get to ([`got_there`]).
    asked: Option<(Vec<ObjectId>, ZoneKind)>,
    /// Cards a player looked at that may be exiled face down (`zones::looked_then_exiled`).
    looked: Vec<(PlayerId, Vec<ObjectId>)>,
    /// Objects put onto the battlefield by an [`Effect::Move`]: "it" is what entered.
    entering: Vec<ObjectId>,
}

/// Records moves of the instruction being performed ([`Effect::OneMove`]); each object is
/// answered as still itself. `None` if no such instruction is.
///
/// One that can't go there is answered as not moved, as [`Game::move_objects`] would: a card
/// chosen that can't enter the battlefield (an Aura with nothing to enchant, CR 303.4g) is
/// one of "the rest" ("If the Aura can't legally be attached to anything, you can't choose to
/// put it onto the battlefield; in this case, it would be put into your hand along with any
/// other cards that weren't put onto the battlefield this way", Genesis Ultimatum's ruling).
pub(crate) fn recorded(g: &mut Game, moves: &[MoveEv]) -> Option<Vec<Option<ObjectId>>> {
    g.zones.one_move.as_ref()?;
    let live: Vec<bool> = moves.iter().map(|m| can_go(g, m)).collect();
    let rec = g.zones.one_move.as_mut()?;
    let mut out = Vec::with_capacity(moves.len());
    for (m, live) in moves.iter().zip(live) {
        let new = live && !rec.moves.iter().any(|x| x.obj == m.obj);
        if new {
            rec.moves.push(m.clone());
        }
        out.push(new.then_some(m.obj));
    }
    Some(out)
}

/// Whether `m` can happen, as far as that's known before replacement effects apply to it.
fn can_go(g: &mut Game, m: &MoveEv) -> bool {
    g.is_live(m.obj)
        && !g.move_forbidden(m)
        && !(m.to == Zone::Battlefield && (g.cant_enter(m) || crate::attach::aura_cant_enter(g, m)))
}

/// Whether the moves made now are recorded ([`recorded`]).
pub(crate) fn recording(g: &Game) -> bool {
    g.zones.one_move.is_some()
}

/// Whether any of `objs`, which an instruction puts into a `zone` zone, got there
/// (`zones::any_in_zone`, for `Condition::PutThisWay`). While the moves are only recorded,
/// one that is to be put there has; [`run`] asks again once the cards have moved.
pub(crate) fn got_there(g: &mut Game, objs: &[ObjectId], zone: ZoneKind) -> bool {
    let there = crate::zones::any_in_zone(g, objs, zone);
    let Some(rec) = g.zones.one_move.as_mut() else {
        return there;
    };
    rec.asked = Some((objs.to_vec(), zone));
    there
        || rec
            .moves
            .iter()
            .any(|m| objs.contains(&m.obj) && m.to.kind() == Some(zone))
}

/// Whether the instruction being performed has already put `obj` somewhere, though it hasn't
/// moved yet: it isn't among the cards of its library that are rearranged there.
pub(crate) fn already_put(g: &Game, obj: ObjectId) -> bool {
    let rec = g.zones.one_move.as_ref();
    rec.is_some_and(|r| r.moves.iter().any(|m| m.obj == obj))
}

/// `zones::looked_then_exiled`, once the cards have moved.
pub(crate) fn looked_then_exiled(g: &mut Game, p: PlayerId, objs: &[ObjectId]) {
    match g.zones.one_move.as_mut() {
        Some(rec) => rec.looked.push((p, objs.to_vec())),
        None => crate::zones::looked_then_exiled(g, p, objs),
    }
}

/// Records the objects an [`Effect::Move`] puts onto the battlefield; false if moves aren't
/// recorded now.
pub(crate) fn note_entering(g: &mut Game, objs: &[ObjectId]) -> bool {
    match g.zones.one_move.as_mut() {
        Some(rec) => {
            rec.entering.extend_from_slice(objs);
            true
        }
        None => false,
    }
}

/// Between two moves that are two actions, one after the other (CR 608.2c), of a single
/// effect: what the first caused is checked for triggers before the second.
pub(crate) fn next_action(g: &mut Game) {
    if !recording(g) {
        g.sequential_step();
    }
}

/// Performs [`Effect::OneMove`]: the instructions in it choose the cards and where each
/// goes, then all of them move at the same time.
pub(crate) fn run(g: &mut Game, inner: &Effect, ctx: &mut Ctx) {
    let before = ctx.vars.clone();
    let outer = g.zones.one_move.replace(OneMove::default());
    g.exec(inner, ctx);
    let rec = std::mem::replace(&mut g.zones.one_move, outer).unwrap_or_default();
    if rec.moves.is_empty() {
        return;
    }
    let olds: Vec<ObjectId> = rec.moves.iter().map(|m| m.obj).collect();
    let mut moves = rec.moves;
    for m in &mut moves {
        // (Revealed cards become new objects if their library was shuffled, CR 701.20d.)
        m.obj = g.current(m.obj);
    }
    let (news, started) = g.move_objects_started(moves);
    let mut became: HashMap<ObjectId, Option<ObjectId>> = olds.iter().copied().zip(news).collect();
    // "If you put a card onto the battlefield this way" asks whether one got there; "if you
    // do", whether one started to move (CR 118.12).
    if let Some((objs, zone)) = rec.asked {
        if ctx.prev_happened && !ctx.only_started {
            let now: Vec<ObjectId> = objs
                .iter()
                .filter_map(|o| became.get(o).copied().unwrap_or(Some(*o)))
                .collect();
            let event = got_there(g, &now, zone);
            let began = objs
                .iter()
                .any(|o| olds.iter().position(|x| x == o).is_none_or(|i| started[i]));
            ctx.set_done(event, began);
        }
    }
    if !recording(g) {
        let mut entered = Vec::new();
        for o in &rec.entering {
            // A card put somewhere else instead didn't enter (CR 614.6).
            let new = became
                .get(o)
                .copied()
                .flatten()
                .filter(|n| g.obj(*n).zone == Zone::Battlefield);
            became.insert(*o, new);
            entered.extend(new);
        }
        g.link_to_creator(ctx, &entered);
    }
    let taken: Vec<Entity> = ctx.vars.get(&vars::DUG_TAKEN).cloned().unwrap_or_default();
    let follow = |v: &[Entity]| -> Vec<Entity> {
        v.iter()
            .filter_map(|e| match e.object().and_then(|o| became.get(&o)) {
                Some(new) => new.map(Entity::Object),
                None => Some(*e),
            })
            .collect()
    };
    // What the instructions noted about the cards ("it", "the cards put into your graveyard
    // this way") is about what they became. A dig keeps the cards it looked at as they
    // were: those still there are "among them" (`dig_steps.rs`).
    let steps: &[Effect] = match inner {
        Effect::Seq(v) => v,
        e => std::slice::from_ref(e),
    };
    let until = matches!(inner, Effect::RevealUntil { .. });
    let took = until
        || steps.iter().any(|e| {
            matches!(e, Effect::Dig { .. })
                || matches!(e, Effect::DigStep(s) if matches!(**s, DigStep::Take { .. }))
        });
    for (var, v) in ctx.vars.iter_mut() {
        if !until && [vars::DUG, vars::DUG_CHOSEN, vars::REVEALED].contains(var) {
            continue;
        }
        // (What's noted can look the same as before, the cards still being themselves when
        // it was: all the cards looked at, all of them lands put onto the battlefield.)
        let noted = took
            && [
                vars::IT,
                vars::DUG,
                vars::REVEALED,
                vars::DUG_FOUND,
                vars::DUG_TAKEN,
                crate::dig_steps::DUG_PLACED,
            ]
            .contains(var);
        if !noted && before.get(var) == Some(v) {
            continue;
        }
        let mut new = follow(v);
        if *var == vars::DUG_TAKEN {
            // A card that couldn't move isn't one of the rest.
            new.extend(
                v.iter()
                    .filter(|e| matches!(e.object().map(|o| became.get(&o)), Some(Some(None)))),
            );
        }
        *v = new;
    }
    let had = !ctx.prev_affected.is_empty();
    ctx.prev_affected = follow(&ctx.prev_affected);
    if had && ctx.prev_affected.is_empty() && !matches!(steps.last(), Some(Effect::DigStep(_))) {
        ctx.prev_happened = false;
    }
    // "For each card put into your graveyard this way".
    if steps
        .iter()
        .any(|e| matches!(e, Effect::DigStep(s) if matches!(**s, DigStep::Rest { .. })))
    {
        let unmoved = olds
            .iter()
            .filter(|o| became.get(o) == Some(&None) && !taken.contains(&Entity::Object(**o)))
            .count();
        if let Some(n) = ctx.nums.get_mut(&vars::DUG) {
            *n -= unmoved as i64;
        }
    }
    for (p, objs) in rec.looked {
        let new: Vec<ObjectId> = objs
            .iter()
            .filter_map(|o| became.get(o).copied().flatten())
            .collect();
        looked_then_exiled(g, p, &new);
    }
}

/// How the others are named after "and" when the verb isn't repeated.
const OTHERS: [&str; 5] = [
    "the rest",
    "the others",
    "the other",
    "all other cards",
    "all others",
];

/// How many times `text` puts some cards in one place "and the rest" in another with one
/// verb.
pub fn one_verb_splits(text: &str) -> usize {
    let text = text.to_lowercase();
    text.split(['.', '\n'])
        .map(|sentence| {
            sentence
                .match_indices(" and ")
                .filter(|(at, _)| {
                    let before = &sentence[..*at];
                    let after = &sentence[at + " and ".len()..];
                    ["put ", "puts ", "return ", "returns "]
                        .iter()
                        .any(|v| before.contains(v))
                        && OTHERS
                            .iter()
                            .find_map(|o| after.strip_prefix(o))
                            .is_some_and(names_a_place)
                })
                .count()
        })
        .sum()
}

/// Whether what follows "the rest" is where they go ("into your graveyard", " revealed this
/// way into your graveyard"), not something they do.
fn names_a_place(r: &str) -> bool {
    let r = [
        " of the revealed cards",
        " of the cards",
        " of those cards",
        " of them",
        " chosen cards",
        " cards",
        " revealed this way",
        " exiled this way",
    ]
    .iter()
    .fold(r, |r, p| r.strip_prefix(p).unwrap_or(r));
    [" into ", " onto ", " on ", " to ", " back "]
        .iter()
        .any(|p| r.starts_with(p))
}

/// `abilities`, read from `text`, with the two halves of its one-verb splits made one move.
pub fn join(abilities: Vec<Ability>, text: &str) -> Vec<Ability> {
    if one_verb_splits(text) == 0 {
        return abilities;
    }
    abilities
        .into_iter()
        .map(|a| map_kind(&a, join_json).unwrap_or(a))
        .collect()
}

/// `a` without its [`Effect::OneMove`]s: the instructions as the Oracle patterns read them
/// (for the renderer, which writes both wordings the same way).
pub fn unjoined(a: &Ability) -> Ability {
    if one_verb_splits(&a.text) == 0 {
        return a.clone();
    }
    map_kind(a, unjoin_json).unwrap_or_else(|| a.clone())
}

fn map_kind(a: &Ability, f: fn(J, &mut bool) -> J) -> Option<Ability> {
    let mut changed = false;
    let json = f(serde_json::to_value(&a.kind).ok()?, &mut changed);
    if !changed {
        return None;
    }
    let kind: AbilityKind = serde_json::from_value(json).ok()?;
    Some(AbilityDef::with_link(kind, &a.text, a.link))
}

/// The variant `v` of `Effect` as JSON, and its content.
fn variant<'a>(v: &'a J, name: &str) -> Option<&'a J> {
    v.as_object().filter(|m| m.len() == 1)?.get(name)
}

/// Whether `e` puts objects somewhere: one half of a split.
fn puts(e: &J) -> bool {
    variant(e, "Move").is_some()
        || variant(e, "DigStep")
            .is_some_and(|s| variant(s, "Take").is_some() || variant(s, "Rest").is_some())
}

/// Whether `e` is both halves in one instruction, each a zone change.
fn puts_both(e: &J) -> bool {
    let (parts, first) = if let Some(d) = variant(e, "Dig") {
        if d["take"] == serde_json::json!({ "Const": 0 }) {
            return false;
        }
        (d, "take_to")
    } else if let Some(d) = variant(e, "RevealUntil") {
        (d, "found_to")
    } else {
        return false;
    };
    let (a, b) = (&parts[first]["zone"], &parts["rest_to"]["zone"]);
    // (Exiled one at a time: "exile cards from the top of your library until ...".)
    a != "Library" && b != "Library" && !(a == "Exile" && b == "Exile")
}

fn one_move(e: J) -> J {
    serde_json::json!({ "OneMove": e })
}

fn join_json(v: J, changed: &mut bool) -> J {
    if puts_both(&v) {
        *changed = true;
        return one_move(v);
    }
    match v {
        J::Object(m) => {
            let seq = m.len() == 1 && m.get("Seq").is_some_and(|s| s.is_array());
            J::Object(
                m.into_iter()
                    .map(|(k, v)| match v {
                        J::Array(items) if seq => (k, J::Array(join_runs(items, changed))),
                        v => (k, join_json(v, changed)),
                    })
                    .collect(),
            )
        }
        J::Array(a) => J::Array(a.into_iter().map(|x| join_json(x, changed)).collect()),
        other => other,
    }
}

/// The instructions of a sequence, each run of two or more halves next to each other made
/// one move.
fn join_runs(items: Vec<J>, changed: &mut bool) -> Vec<J> {
    let mut out: Vec<J> = Vec::new();
    let mut run: Vec<J> = Vec::new();
    let mut flush = |run: &mut Vec<J>, out: &mut Vec<J>| match run.len() {
        0 | 1 => out.append(run),
        _ => {
            *changed = true;
            out.push(one_move(serde_json::json!({ "Seq": std::mem::take(run) })));
        }
    };
    let mut nested = false;
    for i in items {
        if puts(&i) {
            run.push(i);
        } else {
            flush(&mut run, &mut out);
            out.push(join_json(i, &mut nested));
        }
    }
    flush(&mut run, &mut out);
    *changed |= nested;
    out
}

fn unjoin_json(v: J, changed: &mut bool) -> J {
    if let Some(inner) = variant(&v, "OneMove") {
        *changed = true;
        return unjoin_json(inner.clone(), changed);
    }
    match v {
        J::Object(m) => J::Object(
            m.into_iter()
                .map(|(k, v)| (k, unjoin_json(v, changed)))
                .map(|(k, v)| match v {
                    // The halves go back among the instructions around them.
                    J::Array(items) if k == "Seq" => {
                        let flat = items
                            .into_iter()
                            .flat_map(|i| match variant(&i, "Seq") {
                                Some(J::Array(inner)) if inner.iter().all(puts) => inner.clone(),
                                _ => vec![i],
                            })
                            .collect();
                        (k, J::Array(flat))
                    }
                    v => (k, v),
                })
                .collect(),
        ),
        J::Array(a) => J::Array(a.into_iter().map(|x| unjoin_json(x, changed)).collect()),
        other => other,
    }
}

#[cfg(test)]
mod tests {
    use super::one_verb_splits;

    #[test]
    fn one_verb_or_two() {
        for (text, n) in [
            ("Put that card onto the battlefield and the rest into your graveyard.", 1),
            ("That player puts that card onto the battlefield and all other cards revealed this way into their graveyard.", 1),
            ("Put one of the chosen cards onto the battlefield, the other chosen cards into your hand, and the rest into your graveyard.", 1),
            ("Put that pile into your hand and the other into your graveyard.", 1),
            ("Put that card onto the battlefield and put all other cards revealed this way into your graveyard.", 0),
            ("Put that card into your hand. Put the rest into your graveyard.", 0),
            ("Put that card into your hand, then put the rest into your graveyard.", 0),
            ("Puts all permanent cards they revealed this way onto the battlefield, and puts the rest into their graveyard.", 0),
            ("Tap one of them and the other becomes a creature.", 0),
        ] {
            assert_eq!(one_verb_splits(text), n, "{text}");
        }
    }
}
