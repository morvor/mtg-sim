//! verified-gap-2 (chunk A): activated abilities that give a target creature +N/+M (and
//! sometimes a keyword) until end of turn, one row per real card, outside combat: target
//! restrictions by type, color, P/T, legendary status and controller, "another target",
//! several targets, loyalty abilities with "up to one target", and activation conditions
//! ("Activate only as a sorcery", "only if an opponent has three or more poison
//! counters", "only during your turn, before attackers are declared", coven). Each row
//! checks a decoy the restriction excludes wasn't offered (CR 115.1, 602.2b), the cost,
//! the pump and its end (CR 611.2a, 514.2).

use super::vg1b_common::last_offered;
use super::vg2a_common::*;
use mtg_engine::keywords::KeywordKind as K;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::*;

/// A target-pump row: `card` (on P0's battlefield) pays `cost`, targets `target` (on the
/// battlefield of the player given), may not target any of `decoys`, and gives `d` and
/// `kws`. Returns the game, the source and the target.
fn pump(
    card: &str,
    cost: &str,
    text: &str,
    target: (PlayerId, &str),
    decoys: &[(PlayerId, &str)],
    d: (i32, i32),
    kws: &[K],
) -> (TestGame, ObjectId, ObjectId) {
    let mut t = TestGame::new(2);
    let s = t.battlefield(P0, card);
    let lands = pay(&mut t, P0, cost);
    let tg = t.battlefield(target.0, target.1);
    let ds: Vec<_> = decoys.iter().map(|(p, n)| t.battlefield(*p, n)).collect();
    pump_target(&mut t, P0, s, text, tg, &ds, d, kws);
    assert!(all_tapped(&t, &lands), "mana paid");
    (t, s, tg)
}

/// The loyalty of planeswalker `id`.
fn loyalty(t: &TestGame, id: ObjectId) -> u32 {
    t.counters(id, "loyalty")
}

