//! Helpers for the `vg4a_*` structure-coverage tests (item `verified-gap-4`): triggered
//! abilities that create tokens. A token is checked against a description written like the
//! Oracle text ("2/2 red Dragon creature with flying"), exactly: name, supertypes, card types,
//! subtypes, colors, power and toughness, keywords, the number of its other abilities, and
//! whether it's tapped. The predefined tokens' own abilities are used by one helper each.

#![allow(dead_code)]

pub use super::structure_activated_2::act;
pub use super::structure_activated_6::entity_choices;
pub use super::vg3_common::*;
use mtg_engine::ability::AbilityKind;
pub use mtg_engine::decision::{Action, Answer, Decision, SpecialAction};
use mtg_engine::events::{Event, MoveCause};
pub use mtg_engine::keywords::KeywordKind as K;
pub use mtg_engine::mana::ManaType;
pub use mtg_engine::object::{CastMethod, Zone};
pub use mtg_engine::testing::*;
pub use mtg_engine::turn::Step;
pub use mtg_engine::types::{CardType, Color, Supertype};
use mtg_engine::*;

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
/// written like Oracle text: "[tapped] [legendary] [P/T] [colors] Subtypes types [with
/// keyword, keyword] [+N] [named Name]". No color word: colorless. `+N`: the token has N
/// abilities that aren't keywords. Not named: named for its subtypes (CR 111.4).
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
    let (mut tap, mut legendary) = (false, false);
    for w in rest.split_whitespace().map(|w| w.trim_matches(',')) {
        match w {
            "tapped" => tap = true,
            "legendary" => legendary = true,
            "and" | "" => {}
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
}

/// Asserts that `p` controls exactly `n` tokens, each exactly like `spec`; returns them.
pub fn made(t: &TestGame, p: PlayerId, n: usize, spec: &str) -> Vec<ObjectId> {
    let ts = all_tokens(t, p);
    assert_eq!(ts.len(), n, "{p:?}'s tokens ({spec})");
    for id in &ts {
        is_tok(t, p, *id, spec);
    }
    ts
}

pub fn made1(t: &TestGame, p: PlayerId, spec: &str) -> ObjectId {
    made(t, p, 1, spec)[0]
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

/// How many yes/no questions `p` was asked.
pub fn yes_asked(t: &TestGame, p: PlayerId) -> usize {
    t.asked()
        .iter()
        .filter(|(q, d)| *q == p && matches!(d, Decision::YesNo { .. }))
        .count()
}

/// Asserts that P0's last target choice offered all of `yes` and none of `no`.
pub fn offered_targets(t: &TestGame, yes: &[Entity], no: &[Entity]) {
    let c = target_choices(t, P0).pop().expect("a target choice");
    among(t, &c, yes, no);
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
    let before = t.life(p);
    act(t, p, id, "gain 3 life", &[]).expect("the Food's ability");
    t.resolve_all();
    assert_eq!(t.life(p), before + 3, "the Food gains 3 life");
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
