//! Helpers for the `vg4a_*` structure-coverage tests (item `verified-gap-4`): triggered
//! abilities that create tokens. A token is checked against a description written like the
//! Oracle text ("2/2 red Dragon creature with flying"), exactly: name, supertypes, card types,
//! subtypes, colors, power and toughness, keywords, the number of its other abilities, and
//! whether it's tapped or attacking. A predefined token's own ability (CR 111.10) is used
//! each time one is checked, in a copy of the game.

#![allow(dead_code)]

pub use super::structure_activated_2::act;
pub use super::structure_activated_6::entity_choices;
pub use super::vg3_common::*;
use mtg_engine::ability::AbilityKind;
use mtg_engine::decision::Agent;
pub use mtg_engine::decision::{Action, Answer, Decision, SpecialAction};
pub use mtg_engine::events::Event;
use mtg_engine::events::MoveCause;
pub use mtg_engine::keywords::KeywordKind as K;
pub use mtg_engine::mana::ManaType;
pub use mtg_engine::object::{CastMethod, Zone};
pub use mtg_engine::testing::*;
pub use mtg_engine::turn::Step;
pub use mtg_engine::types::{CardType, Color, Supertype};
use mtg_engine::*;
use std::collections::VecDeque;
use std::sync::{Arc, Mutex};

pub fn kw(t: &TestGame, id: ObjectId, k: K) -> bool {
    t.obj_now(id).has_keyword(k)
}

pub fn tapped(t: &TestGame, id: ObjectId) -> bool {
    t.obj_now(id).tapped
}

/// How many tokens `p` controls.
pub fn ntok(t: &TestGame, p: PlayerId) -> usize {
    all_tokens(t, p).len()
}

fn sorted<T: ToString>(it: impl IntoIterator<Item = T>) -> Vec<String> {
    let mut v: Vec<String> = it.into_iter().map(|x| x.to_string()).collect();
    v.sort();
    v.dedup();
    v
}

/// Asserts that `id` is a token controlled by `p` that is exactly what `spec` says. A spec is
/// written like Oracle text: "[tapped] [attacking] [legendary] [P/T] [colors] Subtypes types
/// [with keyword, keyword] [+N] [named Name]". No color word: colorless. `+N`: the token has
/// N abilities that aren't keywords. Not named: named for its subtypes (CR 111.4).
pub fn is_tok(t: &TestGame, p: PlayerId, id: ObjectId, spec: &str) {
    let (rest, name) = match spec.split_once(" named ") {
        Some((r, n)) => (r, Some(n.to_string())),
        None => (spec, None),
    };
    let (rest, others) = match rest.split_once(" +") {
        Some((r, n)) => (r, n.trim().parse::<usize>().expect("+N")),
        None => (rest, 0),
    };
    let (rest, kws) = match rest.split_once(" with ") {
        Some((r, k)) => (r, sorted(k.split(", ").map(|k| k.trim().to_string()))),
        None => (rest, vec![]),
    };
    let (mut pt, mut colors, mut types, mut subs) = (None, vec![], vec![], vec![]);
    let (mut tap, mut attacking, mut legendary) = (false, false, false);
    for w in rest.split_whitespace().map(|w| w.trim_matches(',')) {
        match w {
            "tapped" => tap = true,
            "attacking" => attacking = true,
            "legendary" => legendary = true,
            "and" | "colorless" | "" => {}
            "white" | "blue" | "black" | "red" | "green" => colors.push(w.to_string()),
            "creature" | "artifact" | "enchantment" | "land" => types.push(w.to_string()),
            _ if w.contains('/') => {
                let (a, b) = w.split_once('/').unwrap();
                pt = Some((a.parse::<i32>().unwrap(), b.parse::<i32>().unwrap()));
            }
            _ => {
                assert!(w.starts_with(char::is_uppercase), "{w:?} in {spec:?}");
                subs.push(w.to_string());
            }
        }
    }
    let name = name.unwrap_or_else(|| format!("{} Token", subs.join(" ")));
    let o = t.obj_now(id);
    assert!(o.is_token(), "{} is a token", o.chars.name);
    assert_eq!(o.zone, Zone::Battlefield, "{spec}: on the battlefield");
    assert_eq!(o.controller, p, "{spec}: its controller");
    assert_eq!(o.owner, p, "{spec}: its owner (CR 111.2)");
    assert_eq!(o.chars.name.as_str(), name, "{spec}: its name");
    assert_eq!(o.chars.is_creature().then(|| t.pt(id)), pt, "{spec}: P/T");
    let lower = |s: String| s.to_lowercase();
    assert_eq!(
        sorted(o.chars.colors.iter().map(|c| lower(format!("{c:?}")))),
        sorted(colors),
        "{spec}: its colors"
    );
    assert_eq!(
        sorted(o.chars.card_types.iter().map(|c| lower(format!("{c:?}")))),
        sorted(types),
        "{spec}: its card types"
    );
    assert_eq!(sorted(&o.chars.subtypes), sorted(subs), "{spec}: subtypes");
    assert_eq!(o.chars.is_legendary(), legendary, "{spec}: legendary");
    assert_eq!(
        sorted(o.chars.keywords().map(|k| lower(k.kind.name().to_string()))),
        kws,
        "{spec}: its keywords"
    );
    let n = o
        .chars
        .abilities
        .iter()
        // Keywords, and the abilities they stand for (with the keyword as their text).
        .filter(|a| !matches!(a.kind, AbilityKind::Keyword(_)))
        .filter(|a| {
            let text = a.text.to_lowercase();
            !kws.contains(&text) && text != "changeling (every creature type)"
        })
        .count();
    assert_eq!(n, others, "{spec}: its other abilities");
    assert_eq!(o.tapped, tap, "{spec}: tapped");
    assert_eq!(t.g.is_attacking(id), attacking, "{spec}: attacking");
}

