//! verified-gap-2 (chunk E): activated abilities that make a permanent become a creature (the
//! Keyrunes, creature lands, animated artifacts and enchantments, Vehicles becoming artifact
//! creatures) until end of turn or for good. Each row checks the exact characteristics the
//! effect gives — power and toughness, colors, card types ("still a land", "in addition to
//! its other types"), subtypes and keywords (CR 613.1d-f, 205.1b) — that they end with the
//! turn where the text says so, the decoys of each target restriction, and each cost.

use super::vg2e_common::*;
use mtg_engine::testing::*;
use mtg_engine::types::CardType as T;
use mtg_engine::*;

/// Activates `src`'s ability containing `text` (its cost payable) and checks `src` becomes a
/// creature with those characteristics until end of turn, then is `before` again (a
/// noncreature with `before.0` colors and `before.1` card types and `before.2` subtypes).
#[allow(clippy::too_many_arguments)]
fn animates(
    t: &mut TestGame,
    src: ObjectId,
    text: &str,
    pt: (i32, i32),
    colors: &[Color],
    types: &[CardType],
    subs: &[&str],
    kws: &[K],
    before: (&[Color], &[CardType], &[&str]),
) {
    chars_are(t, src, None, before.0, before.1, before.2, &[]);
    act(t, P0, src, text, &[]).expect("activating");
    chars_are(t, src, None, before.0, before.1, before.2, &[]);
    t.resolve_all();
    chars_are(t, src, Some(pt), colors, types, subs, kws);
    next_turn(t);
    chars_are(t, src, None, before.0, before.1, before.2, &[]);
    for k in kws {
        assert!(!t.obj_now(src).has_keyword(*k), "no {k:?} after the turn");
    }
}