#[test]
fn vg2a_target_pumps_by_type() {
    cr!("602.2", "115.1", "611.2a", "514.2", "205.3m", "602.5d");
    let rows: &[Row] = &[
        ("Zhalfirin Commander", || {
            // "{1}{W}{W}: Target Knight creature gets +1/+1 until end of turn."
            pump(
                "Zhalfirin Commander",
                "1WW",
                "+1/+1",
                (P0, "Knight of the Keep"),
                &[(P0, "Grizzly Bears"), (P1, "Dromoka Warrior")],
                (1, 1),
                &[],
            );
        }),
        ("Snarling Undorak", || {
            // "{2}{G}: Target Beast creature gets +1/+1 until end of turn."
            pump(
                "Snarling Undorak",
                "2G",
                "+1/+1",
                (P1, "Kalonian Tusker"),
                &[(P0, "Grizzly Bears")],
                (1, 1),
                &[],
            );
        }),
        ("Alpha Kavu", || {
            // "{1}{G}: Target Kavu creature gets -1/+1 until end of turn."
            pump(
                "Alpha Kavu",
                "1G",
                "-1/+1",
                (P1, "Penumbra Kavu"),
                &[(P0, "Grizzly Bears")],
                (-1, 1),
                &[],
            );
        }),
        ("Goblin Burrows", || {
            // "{1}{R}, {T}: Target Goblin creature gets +2/+0 until end of turn."
            let (t, s, _) = pump(
                "Goblin Burrows",
                "1R",
                "+2/+0",
                (P0, "Goblin Hero"),
                &[(P0, "Grizzly Bears"), (P1, "Hill Giant")],
                (2, 0),
                &[],
            );
            assert!(t.obj_now(s).tapped);
        }),
        ("One-Clown Band", || {
            // "{2}{R}: Target Robot gets +2/+0 until end of turn."
            pump(
                "One-Clown Band",
                "2R",
                "+2/+0",
                (P1, "Zookeeper Mechan"),
                &[(P0, "Grizzly Bears"), (P0, "Ornithopter")],
                (2, 0),
                &[],
            );
        }),
        ("Pia Nalaar", || {
            // "{1}{R}: Target artifact creature gets +1/+0 until end of turn."
            pump(
                "Pia Nalaar",
                "1R",
                "+1/+0",
                (P0, "Ornithopter"),
                &[(P0, "Grizzly Bears"), (P1, "Mind Stone")],
                (1, 0),
                &[],
            );
        }),
        ("Safewright Cavalry", || {
            // "{5}: Target Elf you control gets +2/+2 until end of turn."
            pump(
                "Safewright Cavalry",
                "5",
                "+2/+2",
                (P0, "Willow Elf"),
                &[(P1, "Willow Elf"), (P0, "Grizzly Bears")],
                (2, 2),
                &[],
            );
        }),
        ("Grassland Crusader", || {
            // "{T}: Target Elf or Soldier creature gets +2/+2 until end of turn." Both an
            // Elf and a Soldier are offered.
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Grassland Crusader");
            let elf = t.battlefield(P1, "Willow Elf");
            let sol = t.battlefield(P0, "Independent Troops");
            let b = t.battlefield(P0, "Grizzly Bears");
            pump_target(&mut t, P0, s, "+2/+2", sol, &[b], (2, 2), &[]);
            offers(&t, P0, &[elf, sol], &[b]);
            assert!(t.obj_now(s).tapped);
        }),
        ("Anaba Ancestor", || {
            // "{T}: Another target Minotaur creature gets +1/+1 until end of turn." (it's
            // a Minotaur itself)
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Anaba Ancestor");
            let m = t.battlefield(P1, "Hurloon Minotaur");
            let b = t.battlefield(P0, "Grizzly Bears");
            pump_target(&mut t, P0, s, "+1/+1", m, &[s, b], (1, 1), &[]);
        }),
        ("Balthor the Stout", || {
            // "{R}: Another target Barbarian creature gets +1/+0 until end of turn."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Balthor the Stout");
            pay(&mut t, P0, "R");
            let bb = t.battlefield(P0, "Balduvian Barbarians");
            let b = t.battlefield(P0, "Grizzly Bears");
            assert_eq!(t.pt(bb), (4, 3), "its lord bonus");
            pump_target(&mut t, P0, s, "+1/+0", bb, &[s, b], (1, 0), &[]);
        }),
        ("Hearthcage Giant", || {
            // "Sacrifice an Elemental: Target Giant creature gets +3/+1 until end of turn."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Hearthcage Giant");
            let g = t.battlefield(P1, "Obsidian Giant");
            let b = t.battlefield(P0, "Grizzly Bears");
            t.battlefield(P1, "Water Elemental");
            assert!(
                refused(&mut t, P0, s, "+3/+1", &[Entity::Object(g)]),
                "no Elemental of yours"
            );
            let e = t.battlefield(P0, "Water Elemental");
            pump_target(&mut t, P0, s, "+3/+1", g, &[b], (3, 1), &[]);
            assert!(
                !t.on_battlefield(e) && t.on_battlefield(b),
                "sacrificed the Elemental"
            );
        }),
        ("Streambed Aquitects", || {
            // "{T}: Target Merfolk creature gets +1/+1 and gains islandwalk until end of
            // turn."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Streambed Aquitects");
            let m = t.battlefield(P0, "Sworn Guardian");
            let b = t.battlefield(P0, "Grizzly Bears");
            pump_target_and(
                &mut t,
                P0,
                s,
                "islandwalk",
                m,
                &[b],
                (1, 1),
                &[K::Landwalk],
                |t, m| {
                    assert_eq!(walks(t, m), vec!["islandwalk"]);
                },
            );
        }),
        ("Inside Source", || {
            // "{3}, {T}: Target Detective you control gets +2/+0 and gains vigilance until
            // end of turn. Activate only as a sorcery."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Inside Source");
            pay(&mut t, P0, "3");
            let d = t.battlefield(P0, "Vengeful Tracker");
            let theirs = t.battlefield(P1, "Vengeful Tracker");
            let b = t.battlefield(P0, "Grizzly Bears");
            t.set_step(P0, Step::BeginningOfCombat);
            assert!(
                refused(&mut t, P0, s, "+2/+0", &[Entity::Object(d)]),
                "sorcery"
            );
            t.set_step(P0, Step::PrecombatMain);
            pump_target(
                &mut t,
                P0,
                s,
                "+2/+0",
                d,
                &[theirs, b],
                (2, 0),
                &[K::Vigilance],
            );
        }),
        ("Rockface Village", || {
            // "{R}, {T}: Target Lizard, Mouse, Otter, or Raccoon you control gets +1/+0 and
            // gains haste until end of turn. Activate only as a sorcery."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Rockface Village");
            pay(&mut t, P0, "R");
            let liz = t.battlefield(P0, "Lagac Lizard");
            let rac = t.battlefield_sick(P0, "Scrapshooter");
            let mouse = t.battlefield(P0, "Thistledown Players");
            let otter = t.battlefield(P0, "Thieving Otter");
            let theirs = t.battlefield(P1, "Lagac Lizard");
            let b = t.battlefield(P0, "Grizzly Bears");
            t.set_step(P0, Step::BeginningOfCombat);
            assert!(
                refused(&mut t, P0, s, "haste", &[Entity::Object(rac)]),
                "sorcery"
            );
            t.set_step(P0, Step::PrecombatMain);
            pump_target(
                &mut t,
                P0,
                s,
                "haste",
                rac,
                &[theirs, b],
                (1, 0),
                &[K::Haste],
            );
            offers(&t, P0, &[liz, rac, mouse, otter], &[]);
        }),
    ];
    run_rows(rows);
}