/// A copy of the game to play on without changing `t`; its decisions are asked apart.
pub fn fork(t: &TestGame) -> TestGame {
    let n = t.g.players.len();
    let script = Arc::new(Mutex::new(Script {
        queues: vec![VecDeque::new(); n],
        asked: vec![],
        only: vec![],
        marks: Default::default(),
    }));
    let agents = (0..n)
        .map(|i| {
            Box::new(ScriptedAgent {
                player: PlayerId(i as u8),
                script: script.clone(),
            }) as Box<dyn Agent>
        })
        .collect();
    let mut g = t.g.clone();
    g.set_agents(agents);
    TestGame { g, script }
}

/// Uses the own ability of a predefined token (CR 111.10) in a copy of the game: when it can
/// be activated, what it costs exactly, and what it does. Does nothing for other tokens.
pub fn use_predefined(t: &TestGame, id: ObjectId) {
    let sub = t.obj_now(id).chars.subtypes.first().map(|s| s.to_string());
    // Its text, its mana cost, whether it has {T} in its cost, "activate only as a sorcery".
    let (text, cost, taps, sorcery) = match sub.as_deref() {
        Some("Treasure") => ("add one mana of any color", 0, true, false),
        Some("Gold") => ("add one mana of any color", 0, false, false),
        Some("Food") => ("gain 3 life", 2, true, false),
        Some("Clue") => ("draw a card", 2, false, false),
        Some("Blood") => ("draw a card", 1, true, false),
        Some("Map") => ("explores", 1, true, true),
        Some("Junk") => ("exile the top card", 0, true, true),
        Some("Mutagen") => ("put a +1/+1 counter", 1, true, true),
        Some("Lander") => ("search your library", 2, true, false),
        Some("Powerstone") => ("add {c}", 0, true, false),
        _ => return,
    };
    let mut f = fork(t);
    let f = &mut f;
    let p = f.obj_now(id).controller;
    let other = PlayerId((p.0 + 1) % f.g.players.len() as u8);
    f.resolve_all();
    assert!(f.on_battlefield(id), "the token is still there");
    // Only the lands added here can pay.
    for o in f.g.battlefield.clone() {
        f.g.objects[o.0 as usize].tapped = true;
    }
    f.g.player_mut(p).mana_pool.empty();
    f.set_step(p, Step::PrecombatMain);
    let mine = f.battlefield(p, "Grizzly Bears");
    let theirs = f.battlefield(other, "Grizzly Bears");
    let rock = f.battlefield(p, "Sol Ring");
    f.g.tap(rock);
    let top = f.library_top(p, "Memnite");
    let forest = f.library_top(p, "Forest");
    let plains = f.library_top(p, "Plains");
    let desert = f.library_top(p, "Desert");
    let their_basic = f.library_top(other, "Forest");
    if text != "search your library" {
        for x in [forest, plains, desert] {
            f.g.move_object(x, Zone::Exile, MoveCause::Effect, None);
        }
    }
    let fodder = f.hand(p, "Grizzly Bears");
    let targets: &[Entity] = match text {
        "explores" => &[obj(mine)],
        "put a +1/+1 counter" => &[obj(theirs)],
        _ => &[],
    };
    let refused = |f: &mut TestGame, why: &str| {
        assert!(act(f, p, id, text, targets).is_err(), "{why}");
        f.clear_answers();
    };
    if cost > 0 {
        f.lands(p, "Wastes", cost - 1);
        f.g.objects[id.0 as usize].tapped = false;
        refused(f, "for less mana");
        f.lands(p, "Wastes", 1);
    }
    f.g.objects[id.0 as usize].tapped = true;
    if taps {
        refused(f, "tapped");
        f.g.objects[id.0 as usize].tapped = false;
    }
    if sorcery {
        f.set_step(other, Step::PrecombatMain);
        refused(f, "only as a sorcery");
        f.set_step(p, Step::PrecombatMain);
    }
    let others = |f: &TestGame| -> Vec<(i32, usize, usize, usize)> {
        (0..f.g.players.len() as u8)
            .map(PlayerId)
            .filter(|q| *q != p)
            .map(|q| {
                let mana = f.g.player(q).mana_pool.total();
                (f.life(q), f.hand_size(q), f.library_size(q), mana)
            })
            .collect()
    };
    let before = others(f);
    let life = f.life(p);
    let (hand, library) = (f.hand_size(p), f.library_size(p));
    // The options for a color are in WUBRG order: blue.
    f.answer(p, DecisionKind::Option, Answer::Index(1));
    f.answer_choose(
        p,
        &[obj(if text == "draw a card" {
            fodder
        } else {
            forest
        })],
    );
    act(f, p, id, text, targets).expect("the token's own ability");
    if text.starts_with("add") {
        assert_eq!(f.stack_len(), 0, "a mana ability");
        let ty = if taps && text == "add {c}" {
            ManaType::C
        } else {
            ManaType::U
        };
        assert_eq!(pool(f, p, ty), 1, "one mana");
        assert_eq!(f.g.player(p).mana_pool.total(), 1, "one mana");
        if ty == ManaType::C {
            assert!(tapped(f, id), "tapped, not sacrificed");
            f.g.player_mut(p).mana_pool.add_type(ManaType::G, 1);
            assert!(f.cast(p, fodder).try_go().is_err(), "a nonartifact spell");
            let splitter = f.hand(p, "Bonesplitter");
            f.g.player_mut(p).mana_pool.empty();
            f.g.objects[id.0 as usize].tapped = false;
            act(f, p, id, text, targets).expect("again");
            assert!(f.cast(p, splitter).try_go().is_ok(), "an artifact spell");
            return;
        }
    }
    assert!(!f.on_battlefield(id), "it's sacrificed");
    f.resolve_all();
    assert_eq!(others(f), before, "only its controller");
    only_asked(f, p);
    match text {
        "gain 3 life" => assert_eq!(f.life(p), life + 3),
        "draw a card" => {
            let blood = f.zone(fodder) == Zone::Graveyard(p);
            assert_eq!(blood, sub.as_deref() == Some("Blood"), "discard a card");
            assert_eq!(f.hand_size(p), hand + usize::from(!blood));
            assert_eq!(f.library_size(p), library - 1);
        }
        "explores" => {
            offered_targets_of(f, p, &[obj(mine)], &[obj(theirs), obj(rock)]);
            assert_eq!(f.counters(mine, "+1/+1"), 1, "it explored");
        }
        "put a +1/+1 counter" => {
            offered_targets_of(f, p, &[obj(mine), obj(theirs)], &[obj(rock)]);
            assert_eq!(f.counters(theirs, "+1/+1"), 1);
        }
        "search your library" => {
            let no = [desert, top, their_basic].map(obj);
            offered_choice(f, &[obj(forest), obj(plains)], &no);
            assert_eq!(choice_bounds(f), (0, 1), "a basic land card");
            assert!(f.on_battlefield(forest) && tapped(f, forest));
            assert!(!f.obj_now(forest).face_down && f.obj_now(forest).controller == p);
            assert_eq!(f.library_size(p), library - 1, "one card");
            assert!(shuffled(f, p), "then shuffle");
        }
        "exile the top card" => {
            assert_eq!(f.zone(top), Zone::Exile);
            assert!(!f.obj_now(top).face_down, "face up");
            assert_eq!(f.library_size(p), library - 1, "one card");
            assert!(castable(f, p, top, CastMethod::Normal), "this turn");
            assert_eq!(last_offered(f), vec![obj(top)], "there's no choice");
            f.set_step(other, Step::PrecombatMain);
            assert!(!castable(f, other, top, CastMethod::Normal), "only you");
            f.advance_to(other, Step::Upkeep);
            f.set_step(p, Step::PrecombatMain);
            assert!(!castable(f, p, top, CastMethod::Normal), "only this turn");
        }
        _ => {}
    }
}