#[test]
fn vg2e_becomes_a_creature_until_end_of_turn() {
    cr!("602.2", "613.1d", "613.1e", "613.4b", "611.2a", "514.2");
    let rows: &[Row] = &[
        ("Rakdos Keyrune", || {
            // "{B}{R}: This artifact becomes a 3/1 black and red Devil artifact creature with
            // first strike until end of turn." Colorless until the ability resolves.
            ruling!(
                "Rakdos Keyrune",
                "Until the ability that turns the Keyrune into a creature resolves, the Keyrune is colorless."
            );
            let mut t = TestGame::new(2);
            let k = t.battlefield(P0, "Rakdos Keyrune");
            pay(&mut t, P0, "BR");
            animates(
                &mut t,
                k,
                "becomes a 3/1",
                (3, 1),
                &[Color::Black, Color::Red],
                &[T::Artifact, T::Creature],
                &["Devil"],
                &[K::FirstStrike],
                (&[], &[T::Artifact], &[]),
            );
        }),
        ("Simic Keyrune", || {
            // "{G}{U}: This artifact becomes a 2/3 green and blue Crab artifact creature with
            // hexproof until end of turn."
            let mut t = TestGame::new(2);
            let k = t.battlefield(P0, "Simic Keyrune");
            pay(&mut t, P0, "GU");
            animates(
                &mut t,
                k,
                "becomes a 2/3",
                (2, 3),
                &[Color::Green, Color::Blue],
                &[T::Artifact, T::Creature],
                &["Crab"],
                &[K::Hexproof],
                (&[], &[T::Artifact], &[]),
            );
        }),
        ("Golgari Keyrune", || {
            // "{B}{G}: This artifact becomes a 2/2 black and green Insect artifact creature
            // with deathtouch until end of turn."
            let mut t = TestGame::new(2);
            let k = t.battlefield(P0, "Golgari Keyrune");
            pay(&mut t, P0, "BG");
            animates(
                &mut t,
                k,
                "becomes a 2/2",
                (2, 2),
                &[Color::Black, Color::Green],
                &[T::Artifact, T::Creature],
                &["Insect"],
                &[K::Deathtouch],
                (&[], &[T::Artifact], &[]),
            );
        }),
        ("Boros Keyrune", || {
            // "{R}{W}: This artifact becomes a 1/1 red and white Soldier artifact creature
            // with double strike until end of turn."
            let mut t = TestGame::new(2);
            let k = t.battlefield(P0, "Boros Keyrune");
            pay(&mut t, P0, "RW");
            animates(
                &mut t,
                k,
                "becomes a 1/1",
                (1, 1),
                &[Color::Red, Color::White],
                &[T::Artifact, T::Creature],
                &["Soldier"],
                &[K::DoubleStrike],
                (&[], &[T::Artifact], &[]),
            );
        }),
        ("Xanthic Statue", || {
            // "{5}: Until end of turn, this artifact becomes an 8/8 Golem artifact creature
            // with trample."
            let mut t = TestGame::new(2);
            let k = t.battlefield(P0, "Xanthic Statue");
            pay(&mut t, P0, "5");
            animates(
                &mut t,
                k,
                "becomes an 8/8",
                (8, 8),
                &[],
                &[T::Artifact, T::Creature],
                &["Golem"],
                &[K::Trample],
                (&[], &[T::Artifact], &[]),
            );
        }),
        ("Thunder Totem", || {
            // "{1}{W}{W}: This artifact becomes a 2/2 white Spirit artifact creature with
            // flying and first strike until end of turn."
            let mut t = TestGame::new(2);
            let k = t.battlefield(P0, "Thunder Totem");
            pay(&mut t, P0, "1WW");
            animates(
                &mut t,
                k,
                "becomes a 2/2",
                (2, 2),
                &[Color::White],
                &[T::Artifact, T::Creature],
                &["Spirit"],
                &[K::Flying, K::FirstStrike],
                (&[], &[T::Artifact], &[]),
            );
        }),
        ("Restless Vents", || {
            // "{1}{B}{R}: Until end of turn, this land becomes a 2/3 black and red Insect
            // creature with menace. It's still a land."
            let mut t = TestGame::new(2);
            let k = t.battlefield(P0, "Restless Vents");
            pay(&mut t, P0, "1BR");
            animates(
                &mut t,
                k,
                "becomes a 2/3",
                (2, 3),
                &[Color::Black, Color::Red],
                &[T::Land, T::Creature],
                &["Insect"],
                &[K::Menace],
                (&[], &[T::Land], &[]),
            );
        }),
        ("Stirring Wildwood", || {
            // "{1}{G}{W}: Until end of turn, this land becomes a 3/4 green and white Elemental
            // creature with reach. It's still a land."
            let mut t = TestGame::new(2);
            let k = t.battlefield(P0, "Stirring Wildwood");
            pay(&mut t, P0, "1GW");
            animates(
                &mut t,
                k,
                "becomes a 3/4",
                (3, 4),
                &[Color::Green, Color::White],
                &[T::Land, T::Creature],
                &["Elemental"],
                &[K::Reach],
                (&[], &[T::Land], &[]),
            );
        }),
        ("Ghitu Encampment", || {
            // "{1}{R}: This land becomes a 2/1 red Warrior creature with first strike until
            // end of turn. It's still a land."
            let mut t = TestGame::new(2);
            let k = t.battlefield(P0, "Ghitu Encampment");
            pay(&mut t, P0, "1R");
            animates(
                &mut t,
                k,
                "becomes a 2/1",
                (2, 1),
                &[Color::Red],
                &[T::Land, T::Creature],
                &["Warrior"],
                &[K::FirstStrike],
                (&[], &[T::Land], &[]),
            );
        }),
        ("Restless Spire", || {
            // "{U}{R}: Until end of turn, this land becomes a 2/1 blue and red Elemental
            // creature with "During your turn, this creature has first strike." It's still a
            // land." First strike during P0's turn, not during P1's.
            let mut t = TestGame::new(2);
            let k = t.battlefield(P0, "Restless Spire");
            pay(&mut t, P0, "UR");
            animates(
                &mut t,
                k,
                "becomes a 2/1",
                (2, 1),
                &[Color::Blue, Color::Red],
                &[T::Land, T::Creature],
                &["Elemental"],
                &[K::FirstStrike],
                (&[], &[T::Land], &[]),
            );
            let mut t = TestGame::new(2);
            let k = t.battlefield(P0, "Restless Spire");
            pay(&mut t, P0, "UR");
            t.set_step(P1, Step::PrecombatMain);
            run(&mut t, P0, k, "becomes a 2/1", &[]);
            assert!(t.obj_now(k).chars.is_creature());
            assert!(
                !t.obj_now(k).has_keyword(K::FirstStrike),
                "not during P1's turn"
            );
        }),
        ("Testament of Faith", || {
            // "{X}: This enchantment becomes an X/X Wall creature with defender in addition to
            // its other types until end of turn." X = 3: a 3/3; still an enchantment.
            let mut t = TestGame::new(2);
            let k = t.battlefield(P0, "Testament of Faith");
            pay(&mut t, P0, "3");
            x_is(&mut t, P0, 3);
            animates(
                &mut t,
                k,
                "x/x wall",
                (3, 3),
                &[Color::White],
                &[T::Enchantment, T::Creature],
                &["Wall"],
                &[K::Defender],
                (&[Color::White], &[T::Enchantment], &[]),
            );
        }),
        ("Lifespark Spellbomb", || {
            // "{G}, Sacrifice this artifact: Until end of turn, target land becomes a 3/3
            // creature that's still a land." A nonland permanent isn't offered.
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Lifespark Spellbomb");
            pay(&mut t, P0, "G");
            let land = t.battlefield(P1, "Island");
            let bears = t.battlefield(P0, "Grizzly Bears");
            act(&mut t, P0, s, "becomes a 3/3", &[ob(land)]).unwrap();
            offers(&t, P0, &[land], &[bears, s]);
            t.resolve_all();
            assert!(t.in_graveyard(P0, "Lifespark Spellbomb"), "sacrificed");
            chars_are(
                &t,
                land,
                Some((3, 3)),
                &[],
                &[T::Land, T::Creature],
                &["Island"],
                &[],
            );
            next_turn(&mut t);
            chars_are(&t, land, None, &[], &[T::Land], &["Island"], &[]);
        }),
        ("Capenna Express", || {
            // "Sacrifice a Treasure: This Vehicle becomes an artifact creature until end of
            // turn." A Food can't be sacrificed for it.
            let mut t = TestGame::new(2);
            let k = t.battlefield(P0, "Capenna Express");
            let food = predef(&mut t, P0, "Food");
            assert!(
                refused(&mut t, P0, k, "sacrifice a treasure", &[]),
                "a Food isn't one"
            );
            let tr = predef(&mut t, P0, "Treasure");
            animates(
                &mut t,
                k,
                "sacrifice a treasure",
                (6, 6),
                &[Color::Green],
                &[T::Artifact, T::Creature],
                &["Vehicle"],
                &[],
                (&[Color::Green], &[T::Artifact], &["Vehicle"]),
            );
            token_gone(&t, tr);
            assert!(t.on_battlefield(food), "the Food stays");
        }),
    ];
    run_rows(rows);
}

