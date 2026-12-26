//! Structure-coverage tests (item `verified-gap-5`): modal spells one of whose modes
//! returns a permanent, a spell or a card in a graveyard ("choose one", "choose one or
//! both", the Confluences), each alone keeping a round-trip card from being verified.
//! Every mode of every card is played out: the exact set of legal targets offered (with
//! how many may be chosen), where the objects went (an object goes to its owner's zone and
//! is a new object, CR 400.3, 400.7), and the riders. Also holds the helpers shared by the
//! `vg5_return_*.rs` files.

#![allow(dead_code)]

use super::vg5_common::*;
use mtg_engine::card::card;
use mtg_engine::decision::{Answer, Decision};
use mtg_engine::events::MoveCause;
use mtg_engine::keywords::KeywordKind;
use mtg_engine::object::Zone;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::types::{CardType, Color};
use mtg_engine::*;

/// Puts `name`, owned by `owner`, onto the battlefield under `p`'s control.
pub fn lent(t: &mut TestGame, owner: PlayerId, name: &str, p: PlayerId) -> ObjectId {
    let id = t.battlefield(owner, name);
    let o = &mut t.g.objects[id.0 as usize];
    o.base_controller = p;
    o.controller = p;
    t.g.recompute();
    id
}

/// Puts `names` on top of `p`'s library, the first one on top; returns them in that order.
pub fn stack_library(t: &mut TestGame, p: PlayerId, names: &[&str]) -> Vec<ObjectId> {
    let mut ids: Vec<ObjectId> = names.iter().rev().map(|n| t.library_top(p, n)).collect();
    ids.reverse();
    ids
}

/// Asserts that each of `ids` is now in `z`, as a new object (CR 400.7).
pub fn went(t: &TestGame, ids: &[ObjectId], z: Zone) {
    for id in ids {
        let name = &t.obj_now(*id).chars.name;
        assert_eq!(t.zone(*id), z, "where {name} went");
        assert!(!t.g.is_live(*id), "{name} is a new object");
    }
}

/// Asserts that none of `ids` has changed zones.
pub fn unmoved(t: &TestGame, ids: &[ObjectId]) {
    for id in ids {
        let o = t.obj_now(*id);
        assert!(
            t.g.is_live(*id),
            "{} hasn't moved (it's in {:?})",
            o.chars.name,
            o.zone
        );
    }
}

/// Asserts that `id` (followed through its zone changes) is on the battlefield as a new
/// object that `p` controls, and whether it's tapped; returns the permanent.
pub fn entered(t: &TestGame, id: ObjectId, p: PlayerId, is_tapped: bool) -> ObjectId {
    went(t, &[id], Zone::Battlefield);
    let o = t.obj_now(id);
    assert_eq!(o.controller, p, "{}'s controller", o.chars.name);
    assert_eq!(o.tapped, is_tapped, "whether {} is tapped", o.chars.name);
    t.g.current(id)
}

pub fn ents(ids: &[ObjectId]) -> Vec<Entity> {
    ids.iter().map(|i| obj(*i)).collect()
}

/// Asserts that two lists of entities hold the same entities.
pub fn same(got: &[Entity], want: &[Entity], what: &str) {
    let key = |e: &Entity| format!("{e:?}");
    let (mut g, mut w) = (got.to_vec(), want.to_vec());
    g.sort_by_key(key);
    w.sort_by_key(key);
    assert_eq!(g, w, "{what}");
}

/// Every target choice asked of P0 so far: the candidates, and the least and most to
/// choose.
pub fn asked_targets(t: &TestGame) -> Vec<(Vec<Entity>, u32, u32)> {
    t.offered()
        .into_iter()
        .filter_map(|(q, d)| match d {
            Decision::ChooseTargets {
                candidates,
                min,
                max,
                ..
            } if q == P0 => Some((candidates, min, max)),
            _ => None,
        })
        .collect()
}

/// Asserts that P0's `back`th target choice from the end (0 is the last one) offered
/// exactly `want`, of which `min` to `max` could be chosen.
pub fn legal_from_end(t: &TestGame, back: usize, want: &[Entity], (min, max): (u32, u32)) {
    let s = asked_targets(t);
    assert!(s.len() > back, "no target choice {back} from the end");
    let (c, lo, hi) = &s[s.len() - 1 - back];
    same(c, want, "the legal targets");
    assert_eq!((*lo, *hi), (min, max), "how many targets");
}

/// Asserts that P0's last target choice offered exactly the objects `want`, one to be
/// chosen.
pub fn legal(t: &TestGame, want: &[ObjectId]) {
    legal_from_end(t, 0, &ents(want), (1, 1));
}

/// Asserts that P0's last target choice offered exactly the objects `want`, of which up to
/// `max` could be chosen.
pub fn legal_up_to(t: &TestGame, want: &[ObjectId], max: u32) {
    legal_from_end(t, 0, &ents(want), (0, max));
}

/// Asserts what P0's most recent choice of modes allowed: how many, and which.
pub fn modes_were(t: &TestGame, how_many: (u32, u32), which: &[usize], repeat: bool) {
    let m = t
        .asked()
        .into_iter()
        .rev()
        .find_map(|(p, d)| match d {
            Decision::ChooseModes {
                min,
                max,
                available,
                allow_repeat,
                ..
            } if p == P0 => Some(((min, max), available, allow_repeat)),
            _ => None,
        })
        .expect("no choice of modes");
    assert_eq!(m, (how_many, which.to_vec(), repeat), "the modes offered");
}

/// Adds the lands that pay for `name` and casts it from P0's hand with `modes`, choosing
/// `slots` for its target choices; it's left on the stack.
pub fn cast_mode(t: &mut TestGame, name: &str, modes: &[usize], slots: &[&[Entity]]) -> ObjectId {
    let c = pay(t, P0, name);
    for s in slots {
        t.answer_targets(P0, s);
    }
    t.cast(P0, c).modes(modes).go()
}

/// Like [`cast_mode`], then resolves the stack.
pub fn play_mode(t: &mut TestGame, name: &str, modes: &[usize], slots: &[&[Entity]]) {
    cast_mode(t, name, modes, slots);
    t.resolve_all();
}

/// Casts `name` from P0's hand (paid with the lands added for it), choosing `slots` for its
/// target choices, and resolves the stack.
pub fn play(t: &mut TestGame, name: &str, slots: &[&[Entity]]) -> ObjectId {
    let c = pay(t, P0, name);
    for s in slots {
        t.answer_targets(P0, s);
    }
    let s = t.cast(P0, c).go();
    t.resolve_all();
    s
}

/// The number of `p`'s untapped lands.
pub fn open_lands(t: &TestGame, p: PlayerId) -> usize {
    t.g.permanents()
        .filter(|o| o.controller == p && o.is(CardType::Land) && !o.tapped)
        .count()
}