/// Asserts that `p` controls exactly `n` tokens, each exactly like `spec`, and that no other
/// player controls a token; returns them.
pub fn made(t: &TestGame, p: PlayerId, n: usize, spec: &str) -> Vec<ObjectId> {
    for q in 0..t.g.players.len() {
        let q = PlayerId(q as u8);
        assert!(q == p || ntok(t, q) == 0, "{q:?} controls no token");
    }
    made_by(t, p, n, spec)
}

/// Asserts that `p` controls exactly `n` tokens, each exactly like `spec`, whatever the other
/// players control; returns them.
pub fn made_by(t: &TestGame, p: PlayerId, n: usize, spec: &str) -> Vec<ObjectId> {
    let ts = made_unused(t, p, n, spec);
    if let Some(id) = ts.first() {
        use_predefined(t, *id);
    }
    ts
}

pub fn made1(t: &TestGame, p: PlayerId, spec: &str) -> ObjectId {
    made(t, p, 1, spec)[0]
}

/// As [`made`], for tokens whose own ability the case uses itself, because it doesn't cost or
/// do here what it normally does.
pub fn made_unused(t: &TestGame, p: PlayerId, n: usize, spec: &str) -> Vec<ObjectId> {
    let ts = all_tokens(t, p);
    assert_eq!(ts.len(), n, "{p:?}'s tokens ({spec})");
    for id in &ts {
        is_tok(t, p, *id, spec);
    }
    ts
}

