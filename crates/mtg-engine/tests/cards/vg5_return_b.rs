//! Structure-coverage tests (item `verified-gap-5`): instants and sorceries that return
//! permanents, spells or cards in a graveyard ("return target nonland permanent to its
//! owner's hand", "return up to one target creature card from your graveyard to the
//! battlefield"), each with its riders and each alone keeping a round-trip card from being
//! verified. Each case checks the exact set of targets offered (with the least and most
//! that can be chosen), where the objects went — a permanent another player owns goes to
//! that player's hand, and what moved is a new object (CR 400.7) — and every rider.

use super::vg2c_common::treasure_works;
use super::vg5_common::*;
use mtg_engine::decision::{Answer, Decision};
use mtg_engine::keywords::KeywordKind;
use mtg_engine::kwa::ring::{ring_bearer, the_ring};
use mtg_engine::object::{CastMethod, Zone};
use mtg_engine::testing::*;
use mtg_engine::types::{CardType, Supertype};
use mtg_engine::*;

/// Puts `name`, owned by `owner`, onto the battlefield under `p`'s control.
pub fn stolen(t: &mut TestGame, owner: PlayerId, name: &str, p: PlayerId) -> ObjectId {
    let id = t.battlefield(owner, name);
    let o = &mut t.g.objects[id.0 as usize];
    o.base_controller = p;
    o.controller = p;
    t.g.recompute();
    id
}

/// Puts `names` on top of `p`'s library (`names[0]` on top); returns them top first.
pub fn lib(t: &mut TestGame, p: PlayerId, names: &[&str]) -> Vec<ObjectId> {
    let mut ids: Vec<ObjectId> = names.iter().rev().map(|n| t.library_top(p, n)).collect();
    ids.reverse();
    ids
}

/// Asserts that each of `ids` moved to `z`, as a new object (CR 400.7).
pub fn moved(t: &TestGame, ids: &[ObjectId], z: Zone) {
    for id in ids {
        assert_eq!(t.zone(*id), z, "{} moved", t.obj_now(*id).chars.name);
        assert!(!t.g.is_live(*id), "a new object");
    }
}

/// Asserts that none of `ids` changed zones.
pub fn stayed(t: &TestGame, ids: &[ObjectId]) {
    for id in ids {
        assert!(t.g.is_live(*id), "{} stays", t.obj_now(*id).chars.name);
    }
}

/// Every target choice asked of `p`: the candidates and the least and most to choose.
pub fn slots(t: &TestGame, p: PlayerId) -> Vec<(Vec<Entity>, u32, u32)> {
    t.asked()
        .into_iter()
        .filter_map(|(q, d)| match d {
            Decision::ChooseTargets {
                candidates,
                min,
                max,
                ..
            } if q == p => Some((candidates, min, max)),
            _ => None,
        })
        .collect()
}

/// Asserts that two lists of entities are the same set.
pub fn same_set(got: &[Entity], want: &[Entity], what: &str) {
    let mut g = got.to_vec();
    let mut w = want.to_vec();
    g.sort_by_key(|e| format!("{e:?}"));
    w.sort_by_key(|e| format!("{e:?}"));
    assert_eq!(g, w, "{what}");
}

pub fn objs(ids: &[ObjectId]) -> Vec<Entity> {
    ids.iter().map(|i| obj(*i)).collect()
}

/// Asserts that P0's `i`th target choice of the game offered exactly `want`, of which
/// `min` to `max` could be chosen.
pub fn slot(t: &TestGame, i: usize, want: &[ObjectId], (min, max): (u32, u32)) {
    let s = slots(t, P0);
    let (c, lo, hi) = s.get(i).unwrap_or_else(|| panic!("no target choice {i}"));
    same_set(c, &objs(want), &format!("the legal targets of choice {i}"));
    assert_eq!((*lo, *hi), (min, max), "how many targets");
}

/// The "choose entities" decisions asked of `p` whose prompt contains `prompt`: the
/// candidates and the least and most to choose.
pub fn choices(t: &TestGame, p: PlayerId, prompt: &str) -> Vec<(Vec<Entity>, u32, u32)> {
    t.asked()
        .into_iter()
        .filter_map(|(q, d)| match d {
            Decision::ChooseEntities {
                prompt: s,
                candidates,
                min,
                max,
                ..
            } if q == p && s.to_lowercase().contains(prompt) => Some((candidates, min, max)),
            _ => None,
        })
        .collect()
}