/// Asserts that P0, casting `c` as things are, isn't offered its kicker (or gift): it's
/// cast without it, targeting `target`. The game goes on as if it hadn't been cast.
pub fn no_kicker(t: &mut TestGame, c: ObjectId, target: ObjectId) {
    let kickers = |t: &TestGame| {
        let asked = t.asked().into_iter();
        asked
            .filter(|(_, d)| matches!(d, Decision::OptionalCost { .. }))
            .count()
    };
    let before = t.g.clone();
    let k = kickers(t);
    t.cast(P0, c).kicked(true).target(target).go();
    assert_eq!(kickers(t), k, "the kicker is offered, but can't be chosen");
    t.clear_answers();
    t.g = before;
    assert_eq!(t.zone(c), Zone::Hand(P0), "still in hand");
}

/// [`no_kicker`] with one untapped Wastes fewer than now: the kicker can't be paid
/// (CR 118.3).
pub fn one_land_short(t: &mut TestGame, c: ObjectId, target: ObjectId) {
    let land =
        t.g.permanents()
            .find(|o| o.controller == P0 && o.chars.name == "Wastes" && !o.tapped)
            .map(|o| o.id)
            .expect("an untapped Wastes");
    t.g.objects[land.0 as usize].tapped = true;
    no_kicker(t, c, target);
    t.g.objects[land.0 as usize].tapped = false;
}

/// Asserts that P0 controls exactly one Jace token, the blue planeswalker of CR 701.71a,
/// with `loyalty` loyalty counters, and uses its "[−1]: Surveil 1" ability.
pub fn assert_jace(t: &mut TestGame, loyalty: u32) {
    let ts = assert_tokens(
        t,
        P0,
        1,
        "Jace",
        None,
        &[Color::Blue],
        CardType::Planeswalker,
    );
    assert_eq!(t.counters(ts[0], "loyalty"), loyalty);
    let n = surveils(t).len();
    t.activate(P0, ts[0], 0, &[]).expect("[−1]: Surveil 1");
    t.resolve_all();
    assert_eq!(surveils(t)[n..], [1]);
    assert_eq!(t.counters(ts[0], "loyalty"), loyalty - 1);
}

/// Mode `mode` of `n`: P0's creatures get +`d.0`/+`d.1` (and trample, if `trample`) until
/// end of turn; an opponent's creature and a creature that comes later don't.
fn team_pump(n: &str, mode: usize, d: (i32, i32), trample: bool) {
    let mut t = TestGame::new(2);
    let a = t.battlefield(P0, "Grizzly Bears");
    let b = lent(&mut t, P1, "Hill Giant", P0);
    let x = lent(&mut t, P0, "Grizzly Bears", P1);
    let copter = t.battlefield(P0, "Smuggler's Copter");
    play_mode(&mut t, n, &[mode], &[]);
    assert!(asked_targets(&t).is_empty(), "no targets");
    crewed_later(&mut t, copter);
    let late = t.battlefield(P0, "Grizzly Bears");
    assert_eq!(pt(&mut t, a), (2 + d.0, 2 + d.1), "yours");
    assert_eq!(pt(&mut t, b), (3 + d.0, 3 + d.1), "yours, whoever owns it");
    assert_eq!(pt(&mut t, x), (2, 2), "an opponent's");
    assert_eq!(pt(&mut t, late), (2, 2), "a creature that came later");
    for (id, yes) in [(a, trample), (b, trample), (x, false), (late, false)] {
        assert_eq!(kw(&mut t, id, KeywordKind::Trample), yes);
    }
    if trample {
        works(&mut t, a, &[KeywordKind::Trample]);
    }
    after_turn(&mut t);
    assert_eq!((pt(&mut t, a), pt(&mut t, b)), ((2, 2), (3, 3)));
    assert!(!kw(&mut t, a, KeywordKind::Trample));
}