/// Asserts that no player controls a token.
pub fn no_tokens(t: &TestGame, why: &str) {
    for p in 0..t.g.players.len() {
        assert_eq!(ntok(t, PlayerId(p as u8)), 0, "{why}");
    }
}

/// Moves to `step` of `p`'s turn and resolves what triggers there.
pub fn at(t: &mut TestGame, p: PlayerId, step: Step) {
    t.advance_to(p, step);
    t.resolve_all();
}

/// How many tokens were created this turn.
pub fn created(t: &TestGame) -> usize {
    let created = |e: &&Event| matches!(e, Event::TokenCreated { .. });
    t.g.turn_events.iter().filter(created).count()
}

/// How many tokens there are.
pub fn all_ntok(t: &TestGame) -> usize {
    (0..t.g.players.len() as u8)
        .map(|p| ntok(t, PlayerId(p)))
        .sum()
}

/// Moves to `step` of `p`'s turn: nothing triggers there (CR 603.4: an intervening "if" that's
/// false).
pub fn quiet_at(t: &mut TestGame, p: PlayerId, step: Step, why: &str) {
    t.advance_to(p, step);
    t.settle();
    assert_eq!(t.stack_len(), 0, "{why}");
}

/// Moves to P0's end step: nothing triggers there.
pub fn quiet_end(t: &mut TestGame, why: &str) {
    to_p0_main2(t);
    quiet_at(t, P0, Step::End, why);
}

/// Moves to P0's end step and resolves what triggers there. Nothing creates a token from now
/// on before it (in P0's upkeep, main phases or combat).
pub fn p0_end(t: &mut TestGame) {
    to_p0_main2(t);
    t.advance_to(P0, Step::End);
    t.resolve_all();
}

/// Moves to P0's postcombat main phase, before P0's next end step; nothing creates a token or
/// is left on the stack on the way.
fn to_p0_main2(t: &mut TestGame) {
    let n = all_ntok(t);
    let turn = &t.g.turn;
    let in_turn = turn.active == P0 && turn.step < Step::End;
    if !in_turn || turn.step < Step::PrecombatMain {
        t.advance_to(P0, Step::PrecombatMain);
        t.settle();
    }
    let main = Step::PostcombatMain;
    if t.g.turn.step < main {
        t.advance_to(P0, main);
        t.settle();
    }
    assert_eq!(
        (all_ntok(t), t.stack_len()),
        (n, 0),
        "not before the end step"
    );
}