/// The number of `p`'s untapped lands.
pub fn lands_left(t: &TestGame, p: PlayerId) -> usize {
    t.g.permanents()
        .filter(|o| o.controller == p && o.is(CardType::Land) && !o.tapped)
        .count()
}

/// Puts one +1/+1 counter on `id`.
pub fn plus(t: &mut TestGame, id: ObjectId) {
    t.g.add_counters(obj(id), "+1/+1", 1, None);
    t.g.recompute();
}

/// P0 casts `c` with `targets` for its slots (one list each) and resolves the stack.
pub fn cast_slots(t: &mut TestGame, c: ObjectId, targets: &[&[ObjectId]]) -> ObjectId {
    for s in targets {
        t.answer_targets(P0, &objs(s));
    }
    let s = t.cast(P0, c).go();
    t.resolve_all();
    s
}

#[test]
fn bounce_with_riders() {
    cr!("608.2c", "115.1a", "400.3", "400.7");
    cases(&[
        // "Return target nonland permanent to its owner's hand. Each player mills two
        // cards."
        ("Winds of Rebuke", |t, n| {
            let theirs = stolen(t, P0, "Grizzly Bears", P1);
            let mine = t.battlefield(P0, "Sol Ring");
            t.battlefield(P1, "Forest");
            let a = lib(t, P0, &["Hill Giant", "Divination", "Craw Wurm"]);
            let b = lib(t, P1, &["Shock", "Swamp", "Craw Wurm"]);
            cast_resolve(t, P0, n, &[obj(theirs)]);
            slot(t, 0, &[theirs, mine], (1, 1));
            moved(t, &[theirs], Zone::Hand(P0));
            stayed(t, &[mine]);
            moved(t, &a[..2], Zone::Graveyard(P0));
            moved(t, &b[..2], Zone::Graveyard(P1));
            stayed(t, &[a[2], b[2]]);
            ruling!(
                "Winds of Rebuke",
                "No player loses cards from the top of their library"
            );
            let mut t2 = TestGame::new(2);
            let b = t2.battlefield(P1, "Grizzly Bears");
            cast_losing_target(&mut t2, n, b);
            assert_eq!((t2.library_size(P0), t2.library_size(P1)), (30, 30));
        }),
        // "Return target nonland permanent to its owner's hand. If that permanent had mana
        // value 3 or less, proliferate."
        ("Serum Snare", |t, n| {
            let three = t.battlefield(P1, "Centaur Courser");
            plus(t, three);
            let a = t.battlefield(P0, "Grizzly Bears");
            let b = t.battlefield(P1, "Grizzly Bears");
            plus(t, a);
            plus(t, b);
            t.battlefield(P1, "Forest");
            let bare = t.battlefield(P0, "Sol Ring");
            t.g.add_counters(pl(P1), "poison", 1, None);
            t.answer_choose(P0, &[obj(a), pl(P1)]);
            cast_resolve(t, P0, n, &[obj(three)]);
            slot(t, 0, &[three, a, b, bare], (1, 1));
            moved(t, &[three], Zone::Hand(P1));
            let pro = choices(t, P0, "proliferate");
            assert_eq!(pro.len(), 1, "mana value 3: proliferates once");
            same_set(&pro[0].0, &[obj(a), obj(b), pl(P1)], "what has a counter");
            assert_eq!((t.counters(a, "+1/+1"), t.counters(b, "+1/+1")), (2, 1));
            assert_eq!(t.g.player(P1).poison(), 2);
            let mut t2 = TestGame::new(2);
            let four = t2.battlefield(P1, "Hill Giant");
            let a = t2.battlefield(P0, "Grizzly Bears");
            plus(&mut t2, a);
            t2.answer_choose(P0, &[obj(a)]);
            cast_resolve(&mut t2, P0, n, &[obj(four)]);
            moved(&t2, &[four], Zone::Hand(P1));
            assert!(choices(&t2, P0, "proliferate").is_empty(), "mana value 4");
            assert_eq!(t2.counters(a, "+1/+1"), 1);
        }),
        // "Return target nontoken creature to its owner's hand. The Ring tempts you."
        ("Soothing of Sméagol", |t, n| {
            cast_resolve(t, P1, "Raise the Alarm", &[]);
            assert_eq!(tokens(t, P1, "Soldier").len(), 2);
            let theirs = stolen(t, P0, "Hill Giant", P1);
            let a = t.battlefield(P0, "Grizzly Bears");
            let b = t.battlefield(P0, "Llanowar Elves");
            t.battlefield(P0, "Sol Ring");
            t.answer_choose(P0, &[obj(b)]);
            cast_resolve(t, P0, n, &[obj(theirs)]);
            slot(t, 0, &[theirs, a, b], (1, 1));
            moved(t, &[theirs], Zone::Hand(P0));
            same_set(&last_offered(t), &objs(&[a, b]), "a creature you control");
            assert!(the_ring(&t.g, P0).is_some() && the_ring(&t.g, P1).is_none());
            assert_eq!(ring_bearer(&t.g, P0), Some(b));
            t.g.recompute();
            assert!(t.obj_now(b).chars.supertypes.contains(Supertype::Legendary));
            ruling!("Soothing of Sméagol", "The Ring won't tempt you.");
            let mut t2 = TestGame::new(2);
            let c = t2.battlefield(P1, "Hill Giant");
            t2.battlefield(P0, "Grizzly Bears");
            cast_losing_target(&mut t2, n, c);
            assert!(the_ring(&t2.g, P0).is_none());
        }),
        // "Return target permanent to its owner's hand. Its controller loses 3 life."
        ("Clutch of the Undercity", |t, n| {
            let theirs = stolen(t, P0, "Sol Ring", P1);
            let land = t.battlefield(P1, "Forest");
            let e = t.battlefield(P0, "Glorious Anthem");
            let c = pay(t, P0, n);
            cast_slots(t, c, &[&[theirs]]);
            offers(t, &objs(&[theirs, land, e]), &[pl(P0), pl(P1)]);
            moved(t, &[theirs], Zone::Hand(P0));
            stayed(t, &[land, e]);
            assert_eq!(
                (t.life(P0), t.life(P1)),
                (20, 17),
                "its controller, not its owner"
            );
        }),
        // "Return target permanent you control to its owner's hand. You gain 4 life."
        ("Narrow Escape", |t, n| {
            let borrowed = stolen(t, P1, "Hill Giant", P0);
            let land = t.battlefield(P0, "Forest");
            let lent = stolen(t, P0, "Sol Ring", P1);
            cast_resolve(t, P0, n, &[obj(borrowed)]);
            offers(t, &objs(&[borrowed, land]), &[obj(lent)]);
            moved(t, &[borrowed], Zone::Hand(P1));
            stayed(t, &[land, lent]);
            assert_eq!((t.life(P0), t.life(P1)), (24, 20));
        }),
    ]);
}