#[test]
fn choose_one_with_two_modes() {
    cr!("700.2a", "601.2c", "608.2c", "400.3", "400.7", "611.2a");
    cases(&[
        // "Creatures target opponent controls get -1/-1 until end of turn. / Return up to
        // two target creature cards from your graveyard to your hand."
        ("Wail of War", |t, n| {
            *t = TestGame::new(3);
            let a = t.battlefield(P1, "Grizzly Bears");
            let b = lent(t, P0, "Hill Giant", P1);
            let elf = t.battlefield(P1, "Llanowar Elves");
            let x = lent(t, P1, "Grizzly Bears", P2);
            let mine = t.battlefield(P0, "Grizzly Bears");
            let copter = t.battlefield(P1, "Smuggler's Copter");
            play_mode(t, n, &[0], &[&[pl(P1)]]);
            crewed_later(t, copter);
            legal_from_end(t, 0, &[pl(P1), pl(P2)], (1, 1));
            modes_were(t, (1, 1), &[0, 1], false);
            assert_eq!((pt(t, a), pt(t, b)), ((1, 1), (2, 2)));
            went(t, &[elf], Zone::Graveyard(P1));
            assert_eq!((pt(t, x), pt(t, mine)), ((2, 2), (2, 2)));
            // The creatures that player controls then (CR 611.2c).
            let late = t.battlefield(P1, "Grizzly Bears");
            assert_eq!(pt(t, late), (2, 2), "it came later");
            t.advance_to(P1, Step::Upkeep);
            assert_eq!((pt(t, a), pt(t, b)), ((2, 2), (3, 3)));
            let mut t2 = TestGame::new(2);
            let a = t2.graveyard(P0, "Grizzly Bears");
            let b = t2.graveyard(P0, "Hill Giant");
            let c = t2.graveyard(P0, "Ornithopter");
            let r = t2.graveyard(P0, "Sol Ring");
            let theirs = t2.graveyard(P1, "Craw Wurm");
            play_mode(&mut t2, n, &[1], &[&ents(&[a, c])]);
            legal_up_to(&t2, &[a, b, c], 2);
            went(&t2, &[a, c], Zone::Hand(P0));
            unmoved(&t2, &[b, r, theirs]);
            // "Up to": one, or none.
            play_mode(&mut t2, n, &[1], &[&ents(&[b])]);
            went(&t2, &[b], Zone::Hand(P0));
            let d = t2.graveyard(P0, "Hill Giant");
            play_mode(&mut t2, n, &[1], &[&[]]);
            legal_up_to(&t2, &[d], 1);
            unmoved(&t2, &[d]);
        }),
        // "Creatures you control get +3/+3 until end of turn. / Return up to two target
        // permanent cards from your graveyard to your hand."
        ("Rydia's Return", |t, n| {
            cr!("110.4a");
            team_pump(n, 0, (3, 3), false);
            let land = t.graveyard(P0, "Forest");
            let e = t.graveyard(P0, "Glorious Anthem");
            let pw = t.graveyard(P0, "Ajani Goldmane");
            let r = t.graveyard(P0, "Sol Ring");
            let c = t.graveyard(P0, "Grizzly Bears");
            let siege = t.graveyard(P0, "Invasion of Segovia");
            let i = t.graveyard(P0, "Shock");
            let s = t.graveyard(P0, "Divination");
            let theirs = t.graveyard(P1, "Craw Wurm");
            play_mode(t, n, &[1], &[&ents(&[land, pw])]);
            legal_up_to(t, &[land, e, pw, r, c, siege], 2);
            went(t, &[land, pw], Zone::Hand(P0));
            unmoved(t, &[e, r, c, siege, i, s, theirs]);
            play_mode(t, n, &[1], &[&[]]);
            legal_up_to(t, &[e, r, c, siege], 2);
            unmoved(t, &[e, r, c, siege]);
        }),
        // "Draw three cards. / Return up to two target creatures to their owners' hands."
        ("Read the Tides", |t, n| {
            let lib = stack_library(t, P0, &["Shock", "Hill Giant", "Swamp", "Divination"]);
            play_mode(t, n, &[0], &[]);
            went(t, &lib[..3], Zone::Hand(P0));
            unmoved(t, &lib[3..]);
            assert_eq!((t.hand_size(P0), t.hand_size(P1)), (3, 0));
            let mut t2 = TestGame::new(2);
            let a = lent(&mut t2, P0, "Hill Giant", P1);
            let b = t2.battlefield(P1, "Grizzly Bears");
            let c = t2.battlefield(P0, "Grizzly Bears");
            let r = t2.battlefield(P1, "Sol Ring");
            play_mode(&mut t2, n, &[1], &[&ents(&[a, b])]);
            legal_up_to(&t2, &[a, b, c], 2);
            went(&t2, &[a], Zone::Hand(P0));
            went(&t2, &[b], Zone::Hand(P1));
            unmoved(&t2, &[c, r]);
            assert_eq!(t2.hand_size(P0), 1, "only the Giant: no card is drawn");
            play_mode(&mut t2, n, &[1], &[&[]]);
            unmoved(&t2, &[c]);
        }),
        // "Make a Retreat — Return target creature you control to its owner's hand. / Stand
        // and Fight — Target creature gets +1/+3 until end of turn."
        ("You're Ambushed on the Road", |t, n| {
            let borrowed = lent(t, P1, "Hill Giant", P0);
            let own = t.battlefield(P0, "Grizzly Bears");
            let r = t.battlefield(P0, "Sol Ring");
            let theirs = lent(t, P0, "Grizzly Bears", P1);
            play_mode(t, n, &[0], &[&[obj(borrowed)]]);
            legal(t, &[borrowed, own]);
            went(t, &[borrowed], Zone::Hand(P1));
            unmoved(t, &[own, r, theirs]);
            play_mode(t, n, &[1], &[&[obj(theirs)]]);
            legal(t, &[own, theirs]);
            assert_eq!((pt(t, theirs), pt(t, own)), ((3, 5), (2, 2)));
            after_turn(t);
            assert_eq!(pt(t, theirs), (2, 2));
        }),
        // "Target creature you control gets +1/+2 until end of turn. / Return target
        // creature you control to its owner's hand."
        ("Alley Evasion", |t, n| {
            let borrowed = lent(t, P1, "Hill Giant", P0);
            let own = t.battlefield(P0, "Grizzly Bears");
            let r = t.battlefield(P0, "Sol Ring");
            let theirs = lent(t, P0, "Grizzly Bears", P1);
            play_mode(t, n, &[0], &[&[obj(own)]]);
            legal(t, &[borrowed, own]);
            assert_eq!((pt(t, own), pt(t, borrowed)), ((3, 4), (3, 3)));
            play_mode(t, n, &[1], &[&[obj(borrowed)]]);
            legal(t, &[borrowed, own]);
            went(t, &[borrowed], Zone::Hand(P1));
            unmoved(t, &[own, r, theirs]);
            after_turn(t);
            assert_eq!(pt(t, own), (2, 2));
        }),
        // "Return target nonland permanent to its owner's hand. / Return target instant or
        // sorcery card from your graveyard to your hand." Rebound.
        ("Fantastic Elasticity", |t, n| {
            cr!("702.88a");
            let e = lent(t, P0, "Glorious Anthem", P1);
            let c = t.battlefield(P0, "Grizzly Bears");
            let land = t.battlefield(P1, "Forest");
            let i = t.graveyard(P0, "Shock");
            let s = t.graveyard(P0, "Divination");
            let k = t.graveyard(P0, "Hill Giant");
            let theirs = t.graveyard(P1, "Shock");
            let spell = cast_mode(t, n, &[0], &[&[obj(e)]]);
            legal(t, &[e, c]);
            t.resolve_all();
            went(t, &[e], Zone::Hand(P0));
            unmoved(t, &[c, land, i, s]);
            // Rebound: exiled, and cast from exile in P0's next upkeep, with new choices.
            assert_eq!(t.zone(spell), Zone::Exile);
            t.advance_to(P0, Step::Upkeep);
            t.answer_yes(P0, true);
            t.answer(P0, DecisionKind::Modes, Answer::Indices(vec![1]));
            t.answer_targets(P0, &[obj(s)]);
            t.resolve_all();
            legal(t, &[i, s]);
            went(t, &[s], Zone::Hand(P0));
            unmoved(t, &[i, k, theirs, c]);
            assert_eq!(t.zone(spell), Zone::Graveyard(P0));
        }),
    ]);
}