/// Puts `name` onto P0's battlefield, has another creature P0 controls die (which triggers
/// nothing) and then `name` (destroyed), resolving its triggers. Answers for its dies trigger
/// must be queued first.
pub fn dies(t: &mut TestGame, name: &str) -> ObjectId {
    let c = t.battlefield(P0, name);
    let other = t.battlefield(P0, "Grizzly Bears");
    t.g.destroy(other, None);
    t.settle();
    assert_eq!(t.stack_len(), 0, "another creature died");
    kill(t, c);
    c
}

/// Another permanent, `name` (of the same type as the card under test), enters under P0's
/// control: nothing triggers.
pub fn another_enters(t: &mut TestGame, name: &str) {
    let c = doesnt_trigger(t, name, "another permanent entered");
    t.g.recompute();
    let cur = t.g.current(c);
    t.g.move_object(cur, Zone::Exile, MoveCause::Effect, None);
}

/// Puts `name` onto P0's battlefield; no ability triggers.
pub fn doesnt_trigger(t: &mut TestGame, name: &str, why: &str) -> ObjectId {
    let c = t.enter(P0, name);
    t.settle();
    assert_eq!(t.stack_len(), 0, "{why}");
    c
}

/// Asserts that the Role `r`, the only one created this turn, is attached to the creature
/// `on`. "Enchant creature": it's put into the graveyard once `on` isn't a creature.
pub fn role_on(t: &TestGame, r: ObjectId, on: ObjectId) {
    assert_eq!(created(t), 1, "one Role");
    assert_eq!(t.obj(r).attached_to, Some(obj(on)));
    let mut f = fork(t);
    let stars = f.battlefield(P0, "One with the Stars");
    assert!(f.g.attach(stars, obj(on)));
    f.g.recompute();
    f.settle();
    assert!(f.on_battlefield(on) && !f.obj_now(on).chars.is_creature());
    assert!(!f.on_battlefield(r), "enchant creature");
}

/// P0's precombat main phase of its next turn (from P0's own turn), its triggers resolved.
pub fn my_next_main(t: &mut TestGame) {
    t.advance_to(P1, Step::Upkeep);
    at(t, P0, Step::PrecombatMain);
}

/// Puts `name` onto P0's battlefield during P1's turn and moves on to P0's next precombat
/// main phase: it (and everything before it) entered in an earlier turn.
pub fn old_perm(t: &mut TestGame, name: &str) -> ObjectId {
    t.advance_to(P1, Step::PrecombatMain);
    let id = t.battlefield(P0, name);
    at(t, P0, Step::PrecombatMain);
    id
}

pub fn bounce(t: &mut TestGame, id: ObjectId) {
    let cur = t.g.current(id);
    let owner = t.obj_now(id).owner;
    t.g.move_object(cur, Zone::Hand(owner), MoveCause::Effect, None);
    t.resolve_all();
}

pub fn exile_it(t: &mut TestGame, id: ObjectId) {
    let cur = t.g.current(id);
    t.g.move_object(cur, Zone::Exile, MoveCause::Effect, None);
}

pub fn modes(t: &mut TestGame, m: &[usize]) {
    t.answer(P0, DecisionKind::Modes, Answer::Indices(m.to_vec()));
}

/// The modes P0 could choose at the last mode choice, with its (min, max).
pub fn last_modes(t: &TestGame) -> (Vec<usize>, u32, u32) {
    t.asked()
        .into_iter()
        .rev()
        .find_map(|(_, d)| match d {
            Decision::ChooseModes {
                available,
                min,
                max,
                ..
            } => Some((available, min, max)),
            _ => None,
        })
        .expect("no mode was asked")
}

pub fn modes_asked(t: &TestGame) -> usize {
    t.asked()
        .iter()
        .filter(|(_, d)| matches!(d, Decision::ChooseModes { .. }))
        .count()
}