#[test]
fn proliferate_only_if_the_permanent_was_cheap_uses_its_last_known_mana_value() {
    cr!("608.2h", "701.34a");
    supported("Serum Snare");
    // The mana value is the permanent's as it last existed on the battlefield: a Clone
    // ({3}{U}) that was a copy of Grizzly Bears had mana value 2.
    let mut t = TestGame::new(2);
    let bear = t.battlefield(P1, "Grizzly Bears");
    t.answer_yes(P1, true);
    t.answer_choose(P1, &[obj(bear)]);
    let w = etb(&mut t, P1, "Clone");
    t.clear_answers();
    assert_eq!(t.obj_now(w).chars.name, "Grizzly Bears");
    let a = t.battlefield(P0, "Hill Giant");
    plus(&mut t, a);
    t.answer_choose(P0, &[obj(a)]);
    cast_resolve(&mut t, P0, "Serum Snare", &[obj(w)]);
    moved(&t, &[w], Zone::Hand(P1));
    assert_eq!(t.obj_now(w).chars.mana_value(), 4);
    assert_eq!(t.counters(a, "+1/+1"), 2);
}

#[test]
fn bounce_conditions_costs_and_groups() {
    cr!("608.2c", "115.1a", "400.3", "601.2f");
    cases(&[
        // "Delve. Return target nonland permanent you control and target nonland permanent
        // you don't control to their owners' hands."
        ("Rite of Undoing", |t, n| {
            cr!("702.66a");
            let mine = stolen(t, P1, "Grizzly Bears", P0);
            let own = t.battlefield(P0, "Sol Ring");
            let theirs = t.battlefield(P1, "Hill Giant");
            let other = t.battlefield(P1, "Glorious Anthem");
            t.battlefield(P1, "Forest");
            let gy: Vec<_> = (0..3).map(|_| t.graveyard(P0, "Shock")).collect();
            // {4}{U}: two lands and the {U}, and two cards exiled for the other {2}.
            t.lands(P0, "Wastes", 2);
            t.battlefield(P0, "Island");
            let c = t.hand(P0, n);
            t.answer_choose(P0, &objs(&gy[..2]));
            cast_slots(t, c, &[&[mine], &[theirs]]);
            slot(t, 0, &[mine, own], (1, 1));
            slot(t, 1, &[theirs, other], (1, 1));
            moved(t, &[mine, theirs], Zone::Hand(P1));
            stayed(t, &[own, other, gy[2]]);
            moved(t, &gy[..2], Zone::Exile);
            assert_eq!(lands_left(t, P0), 0);
            // One card short.
            let mut t2 = TestGame::new(2);
            let a = t2.battlefield(P0, "Sol Ring");
            t2.g.objects[a.0 as usize].tapped = true;
            let b = t2.battlefield(P1, "Hill Giant");
            t2.graveyard(P0, "Shock");
            t2.lands(P0, "Wastes", 2);
            t2.battlefield(P0, "Island");
            let c = t2.hand(P0, n);
            assert!(t2.cast(P0, c).target(a).target(b).try_go().is_err());
            t2.clear_answers();
            t2.graveyard(P0, "Shock");
            t2.cast(P0, c).target(a).target(b).go();
            t2.resolve_all();
            moved(&t2, &[a], Zone::Hand(P0));
        }),
        // "Return target permanent to its owner's hand if that permanent shares a color
        // with the most common color among all permanents or a color tied for most common."
        ("Barrin's Unmaking", |t, n| {
            cr!("105.2");
            let red = stolen(t, P0, "Hill Giant", P1);
            let g1 = t.battlefield(P0, "Grizzly Bears");
            let g2 = t.battlefield(P1, "Grizzly Bears");
            let ring = t.battlefield(P1, "Sol Ring");
            let land = t.battlefield(P1, "Forest");
            cast_resolve(t, P0, n, &[obj(red)]);
            offers(t, &objs(&[red, g1, g2, ring, land]), &[pl(P1)]);
            stayed(t, &[red]);
            // Two red, two green: tied.
            let r2 = t.battlefield(P1, "Goblin Piker");
            cast_resolve(t, P0, n, &[obj(red)]);
            moved(t, &[red], Zone::Hand(P0));
            // One red, two green.
            cast_resolve(t, P0, n, &[obj(r2)]);
            stayed(t, &[r2]);
            cast_resolve(t, P0, n, &[obj(ring)]);
            stayed(t, &[ring]);
            // A green and white creature shares green, and counts for both colors.
            let gw = t.battlefield(P1, "Watchwolf");
            cast_resolve(t, P0, n, &[obj(gw)]);
            moved(t, &[gw], Zone::Hand(P1));
            cast_resolve(t, P0, n, &[obj(g2)]);
            moved(t, &[g2], Zone::Hand(P1));
        }),
        // "Return target [Wolf or Werewolf] creature to its owner's hand. / Draw a card."
        // Cleave {3}{U}.
        ("Lunar Rejection", |t, n| {
            cr!("702.148a");
            let wolf = t.battlefield(P0, "Wyluli Wolf");
            let were = stolen(t, P0, "Greater Werewolf", P1);
            let bear = t.battlefield(P1, "Grizzly Bears");
            // An artifact that is every creature type, but isn't a creature.
            t.battlefield(P1, "Firdoch Core");
            let top = lib(t, P0, &["Hill Giant"]);
            cast_resolve(t, P0, n, &[obj(were)]);
            slot(t, 0, &[wolf, were], (1, 1));
            moved(t, &[were, top[0]], Zone::Hand(P0));
            assert_eq!(t.hand_size(P0), 2);
            // Cleaved: any creature, for {3}{U}.
            let c = t.hand(P0, n);
            let cleave = CastMethod::Keyword(KeywordKind::Cleave);
            t.battlefield(P0, "Island");
            t.lands(P0, "Wastes", 2);
            assert!(t
                .cast(P0, c)
                .method(cleave.clone())
                .target(bear)
                .try_go()
                .is_err());
            t.clear_answers();
            t.lands(P0, "Wastes", 1);
            let k = slots(t, P0).len();
            t.cast(P0, c).method(cleave).target(bear).go();
            slot(t, k, &[wolf, bear], (1, 1));
            t.resolve_all();
            moved(t, &[bear], Zone::Hand(P1));
            assert_eq!(t.hand_size(P0), 3, "draws a card");
            assert_eq!(lands_left(t, P0), 0);
        }),
        // "Return to their owners' hands all creatures with toughness less than or equal
        // to the number of Islands you control."
        ("Engulf the Shore", |t, n| {
            t.battlefield(P0, "Tropical Island");
            t.lands(P1, "Island", 3);
            let own = t.battlefield(P0, "Grizzly Bears");
            let borrowed = stolen(t, P1, "Goblin Piker", P0);
            let small = t.battlefield(P1, "Llanowar Elves");
            let big = t.battlefield(P1, "Hill Giant");
            let grown = t.battlefield(P1, "Grizzly Bears");
            plus(t, grown);
            let ring = t.battlefield(P1, "Sol Ring");
            // The Island that pays {U} is the second one.
            cast_resolve(t, P0, n, &[]);
            assert!(slots(t, P0).is_empty(), "no targets");
            moved(t, &[own], Zone::Hand(P0));
            assert_eq!(t.zone(borrowed), Zone::Hand(P1));
            // Goblin Piker is 2/1.
            moved(t, &[borrowed, small], Zone::Hand(P1));
            stayed(t, &[big, grown, ring]);
        }),
        // "Return up to three target creatures and/or enchantments to their owners' hands."
        ("Sea God's Scorn", |t, n| {
            let a = t.battlefield(P1, "Grizzly Bears");
            let e = t.battlefield(P0, "Glorious Anthem");
            let s = stolen(t, P1, "Hill Giant", P0);
            let d = t.battlefield(P1, "Glorious Anthem");
            t.battlefield(P1, "Sol Ring");
            t.battlefield(P1, "Forest");
            let c = pay(t, P0, n);
            cast_slots(t, c, &[&[a, e, s]]);
            slot(t, 0, &[a, e, s, d], (0, 3));
            moved(t, &[a, s], Zone::Hand(P1));
            moved(t, &[e], Zone::Hand(P0));
            stayed(t, &[d]);
        }),
        // "Return up to two target nonland permanents to their owners' hands."
        ("Quicksilver Geyser", |t, n| {
            let a = stolen(t, P0, "Grizzly Bears", P1);
            let e = t.battlefield(P1, "Glorious Anthem");
            let r = t.battlefield(P0, "Sol Ring");
            t.battlefield(P1, "Forest");
            let c = pay(t, P0, n);
            cast_slots(t, c, &[&[a, e]]);
            slot(t, 0, &[a, e, r], (0, 2));
            moved(t, &[a], Zone::Hand(P0));
            moved(t, &[e], Zone::Hand(P1));
            stayed(t, &[r]);
            // "Up to": none.
            let c = pay(t, P0, n);
            cast_slots(t, c, &[&[]]);
            stayed(t, &[r]);
            assert_eq!(gy(t, P0).len(), 2);
        }),
    ]);
}