#[test]
fn choose_one_charms() {
    cr!("700.2a", "601.2c", "608.2c", "400.3", "400.7", "611.2a");
    cases(&[
        // "Draw a card. Empower Jace 2. / Return target spell or creature to its owner's
        // hand. / Creatures you control get +1/+2 until end of turn."
        ("Fatehold Charm", |t, n| {
            cr!("701.71a", "112.1");
            play_mode(t, n, &[0], &[]);
            assert_eq!((t.hand_size(P0), t.library_size(P0)), (1, 29));
            assert_jace(t, 2);
            // A spell, but not an ability; a creature, but not another permanent.
            let mut t2 = TestGame::new(2);
            let pinger = t2.battlefield(P1, "Prodigal Pyromancer");
            let r = t2.battlefield(P1, "Sol Ring");
            let c = lent(&mut t2, P0, "Grizzly Bears", P1);
            t2.activate(P1, pinger, 0, &[pl(P0)]).unwrap();
            let ability = *t2.g.stack.last().unwrap();
            let bolt = pay(&mut t2, P1, "Lightning Bolt");
            let bolt = t2.cast(P1, bolt).target(P0).go();
            cast_mode(&mut t2, n, &[1], &[&[obj(bolt)]]);
            legal(&t2, &[bolt, pinger, c]);
            offers(&t2, &[], &[obj(ability), obj(r)]);
            t2.resolve();
            went(&t2, &[bolt], Zone::Hand(P1));
            t2.resolve_all();
            assert_eq!(t2.life(P0), 19, "only the ability resolved");
            play_mode(&mut t2, n, &[1], &[&[obj(c)]]);
            went(&t2, &[c], Zone::Hand(P0));
            team_pump(n, 2, (1, 2), false);
        }),
        // "Each opponent sacrifices a nontoken artifact of their choice. / Return target
        // artifact or creature card with mana value 2 or less from your graveyard to the
        // battlefield. / Creatures you control get +1/+1 and gain trample until end of
        // turn."
        ("Lorehold Charm", |t, n| {
            cr!("701.21a", "202.3");
            *t = TestGame::new(3);
            for p in [P1, P2] {
                t.set_step(p, Step::PrecombatMain);
                cast_resolve(t, p, "Strike It Rich", &[]);
            }
            t.set_step(P0, Step::PrecombatMain);
            let ring = t.battlefield(P1, "Sol Ring");
            let copter = t.battlefield(P1, "Ornithopter");
            t.battlefield(P1, "Grizzly Bears");
            let mine = t.battlefield(P0, "Sol Ring");
            t.answer_choose(P1, &[obj(copter)]);
            play_mode(t, n, &[0], &[]);
            same(
                &last_offered(t),
                &ents(&[ring, copter]),
                "P1's nontoken artifacts",
            );
            went(t, &[copter], Zone::Graveyard(P1));
            unmoved(t, &[ring, mine]);
            assert_eq!(tokens(t, P1, "Treasure").len(), 1);
            assert_eq!(tokens(t, P2, "Treasure").len(), 1, "P2 has only a token");

            let mut t2 = TestGame::new(2);
            let two = t2.graveyard(P0, "Grizzly Bears");
            let a2 = t2.graveyard(P0, "Mind Stone");
            t2.graveyard(P0, "Centaur Courser");
            t2.graveyard(P0, "Manalith");
            t2.graveyard(P0, "Zombie Infestation");
            t2.graveyard(P1, "Grizzly Bears");
            ruling!(
                "Lorehold Charm",
                "If a card in a graveyard has {X} in its mana cost, X is 0 for the purpose of determining its mana value."
            );
            let x = t2.graveyard(P0, "Chalice of the Void");
            play_mode(&mut t2, n, &[1], &[&[obj(two)]]);
            legal(&t2, &[two, a2, x]);
            entered(&t2, two, P0, false);
            unmoved(&t2, &[a2, x]);
            play_mode(&mut t2, n, &[1], &[&[obj(a2)]]);
            entered(&t2, a2, P0, false);
            team_pump(n, 2, (1, 1), true);
        }),
        // "Return target Aura attached to a creature to its owner's hand. / Regenerate
        // target green creature. / Target creature gains trample until end of turn."
        ("Seedling Charm", |t, n| {
            cr!("303.4", "701.19a");
            let c = t.battlefield(P1, "Grizzly Bears");
            let red = t.battlefield(P0, "Hill Giant");
            let land = t.battlefield(P1, "Forest");
            let a = lent(t, P0, "Holy Strength", P1);
            assert!(t.g.attach(a, obj(c)));
            let b = t.battlefield(P1, "Pacifism");
            assert!(t.g.attach(b, obj(red)));
            let on_land = t.battlefield(P1, "Wild Growth");
            assert!(t.g.attach(on_land, obj(land)));
            let eq = t.battlefield(P0, "Bonesplitter");
            assert!(t.g.attach(eq, obj(red)));
            assert_eq!(pt(t, c), (3, 4));
            play_mode(t, n, &[0], &[&[obj(a)]]);
            legal(t, &[a, b]);
            went(t, &[a], Zone::Hand(P0));
            unmoved(t, &[b, on_land, eq, c]);
            assert_eq!(pt(t, c), (2, 2));

            play_mode(t, n, &[1], &[&[obj(c)]]);
            legal(t, &[c]);
            kill(t, c);
            assert!(t.on_battlefield(c) && tapped(t, c), "regenerated");
            kill(t, c);
            went(t, &[c], Zone::Graveyard(P1));

            let other = t.battlefield(P0, "Hill Giant");
            play_mode(t, n, &[2], &[&[obj(red)]]);
            legal(t, &[red, other]);
            // (Without the Pacifism, which keeps it from attacking.)
            kill(t, b);
            works(t, red, &[KeywordKind::Trample]);
            assert!(!kw(t, other, KeywordKind::Trample));
            after_turn(t);
            assert!(!kw(t, red, KeywordKind::Trample));
        }),
        // "Return target creature card from your graveyard to your hand. / Darigaaz's Charm
        // deals 3 damage to any target. / Target creature gets +3/+3 until end of turn."
        ("Darigaaz's Charm", |t, n| {
            cr!("115.4");
            let c = t.graveyard(P0, "Hill Giant");
            let d = t.graveyard(P0, "Grizzly Bears");
            t.graveyard(P0, "Sol Ring");
            t.graveyard(P1, "Grizzly Bears");
            play_mode(t, n, &[0], &[&[obj(c)]]);
            legal(t, &[c, d]);
            went(t, &[c], Zone::Hand(P0));
            unmoved(t, &[d]);
            let w = t.battlefield(P1, "Craw Wurm");
            let pw = t.battlefield(P1, "Ajani Goldmane");
            t.battlefield(P1, "Sol Ring");
            let any = [pl(P0), pl(P1), obj(w), obj(pw)];
            play_mode(t, n, &[1], &[&[pl(P1)]]);
            legal_from_end(t, 0, &any, (1, 1));
            assert_eq!((t.life(P0), t.life(P1)), (20, 17));
            play_mode(t, n, &[1], &[&[obj(w)]]);
            assert_eq!(damage(t, w), 3);
            play_mode(t, n, &[1], &[&[obj(pw)]]);
            assert_eq!(t.counters(pw, "loyalty"), 1);
            play_mode(t, n, &[2], &[&[obj(w)]]);
            legal(t, &[w]);
            assert_eq!(pt(t, w), (9, 7));
            after_turn(t);
            assert_eq!(pt(t, w), (6, 4));
        }),
        // "Surveil 2, then draw a card. / Prismari Charm deals 1 damage to each of one or
        // two targets. / Return target nonland permanent to its owner's hand."
        ("Prismari Charm", |t, n| {
            cr!("701.25a", "115.4");
            let lib = stack_library(t, P0, &["Shock", "Swamp", "Hill Giant", "Divination"]);
            t.answer(
                P0,
                DecisionKind::Surveil,
                Answer::Split(vec![], vec![lib[0], lib[1]]),
            );
            play_mode(t, n, &[0], &[]);
            assert_eq!(surveils(t), vec![2]);
            went(t, &lib[..2], Zone::Graveyard(P0));
            went(t, &lib[2..3], Zone::Hand(P0));
            unmoved(t, &lib[3..]);
            let w = t.battlefield(P1, "Craw Wurm");
            let g = t.battlefield(P0, "Hill Giant");
            let pw = t.battlefield(P1, "Ajani Goldmane");
            let e = lent(t, P0, "Glorious Anthem", P1);
            let land = t.battlefield(P1, "Forest");
            play_mode(t, n, &[1], &[&[pl(P1), obj(w)]]);
            let any = [pl(P0), pl(P1), obj(w), obj(g), obj(pw)];
            legal_from_end(t, 0, &any, (1, 2));
            assert_eq!((t.life(P0), t.life(P1)), (20, 19));
            assert_eq!((damage(t, w), damage(t, g)), (1, 0));
            play_mode(t, n, &[1], &[&[obj(pw)]]);
            assert_eq!(t.counters(pw, "loyalty"), 3);
            assert_eq!((t.life(P0), t.life(P1)), (20, 19), "one target");
            play_mode(t, n, &[2], &[&[obj(e)]]);
            legal(t, &[w, g, pw, e]);
            went(t, &[e], Zone::Hand(P0));
            unmoved(t, &[w, g, pw, land]);
        }),
    ]);
}