/// Asserts that no other player than `p` has made a choice, apart from attacks and blocks.
pub fn only_asked(t: &TestGame, p: PlayerId) {
    for (q, d) in t.offered() {
        let choice = matches!(
            d,
            Decision::YesNo { .. }
                | Decision::ChooseModes { .. }
                | Decision::ChooseTargets { .. }
                | Decision::ChooseEntities { .. }
                | Decision::ChooseOption { .. }
                | Decision::ChooseX { .. }
                | Decision::ChooseNumber { .. }
                | Decision::Scry { .. }
                | Decision::Surveil { .. }
        );
        assert!(q == p || !choice, "{q:?} was asked: {d:?}");
    }
}

/// How many yes/no questions `p` was asked.
pub fn yes_asked(t: &TestGame, p: PlayerId) -> usize {
    t.asked()
        .iter()
        .filter(|(q, d)| *q == p && matches!(d, Decision::YesNo { .. }))
        .count()
}

/// Asserts that P0's last target choice was of exactly one target, and offered all of `yes`
/// and none of `no`.
pub fn offered_targets(t: &TestGame, yes: &[Entity], no: &[Entity]) {
    offered_targets_of(t, P0, yes, no);
}

pub fn offered_targets_of(t: &TestGame, p: PlayerId, yes: &[Entity], no: &[Entity]) {
    assert_eq!(target_bounds(t), (1, 1), "one target");
    let c = target_choices(t, p).pop().expect("a target choice");
    among(t, &c, yes, no);
}

/// As [`offered_targets`], for a choice of `min` to `max` targets.
pub fn offered_up_to(t: &TestGame, (min, max): (u32, u32), yes: &[Entity], no: &[Entity]) {
    assert_eq!(target_bounds(t), (min, max));
    let c = target_choices(t, P0).pop().expect("a target choice");
    among(t, &c, yes, no);
}

/// The last "choose among" decision's (min, max).
pub fn choice_bounds(t: &TestGame) -> (u32, u32) {
    t.asked()
        .into_iter()
        .rev()
        .find_map(|(_, d)| match d {
            Decision::ChooseEntities { min, max, .. } => Some((min, max)),
            _ => None,
        })
        .expect("no choice")
}

/// Asserts that the last "choose among" decision offered all of `yes` and none of `no`.
pub fn offered_choice(t: &TestGame, yes: &[Entity], no: &[Entity]) {
    among(t, &last_offered(t), yes, no);
}

fn among(t: &TestGame, c: &[Entity], yes: &[Entity], no: &[Entity]) {
    let name = |e: &Entity| match e {
        Entity::Object(o) => t.obj_now(*o).chars.name.to_string(),
        e => format!("{e:?}"),
    };
    for y in yes {
        assert!(c.contains(y), "{} is offered", name(y));
    }
    for n in no {
        assert!(!c.contains(n), "{} isn't offered", name(n));
    }
}

/// The last target choice's (min, max).
pub fn target_bounds(t: &TestGame) -> (u32, u32) {
    t.asked()
        .into_iter()
        .rev()
        .find_map(|(_, d)| match d {
            Decision::ChooseTargets { min, max, .. } => Some((min, max)),
            _ => None,
        })
        .expect("no target choice")
}

/// The zone `id` went to from the battlefield this turn.
pub fn left_to(t: &TestGame, id: ObjectId) -> Option<Zone> {
    t.g.turn_events.iter().find_map(|e| match e {
        Event::ZoneChange { old, from, to, .. } if *old == id && *from == Zone::Battlefield => {
            Some(*to)
        }
        _ => None,
    })
}

/// Whether `p` could cast `card` now with `method`.
pub fn castable(t: &mut TestGame, p: PlayerId, card: ObjectId, method: CastMethod) -> bool {
    t.g.turn.priority = Some(p);
    let card = t.g.current(card);
    t.g.legal_actions(p)
        .iter()
        .any(|a| matches!(a, Action::Cast { card: c, method: m } if *c == card && *m == method))
}

/// Takes a special action for P0 and resolves what it triggers.
pub fn special(t: &mut TestGame, a: SpecialAction) {
    t.g.turn.priority = Some(P0);
    t.g.perform_action(P0, Action::Special(a))
        .expect("the special action");
    t.g.flush_events();
    t.resolve_all();
}