#[test]
fn vg2a_target_pumps_by_color_and_quality() {
    cr!("602.2", "115.1", "611.2a", "514.2", "105.2", "208.1", "205.4a", "608.2b");
    let rows: &[Row] = &[
        ("Spirit Weaver", || {
            // "{2}: Target green or blue creature gets +0/+1 until end of turn."
            pump(
                "Spirit Weaver",
                "2",
                "+0/+1",
                (P0, "Wind Drake"),
                &[(P0, "Hill Giant"), (P1, "Savannah Lions")],
                (0, 1),
                &[],
            );
            pump(
                "Spirit Weaver",
                "2",
                "+0/+1",
                (P1, "Grizzly Bears"),
                &[(P0, "Walking Corpse")],
                (0, 1),
                &[],
            );
        }),
        ("Hate Weaver", || {
            // "{2}: Target blue or red creature gets +1/+0 until end of turn."
            pump(
                "Hate Weaver",
                "2",
                "+1/+0",
                (P0, "Hill Giant"),
                &[(P0, "Grizzly Bears"), (P1, "Walking Corpse")],
                (1, 0),
                &[],
            );
            pump(
                "Hate Weaver",
                "2",
                "+1/+0",
                (P1, "Wind Drake"),
                &[(P1, "Savannah Lions")],
                (1, 0),
                &[],
            );
        }),
        ("Hoof Skulkin", || {
            // "{3}: Target green creature gets +1/+1 until end of turn."
            pump(
                "Hoof Skulkin",
                "3",
                "+1/+1",
                (P1, "Grizzly Bears"),
                &[(P0, "Hill Giant"), (P0, "Ornithopter")],
                (1, 1),
                &[],
            );
        }),
        ("Krosan Constrictor", || {
            // "{T}: Target black creature gets -2/-0 until end of turn."
            pump(
                "Krosan Constrictor",
                "",
                "-2/-0",
                (P1, "Walking Corpse"),
                &[(P1, "Hill Giant"), (P0, "Grizzly Bears")],
                (-2, 0),
                &[],
            );
        }),
        ("Wilderness Hypnotist", || {
            // "{T}: Target red or green creature gets -2/-0 until end of turn."
            pump(
                "Wilderness Hypnotist",
                "",
                "-2/-0",
                (P1, "Hill Giant"),
                &[(P1, "Walking Corpse"), (P0, "Wind Drake")],
                (-2, 0),
                &[],
            );
            pump(
                "Wilderness Hypnotist",
                "",
                "-2/-0",
                (P1, "Craw Wurm"),
                &[(P1, "Savannah Lions")],
                (-2, 0),
                &[],
            );
        }),
        ("Skyshroud Archer", || {
            // "{T}: Target creature with flying gets -1/-1 until end of turn."
            pump(
                "Skyshroud Archer",
                "",
                "-1/-1",
                (P1, "Air Elemental"),
                &[(P1, "Hill Giant"), (P0, "Grizzly Bears")],
                (-1, -1),
                &[],
            );
        }),
        ("Aegis of the Meek", || {
            // "{1}, {T}: Target 1/1 creature gets +1/+2 until end of turn."
            pump(
                "Aegis of the Meek",
                "1",
                "+1/+2",
                (P1, "Willow Elf"),
                &[
                    (P0, "Grizzly Bears"),
                    (P0, "Storm Crow"),
                    (P1, "Savannah Lions"),
                ],
                (1, 2),
                &[],
            );
        }),
        ("Pendelhaven", || {
            // "{T}: Target 1/1 creature gets +1/+2 until end of turn."
            let (t, s, _) = pump(
                "Pendelhaven",
                "",
                "+1/+2",
                (P0, "Willow Elf"),
                &[(P0, "Grizzly Bears"), (P1, "Storm Crow")],
                (1, 2),
                &[],
            );
            assert!(t.obj_now(s).tapped);
            // Being 1/1 is checked again as the ability resolves (CR 608.2b).
            ruling!(
                "Pendelhaven",
                "The current power/toughness being 1/1 is a targeting requirement so it is checked when announcing and again right before resolving."
            );
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Pendelhaven");
            let e = t.battlefield(P0, "Willow Elf");
            act(&mut t, P0, s, "+1/+2", &[Entity::Object(e)]).unwrap();
            add_counters(&mut t, e, "+1/+1", 1);
            t.resolve_all();
            assert_eq!(t.pt(e), (2, 2), "a 2/2 now: the ability doesn't resolve");
        }),
        ("The Seedcore", || {
            // "Corrupted — {T}: Target 1/1 creature gets +2/+1 until end of turn. Activate
            // only if an opponent has three or more poison counters."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "The Seedcore");
            let e = t.battlefield(P0, "Willow Elf");
            let b = t.battlefield(P0, "Grizzly Bears");
            set_poison(&mut t, P1, 2);
            set_poison(&mut t, P0, 3);
            assert!(
                refused(&mut t, P0, s, "+2/+1", &[Entity::Object(e)]),
                "an opponent needs three poison counters (you having them doesn't count)"
            );
            set_poison(&mut t, P1, 3);
            pump_target(&mut t, P0, s, "+2/+1", e, &[b], (2, 1), &[]);
        }),
        ("Okina, Temple to the Grandfathers", || {
            // "{G}, {T}: Target legendary creature gets +1/+1 until end of turn."
            // (Okina itself is legendary but no creature)
            let (t, s, _) = pump(
                "Okina, Temple to the Grandfathers",
                "G",
                "+1/+1",
                (P1, "Jerrard of the Closed Fist"),
                &[(P0, "Grizzly Bears")],
                (1, 1),
                &[],
            );
            offers(&t, P0, &[], &[s]);
        }),
        ("Sword of the Chosen", || {
            // "{T}: Target legendary creature gets +2/+2 until end of turn."
            // (the Sword itself is legendary but no creature)
            let (t, s, _) = pump(
                "Sword of the Chosen",
                "",
                "+2/+2",
                (P0, "Jerrard of the Closed Fist"),
                &[(P0, "Grizzly Bears"), (P1, "Hill Giant")],
                (2, 2),
                &[],
            );
            offers(&t, P0, &[], &[s]);
            assert!(t.obj_now(s).tapped, "{{T}}");
        }),
        ("Disciple of Tevesh Szat", || {
            // "{T}: Target creature gets -1/-1 until end of turn."
            pump(
                "Disciple of Tevesh Szat",
                "",
                "-1/-1 until",
                (P1, "Hill Giant"),
                &[(P1, "Mind Stone")],
                (-1, -1),
                &[],
            );
        }),
    ];
    run_rows(rows);
}

