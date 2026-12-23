//! Structure-coverage tests (item `verified-gap-5`): instants and sorceries that pump or
//! shrink groups of creatures — every creature, any number of targets (strive), attacking
//! creatures, a creature type — and modal pumps, each alone keeping a
//! round-trip card from being verified. Each case checks the affected creatures, a decoy
//! for every filter and target restriction, both sides of every condition, what a kicker,
//! entwine, strive or teamwork cost pays for, and that the effect ends with the turn.

use super::structure_activated_2::act;
use super::vg5_common::*;
use super::vg5_costs_common::chose_from;
use mtg_engine::decision::{Answer, Decision};
use mtg_engine::keywords::KeywordKind;
use mtg_engine::object::{CastMethod, Zone};
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::types::CardType;
use mtg_engine::*;

use KeywordKind as K;

/// Asserts each creature's power and toughness.
#[track_caller]
pub fn pts(t: &mut TestGame, want: &[(ObjectId, (i32, i32))], why: &str) {
    t.g.recompute();
    for (id, pt) in want {
        let name = t.obj_now(*id).chars.name.clone();
        assert!(t.on_battlefield(*id), "{name} is on the battlefield: {why}");
        assert_eq!(t.pt(*id), *pt, "{name}: {why}");
    }
}

/// The number of `p`'s untapped lands.
pub fn untapped_lands(t: &TestGame, p: PlayerId) -> usize {
    t.g.battlefield
        .iter()
        .filter(|id| {
            let o = t.obj_now(**id);
            o.controller == p && o.is(CardType::Land) && !o.tapped
        })
        .count()
}

/// The number of yes/no questions `p` has been asked.
pub fn yes_nos(t: &TestGame, p: PlayerId) -> usize {
    t.asked()
        .iter()
        .filter(|(q, d)| *q == p && matches!(d, Decision::YesNo { .. }))
        .count()
}

/// The number of optional costs (a kicker, teamwork) `p` has been asked about: one that
/// can't be paid isn't a choice.
pub fn optional_costs(t: &TestGame, p: PlayerId) -> usize {
    t.asked()
        .iter()
        .filter(|(q, d)| *q == p && matches!(d, Decision::OptionalCost { .. }))
        .count()
}

/// Casts the kicker (or entwine) spell `n` from P0's hand with the lands for its mana cost
/// and `extra` untapped, paying the optional cost if `yes`; checks that exactly the lands of
/// what was paid are tapped, and resolves the stack.
pub fn cast_kicked(
    t: &mut TestGame,
    n: &str,
    extra: &[&str],
    yes: bool,
    modes: &[usize],
    targets: &[Entity],
) {
    let before = untapped_lands(t, P0);
    let c = pay(t, P0, n);
    for l in extra {
        t.battlefield(P0, l);
    }
    for e in targets {
        t.answer_targets(P0, &[*e]);
    }
    let mut b = t.cast(P0, c).kicked(yes);
    if !modes.is_empty() {
        b = b.modes(modes);
    }
    b.go();
    let left = before + if yes { 0 } else { extra.len() };
    assert_eq!(untapped_lands(t, P0), left, "the lands not needed");
    t.resolve_all();
    t.clear_answers();
}

/// P0's Treasure tokens, from an entering Prosperous Pirates (a 3/4 that creates two).
pub fn two_treasures(t: &mut TestGame) -> Vec<ObjectId> {
    etb(t, P0, "Prosperous Pirates");
    let ts = tokens(t, P0, "Treasure");
    assert_eq!(ts.len(), 2);
    ts
}

/// P0 sacrifices the Treasure `id` for mana (left in the mana pool).
pub fn crack(t: &mut TestGame, id: ObjectId) {
    act(t, P0, id, "add one mana", &[]).expect("the Treasure's mana ability");
    assert!(!t.on_battlefield(id), "sacrificed");
}

/// Checks that P0 investigated once, and uses the Clue: "{2}, Sacrifice this token: Draw a
/// card."
pub fn use_clue(t: &mut TestGame) {
    let ts = assert_tokens(t, P0, 1, "Clue", None, &[], CardType::Artifact);
    let clue = ts[0];
    assert!(all_tokens(t, P1).is_empty(), "only its controller's");
    assert!(
        act(t, P0, clue, "draw a card", &[]).is_err(),
        "it costs {{2}}"
    );
    let h = t.hand_size(P0);
    t.lands(P0, "Wastes", 2);
    act(t, P0, clue, "draw a card", &[]).unwrap();
    assert_eq!(untapped_lands(t, P0), 0, "{{2}} paid");
    assert!(!t.on_battlefield(clue), "sacrificed");
    t.resolve_all();
    assert_eq!(t.hand_size(P0), h + 1);
}