#[test]
fn bounce_up_to_two_creatures_and_cards() {
    cr!("608.2c", "115.1a", "115.6", "400.3", "121.1");
    cases(&[
        // "As an additional cost to cast this spell, waterbend {5}. / Return up to two
        // target creatures to their owners' hands. Draw two cards."
        ("Water Whip", |t, n| {
            cr!("701.67a");
            ruling!(
                "Water Whip",
                "You can tap any untapped creature or artifact you control to pay a waterbend cost, even one you haven't controlled continuously since the beginning of your most recent turn."
            );
            let a = t.battlefield(P1, "Grizzly Bears");
            let s = stolen(t, P0, "Hill Giant", P1);
            let d = t.battlefield(P1, "Llanowar Elves");
            let sick = t.battlefield_sick(P0, "Craw Wurm");
            let jars: Vec<_> = (0..3).map(|_| t.battlefield(P0, "Welding Jar")).collect();
            t.lands(P0, "Island", 2);
            let c = t.hand(P0, n);
            // {U}{U} and four permanents to tap: {1} short.
            assert!(t.cast(P0, c).targets(&objs(&[a, s])).try_go().is_err());
            t.clear_answers();
            let jar = t.battlefield(P0, "Welding Jar");
            let k = slots(t, P0).len();
            t.answer_choose(P0, &objs(&[sick, jars[0], jars[1], jars[2], jar]));
            cast_slots(t, c, &[&[a, s]]);
            slot(t, k, &[a, s, d, sick], (0, 2));
            assert!([sick, jar, jars[0], jars[1], jars[2]]
                .iter()
                .all(|i| tapped(t, *i)));
            assert_eq!(lands_left(t, P0), 0);
            moved(t, &[a], Zone::Hand(P1));
            moved(t, &[s], Zone::Hand(P0));
            stayed(t, &[d]);
            assert_eq!(t.hand_size(P0), 3, "the Giant and two cards drawn");
        }),
        // "Return up to two target creatures to their owners' hands. Draw two cards, then
        // discard a card."
        ("Calamitous Tide", |t, n| {
            let a = t.battlefield(P1, "Grizzly Bears");
            let s = stolen(t, P0, "Hill Giant", P1);
            let d = t.battlefield(P1, "Llanowar Elves");
            t.battlefield(P1, "Sol Ring");
            let held = t.hand(P0, "Divination");
            let top = lib(t, P0, &["Shock", "Swamp", "Craw Wurm"]);
            t.answer_choose_moved(P0, &[obj(top[1])]);
            let c = pay(t, P0, n);
            cast_slots(t, c, &[&[a, s]]);
            slot(t, 0, &[a, s, d], (0, 2));
            moved(t, &[a], Zone::Hand(P1));
            moved(t, &[s, top[0]], Zone::Hand(P0));
            moved(t, &[top[1]], Zone::Graveyard(P0));
            stayed(t, &[d, held, top[2]]);
            assert_eq!(last_offered(t).len(), 4, "any card in hand is discarded");
            // No target: still draws and discards.
            let mut t2 = TestGame::new(2);
            let c = pay(&mut t2, P0, n);
            cast_slots(&mut t2, c, &[&[]]);
            assert_eq!((t2.hand_size(P0), t2.graveyard_size(P0)), (1, 2));
            ruling!("Calamitous Tide", "You won’t draw or discard any cards");
            let mut t3 = TestGame::new(2);
            let b = t3.battlefield(P1, "Grizzly Bears");
            t3.hand(P0, "Divination");
            cast_losing_target(&mut t3, n, b);
            assert_eq!((t3.hand_size(P0), t3.graveyard_size(P0)), (1, 1));
        }),
        // "Return up to two target creatures to their owners' hands. Scry 1. The Ring
        // tempts you."
        ("Horses of the Bruinen", |t, n| {
            cr!("701.54a", "701.22a");
            let a = t.battlefield(P1, "Grizzly Bears");
            let s = stolen(t, P0, "Hill Giant", P1);
            let d = t.battlefield(P1, "Llanowar Elves");
            let m1 = t.battlefield(P0, "Craw Wurm");
            let m2 = t.battlefield(P0, "Grizzly Bears");
            t.battlefield(P1, "Sol Ring");
            let top = lib(t, P0, &["Shock", "Swamp"]);
            t.answer(P0, DecisionKind::Scry, Answer::Split(vec![], vec![top[0]]));
            t.answer_choose(P0, &[obj(m2)]);
            let c = pay(t, P0, n);
            cast_slots(t, c, &[&[a, s]]);
            slot(t, 0, &[a, s, d, m1, m2], (0, 2));
            moved(t, &[a], Zone::Hand(P1));
            moved(t, &[s], Zone::Hand(P0));
            stayed(t, &[d]);
            assert_eq!(scries(t), vec![1]);
            assert_eq!(t.obj_now(self::top(t, P0)).chars.name, "Swamp");
            assert_eq!(t.g.player(P0).library[0], t.g.current(top[0]), "the bottom");
            same_set(&last_offered(t), &objs(&[m1, m2]), "a creature you control");
            assert_eq!(ring_bearer(&t.g, P0), Some(m2));
            // The Ring tempts you even without a creature.
            ruling!(
                "Horses of the Bruinen",
                "The Ring can tempt you even if you don't control a creature."
            );
            let mut t2 = TestGame::new(2);
            let c = pay(&mut t2, P0, n);
            cast_slots(&mut t2, c, &[&[]]);
            assert!(the_ring(&t2.g, P0).is_some());
            assert_eq!(ring_bearer(&t2.g, P0), None);
        }),
        // "Return up to two target creatures your opponents control to their owners'
        // hands. Target player draws two cards."
        ("Roiling Waters", |t, n| {
            *t = TestGame::new(3);
            let a = t.battlefield(P1, "Grizzly Bears");
            let b = t.battlefield(P2, "Grizzly Bears");
            let s = stolen(t, P0, "Hill Giant", P2);
            stolen(t, P1, "Craw Wurm", P0);
            t.battlefield(P1, "Sol Ring");
            t.answer_targets(P0, &objs(&[a, s]));
            t.answer_targets(P0, &[pl(P2)]);
            let c = pay(t, P0, n);
            t.cast(P0, c).go();
            t.resolve_all();
            slot(t, 0, &[a, b, s], (0, 2));
            let who = &slots(t, P0)[1];
            same_set(&who.0, &[pl(P0), pl(P1), pl(P2)], "target player");
            assert_eq!((who.1, who.2), (1, 1));
            moved(t, &[a], Zone::Hand(P1));
            moved(t, &[s], Zone::Hand(P0));
            stayed(t, &[b]);
            assert_eq!(t.hand_size(P2), 2);
            assert_eq!((t.hand_size(P0), t.hand_size(P1)), (1, 1), "no cards drawn");
        }),
    ]);
}