#[test]
fn vg2a_target_pumps_you_control() {
    cr!("602.2", "115.1", "611.2a", "514.2", "109.5", "602.5d", "606.4", "115.6");
    let rows: &[Row] = &[
        ("Zookeeper Mechan", || {
            // "{6}{R}: Target creature you control gets +4/+0 until end of turn. Activate
            // only as a sorcery."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Zookeeper Mechan");
            pay(&mut t, P0, "6R");
            let b = t.battlefield(P0, "Grizzly Bears");
            let o = t.battlefield(P1, "Hill Giant");
            t.set_step(P0, Step::BeginningOfCombat);
            assert!(
                refused(&mut t, P0, s, "+4/+0", &[Entity::Object(b)]),
                "sorcery"
            );
            t.set_step(P0, Step::PrecombatMain);
            pump_target(&mut t, P0, s, "+4/+0", b, &[o], (4, 0), &[]);
        }),
        ("Surly Farrier", || {
            // "{T}: Target creature you control gets +1/+1 and gains vigilance until end of
            // turn. Activate only as a sorcery."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Surly Farrier");
            let b = t.battlefield(P0, "Grizzly Bears");
            let o = t.battlefield(P1, "Hill Giant");
            t.set_step(P1, Step::PrecombatMain);
            assert!(
                refused(&mut t, P0, s, "vigilance", &[Entity::Object(b)]),
                "your turn"
            );
            t.set_step(P0, Step::PrecombatMain);
            pump_target(&mut t, P0, s, "vigilance", b, &[o], (1, 1), &[K::Vigilance]);
            assert!(t.obj_now(s).tapped);
        }),
        ("Kavaron Turbodrone", || {
            // "{T}: Target creature you control gets +1/+1 and gains haste until end of
            // turn. Activate only as a sorcery."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Kavaron Turbodrone");
            let b = t.battlefield_sick(P0, "Grizzly Bears");
            let o = t.battlefield(P1, "Hill Giant");
            t.set_step(P0, Step::End);
            assert!(
                refused(&mut t, P0, s, "haste", &[Entity::Object(b)]),
                "sorcery"
            );
            t.set_step(P0, Step::PrecombatMain);
            pump_target_and(
                &mut t,
                P0,
                s,
                "haste",
                b,
                &[o],
                (1, 1),
                &[K::Haste],
                |t, b| {
                    assert!(t.g.can_attack(b));
                },
            );
        }),
        ("Osgir, the Reconstructor", || {
            // "{1}, Sacrifice an artifact: Target creature you control gets +2/+0 until
            // end of turn."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Osgir, the Reconstructor");
            pay(&mut t, P0, "1");
            let b = t.battlefield(P0, "Grizzly Bears");
            let o = t.battlefield(P1, "Hill Giant");
            t.battlefield(P1, "Mind Stone");
            assert!(
                refused(&mut t, P0, s, "+2/+0", &[Entity::Object(b)]),
                "no artifact of yours"
            );
            let a = t.battlefield(P0, "Mind Stone");
            pump_target(&mut t, P0, s, "+2/+0", b, &[o], (2, 0), &[]);
            assert!(!t.on_battlefield(a), "sacrificed the artifact");
        }),
        ("Xun Yu, Wei Advisor", || {
            // "{T}: Target creature you control gets +2/+0 until end of turn. Activate only
            // during your turn, before attackers are declared."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Xun Yu, Wei Advisor");
            let b = t.battlefield(P0, "Grizzly Bears");
            let o = t.battlefield(P1, "Hill Giant");
            t.set_step(P1, Step::PrecombatMain);
            assert!(
                refused(&mut t, P0, s, "+2/+0", &[Entity::Object(b)]),
                "your turn"
            );
            t.set_step(P0, Step::DeclareAttackers);
            assert!(
                refused(&mut t, P0, s, "+2/+0", &[Entity::Object(b)]),
                "before attackers are declared"
            );
            t.set_step(P0, Step::BeginningOfCombat);
            pump_target(&mut t, P0, s, "+2/+0", b, &[o], (2, 0), &[]);
        }),
        ("Dawnhart Mentor", || {
            // "Coven — {5}{G}: Target creature you control gets +3/+3 and gains trample
            // until end of turn. Activate only if you control three or more creatures with
            // different powers."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Dawnhart Mentor");
            pay(&mut t, P0, "5G");
            let b = t.battlefield(P0, "Grizzly Bears");
            let b2 = t.battlefield(P0, "Grizzly Bears");
            let o = t.battlefield(P1, "Hill Giant");
            t.battlefield(P1, "Craw Wurm");
            assert!(
                refused(&mut t, P0, s, "+3/+3", &[Entity::Object(b)]),
                "powers 0, 2, 2: two different"
            );
            t.battlefield(P0, "Hill Giant");
            pump_target(&mut t, P0, s, "+3/+3", b, &[o], (3, 3), &[K::Trample]);
            let _ = b2;
        }),
        ("Rhonas the Indomitable", || {
            // "{2}{G}: Another target creature gets +2/+0 and gains trample until end of
            // turn."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Rhonas the Indomitable");
            pay(&mut t, P0, "2G");
            let o = t.battlefield(P1, "Hill Giant");
            pump_target(&mut t, P0, s, "+2/+0", o, &[s], (2, 0), &[K::Trample]);
        }),
        ("Wose Pathfinder", || {
            // "{6}{G}, {T}: Another target creature gets +3/+3 and gains trample until end
            // of turn."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Wose Pathfinder");
            pay(&mut t, P0, "6G");
            let b = t.battlefield(P0, "Grizzly Bears");
            pump_target(&mut t, P0, s, "+3/+3", b, &[s], (3, 3), &[K::Trample]);
            assert!(t.obj_now(s).tapped);
        }),
        ("Twigwalker", || {
            // "{1}{G}, Sacrifice ~: Two target creatures each get +2/+2 until end of turn."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Twigwalker");
            pay(&mut t, P0, "1G");
            let b = t.battlefield(P0, "Grizzly Bears");
            let o = t.battlefield(P1, "Hill Giant");
            let idle = t.battlefield(P0, "Storm Crow");
            let a = t.battlefield(P1, "Mind Stone");
            // One target slot of two targets: answered together.
            t.answer_targets(P0, &[Entity::Object(b), Entity::Object(o)]);
            act(&mut t, P0, s, "+2/+2", &[]).unwrap();
            offers(&t, P0, &[b, o, idle], &[a]);
            assert!(!t.on_battlefield(s), "sacrificed");
            t.resolve_all();
            assert_eq!(t.pt(b), (4, 4));
            assert_eq!(t.pt(o), (5, 5));
            assert_eq!(t.pt(idle), (1, 2));
            next_turn(&mut t);
            assert_eq!((t.pt(b), t.pt(o)), ((2, 2), (3, 3)));
        }),
        ("Chatterfang, Squirrel General", || {
            // "{B}, Sacrifice X Squirrels: Target creature gets +X/-X until end of turn."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Chatterfang, Squirrel General");
            pay(&mut t, P0, "B");
            let q1 = t.battlefield(P0, "Krosan Beast");
            let q2 = t.battlefield(P0, "Curious Forager");
            let b = t.battlefield(P0, "Grizzly Bears");
            let w = t.battlefield(P1, "Craw Wurm");
            let a = t.battlefield(P1, "Mind Stone");
            x_is(&mut t, P0, 2);
            t.answer_choose(P0, &[Entity::Object(q1), Entity::Object(q2)]);
            act(&mut t, P0, s, "+x/-x", &[Entity::Object(w)]).unwrap();
            offers(&t, P0, &[w, b], &[a]);
            // Squirrels only (Chatterfang is one too), not the Bears.
            let c = last_offered(&t);
            for q in [q1, q2, s] {
                assert!(c.contains(&Entity::Object(q)), "a Squirrel offered");
            }
            assert!(!c.contains(&Entity::Object(b)) && !c.contains(&Entity::Object(w)));
            assert!(
                !t.on_battlefield(q1) && !t.on_battlefield(q2),
                "two Squirrels"
            );
            assert!(t.on_battlefield(b) && t.on_battlefield(s));
            t.resolve_all();
            assert_eq!(t.pt(w), (8, 2), "+2/-2");
            next_turn(&mut t);
            assert_eq!(t.pt(w), (6, 4));
        }),
        ("Arlinn Kord // Arlinn, Embraced by the Moon", || {
            // "+1: Until end of turn, up to one target creature gets +2/+2 and gains
            // vigilance and haste."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Arlinn Kord");
            let b = t.battlefield_sick(P0, "Grizzly Bears");
            let a = t.battlefield(P1, "Mind Stone");
            let l = loyalty(&t, s);
            pump_target(
                &mut t,
                P0,
                s,
                "+1:",
                b,
                &[a],
                (2, 2),
                &[K::Vigilance, K::Haste],
            );
            assert_eq!(loyalty(&t, s), l + 1);
        }),
        ("Rowan, Fearless Sparkmage", || {
            // "+1: Up to one target creature gets +3/+0 and gains first strike until end
            // of turn."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Rowan, Fearless Sparkmage");
            let o = t.battlefield(P1, "Hill Giant");
            let a = t.battlefield(P1, "Mind Stone");
            pump_target(&mut t, P0, s, "+1:", o, &[a], (3, 0), &[K::FirstStrike]);
            assert_eq!(loyalty(&t, s), 6);
        }),
        ("Garruk, Unleashed", || {
            // "+1: Up to one target creature gets +3/+3 and gains trample until end of
            // turn."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Garruk, Unleashed");
            let b = t.battlefield(P0, "Grizzly Bears");
            let l = t.battlefield(P0, "Forest");
            pump_target(&mut t, P0, s, "+1:", b, &[l, s], (3, 3), &[K::Trample]);
            assert_eq!(loyalty(&t, s), 5);
        }),
        ("Sorin, Vampire Lord", || {
            // "+1: Up to one target creature gets +2/+0 until end of turn."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Sorin, Vampire Lord");
            let b = t.battlefield(P0, "Grizzly Bears");
            let l = t.battlefield(P1, "Forest");
            pump_target(&mut t, P0, s, "+1:", b, &[l, s], (2, 0), &[]);
            assert_eq!(loyalty(&t, s), 5);
            // "Up to one": with no target chosen it's still activated (CR 115.6).
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Sorin, Vampire Lord");
            let b = t.battlefield(P0, "Grizzly Bears");
            t.answer_targets(P0, &[]);
            act(&mut t, P0, s, "+1:", &[]).unwrap();
            t.resolve_all();
            assert_eq!(loyalty(&t, s), 5);
            assert_eq!(t.pt(b), (2, 2), "no target, no pump");
        }),
        ("Samut, the Tested", || {
            // "+1: Up to one target creature gains double strike until end of turn."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Samut, the Tested");
            let b = t.battlefield(P0, "Grizzly Bears");
            let a = t.battlefield(P0, "Mind Stone");
            pump_target(&mut t, P0, s, "+1:", b, &[a, s], (0, 0), &[K::DoubleStrike]);
            assert_eq!(loyalty(&t, s), 5);
        }),
        ("Bane's Invoker", || {
            // "Wind Walk — {8}: Up to two target creatures each get +2/+2 and gain flying
            // until end of turn."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Bane's Invoker");
            pay(&mut t, P0, "8");
            let b = t.battlefield(P0, "Grizzly Bears");
            let o = t.battlefield(P1, "Hill Giant");
            let idle = t.battlefield(P0, "Savannah Lions");
            let a = t.battlefield(P1, "Mind Stone");
            t.answer_targets(P0, &[Entity::Object(b), Entity::Object(o)]);
            act(&mut t, P0, s, "+2/+2", &[]).unwrap();
            offers(&t, P0, &[b, o, idle], &[a]);
            t.resolve_all();
            assert_eq!((t.pt(b), t.pt(o), t.pt(idle)), ((4, 4), (5, 5), (2, 1)));
            assert!(has_all(&t, b, &[K::Flying]) && has_all(&t, o, &[K::Flying]));
            assert!(!t.obj_now(idle).has_keyword(K::Flying));
            next_turn(&mut t);
            assert_eq!((t.pt(b), t.pt(o)), ((2, 2), (3, 3)));
            assert!(!t.obj_now(b).has_keyword(K::Flying));
        }),
        (
            "Tovolar, Dire Overlord // Tovolar, the Midnight Scourge",
            || {
                // Back face: "{X}{R}{G}: Target Wolf or Werewolf you control gets +X/+0 and
                // gains trample until end of turn."
                let mut t = TestGame::new(2);
                let s = t.battlefield(P0, "Tovolar, Dire Overlord");
                assert!(mtg_engine::dfc::transform_by_day_night(&mut t.g, s));
                t.g.recompute();
                assert_eq!(t.obj_now(s).chars.name, "Tovolar, the Midnight Scourge");
                pay(&mut t, P0, "3RG");
                let w = t.battlefield(P0, "Russet Wolves");
                let ww = t.battlefield(P0, "Greater Werewolf");
                let theirs = t.battlefield(P1, "Russet Wolves");
                let b = t.battlefield(P0, "Grizzly Bears");
                x_is(&mut t, P0, 3);
                pump_target(
                    &mut t,
                    P0,
                    s,
                    "+x/+0",
                    w,
                    &[theirs, b],
                    (3, 0),
                    &[K::Trample],
                );
                offers(&t, P0, &[w, ww, s], &[]);
            },
        ),
    ];
    run_rows(rows);
}