/// P0 casts a strive spell ("This spell costs {2}{C} more to cast for each target beyond the
/// first. Any number of target creatures each get +dp/+dt and gain `k`"): two targets cost
/// {C} plus {2}{C}, no more and no less.
fn strive(t: &mut TestGame, n: &str, land: &str, d: (i32, i32), k: K) {
    let a = t.battlefield(P0, "Grizzly Bears");
    let b = t.battlefield(P1, "Hill Giant");
    let c = t.battlefield(P1, "Craw Wurm");
    let ring = t.battlefield(P1, "Sol Ring");
    t.lands(P0, land, 2);
    let w = t.battlefield(P0, "Wastes");
    let s = t.hand(P0, n);
    // {2}{C} more for the second target: three lands aren't enough.
    let r = t.cast(P0, s).targets(&[obj(a), obj(b)]).try_go();
    if let Ok(id) = r {
        let ch = &t.obj_now(id).stack.as_ref().unwrap().chosen[0].targets[0];
        panic!("cast with three lands for {ch:?}");
    }
    t.clear_answers();
    assert!(!tapped(t, w), "nothing was paid");
    assert!(t.in_hand(P0, n));
    t.battlefield(P0, "Wastes");
    t.cast(P0, s).targets(&[obj(a), obj(b)]).go();
    assert_eq!(untapped_lands(t, P0), 0, "{{C}} and {{2}}{{C}} paid");
    offers(t, &[obj(a), obj(b), obj(c)], &[obj(ring), pl(P0), pl(P1)]);
    t.resolve_all();
    pts(
        t,
        &[
            (a, (2 + d.0, 2 + d.1)),
            (b, (3 + d.0, 3 + d.1)),
            (c, (6, 4)),
        ],
        "both targets, not the third creature",
    );
    assert!(kw(t, a, k) && kw(t, b, k) && !kw(t, c, k));
    works(t, a, &[k]);
    after_turn(t);
    pts(t, &[(a, (2, 2)), (b, (3, 3))], "until end of turn");
    assert!(!kw(t, a, k) && !kw(t, b, k));
}