/// A "choose one or both" spell each of whose modes returns a target card from P0's
/// graveyard to P0's hand. `a` and `b` are cards only the first and only the second mode
/// can target, `both` a card both can (if any), `neither` cards that neither can. Plays
/// the first mode alone, the second alone, and both.
fn one_or_both(n: &str, a: &str, b: &str, both: Option<&str>, neither: &[&str]) {
    let mut t = TestGame::new(2);
    let a1 = t.graveyard(P0, a);
    let b1 = t.graveyard(P0, b);
    let c = both.map(|c| t.graveyard(P0, c));
    let no: Vec<_> = neither.iter().map(|c| t.graveyard(P0, c)).collect();
    let theirs = [t.graveyard(P1, a), t.graveyard(P1, b)];
    let first: Vec<_> = [a1].into_iter().chain(c).collect();
    let second: Vec<_> = [b1].into_iter().chain(c).collect();
    cast_mode(&mut t, n, &[0, 1], &[&[obj(a1)], &[obj(b1)]]);
    modes_were(&t, (1, 2), &[0, 1], false);
    legal_from_end(&t, 1, &ents(&first), (1, 1));
    legal_from_end(&t, 0, &ents(&second), (1, 1));
    t.resolve_all();
    went(&t, &[a1, b1], Zone::Hand(P0));
    unmoved(&t, &theirs);
    unmoved(&t, &no);
    if let Some(c) = c {
        unmoved(&t, &[c]);
        // One card may be the target of both modes: it's returned once (CR 115.3).
        play_mode(&mut t, n, &[0, 1], &[&[obj(c)], &[obj(c)]]);
        legal_from_end(&t, 1, &[obj(c)], (1, 1));
        legal_from_end(&t, 0, &[obj(c)], (1, 1));
        went(&t, &[c], Zone::Hand(P0));
    }
    // One mode.
    for (mode, name) in [(0, a), (1, b)] {
        let mut t = TestGame::new(2);
        let x = t.graveyard(P0, name);
        for c in neither {
            t.graveyard(P0, c);
        }
        play_mode(&mut t, n, &[mode], &[&[obj(x)]]);
        // Only it has a target: there's one mode to choose.
        modes_were(&t, (1, 1), &[mode], false);
        assert_eq!(asked_targets(&t).len(), 1);
        went(&t, &[x], Zone::Hand(P0));
        assert_eq!(t.hand_size(P0), 1);
        let y = t.graveyard(P0, a);
        let z = t.graveyard(P0, b);
        play_mode(&mut t, n, &[mode], &[&[obj([y, z][mode])]]);
        modes_were(&t, (1, 2), &[0, 1], false);
        went(&t, &[[y, z][mode]], Zone::Hand(P0));
        unmoved(&t, &[[z, y][mode]]);
    }
}