/// Casts `name` face down for {3}, resolves it, checks nothing was created, and turns it face
/// up, paying with `up` (basic lands); resolves the triggers. Returns the permanent.
pub fn face_down_then_up(t: &mut TestGame, name: &str, k: K, up: &[&str]) -> ObjectId {
    t.lands(P0, "Wastes", 3);
    let c = t.hand(P0, name);
    t.cast(P0, c).method(CastMethod::FaceDown(k)).go();
    t.resolve_all();
    let id = t.g.current(c);
    assert!(t.obj_now(id).face_down && t.on_battlefield(id));
    no_tokens(t, "it entered face down");
    let lands: Vec<ObjectId> = up.iter().map(|l| t.battlefield(P0, l)).collect();
    special(t, SpecialAction::TurnFaceUp { obj: id });
    assert!(!t.obj_now(id).face_down && t.on_battlefield(id));
    assert!(lands.iter().all(|l| tapped(t, *l)), "the cost was paid");
    // Another creature entering face down and being turned face up triggers nothing.
    let n = all_ntok(t);
    let other = t.hand(P0, "Battering Craghorn");
    t.lands(P0, "Mountain", 6);
    t.cast(P0, other)
        .method(CastMethod::FaceDown(K::Morph))
        .go();
    t.resolve_all();
    let other = t.g.current(other);
    assert!(t.obj_now(other).face_down);
    special(t, SpecialAction::TurnFaceUp { obj: other });
    assert!(!t.obj_now(other).face_down);
    assert_eq!(all_ntok(t), n, "another creature turned face up");
    id
}

/// Casts `name` with X = `x` (paid with `x` extra Wastes) and resolves the stack.
pub fn cast_x(t: &mut TestGame, name: &str, x: i64) {
    let c = pay(t, P0, name);
    t.lands(P0, "Wastes", x as usize);
    t.cast(P0, c).x(x).go();
    t.resolve_all();
}

fn pool(t: &TestGame, p: PlayerId, ty: ManaType) -> usize {
    t.g.player(p).mana_pool.count(ty) as usize
}

/// Uses a Food's ability (paid with `n` Wastes): its controller gains 3 life.
pub fn food_for(t: &mut TestGame, id: ObjectId, n: usize) {
    let p = t.obj_now(id).controller;
    let ls = t.lands(p, "Wastes", n);
    let lives = |t: &TestGame| -> Vec<i32> {
        let players = 0..t.g.players.len() as u8;
        players.map(|q| t.life(PlayerId(q))).collect()
    };
    let before = lives(t);
    act(t, p, id, "gain 3 life", &[]).expect("the Food's ability");
    t.resolve_all();
    let gained: Vec<i32> = lives(t).iter().zip(before).map(|(a, b)| a - b).collect();
    let you = |q: usize| if q == p.0 as usize { 3 } else { 0 };
    assert_eq!(gained, (0..gained.len()).map(you).collect::<Vec<_>>());
    assert!(!t.on_battlefield(id), "the Food is sacrificed");
    assert!(ls.iter().all(|l| tapped(t, *l)), "{n} mana was paid");
}

pub fn food(t: &mut TestGame, id: ObjectId) {
    food_for(t, id, 2);
}

/// Uses a Treasure (untapping it first): one mana of a chosen color.
pub fn treasure(t: &mut TestGame, id: ObjectId) {
    let p = t.obj_now(id).controller;
    t.g.objects[id.0 as usize].tapped = false;
    // The options are the colors in WUBRG order: blue.
    t.answer(p, DecisionKind::Option, Answer::Index(1));
    act(t, p, id, "add one mana of any color", &[]).expect("the Treasure's ability");
    assert_eq!(pool(t, p, ManaType::U), 1, "the Treasure adds {{U}}");
    assert!(!t.on_battlefield(id), "the Treasure is sacrificed");
    t.g.player_mut(p).mana_pool.empty();
}

/// Uses a Powerstone (untapping it first): {C} that pays for an artifact spell but not for
/// a nonartifact one.
pub fn powerstone(t: &mut TestGame, id: ObjectId) {
    t.g.objects[id.0 as usize].tapped = false;
    let bears = t.hand(P0, "Grizzly Bears");
    let bonesplitter = t.hand(P0, "Bonesplitter");
    assert_eq!(t.g.player(P0).mana_pool.total(), 0);
    act(t, P0, id, "add {c}", &[]).expect("the Powerstone's ability");
    assert!(tapped(t, id), "tapped, not sacrificed");
    assert_eq!(pool(t, P0, ManaType::C), 1, "the Powerstone adds {{C}}");
    t.g.player_mut(P0).mana_pool.add_type(ManaType::G, 1);
    t.g.turn.priority = Some(P0);
    assert!(
        t.cast(P0, bears).try_go().is_err(),
        "not for a nonartifact spell"
    );
    assert_eq!(t.g.player(P0).mana_pool.total(), 2, "nothing was spent");
    t.cast(P0, bonesplitter).go();
    t.resolve_all();
    assert!(t.on_battlefield(bonesplitter), "for an artifact spell");
    t.g.player_mut(P0).mana_pool.empty();
}