#[test]
fn all_creatures() {
    cr!("611.2c", "608.2h", "514.2", "613.4c");
    cases(&[
        // "Domain — All creatures get -1/-1 until end of turn for each basic land type among
        // lands you control."
        ("Planar Despair", |t, n| {
            ruling!(
                "Planar Despair",
                "not how many lands you control or how many of any type"
            );
            ruling!(
                "Planar Despair",
                "Land types other than basic land types (such as Desert) don't contribute"
            );
            let mine = t.battlefield(P0, "Craw Wurm");
            let giant = t.battlefield(P1, "Hill Giant");
            let bears = t.battlefield(P1, "Grizzly Bears");
            // Two Swamps (and three Wastes, no basic land type) pay for it; one land with
            // two of the types; a Desert; an opponent's Island and Mountain.
            t.battlefield(P0, "Bayou");
            t.battlefield(P0, "Desert");
            t.battlefield(P1, "Island");
            t.battlefield(P1, "Mountain");
            let copter = t.battlefield(P0, "Smuggler's Copter");
            cast_resolve(t, P0, n, &[]);
            pts(
                t,
                &[(mine, (4, 2)), (giant, (1, 1))],
                "Swamp and Forest: -2/-2",
            );
            crewed_later(t, copter);
            assert!(!t.on_battlefield(bears), "toughness 0");
            // Fixed as it resolved: another type and another creature change nothing.
            t.battlefield(P0, "Plains");
            let late = t.battlefield(P1, "Hill Giant");
            pts(t, &[(mine, (4, 2)), (late, (3, 3))], "after it resolved");
            after_turn(t);
            pts(t, &[(mine, (6, 4)), (giant, (3, 3))], "until end of turn");
        }),
        // "All creatures get -X/-X until end of turn, where X is the number of card types
        // among cards in your graveyard."
        ("Deluge of Doom", |t, n| {
            let mine = t.battlefield(P0, "Craw Wurm");
            let angel = t.battlefield(P1, "Serra Angel");
            let giant = t.battlefield(P1, "Hill Giant");
            // Artifact, creature (twice) and land: three types on four cards.
            for x in ["Ornithopter", "Grizzly Bears", "Forest", "Island"] {
                t.graveyard(P0, x);
            }
            t.graveyard(P1, "Lightning Bolt");
            t.graveyard(P1, "Glorious Anthem");
            let copter = t.battlefield(P0, "Smuggler's Copter");
            cast_resolve(t, P0, n, &[]);
            pts(
                t,
                &[(mine, (3, 1)), (angel, (1, 1))],
                "three card types; the spell itself isn't in the graveyard yet",
            );
            crewed_later(t, copter);
            assert!(!t.on_battlefield(giant), "toughness 0");
            t.graveyard(P0, "Lightning Bolt");
            let late = t.battlefield(P0, "Hill Giant");
            pts(t, &[(mine, (3, 1)), (late, (3, 3))], "after it resolved");
            after_turn(t);
            pts(t, &[(mine, (6, 4)), (angel, (4, 4))], "until end of turn");
        }),
        // "Domain — Each creature gets -X/-X until end of turn, where X is 1 plus the number
        // of basic land types among lands you control."
        ("Drag to the Bottom", |t, n| {
            ruling!(
                "Drag to the Bottom",
                "Domain abilities count the number of basic land types among lands you control"
            );
            let mine = t.battlefield(P0, "Craw Wurm");
            let angel = t.battlefield(P1, "Serra Angel");
            let giant = t.battlefield(P1, "Hill Giant");
            t.battlefield(P0, "Forest");
            t.battlefield(P0, "Desert");
            t.battlefield(P1, "Island");
            let copter = t.battlefield(P0, "Smuggler's Copter");
            cast_resolve(t, P0, n, &[]);
            pts(
                t,
                &[(mine, (3, 1)), (angel, (1, 1))],
                "1 plus Swamp and Forest: -3/-3",
            );
            crewed_later(t, copter);
            assert!(!t.on_battlefield(giant), "toughness 0");
            t.battlefield(P0, "Plains");
            let late = t.battlefield(P0, "Hill Giant");
            pts(t, &[(mine, (3, 1)), (late, (3, 3))], "after it resolved");
            after_turn(t);
            pts(t, &[(mine, (6, 4)), (angel, (4, 4))], "until end of turn");
        }),
        // "Each non-Dragon creature gets -X/-X until end of turn. (Then shuffle this card
        // into its owner's library.)"
        ("Scavenger Regent // Exude Toxin", |t, n| {
            cr!("107.3a", "721.3d");
            ruling!(
                "Scavenger Regent // Exude Toxin",
                "its controller shuffles it into its owner’s library instead of putting it into its owner’s graveyard"
            );
            let mine = t.battlefield(P0, "Craw Wurm");
            let giant = t.battlefield(P1, "Hill Giant");
            let bears = t.battlefield(P1, "Grizzly Bears");
            let whelp = t.battlefield(P0, "Dragon Whelp");
            let shivan = t.battlefield(P1, "Shivan Dragon");
            let copter = t.battlefield(P0, "Smuggler's Copter");
            t.lands(P0, "Swamp", 2);
            t.lands(P0, "Wastes", 2);
            let c = t.hand(P0, n);
            let lib = t.library_size(P0);
            // {X}{B}{B} with X = 2.
            t.cast(P0, c).method(CastMethod::Half(1)).x(2).go();
            assert_eq!(untapped_lands(t, P0), 0, "{{2}}{{B}}{{B}} paid");
            t.resolve_all();
            pts(t, &[(mine, (4, 2)), (giant, (1, 1))], "X = 2");
            assert!(!t.on_battlefield(bears), "toughness 0");
            pts(t, &[(whelp, (2, 3)), (shivan, (5, 5))], "Dragons");
            crewed_later(t, copter);
            assert_eq!(t.library_size(P0), lib + 1);
            assert_eq!(t.zone(c), Zone::Library(P0), "shuffled into the library");
            assert!(shuffled(t, P0));
            after_turn(t);
            pts(t, &[(mine, (6, 4)), (giant, (3, 3))], "until end of turn");
        }),
        // "Each non-Vampire creature gets -X/-X until end of turn, where X is the number of
        // Vampires you control."
        ("Olivia's Wrath", |t, n| {
            let mine = t.battlefield(P0, "Craw Wurm");
            let giant = t.battlefield(P1, "Hill Giant");
            let bears = t.battlefield(P1, "Grizzly Bears");
            let v1 = t.battlefield(P0, "Vampire Noble");
            let v2 = t.battlefield(P0, "Highborn Vampire");
            let theirs = t.battlefield(P1, "Barony Vampire");
            let copter = t.battlefield(P0, "Smuggler's Copter");
            cast_resolve(t, P0, n, &[]);
            pts(
                t,
                &[(mine, (4, 2)), (giant, (1, 1))],
                "two Vampires you control",
            );
            assert!(!t.on_battlefield(bears), "toughness 0");
            pts(
                t,
                &[(v1, (3, 2)), (v2, (4, 3)), (theirs, (3, 2))],
                "Vampires",
            );
            crewed_later(t, copter);
            kill(t, v1);
            pts(t, &[(mine, (4, 2))], "X was fixed as it resolved");
            after_turn(t);
            pts(t, &[(mine, (6, 4)), (giant, (3, 3))], "until end of turn");
        }),
    ]);
}