#[test]
fn choose_one_or_both() {
    cr!("700.2a", "700.2d", "601.2c", "115.3", "608.2c", "400.7");
    cases(&[
        // "Return target artifact card from your graveyard to your hand. / Return target
        // creature card from your graveyard to your hand."
        ("Fortuitous Find", |_, n| {
            one_or_both(
                n,
                "Sol Ring",
                "Grizzly Bears",
                Some("Ornithopter"),
                &["Forest", "Glorious Anthem", "Shock"],
            );
        }),
        // "Return target creature card from your graveyard to your hand. / Return target
        // land card from your graveyard to your hand."
        ("Grim Discovery", |_, n| {
            one_or_both(
                n,
                "Grizzly Bears",
                "Tundra",
                Some("Dryad Arbor"),
                &["Sol Ring", "Glorious Anthem", "Shock"],
            );
        }),
        // "Return target creature card from your graveyard to your hand. / Return target
        // planeswalker card from your graveyard to your hand."
        ("Aid the Fallen", |_, n| {
            one_or_both(
                n,
                "Grizzly Bears",
                "Ajani Goldmane",
                None,
                &["Sol Ring", "Glorious Anthem", "Shock", "Forest"],
            );
        }),
        // "Return target Human creature card from your graveyard to your hand. / Return
        // target non-Human creature card from your graveyard to your hand."
        ("Survivors' Bond", |_, n| {
            // Firdoch Core is a Human (changeling), but not a creature card.
            one_or_both(
                n,
                "Traveling Philosopher",
                "Grizzly Bears",
                None,
                &["Sol Ring", "Firdoch Core", "Shock", "Forest"],
            );
        }),
        // "Return target Villain card from your graveyard to your hand. / Return target
        // Hero card from your graveyard to your hand."
        ("Decoy Ploy", |_, n| {
            one_or_both(
                n,
                "Kingpin's Enforcers",
                "Flatman",
                Some("Kid Loki"),
                &["Traveling Philosopher", "Sol Ring", "Shock"],
            );
            // "Villain card", "Hero card": not only creature cards.
            let mut t = TestGame::new(2);
            let core = t.graveyard(P0, "Firdoch Core");
            play_mode(&mut t, n, &[1], &[&[obj(core)]]);
            went(&t, &[core], Zone::Hand(P0));
        }),
        // "Put target creature on top of its owner's library. / Return target creature to
        // its owner's hand."
        ("Swirling Torrent", |t, n| {
            let a = lent(t, P0, "Hill Giant", P1);
            let b = lent(t, P1, "Grizzly Bears", P0);
            let c = t.battlefield(P1, "Craw Wurm");
            let r = t.battlefield(P1, "Sol Ring");
            play_mode(t, n, &[0, 1], &[&[obj(a)], &[obj(b)]]);
            modes_were(t, (1, 2), &[0, 1], false);
            legal_from_end(t, 1, &ents(&[a, b, c]), (1, 1));
            legal_from_end(t, 0, &ents(&[a, b, c]), (1, 1));
            went(t, &[a], Zone::Library(P0));
            assert_eq!(top(t, P0), t.g.current(a), "on top");
            went(t, &[b], Zone::Hand(P1));
            unmoved(t, &[c, r]);
            play_mode(t, n, &[1], &[&[obj(c)]]);
            went(t, &[c], Zone::Hand(P1));
            let d = t.battlefield(P1, "Craw Wurm");
            play_mode(t, n, &[0], &[&[obj(d)]]);
            went(t, &[d], Zone::Library(P1));
            assert_eq!(top(t, P1), t.g.current(d), "on top");
            // The same creature for both: once in the library it's a new object, which the
            // second mode doesn't return.
            let e = t.battlefield(P1, "Craw Wurm");
            play_mode(t, n, &[0, 1], &[&[obj(e)], &[obj(e)]]);
            went(t, &[e], Zone::Library(P1));
        }),
        // "Target creature gets +1/+1 until end of turn. / Return target creature to its
        // owner's hand."
        ("Applied Biomancy", |t, n| {
            let a = t.battlefield(P1, "Craw Wurm");
            let b = lent(t, P0, "Grizzly Bears", P1);
            let r = t.battlefield(P0, "Sol Ring");
            play_mode(t, n, &[0, 1], &[&[obj(a)], &[obj(b)]]);
            modes_were(t, (1, 2), &[0, 1], false);
            legal_from_end(t, 1, &ents(&[a, b]), (1, 1));
            legal_from_end(t, 0, &ents(&[a, b]), (1, 1));
            assert_eq!(pt(t, a), (7, 5));
            went(t, &[b], Zone::Hand(P0));
            unmoved(t, &[a, r]);
            after_turn(t);
            assert_eq!(pt(t, a), (6, 4));
            t.set_step(P0, Step::PrecombatMain);
            play_mode(t, n, &[0], &[&[obj(a)]]);
            assert_eq!(pt(t, a), (7, 5));
            assert!(t.on_battlefield(a), "only the first mode");
            play_mode(t, n, &[1], &[&[obj(a)]]);
            went(t, &[a], Zone::Hand(P1));
        }),
    ]);
}

#[test]
fn maestros_confluence() {
    cr!("700.2d", "105.2a", "701.15a", "701.15b", "608.2c");
    // "Choose three. You may choose the same mode more than once. / Return target
    // monocolored instant or sorcery card from your graveyard to your hand. / Target
    // creature gets -3/-3 until end of turn. / Goad each creature target player controls."
    let n = "Maestros Confluence";
    supported(n);
    let mut t = TestGame::new(3);
    let shock = t.graveyard(P0, "Shock");
    let div = t.graveyard(P0, "Divination");
    let gold = t.graveyard(P0, "Lightning Helix");
    let none = t.graveyard(P0, "Scour from Existence");
    let mono = t.graveyard(P0, "Grizzly Bears");
    let theirs = t.graveyard(P1, "Shock");
    let w = t.battlefield(P2, "Craw Wurm");
    let a = lent(&mut t, P0, "Grizzly Bears", P1);
    let b = t.battlefield(P1, "Hill Giant");
    let r = t.battlefield(P1, "Sol Ring");
    let mine = lent(&mut t, P1, "Grizzly Bears", P0);
    play_mode(&mut t, n, &[0, 1, 2], &[&[obj(div)], &[obj(w)], &[pl(P1)]]);
    modes_were(&t, (3, 3), &[0, 1, 2], true);
    legal_from_end(&t, 2, &ents(&[shock, div]), (1, 1));
    legal_from_end(&t, 1, &ents(&[w, a, b, mine]), (1, 1));
    legal_from_end(&t, 0, &[pl(P0), pl(P1), pl(P2)], (1, 1));
    went(&t, &[div], Zone::Hand(P0));
    unmoved(&t, &[shock, gold, none, mono, theirs, r]);
    assert_eq!(pt(&mut t, w), (3, 1));
    for (id, by) in [(a, vec![P0]), (b, vec![P0]), (w, vec![]), (mine, vec![])] {
        assert_eq!(t.obj_now(id).goaded_by, by, "{}", t.obj_now(id).chars.name);
    }
    // They attack if able, and a player other than P0.
    t.clear_answers();
    t.advance_to(P1, Step::EndOfCombat);
    assert_eq!((t.life(P0), t.life(P2)), (20, 15));
    assert_eq!(pt(&mut t, w), (6, 4), "until end of turn");
    t.advance_to(P2, Step::EndOfCombat);
    assert_eq!((t.life(P0), t.life(P1)), (20, 20), "the Wurm isn't goaded");
    assert_eq!(t.obj_now(a).goaded_by, vec![P0], "until P0's next turn");
    t.advance_to(P0, Step::Upkeep);
    assert!(t.obj_now(a).goaded_by.is_empty() && t.obj_now(b).goaded_by.is_empty());

    // The same mode three times, with different or the same targets.
    let mut t = TestGame::new(2);
    let big = t.battlefield(P1, "Yargle, Goliath of Otaria");
    let small = t.battlefield(P1, "Hill Giant");
    let e = [obj(big)];
    play_mode(&mut t, n, &[1, 1, 1], &[&e, &e, &[obj(small)]]);
    assert_eq!(pt(&mut t, big), (-3, 3), "twice");
    went(&t, &[small], Zone::Graveyard(P1));
    let (x, y) = (t.graveyard(P0, "Shock"), t.graveyard(P0, "Giant Growth"));
    play_mode(&mut t, n, &[0, 0, 1], &[&[obj(x)], &[obj(y)], &e]);
    went(&t, &[x, y], Zone::Hand(P0));
    assert_eq!(t.zone(big), Zone::Graveyard(P1));
}