#[test]
fn bilbos_gambit_returns_a_spell_and_stops_casting() {
    cr!("702.174h", "702.174k", "400.7", "115.5");
    let n = "Bilbo's Gambit";
    supported(n);
    // "Gift a Treasure. Return target spell to its owner's hand. If the gift was promised,
    // players can't cast spells this turn."
    for promise in [false, true] {
        let mut t = TestGame::new(2);
        let pinger = t.battlefield(P1, "Prodigal Pyromancer");
        t.lands(P1, "Mountain", 2);
        let bolt = t.hand(P1, "Lightning Bolt");
        t.activate(P1, pinger, 0, &[pl(P0)]).unwrap();
        let spell = t.cast(P1, bolt).target(P0).go();
        let c = pay(&mut t, P0, n);
        t.cast(P0, c).kicked(promise).target(spell).go();
        slot(&t, 0, &[spell], (1, 1));
        t.resolve();
        moved(&t, &[spell], Zone::Hand(P1));
        assert_eq!(all_tokens(&t, P1).len(), promise as usize);
        assert!(all_tokens(&t, P0).is_empty());
        t.resolve_all();
        assert_eq!(t.life(P0), 19, "only the ability resolved");
        // P1 has a Mountain left; P0 a Shock and a Mountain.
        t.battlefield(P0, "Mountain");
        let shock = t.hand(P0, "Shock");
        let bolt = t.g.current(bolt);
        if promise {
            let gift = assert_tokens(&t, P1, 1, "Treasure", None, &[], CardType::Artifact)[0];
            trial(&mut t, |t| treasure_works(t, P1, gift));
            assert!(t.cast(P1, bolt).target(P0).try_go().is_err());
            assert!(t.cast(P0, shock).target(P1).try_go().is_err());
            t.clear_answers();
            after_turn(&mut t);
        }
        t.cast(P1, bolt).target(P0).go();
        t.cast(P0, shock).target(P1).go();
        t.resolve_all();
        assert_eq!((t.life(P0), t.life(P1)), (16, 18), "this turn only");
    }
}