/// Uses a Lander: a basic land card (not another land) from the library enters tapped.
pub fn lander(t: &mut TestGame, id: ObjectId) {
    let p = t.obj_now(id).controller;
    t.lands(p, "Wastes", 2);
    let desert = t.library_top(p, "Desert");
    let forest = t.library_top(p, "Forest");
    t.library_top(p, "Grizzly Bears");
    t.answer_choose(p, &[obj(forest)]);
    act(t, p, id, "search your library", &[]).expect("the Lander's ability");
    t.resolve_all();
    offered_choice(t, &[obj(forest)], &[obj(desert)]);
    assert!(t.on_battlefield(forest) && tapped(t, forest));
    assert!(!t.on_battlefield(id), "the Lander is sacrificed");
    assert!(shuffled(t, p), "then shuffle");
}

/// Uses a Junk token: the top card of the library is exiled and may be played this turn only.
pub fn junk(t: &mut TestGame, id: ObjectId) {
    let a = t.library_top(P0, "Memnite");
    act(t, P0, id, "exile the top card", &[]).expect("the Junk's ability");
    t.resolve_all();
    assert!(!t.on_battlefield(id), "the Junk is sacrificed");
    assert_eq!(t.zone(a), Zone::Exile);
    assert!(castable(t, P0, a, CastMethod::Normal), "this turn");
    my_next_main(t);
    assert!(!castable(t, P0, a, CastMethod::Normal), "only this turn");
}

/// Uses a Blood token: {1}, discard a card: draw a card.
pub fn blood(t: &mut TestGame, id: ObjectId) {
    t.lands(P0, "Wastes", 1);
    let c = t.hand(P0, "Grizzly Bears");
    let (h, l) = (t.hand_size(P0), t.library_size(P0));
    t.answer_choose(P0, &[obj(c)]);
    act(t, P0, id, "draw a card", &[]).expect("the Blood's ability");
    t.resolve_all();
    t.clear_answers();
    assert!(!t.on_battlefield(id), "the Blood is sacrificed");
    assert_eq!(t.zone(c), Zone::Graveyard(P0), "discarded");
    assert_eq!((t.hand_size(P0), t.library_size(P0)), (h, l - 1), "drew");
}

/// P0 attacks P1 with `a`, which `b` tries to block; whether the block was legal (it
/// happened). Runs to the end of combat.
pub fn blocks(t: &mut TestGame, a: ObjectId, b: ObjectId) -> bool {
    let life = t.life(P1);
    t.attack(&[(a, pl(P1))], &[(b, a)]);
    t.resolve_all();
    t.clear_answers();
    t.life(P1) == life
}

/// Equips `to` with `e` (paying `cost`, all generic, with Wastes).
pub fn equip(t: &mut TestGame, e: ObjectId, cost: usize, to: ObjectId) {
    let ls = t.lands(P0, "Wastes", cost);
    act(t, P0, e, "equip", &[obj(to)]).expect("equip");
    t.resolve_all();
    assert_eq!(t.obj(e).attached_to, Some(obj(to)), "equipped");
    assert!(ls.iter().all(|l| tapped(t, *l)), "{cost} mana was paid");
    let mut f = fork(t);
    let other = f.battlefield(P0, "Kraken Hatchling");
    f.g.recompute();
    assert_eq!(f.pt(other), (0, 4), "only the equipped creature");
    assert_eq!(f.obj_now(other).chars.keywords().count(), 0);
}

/// Whether P0's `a` attacks P1 on P0's next turn (from any turn) and `b` can't block it.
pub fn attack_next_turn(t: &mut TestGame, a: ObjectId, b: ObjectId) -> bool {
    my_next_main(t);
    let was = t.life(P1);
    let blocked = blocks(t, a, b);
    assert!(tapped(t, a) || !t.on_battlefield(a), "it attacked");
    assert_eq!(blocked, t.life(P1) == was);
    blocked
}