#[test]
fn obscura_confluence() {
    cr!("700.2d", "613.1f", "613.4b", "701.50a", "608.2b", "608.2c");
    // "Choose three. You may choose the same mode more than once. / Until end of turn,
    // target creature loses all abilities and has base power and toughness 1/1. / Target
    // creature connives. / Target player returns a creature card from their graveyard to
    // their hand."
    let n = "Obscura Confluence";
    supported(n);
    let mut t = TestGame::new(2);
    let angel = t.battlefield(P1, "Serra Angel");
    t.g.add_counters(obj(angel), "+1/+1", 2, None);
    let bear = t.battlefield(P1, "Grizzly Bears");
    let r = t.battlefield(P1, "Sol Ring");
    let g1 = t.graveyard(P1, "Hill Giant");
    let g2 = t.graveyard(P1, "Craw Wurm");
    let sorcery = t.graveyard(P1, "Divination");
    let mine = t.graveyard(P0, "Grizzly Bears");
    let lib = stack_library(&mut t, P1, &["Shock", "Swamp"]);
    let held = t.hand(P1, "Forest");
    t.answer_choose_moved(P1, &[obj(lib[0])]);
    t.answer_choose(P1, &[obj(g2)]);
    play_mode(
        &mut t,
        n,
        &[0, 1, 2],
        &[&[obj(angel)], &[obj(bear)], &[pl(P1)]],
    );
    modes_were(&t, (3, 3), &[0, 1, 2], true);
    legal_from_end(&t, 2, &ents(&[angel, bear]), (1, 1));
    legal_from_end(&t, 1, &ents(&[angel, bear]), (1, 1));
    legal_from_end(&t, 0, &[pl(P0), pl(P1)], (1, 1));
    // Base 1/1, with its counters; the other creature stays 2/2, with one.
    assert_eq!((pt(&mut t, angel), pt(&mut t, bear)), ((3, 3), (3, 3)));
    assert!(!kw(&mut t, angel, KeywordKind::Flying));
    assert!(!kw(&mut t, angel, KeywordKind::Vigilance));
    // The creature's controller, P1, draws and discards.
    went(&t, &lib[..1], Zone::Graveyard(P1));
    unmoved(&t, &[held, lib[1], r, mine, sorcery, g1]);
    assert_eq!(t.counters(bear, "+1/+1"), 1, "a nonland card was discarded");
    same(
        &last_offered(&t),
        &ents(&[g1, g2]),
        "a creature card of theirs",
    );
    went(&t, &[g2], Zone::Hand(P1));
    assert_eq!((t.hand_size(P0), t.hand_size(P1)), (0, 2));
    after_turn(&mut t);
    assert_eq!(pt(&mut t, angel), (6, 6));
    assert!(kw(&mut t, angel, KeywordKind::Flying));

    // Three times the same mode, each time with the same target: it connives three times.
    let mut t = TestGame::new(2);
    let bear = t.battlefield(P0, "Grizzly Bears");
    let lib = stack_library(&mut t, P0, &["Swamp", "Shock", "Forest"]);
    for c in &lib {
        t.answer_choose_moved(P0, &[obj(*c)]);
    }
    let e = [obj(bear)];
    play_mode(&mut t, n, &[1, 1, 1], &[&e, &e, &e]);
    went(&t, &lib, Zone::Graveyard(P0));
    assert_eq!(t.counters(bear, "+1/+1"), 1, "one nonland card of three");

    ruling!(
        "Obscura Confluence",
        "If no card is discarded, most likely because that player's hand is empty and an effect says they can't draw cards, the conniving creature does not receive a +1/+1 counter."
    );
    let mut t = TestGame::new(2);
    t.battlefield(P1, "Maralen of the Mornsong");
    let bear = t.battlefield(P0, "Grizzly Bears");
    let e = [obj(bear)];
    play_mode(&mut t, n, &[1, 1, 1], &[&e, &e, &e]);
    assert_eq!((t.library_size(P0), t.graveyard_size(P0)), (30, 1));
    assert_eq!(t.counters(bear, "+1/+1"), 0);

    // A creature that left before the spell resolves is an illegal target: it doesn't
    // connive, and the other mode still happens (CR 608.2b).
    let mut t = TestGame::new(2);
    let bear = t.battlefield(P0, "Grizzly Bears");
    let g = t.graveyard(P0, "Hill Giant");
    let held = t.hand(P0, "Shock");
    cast_mode(
        &mut t,
        n,
        &[1, 1, 2],
        &[&[obj(bear)], &[obj(bear)], &[pl(P0)]],
    );
    t.g.move_object(bear, Zone::Exile, MoveCause::Effect, None);
    t.resolve_all();
    went(&t, &[g], Zone::Hand(P0));
    unmoved(&t, &[held]);
    assert_eq!(t.library_size(P0), 30, "no card is drawn");
}

#[test]
fn riveteers_confluence() {
    cr!("700.2d", "120.3", "110.5b", "608.2d");
    // "Choose three. You may choose the same mode more than once. / You draw a card and you
    // lose 1 life. / Riveteers Confluence deals 1 damage to each creature and planeswalker
    // you don't control. / You may put a land card from your hand or graveyard onto the
    // battlefield tapped."
    let n = "Riveteers Confluence";
    supported(n);
    let mut t = TestGame::new(3);
    let a = t.battlefield(P1, "Grizzly Bears");
    let b = lent(&mut t, P0, "Hill Giant", P2);
    let pw = t.battlefield(P1, "Ajani Goldmane");
    let mine = lent(&mut t, P1, "Hill Giant", P0);
    let my_pw = t.battlefield(P0, "Ajani Goldmane");
    let in_hand = t.hand(P0, "Tundra");
    let in_gy = t.graveyard(P0, "Savannah");
    let nonland = [t.hand(P0, "Grizzly Bears"), t.graveyard(P0, "Sol Ring")];
    let theirs = [t.graveyard(P1, "Forest"), t.hand(P1, "Forest")];
    let lib = stack_library(&mut t, P0, &["Shock"]);
    t.answer_yes(P0, true);
    t.answer_choose(P0, &[obj(in_gy)]);
    play_mode(&mut t, n, &[0, 1, 2], &[]);
    modes_were(&t, (3, 3), &[0, 1, 2], true);
    assert!(asked_targets(&t).is_empty(), "no targets");
    went(&t, &lib, Zone::Hand(P0));
    assert_eq!((t.life(P0), t.life(P1), t.life(P2)), (19, 20, 20));
    assert_eq!((damage(&t, a), damage(&t, b), damage(&t, mine)), (1, 1, 0));
    assert_eq!(
        (t.counters(pw, "loyalty"), t.counters(my_pw, "loyalty")),
        (3, 4)
    );
    same(
        &last_offered(&t),
        &ents(&[in_hand, in_gy]),
        "a land card of P0's",
    );
    entered(&t, in_gy, P0, true);
    unmoved(&t, &[in_hand]);
    unmoved(&t, &nonland);
    unmoved(&t, &theirs);
    // Three times: a land from the hand, one from the graveyard, and none.
    t.clear_answers();
    let second = t.graveyard(P0, "Forest");
    let third = t.graveyard(P0, "Bayou");
    t.answer_yes(P0, true).answer_choose(P0, &[obj(in_hand)]);
    t.answer_yes(P0, true).answer_choose(P0, &[obj(second)]);
    t.answer_yes(P0, false).answer_choose(P0, &[]);
    play_mode(&mut t, n, &[2, 2, 2], &[]);
    entered(&t, in_hand, P0, true);
    entered(&t, second, P0, true);
    unmoved(&t, &[third]);
    // The other two modes, one of them twice.
    t.clear_answers();
    let hand = t.hand_size(P0);
    play_mode(&mut t, n, &[0, 0, 1], &[]);
    assert_eq!((t.hand_size(P0), t.life(P0)), (hand + 2, 17));
    went(&t, &[a], Zone::Graveyard(P1));
    assert_eq!(damage(&t, b), 2);
}