/// Casts a "Return target permanent card from your graveyard to your hand" spell with cards
/// that aren't permanent cards and an opponent's card as decoys.
fn permanent_regrowth(t: &mut TestGame, n: &str) {
    // A card of each permanent type (CR 110.4a).
    let a = [
        "Forest",
        "Grizzly Bears",
        "Sol Ring",
        "Ajani Goldmane",
        "Invasion of Segovia",
    ]
    .map(|k| t.graveyard(P0, k));
    let b = t.graveyard(P0, "Glorious Anthem");
    let i = t.graveyard(P0, "Shock");
    let s = t.graveyard(P0, "Divination");
    let theirs = t.graveyard(P1, "Grizzly Bears");
    let c = pay(t, P0, n);
    cast_slots(t, c, &[&[b]]);
    slot(t, 0, &[&a[..], &[b]].concat(), (1, 1));
    moved(t, &[b], Zone::Hand(P0));
    stayed(t, &a);
    stayed(t, &[i, s, theirs]);
}

#[test]
fn return_a_permanent_card_from_your_graveyard() {
    cr!("608.2c", "115.1a", "400.7", "110.4a");
    cases(&[
        // "Return target permanent card from your graveyard to your hand. Proliferate."
        ("Unnatural Restoration", |t, n| {
            cr!("701.34a");
            let x = t.battlefield(P0, "Grizzly Bears");
            let y = t.battlefield(P1, "Grizzly Bears");
            t.battlefield(P1, "Hill Giant");
            plus(t, x);
            plus(t, y);
            t.answer_choose(P0, &[obj(y)]);
            permanent_regrowth(t, n);
            let pro = choices(t, P0, "proliferate");
            assert_eq!(pro.len(), 1);
            same_set(&pro[0].0, &objs(&[x, y]), "what has a counter");
            assert_eq!((t.counters(x, "+1/+1"), t.counters(y, "+1/+1")), (1, 2));
        }),
        // "Return target permanent card from your graveyard to your hand. You gain 4
        // life."
        ("Restore with Empathy", |t, n| {
            permanent_regrowth(t, n);
            assert_eq!((t.life(P0), t.life(P1)), (24, 20));
        }),
        // "Gift a card. Return target permanent card from your graveyard to your hand. If
        // the gift was promised, instead return two target permanent cards from your
        // graveyard to your hand."
        ("Peerless Recycling", |t, n| {
            cr!("702.174e", "702.174k", "601.2c");
            t.answer(P0, DecisionKind::OptionalCost, Answer::Bool(false));
            permanent_regrowth(t, n);
            assert_eq!((t.hand_size(P0), t.hand_size(P1)), (1, 0), "no gift");
            ruling!(
                "Peerless Recycling",
                "You ignore these targeting requirements if the gifts aren’t promised for those spells"
            );
            // Promised: two.
            let mut t2 = TestGame::new(2);
            let a = t2.graveyard(P0, "Forest");
            t2.graveyard(P0, "Shock");
            t2.graveyard(P1, "Grizzly Bears");
            let c = pay(&mut t2, P0, n);
            // One permanent card isn't two targets.
            super::vg5_return::no_kicker(&mut t2, c, a);
            let b = t2.graveyard(P0, "Glorious Anthem");
            let d = t2.graveyard(P0, "Grizzly Bears");
            let gift = lib(&mut t2, P1, &["Craw Wurm"]);
            let k = slots(&t2, P0).len();
            t2.cast(P0, c).kicked(true).targets(&objs(&[a, b])).go();
            t2.resolve_all();
            slot(&t2, k, &[a, b, d], (2, 2));
            assert_eq!(slots(&t2, P0).len(), k + 1, "instead of the one target");
            moved(&t2, &[a, b], Zone::Hand(P0));
            stayed(&t2, &[d]);
            moved(&t2, &gift, Zone::Hand(P1));
            assert_eq!((t2.hand_size(P0), t2.hand_size(P1)), (2, 1));
        }),
    ]);
}