#[test]
fn vg2e_target_becomes_a_creature() {
    cr!("602.2", "613.1d", "115.1c", "514.2");
    let rows: &[Row] = &[
        ("Quirion Druid", || {
            // "{G}, {T}: Target land becomes a 2/2 green creature that's still a land. (This
            // effect lasts indefinitely.)" Still so on later turns; a nonland isn't offered.
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Quirion Druid");
            pay(&mut t, P0, "G");
            let land = t.battlefield(P1, "Plains");
            let stone = t.battlefield(P1, "Mind Stone");
            act(&mut t, P0, s, "becomes a 2/2", &[ob(land)]).unwrap();
            offers(&t, P0, &[land], &[stone, s]);
            t.resolve_all();
            chars_are(
                &t,
                land,
                Some((2, 2)),
                &[Color::Green],
                &[T::Land, T::Creature],
                &["Plains"],
                &[],
            );
            next_turn(&mut t);
            p0_next_main(&mut t);
            chars_are(
                &t,
                land,
                Some((2, 2)),
                &[Color::Green],
                &[T::Land, T::Creature],
                &["Plains"],
                &[],
            );
        }),
        ("Guidelight Matrix", || {
            // "{2}, {T}: Target Vehicle you control becomes an artifact creature until end of
            // turn." P1's Vehicle and P0's other artifact aren't offered.
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Guidelight Matrix");
            pay(&mut t, P0, "2");
            let v = t.battlefield(P0, "Capenna Express");
            let theirs = t.battlefield(P1, "Capenna Express");
            let stone = t.battlefield(P0, "Mind Stone");
            act(&mut t, P0, s, "target vehicle", &[ob(v)]).unwrap();
            offers(&t, P0, &[v], &[theirs, stone, s]);
            t.resolve_all();
            chars_are(
                &t,
                v,
                Some((6, 6)),
                &[Color::Green],
                &[T::Artifact, T::Creature],
                &["Vehicle"],
                &[],
            );
            assert!(!t.obj_now(theirs).chars.is_creature());
            next_turn(&mut t);
            chars_are(
                &t,
                v,
                None,
                &[Color::Green],
                &[T::Artifact],
                &["Vehicle"],
                &[],
            );
        }),
        ("Peacewalker Colossus", || {
            // "{1}{W}: Another target Vehicle you control becomes an artifact creature until
            // end of turn." Not itself; not P1's Vehicle.
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Peacewalker Colossus");
            pay(&mut t, P0, "1W");
            let v = t.battlefield(P0, "Capenna Express");
            let theirs = t.battlefield(P1, "Capenna Express");
            let stone = t.battlefield(P0, "Mind Stone");
            act(&mut t, P0, s, "another target vehicle", &[ob(v)]).unwrap();
            offers(&t, P0, &[v], &[theirs, stone, s]);
            t.resolve_all();
            chars_are(
                &t,
                v,
                Some((6, 6)),
                &[Color::Green],
                &[T::Artifact, T::Creature],
                &["Vehicle"],
                &[],
            );
            assert!(!t.obj_now(s).chars.is_creature(), "not itself");
            next_turn(&mut t);
            chars_are(
                &t,
                v,
                None,
                &[Color::Green],
                &[T::Artifact],
                &["Vehicle"],
                &[],
            );
        }),
        ("Bespoke Battlewagon", || {
            // "{T}: You get {E}{E} (two energy counters)." Activated the turn it came under
            // P0's control: it isn't a creature, so summoning sickness doesn't matter.
            ruling!(
                "Bespoke Battlewagon",
                "As long as Bespoke Battlewagon isn't a creature, its {T} abilities can be activated even if you haven't controlled it continuously"
            );
            let mut t = TestGame::new(2);
            let s = t.battlefield_sick(P0, "Bespoke Battlewagon");
            run(&mut t, P0, s, "you get {e}{e}", &[]);
            assert_eq!(energy(&t, P0), 2, "two energy counters");
            assert_eq!(energy(&t, P1), 0);
            assert!(is_tapped(&t, s), "tapped");
        }),
    ];
    run_rows(rows);
}