/// How many modes each modal spell of these files lets its player choose, with a legal
/// target for every one of them: "choose one" is one (CR 700.2, 700.2d).
#[test]
fn modal_spells_offer_as_many_modes_as_they_say() {
    cr!("700.2", "700.2a", "700.2d");
    const ONE: (u32, u32) = (1, 1);
    const ONE_OR_BOTH: (u32, u32) = (1, 2);
    let table = [
        ("Airbender's Reversal", ONE, 2),
        ("Alley Evasion", ONE, 2),
        ("Betrayal of Flesh", ONE, 2),
        ("Brotherhood's End", ONE, 2),
        ("Bushwhack", ONE, 2),
        ("Confounding Riddle", ONE, 2),
        ("Crisis of Conscience", ONE, 2),
        ("Crosis's Charm", ONE, 3),
        ("Darigaaz's Charm", ONE, 3),
        ("Deadly Plot", ONE, 2),
        ("Evolution Charm", ONE, 3),
        ("Fantastic Elasticity", ONE, 2),
        ("Fatehold Charm", ONE, 3),
        ("Flash Flood", ONE, 2),
        ("Glimpse the Core", ONE, 2),
        ("Go Forth", ONE, 2),
        ("HULK SMASH!", ONE, 2), // without teamwork
        ("Hearth Charm", ONE, 3),
        ("Hull Breach", ONE, 3),
        ("It's Clobberin' Time!", ONE, 2),
        ("Lorehold Charm", ONE, 3),
        ("Maestros Charm", ONE, 3),
        ("Mastermind's Acquisition", ONE, 2),
        ("Molten Collapse", ONE, 2), // P0 hasn't descended
        ("Null Elemental Blast", ONE, 2),
        ("Obscura Charm", ONE, 3),
        ("Opera Love Song", ONE, 2),
        ("Over the Edge", ONE, 2),
        ("Plow Through", ONE, 2),
        ("Prismari Charm", ONE, 3),
        ("Read the Tides", ONE, 2),
        ("Reap and Sow", ONE, 2),
        ("Rip Apart", ONE, 2),
        ("Rydia's Return", ONE, 2),
        ("Scout the City", ONE, 2),
        ("Second Sight", ONE, 2),
        ("Seedling Charm", ONE, 3),
        ("Shatter the Source", ONE, 2),
        ("Supreme Will", ONE, 2),
        ("Thirsting Roots", ONE, 2),
        ("Thraben Charm", ONE, 3),
        ("Trickery Charm", ONE, 3),
        ("Tyrant's Scorn", ONE, 2),
        ("Valorous Stance", ONE, 2),
        ("Vraska's Final Mercy", ONE, 2),
        ("Wail of War", ONE, 2),
        ("You Happen On a Glade", ONE, 2),
        ("You Meet in a Tavern", ONE, 2),
        ("You're Ambushed on the Road", ONE, 2),
        ("Aid the Fallen", ONE_OR_BOTH, 2),
        ("Applied Biomancy", ONE_OR_BOTH, 2),
        ("Auditore Ambush", ONE_OR_BOTH, 2),
        ("Avengers Disassembled", ONE_OR_BOTH, 2),
        ("Decoy Ploy", ONE_OR_BOTH, 2),
        ("Fortuitous Find", ONE_OR_BOTH, 2),
        ("Grim Discovery", ONE_OR_BOTH, 2),
        ("Pinecone Strike", ONE_OR_BOTH, 2),
        ("Scour for Scrap", ONE_OR_BOTH, 2),
        ("Survivors' Bond", ONE_OR_BOTH, 2),
        ("Swirling Torrent", ONE_OR_BOTH, 2),
        ("Kill! Maim! Burn!", (1, 3), 3),
        ("Return from the Wilds", (2, 2), 3),
        ("Maestros Confluence", (3, 3), 3),
        ("Obscura Confluence", (3, 3), 3),
        ("Riveteers Confluence", (3, 3), 3),
    ];
    rows(
        &table,
        |r| r.0,
        |(n, how_many, modes)| {
            let mut t = TestGame::new(2);
            for c in [
                "Walking Corpse", // a Zombie
                "Elite Vanguard", // a Human
                "Grizzly Bears",
                "Watchwolf",    // multicolored
                "Firdoch Core", // an artifact card, a Hero and a Villain
                "Captivating Cave",
                "Ajani Goldmane",
                "Shock",
            ] {
                t.graveyard(P0, c);
            }
            for c in [
                "Hill Giant",
                "Craw Wurm",  // toughness 4
                "Wind Drake", // flying
                "Watchwolf",
                "Ornithopter",
                "Sol Ring",
                "Smuggler's Copter", // a Vehicle
                "Glorious Anthem",
                "Ajani Goldmane",
                "Mountain",
            ] {
                t.battlefield(P1, c);
            }
            t.enter(P1, "Thraben Inspector"); // a Clue, an artifact token
            t.resolve_all();
            let bears = t.battlefield(P0, "Grizzly Bears");
            on(&mut t, "Holy Strength", bears);
            if card(n).front().chars.is(CardType::Instant) {
                // An attacking creature and a multicolored instant spell.
                declared(&mut t, &[bears]);
                let helix = pay(&mut t, P1, "Lightning Helix");
                t.cast(P1, helix).target(P0).go();
            }
            let c = pay(&mut t, P0, n);
            t.cast(P0, c).kicked(false).go();
            let all: Vec<usize> = (0..*modes).collect();
            modes_were(&t, *how_many, &all, n.ends_with("Confluence"));
        },
    );
}