#[test]
fn strive_any_number_of_targets() {
    cr!("601.2c", "601.2f", "608.2b", "514.2");
    cases(&[
        // "Strive — This spell costs {2}{U} more to cast for each target beyond the first.
        // Any number of target creatures each get +1/+1 and gain flying until end of turn."
        ("Aerial Formation", |t, n| {
            strive(t, n, "Island", (1, 1), K::Flying);
            ruling!(
                "Aerial Formation",
                "the spell will resolve and affect only those legal targets"
            );
            *t = TestGame::new(2);
            let a = t.battlefield(P0, "Grizzly Bears");
            let b = t.battlefield(P0, "Hill Giant");
            t.lands(P0, "Island", 4);
            let s = t.hand(P0, n);
            t.cast(P0, s).targets(&[obj(a), obj(b)]).go();
            t.g.move_object(a, Zone::Exile, mtg_engine::events::MoveCause::Effect, None);
            t.resolve_all();
            pts(t, &[(b, (4, 4))], "the target still legal");
            assert!(kw(t, b, K::Flying));
        }),
        // "Strive — This spell costs {2}{B} more to cast for each target beyond the first.
        // Any number of target creatures each get +1/+0 and gain lifelink until end of turn."
        ("Cruel Feeding", |t, n| {
            strive(t, n, "Swamp", (1, 0), K::Lifelink);
            ruling!(
                "Cruel Feeding",
                "It's legal to cast such a spell with no targets"
            );
            *t = TestGame::new(2);
            let a = t.battlefield(P0, "Grizzly Bears");
            t.battlefield(P0, "Swamp");
            let s = t.hand(P0, n);
            t.cast(P0, s).targets(&[]).go();
            assert_eq!(untapped_lands(t, P0), 0, "{{B}} paid");
            t.resolve_all();
            assert!(t.in_graveyard(P0, n));
            pts(t, &[(a, (2, 2))], "not a target");
            // One target: only {B}. The lifelink works.
            let s = pay(t, P0, n);
            t.cast(P0, s).targets(&[obj(a)]).go();
            assert_eq!(untapped_lands(t, P0), 0);
            t.resolve_all();
            attack_p1(t, &[a]);
            assert_eq!((t.life(P0), t.life(P1)), (23, 17));
        }),
        // "Strive — This spell costs {2}{R} more to cast for each target beyond the first.
        // Any number of target creatures each get +2/+0 and gain trample until end of turn."
        ("Rouse the Mob", |t, n| {
            strive(t, n, "Mountain", (2, 0), K::Trample);
            ruling!(
                "Rouse the Mob",
                "The mana cost and mana value of strive spells don't change"
            );
            *t = TestGame::new(2);
            let cs: Vec<Entity> = (0..3)
                .map(|_| obj(t.battlefield(P0, "Grizzly Bears")))
                .collect();
            t.lands(P0, "Mountain", 7);
            let s = t.hand(P0, n);
            let id = t.cast(P0, s).targets(&cs).go();
            assert_eq!(untapped_lands(t, P0), 0, "{{R}} and twice {{2}}{{R}}");
            assert_eq!(t.obj_now(id).chars.mana_value(), 1);
            t.resolve_all();
            for c in cs {
                let Entity::Object(c) = c else { unreachable!() };
                pts(t, &[(c, (4, 2))], "three targets");
            }
        }),
    ]);
}

#[test]
fn attacking_creatures_and_creature_type() {
    cr!("508.1b", "506.3", "508.6", "611.2c", "514.2");
    cases(&[
        // "Attacking creatures get +X/+0 until end of turn, where X is the number of players
        // being attacked. / Draw a card."
        ("Pack Attack", |t, n| {
            // Two creatures attack P1, one P2, and one P3's planeswalker: X is 2. P3 isn't
            // being attacked: CR 802.4 names a player who's being attacked and one who
            // controls a planeswalker that's being attacked apart, and so does the ruling on
            // the same words of Commander Liara Portyr (2022-06-10, cited in
            // `tests/rulings/r_p047_dnd.rs`).
            *t = TestGame::new(4);
            let a = t.battlefield(P0, "Grizzly Bears");
            let b = t.battlefield(P0, "Hill Giant");
            let c = t.battlefield(P0, "Elite Vanguard");
            let d = t.battlefield(P0, "Craw Wurm");
            let home = t.battlefield(P0, "Grizzly Bears");
            let theirs = t.battlefield(P1, "Grizzly Bears");
            let garruk = t.battlefield(P3, "Garruk Wildspeaker");
            declare(
                t,
                &[(a, pl(P1)), (b, pl(P1)), (c, pl(P2)), (d, obj(garruk))],
            );
            t.advance_to(P0, Step::DeclareAttackers);
            assert_eq!(t.g.attackers().len(), 4, "all four attack");
            cast_resolve(t, P0, n, &[]);
            pts(
                t,
                &[(a, (4, 2)), (b, (5, 3)), (c, (4, 1)), (d, (8, 4))],
                "attacking: +2/+0",
            );
            pts(t, &[(home, (2, 2)), (theirs, (2, 2))], "not attacking");
            assert_eq!(t.hand_size(P0), 1, "draws a card");
            after_turn(t);
            pts(t, &[(a, (2, 2)), (d, (6, 4))], "until end of turn");
            // One player attacked: X is 1.
            *t = TestGame::new(2);
            let a = t.battlefield(P0, "Grizzly Bears");
            declared(t, &[a]);
            cast_resolve(t, P0, n, &[]);
            pts(t, &[(a, (3, 2))], "one player being attacked");
        }),
        // "Creatures of the creature type of your choice get +0/+4 until end of turn."
        ("Defensive Maneuvers", |t, n| {
            let mine = t.battlefield(P0, "Goblin Piker");
            let theirs = t.battlefield(P1, "Mons's Goblin Raiders");
            let warrior = t.battlefield(P0, "Oreskos Swiftclaw");
            let bears = t.battlefield(P1, "Grizzly Bears");
            let types = &mtg_engine::types::subtype_lists().creature;
            let goblin = types.iter().position(|x| x == "Goblin").unwrap();
            t.answer(P0, DecisionKind::Option, Answer::Index(goblin));
            cast_resolve(t, P0, n, &[]);
            assert_eq!(last_options(t).len(), types.len(), "any creature type");
            pts(
                t,
                &[(mine, (2, 5)), (theirs, (1, 5))],
                "Goblins, whoever controls them",
            );
            pts(t, &[(warrior, (3, 1)), (bears, (2, 2))], "not Goblins");
            after_turn(t);
            pts(t, &[(mine, (2, 1)), (theirs, (1, 1))], "until end of turn");
        }),
    ]);
}

#[test]
fn modal_pumps() {
    cr!("700.2a", "700.2c", "514.2", "611.2c");
    cases(&[
        // "Choose one — • All creatures get +2/+0 until end of turn. • All creatures get
        // -0/-2 until end of turn."
        ("Final Revels", |t, n| {
            let a = t.battlefield(P0, "Craw Wurm");
            let b = t.battlefield(P1, "Hill Giant");
            let copter = t.battlefield(P0, "Smuggler's Copter");
            cast_modes(t, n, &[0], &[]);
            pts(t, &[(a, (8, 4)), (b, (5, 3))], "+2/+0");
            crewed_later(t, copter);
            after_turn(t);
            pts(t, &[(a, (6, 4)), (b, (3, 3))], "until end of turn");
            *t = TestGame::new(2);
            let a = t.battlefield(P0, "Craw Wurm");
            let b = t.battlefield(P1, "Hill Giant");
            let bears = t.battlefield(P1, "Grizzly Bears");
            let copter = t.battlefield(P0, "Smuggler's Copter");
            cast_modes(t, n, &[1], &[]);
            pts(t, &[(a, (6, 2)), (b, (3, 1))], "-0/-2");
            crewed_later(t, copter);
            assert!(!t.on_battlefield(bears), "toughness 0");
            after_turn(t);
            pts(t, &[(a, (6, 4)), (b, (3, 3))], "until end of turn");
        }),
        // "Choose one — • Conceal — Until end of turn, target creature you control becomes a
        // Citizen with base power and toughness 1/1 and gains hexproof. • Reveal — Until end
        // of turn, target creature you control becomes a Hero with base power and toughness
        // 3/4 and gains flying and vigilance."
        ("Secret Identity", |t, n| {
            cr!("613.4b", "205.1a", "702.11b");
            let a = with_p1p1(t, P0, "Grizzly Bears", 1);
            let b = t.battlefield(P0, "Hill Giant");
            let ring = t.battlefield(P0, "Sol Ring");
            let theirs = t.battlefield(P1, "Grizzly Bears");
            cast_modes(t, n, &[0], &[obj(a)]);
            offers(t, &[obj(a), obj(b)], &[obj(theirs), obj(ring), pl(P0)]);
            pts(
                t,
                &[(a, (2, 2)), (b, (3, 3))],
                "base 1/1 and a +1/+1 counter",
            );
            let o = t.obj_now(a);
            assert!(o.chars.has_subtype("Citizen") && !o.chars.has_subtype("Bear"));
            assert!(!t.obj_now(b).chars.has_subtype("Citizen"));
            assert!(kw(t, a, K::Hexproof) && !kw(t, a, K::Flying));
            // Hexproof: an opponent can't target it, its controller can.
            t.battlefield(P1, "Mountain");
            let shock = t.hand(P1, "Shock");
            t.cast(P1, shock).target(b).go();
            let o = target_choices(t, P1).pop().unwrap();
            assert!(o.contains(&obj(b)) && !o.contains(&obj(a)));
            t.resolve_all();
            cast_resolve(t, P0, "Shock", &[pl(P1)]);
            offers(t, &[obj(a)], &[]);
            after_turn(t);
            pts(t, &[(a, (3, 3))], "until end of turn");
            let o = t.obj_now(a);
            assert!(!o.chars.has_subtype("Citizen") && o.chars.has_subtype("Bear"));
            assert!(!kw(t, a, K::Hexproof));

            *t = TestGame::new(2);
            let a = with_p1p1(t, P0, "Grizzly Bears", 1);
            let b = t.battlefield(P0, "Hill Giant");
            let ring = t.battlefield(P0, "Sol Ring");
            let theirs = t.battlefield(P1, "Grizzly Bears");
            cast_modes(t, n, &[1], &[obj(a)]);
            offers(t, &[obj(a), obj(b)], &[obj(theirs), obj(ring), pl(P0)]);
            pts(
                t,
                &[(a, (4, 5)), (b, (3, 3))],
                "base 3/4 and a +1/+1 counter",
            );
            let o = t.obj_now(a);
            assert!(o.chars.has_subtype("Hero") && !o.chars.has_subtype("Bear"));
            assert!(!kw(t, b, K::Flying) && !kw(t, b, K::Vigilance));
            assert!(!kw(t, a, K::Hexproof));
            works(t, a, &[K::Flying, K::Vigilance]);
            attack_p1(t, &[a]);
            assert!(!tapped(t, a), "vigilance");
            assert_eq!(t.life(P1), 16);
            after_turn(t);
            pts(t, &[(a, (3, 3))], "until end of turn");
            assert!(!kw(t, a, K::Flying) && !kw(t, a, K::Vigilance));
            assert!(t.obj_now(a).chars.has_subtype("Bear"));
        }),
        // "Choose one — • Counter target creature or legendary spell unless its controller
        // pays {3}. • Target creature gets -5/-0 until end of turn."
        ("Icy Reception", |t, n| {
            cr!("701.6a", "118.12a");
            // P1 (with Vedalken Orrery) casts a creature spell, a legendary artifact spell and
            // a Sol Ring; three more lands could pay {3}.
            let stack = |t: &mut TestGame, spare: usize| {
                t.set_step(P1, Step::PrecombatMain);
                t.battlefield(P1, "Vedalken Orrery");
                let ids: Vec<ObjectId> = ["Grizzly Bears", "Mox Amber", "Sol Ring"]
                    .iter()
                    .map(|x| {
                        let c = pay(t, P1, x);
                        t.cast(P1, c).go()
                    })
                    .collect();
                assert_eq!(untapped_lands(t, P1), 0);
                t.lands(P1, "Wastes", spare);
                (ids[0], ids[1], ids[2])
            };
            // The creature spell; {3} could be paid and isn't.
            let (bears, mox, ring) = stack(t, 3);
            t.answer_yes(P1, false);
            cast_modes(t, n, &[0], &[obj(bears)]);
            offers(t, &[obj(bears), obj(mox)], &[obj(ring)]);
            assert_eq!(yes_nos(t, P1), 1, "asked to pay {{3}}");
            assert!(t.in_graveyard(P1, "Grizzly Bears"), "countered");
            assert_eq!(t.named_on_battlefield("Mox Amber").len(), 1);
            assert_eq!(untapped_lands(t, P1), 3, "nothing paid");
            // Paid: it isn't countered.
            *t = TestGame::new(2);
            let (bears, _, _) = stack(t, 4);
            t.answer_yes(P1, true);
            cast_modes(t, n, &[0], &[obj(bears)]);
            assert_eq!(t.named_on_battlefield("Grizzly Bears").len(), 1);
            assert_eq!(untapped_lands(t, P1), 1, "{{3}} paid");
            // The legendary spell, with only two lands: can't be paid.
            *t = TestGame::new(2);
            let (_, mox, _) = stack(t, 2);
            cast_modes(t, n, &[0], &[obj(mox)]);
            assert_eq!(yes_nos(t, P1), 0, "two lands: not a choice");
            assert!(t.in_graveyard(P1, "Mox Amber"), "countered");
            assert_eq!(t.named_on_battlefield("Grizzly Bears").len(), 1);
            // -5/-0.
            *t = TestGame::new(2);
            let a = t.battlefield(P0, "Craw Wurm");
            let b = t.battlefield(P1, "Craw Wurm");
            let ring = t.battlefield(P1, "Sol Ring");
            cast_modes(t, n, &[1], &[obj(b)]);
            offers(t, &[obj(a), obj(b)], &[obj(ring), pl(P1)]);
            pts(t, &[(a, (6, 4)), (b, (1, 4))], "-5/-0");
            after_turn(t);
            pts(t, &[(b, (6, 4))], "until end of turn");
        }),
        // "Choose one — • Creatures you control get +1/+1 until end of turn. • Creatures you
        // control gain hexproof until end of turn."
        ("Family Reunion", |t, n| {
            cr!("702.11b");
            let a = t.battlefield(P0, "Grizzly Bears");
            let b = t.battlefield(P0, "Hill Giant");
            let theirs = t.battlefield(P1, "Craw Wurm");
            cast_modes(t, n, &[0], &[]);
            let late = t.battlefield(P0, "Grizzly Bears");
            pts(
                t,
                &[(a, (3, 3)), (b, (4, 4)), (theirs, (6, 4)), (late, (2, 2))],
                "creatures you control as it resolved",
            );
            assert!(!kw(t, a, K::Hexproof), "only the first mode");
            after_turn(t);
            pts(t, &[(a, (2, 2)), (b, (3, 3))], "until end of turn");
            *t = TestGame::new(2);
            let a = t.battlefield(P0, "Grizzly Bears");
            let b = t.battlefield(P0, "Hill Giant");
            let ring = t.battlefield(P0, "Sol Ring");
            let theirs = t.battlefield(P1, "Craw Wurm");
            cast_modes(t, n, &[1], &[]);
            pts(t, &[(a, (2, 2)), (b, (3, 3))], "only the second mode");
            assert!(!kw(t, ring, K::Hexproof), "not a creature");
            t.battlefield(P1, "Mountain");
            let shock = t.hand(P1, "Shock");
            t.cast(P1, shock).target(theirs).go();
            let o = target_choices(t, P1).pop().unwrap();
            assert!(o.contains(&obj(theirs)));
            assert!(!o.contains(&obj(a)) && !o.contains(&obj(b)));
            t.resolve_all();
            cast_resolve(t, P0, "Shock", &[pl(P1)]);
            offers(t, &[obj(a), obj(b), obj(theirs)], &[]);
            after_turn(t);
            assert!(!kw(t, a, K::Hexproof), "until end of turn");
        }),
        // "Choose one — • Creatures you control get +1/+1 until end of turn. • Untap all
        // creatures you control. / Entwine {1}{W}"
        ("Roar of the Kha", |t, n| {
            cr!("702.42a");
            // The modes chosen, and whether the entwine cost {1}{W} is paid.
            for (modes, entwine) in [(&[0][..], false), (&[1][..], false), (&[][..], true)] {
                *t = TestGame::new(2);
                let a = t.battlefield(P0, "Grizzly Bears");
                let b = t.battlefield(P0, "Hill Giant");
                let rock = t.battlefield(P0, "Mind Stone");
                let theirs = t.battlefield(P1, "Craw Wurm");
                for id in [a, rock, theirs] {
                    t.g.tap(id);
                }
                cast_kicked(t, n, &["Plains", "Wastes"], entwine, modes, &[]);
                let pump = i32::from(entwine || modes == [0]);
                let untap = entwine || modes == [1];
                pts(
                    t,
                    &[
                        (a, (2 + pump, 2 + pump)),
                        (b, (3 + pump, 3 + pump)),
                        (theirs, (6, 4)),
                    ],
                    "creatures you control",
                );
                assert_eq!(tapped(t, a), !untap, "{modes:?}, entwined: {entwine}");
                assert!(tapped(t, theirs), "an opponent's creature");
                assert!(tapped(t, rock), "not a creature");
                after_turn(t);
                pts(t, &[(a, (2, 2)), (b, (3, 3))], "until end of turn");
            }
        }),
        // "Choose one — • Target creature gets +1/+1 and gains first strike until end of
        // turn. • Target Pirate gets +1/+1 and gains double strike until end of turn."
        ("Buccaneer's Bravado", |t, n| {
            for (mode, k, not) in [
                (0, K::FirstStrike, K::DoubleStrike),
                (1, K::DoubleStrike, K::FirstStrike),
            ] {
                *t = TestGame::new(2);
                let pirate = t.battlefield(P0, "Talas Merchant");
                let theirs = t.battlefield(P1, "Swab Goblin");
                let bears = t.battlefield(P0, "Grizzly Bears");
                let ring = t.battlefield(P0, "Sol Ring");
                cast_modes(t, n, &[mode], &[obj(pirate)]);
                offers(t, &[obj(pirate), obj(theirs)], &[obj(ring), pl(P0)]);
                assert_eq!(
                    offered(t).contains(&obj(bears)),
                    mode == 0,
                    "a creature that isn't a Pirate"
                );
                pts(t, &[(pirate, (2, 4)), (theirs, (2, 2))], "+1/+1");
                assert!(kw(t, pirate, k) && !kw(t, pirate, not));
                attack_p1(t, &[pirate]);
                assert_eq!(t.life(P1), if mode == 0 { 18 } else { 16 });
                after_turn(t);
                pts(t, &[(pirate, (1, 3))], "until end of turn");
                assert!(!kw(t, pirate, k));
                t.set_step(P0, Step::PrecombatMain);
                cast_modes(t, n, &[mode], &[obj(theirs)]);
                works(t, theirs, &[k]);
            }
        }),
        // "Choose one — • Target creature gets -5/-5 until end of turn. • Creature tokens get
        // -2/-2 until end of turn."
        ("Bloodline Culling", |t, n| {
            let board = |t: &mut TestGame| {
                let nontoken = t.battlefield(P1, "Hill Giant");
                cast_resolve(t, P0, "Elephant Ambush", &[]);
                let clock = t.g.turn.active;
                t.set_step(P1, Step::PrecombatMain);
                cast_resolve(t, P1, "Elephant Ambush", &[]);
                cast_resolve(t, P1, "Raise the Alarm", &[]);
                t.set_step(clock, Step::PrecombatMain);
                let mine = tokens(t, P0, "Elephant")[0];
                let theirs = tokens(t, P1, "Elephant")[0];
                assert_eq!(tokens(t, P1, "Soldier").len(), 2);
                (nontoken, mine, theirs)
            };
            let (nontoken, mine, theirs) = board(t);
            let angler = with_p1p1(t, P1, "Gurmag Angler", 2);
            let ring = t.battlefield(P1, "Sol Ring");
            cast_modes(t, n, &[0], &[obj(angler)]);
            offers(
                t,
                &[obj(angler), obj(nontoken), obj(mine), obj(theirs)],
                &[obj(ring), pl(P1)],
            );
            pts(
                t,
                &[
                    (angler, (2, 2)),
                    (nontoken, (3, 3)),
                    (mine, (3, 3)),
                    (theirs, (3, 3)),
                ],
                "-5/-5, the target only",
            );
            after_turn(t);
            pts(t, &[(angler, (7, 7))], "until end of turn");
            *t = TestGame::new(2);
            let (nontoken, mine, theirs) = board(t);
            cast_modes(t, n, &[1], &[]);
            pts(
                t,
                &[(nontoken, (3, 3)), (mine, (1, 1)), (theirs, (1, 1))],
                "creature tokens, whoever controls them",
            );
            assert!(tokens(t, P1, "Soldier").is_empty(), "toughness 0");
            after_turn(t);
            pts(t, &[(mine, (3, 3)), (theirs, (3, 3))], "until end of turn");
        }),
        // "Choose one — • Target creature has base power and toughness 1/1 until end of turn.
        // • Target creature has base power and toughness 4/5 until end of turn."
        ("Perfected Theory", |t, n| {
            cr!("613.4b");
            for (mode, want) in [(0, (2, 2)), (1, (5, 6))] {
                *t = TestGame::new(2);
                let a = with_p1p1(t, P1, "Hill Giant", 1);
                let b = t.battlefield(P0, "Hill Giant");
                let ring = t.battlefield(P1, "Sol Ring");
                cast_modes(t, n, &[mode], &[obj(a)]);
                offers(t, &[obj(a), obj(b)], &[obj(ring), pl(P1)]);
                pts(t, &[(a, want), (b, (3, 3))], "base P/T and a +1/+1 counter");
                after_turn(t);
                pts(t, &[(a, (4, 4))], "until end of turn");
            }
        }),
        // "Teamwork 3. Choose one. If this spell was cast using teamwork, choose both
        // instead. • Target creature gains deathtouch until end of turn. • Target creature
        // gets -2/-2 until end of turn."
        ("Widow's Bite", |t, n| {
            cr!("702.194a", "702.194b");
            // One mode, without teamwork (which could be used).
            for mode in [0, 1] {
                *t = TestGame::new(2);
                let team = t.battlefield(P0, "Hill Giant");
                let foe = t.battlefield(P1, "Craw Wurm");
                let ring = t.battlefield(P1, "Sol Ring");
                cast_kicked(t, n, &[], false, &[mode], &[obj(foe)]);
                offers(t, &[obj(team), obj(foe)], &[obj(ring), pl(P1)]);
                assert!(!tapped(t, team), "no teamwork");
                assert_eq!(kw(t, foe, K::Deathtouch), mode == 0);
                let want = if mode == 0 { (6, 4) } else { (4, 2) };
                pts(t, &[(foe, want), (team, (3, 3))], "one mode");
                after_turn(t);
                pts(t, &[(foe, (6, 4))], "until end of turn");
                assert!(!kw(t, foe, K::Deathtouch));
            }
            // With teamwork: both modes, each with its target.
            *t = TestGame::new(2);
            let e1 = t.battlefield(P0, "Elite Vanguard");
            let e2 = t.battlefield(P0, "Fugitive Wizard");
            t.battlefield(P0, "Sol Ring");
            let foe = t.battlefield(P1, "Craw Wurm");
            cast_kicked(t, n, &[], true, &[0, 1], &[obj(e1), obj(foe)]);
            chose_from(t, &[e1, e2]); // to tap: your creatures
            assert!(tapped(t, e1) && tapped(t, e2), "total power 3 tapped");
            assert!(!kw(t, foe, K::Deathtouch));
            pts(t, &[(foe, (4, 2)), (e1, (2, 1))], "both modes");
            assert!(optional_costs(t, P0) > 0, "teamwork is a choice");
            works(t, e1, &[K::Deathtouch]);
            // Total power 2: teamwork isn't a choice, and only one mode is.
            *t = TestGame::new(2);
            let e1 = t.battlefield(P0, "Elite Vanguard");
            let foe = t.battlefield(P1, "Craw Wurm");
            cast_kicked(t, n, &[], false, &[1], &[obj(foe)]);
            assert_eq!(optional_costs(t, P0), 0, "power 3 or more is needed");
            assert!(!tapped(t, e1));
            assert!(!kw(t, e1, K::Deathtouch) && !kw(t, foe, K::Deathtouch));
            pts(t, &[(foe, (4, 2))], "one mode");
        }),
        // "Choose one or both — • Target Human creature you control gets +1/+1 and gains
        // indestructible until end of turn. • Target non-Human creature you control gets
        // +1/+1 and gains indestructible until end of turn."
        ("Fight as One", |t, n| {
            cr!("702.12b");
            for modes in [&[0][..], &[1][..], &[0, 1][..]] {
                *t = TestGame::new(2);
                let human = t.battlefield(P0, "Elite Vanguard");
                let bears = t.battlefield(P0, "Grizzly Bears");
                let ring = t.battlefield(P0, "Sol Ring");
                let their_human = t.battlefield(P1, "Elite Vanguard");
                let their_bears = t.battlefield(P1, "Grizzly Bears");
                let targets: Vec<Entity> = modes.iter().map(|m| obj([human, bears][*m])).collect();
                cast_modes(t, n, modes, &targets);
                let ch = target_choices(t, P0);
                assert_eq!(ch.len(), modes.len());
                for (c, m) in ch.iter().zip(modes) {
                    let want = obj([human, bears][*m]);
                    let other = obj([bears, human][*m]);
                    assert!(c.contains(&want) && !c.contains(&other), "Human or not");
                    assert!(!c.contains(&obj(ring)), "not a creature");
                    assert!(!c.contains(&obj(their_human)) && !c.contains(&obj(their_bears)));
                }
                let (h, b) = (modes.contains(&0), modes.contains(&1));
                let (hp, bp) = (i32::from(h), i32::from(b));
                pts(
                    t,
                    &[(human, (2 + hp, 1 + hp)), (bears, (2 + bp, 2 + bp))],
                    "+1/+1",
                );
                assert_eq!(kw(t, human, K::Indestructible), h);
                assert_eq!(kw(t, bears, K::Indestructible), b);
                kill(t, human);
                kill(t, bears);
                assert_eq!((t.on_battlefield(human), t.on_battlefield(bears)), (h, b));
                after_turn(t);
                for (id, yes) in [(human, h), (bears, b)] {
                    if yes {
                        kill(t, id);
                        assert!(!t.on_battlefield(id), "until end of turn");
                    }
                }
            }
        }),
    ]);
}
