//! verified-gap-2 (chunk A): activated abilities that give a target creature (or
//! permanent) a keyword until end of turn, one row per real card, over the many target
//! restrictions they're worded with ("target red creature", "another target white
//! creature you control", "target creature with power 5 or greater", "target Zombie",
//! ...). Each row puts a decoy the restriction excludes on the battlefield and checks it
//! wasn't offered (CR 115.1, 601.2c via 602.2b), checks the cost was paid, that the target
//! gains the keyword with the quality it names (landwalk's land type, protection's
//! color), and that it ends with the turn (CR 514.2, 611.2a).

use super::vg2a_common::*;
use mtg_engine::keywords::KeywordKind as K;
use mtg_engine::mana::ManaType;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::*;

/// A target-keyword row: `card` (on P0's battlefield) pays `cost`, targets `target` (on
/// `whose` battlefield), may not target any of `decoys` (each on the battlefield of the
/// player given), and grants `kws`.
fn grant(
    card: &str,
    cost: &str,
    text: &str,
    target: (PlayerId, &str),
    decoys: &[(PlayerId, &str)],
    kws: &[K],
) -> (TestGame, ObjectId, ObjectId) {
    grant_and(card, cost, text, target, decoys, kws, |_, _| {})
}

fn grant_and(
    card: &str,
    cost: &str,
    text: &str,
    target: (PlayerId, &str),
    decoys: &[(PlayerId, &str)],
    kws: &[K],
    check: fn(&mut TestGame, ObjectId),
) -> (TestGame, ObjectId, ObjectId) {
    let mut t = TestGame::new(2);
    let s = t.battlefield(P0, card);
    let lands = pay(&mut t, P0, cost);
    let tg = t.battlefield(target.0, target.1);
    let ds: Vec<_> = decoys.iter().map(|(p, n)| t.battlefield(*p, n)).collect();
    pump_target_and(&mut t, P0, s, text, tg, &ds, (0, 0), kws, check);
    assert!(all_tapped(&t, &lands) || lands.is_empty(), "mana paid");
    (t, s, tg)
}

#[test]
fn vg2a_target_keyword_grants_by_color() {
    cr!("602.2", "115.1", "611.2a", "514.2", "105.2", "702.80a", "702.18a");
    let rows: &[Row] = &[
        ("Jawbone Skulkin", || {
            // "{2}: Target red creature gains haste until end of turn."
            grant(
                "Jawbone Skulkin",
                "2",
                "haste",
                (P0, "Hill Giant"),
                &[(P0, "Grizzly Bears"), (P1, "Walking Corpse")],
                &[K::Haste],
            );
        }),
        ("Sootstoke Kindler", || {
            // "{T}: Target black or red creature gains haste until end of turn."
            let (t, s, _) = grant(
                "Sootstoke Kindler",
                "",
                "haste",
                (P0, "Walking Corpse"),
                &[(P0, "Grizzly Bears"), (P1, "Savannah Lions")],
                &[K::Haste],
            );
            assert!(t.obj_now(s).tapped, "{{T}}");
            grant(
                "Sootstoke Kindler",
                "",
                "haste",
                (P1, "Hill Giant"),
                &[(P0, "Grizzly Bears")],
                &[K::Haste],
            );
        }),
        ("Fang Skulkin", || {
            // "{2}: Target black creature gains wither until end of turn." Wither: its
            // damage to a creature is dealt as -1/-1 counters (CR 702.80a).
            grant_and(
                "Fang Skulkin",
                "2",
                "wither",
                (P0, "Walking Corpse"),
                &[(P0, "Hill Giant"), (P1, "Grizzly Bears")],
                &[K::Wither],
                |t, c| {
                    let w = t.battlefield(P1, "Craw Wurm");
                    t.g.deal_damage(c, Entity::Object(w), 2, false);
                    t.settle();
                    assert_eq!(t.counters(w, "-1/-1"), 2, "wither");
                    assert_eq!(t.obj_now(w).damage, 0);
                },
            );
        }),
        ("Shell Skulkin", || {
            // "{3}: Target blue creature gains shroud until end of turn."
            grant_and(
                "Shell Skulkin",
                "3",
                "shroud",
                (P0, "Wind Drake"),
                &[(P0, "Grizzly Bears"), (P1, "Hill Giant")],
                &[K::Shroud],
                |t, c| {
                    t.lands(P0, "Mountain", 1);
                    let bolt = t.hand(P0, "Lightning Bolt");
                    t.cast(P0, bolt).target(P1).go();
                    let ch = target_choices(t, P0).pop().unwrap();
                    assert!(!ch.contains(&Entity::Object(c)), "shroud: not even by you");
                    t.resolve_all();
                },
            );
        }),
        ("Might Weaver", || {
            // "{2}: Target red or white creature gains trample until end of turn."
            grant(
                "Might Weaver",
                "2",
                "trample",
                (P0, "Savannah Lions"),
                &[(P0, "Grizzly Bears"), (P1, "Wind Drake")],
                &[K::Trample],
            );
            grant(
                "Might Weaver",
                "2",
                "trample",
                (P1, "Hill Giant"),
                &[(P1, "Walking Corpse")],
                &[K::Trample],
            );
        }),
        ("Rage Weaver", || {
            // "{2}: Target black or green creature gains haste until end of turn."
            grant(
                "Rage Weaver",
                "2",
                "haste",
                (P0, "Grizzly Bears"),
                &[(P0, "Hill Giant"), (P1, "Savannah Lions")],
                &[K::Haste],
            );
            grant(
                "Rage Weaver",
                "2",
                "haste",
                (P1, "Walking Corpse"),
                &[(P1, "Wind Drake")],
                &[K::Haste],
            );
        }),
        ("Sky Weaver", || {
            // "{2}: Target white or black creature gains flying until end of turn."
            grant(
                "Sky Weaver",
                "2",
                "flying",
                (P0, "Savannah Lions"),
                &[(P0, "Grizzly Bears"), (P1, "Hill Giant")],
                &[K::Flying],
            );
            grant(
                "Sky Weaver",
                "2",
                "flying",
                (P1, "Walking Corpse"),
                &[(P1, "Wind Drake")],
                &[K::Flying],
            );
        }),
        ("Kelsinko Ranger", || {
            // "{1}{W}: Target green creature gains first strike until end of turn."
            grant(
                "Kelsinko Ranger",
                "1W",
                "first strike",
                (P1, "Grizzly Bears"),
                &[(P0, "Savannah Lions"), (P1, "Hill Giant")],
                &[K::FirstStrike],
            );
        }),
        ("Forerunner of Slaughter", || {
            // "{1}: Target colorless creature gains haste until end of turn." (a colorless
            // artifact that isn't a creature is no target either)
            grant(
                "Forerunner of Slaughter",
                "1",
                "haste",
                (P0, "Ornithopter"),
                &[
                    (P0, "Grizzly Bears"),
                    (P1, "Hill Giant"),
                    (P1, "Mind Stone"),
                ],
                &[K::Haste],
            );
        }),
    ];
    run_rows(rows);
}

#[test]
fn vg2a_target_keyword_grants_by_type() {
    cr!(
        "602.2", "115.1", "611.2a", "514.2", "205.3m", "205.4a", "602.5d", "702.36b", "702.14a",
        "107.4h"
    );
    let rows: &[Row] = &[
        ("Shizo, Death's Storehouse", || {
            // "{B}, {T}: Target legendary creature gains fear until end of turn." Fear:
            // can't be blocked except by artifact and/or black creatures (CR 702.36b).
            grant_and(
                "Shizo, Death's Storehouse",
                "B",
                "fear",
                (P0, "Jerrard of the Closed Fist"),
                &[(P0, "Grizzly Bears"), (P1, "Hill Giant")],
                &[K::Fear],
                |t, c| {
                    let giant = t.battlefield(P1, "Hill Giant");
                    t.attack(&[(c, Entity::Player(P1))], &[(giant, c)]);
                    assert_eq!(t.life(P1), 14, "a red creature couldn't block it");
                },
            );
        }),
        ("Shinka, the Bloodsoaked Keep", || {
            // "{R}, {T}: Target legendary creature gains first strike until end of turn."
            // (Shinka itself is legendary but no creature)
            let (t, s, _) = grant(
                "Shinka, the Bloodsoaked Keep",
                "R",
                "first strike",
                (P1, "Jerrard of the Closed Fist"),
                &[(P0, "Grizzly Bears")],
                &[K::FirstStrike],
            );
            offers(&t, P0, &[], &[s]);
            assert!(t.obj_now(s).tapped, "{{T}}");
        }),
        ("Daily Bugle Building", || {
            // "Smear Campaign — {1}, {T}: Target legendary creature gains menace until end
            // of turn. Activate only as a sorcery."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Daily Bugle Building");
            pay(&mut t, P0, "1");
            let j = t.battlefield(P0, "Jerrard of the Closed Fist");
            let b = t.battlefield(P0, "Grizzly Bears");
            t.set_step(P0, Step::BeginningOfCombat);
            assert!(
                refused(&mut t, P0, s, "menace", &[Entity::Object(j)]),
                "sorcery"
            );
            t.set_step(P0, Step::PrecombatMain);
            pump_target(&mut t, P0, s, "menace", j, &[b], (0, 0), &[K::Menace]);
        }),
        ("Krosan Groundshaker", || {
            // "{G}: Target Beast creature gains trample until end of turn."
            grant(
                "Krosan Groundshaker",
                "G",
                "trample",
                (P1, "Kalonian Tusker"),
                &[(P0, "Grizzly Bears")],
                &[K::Trample],
            );
        }),
        ("Elvish Pathcutter", || {
            // "{2}{G}: Target Elf creature gains forestwalk until end of turn."
            grant_and(
                "Elvish Pathcutter",
                "2G",
                "forestwalk",
                (P0, "Willow Elf"),
                &[(P0, "Grizzly Bears"), (P1, "Hill Giant")],
                &[K::Landwalk],
                |t, c| assert_eq!(walks(t, c), vec!["forestwalk"]),
            );
        }),
        ("Shabraz, the Skyshark", || {
            // "{W/U}: Target Human gains flying until end of turn."
            grant(
                "Shabraz, the Skyshark",
                "U",
                "flying",
                (P0, "Dromoka Warrior"),
                &[(P0, "Grizzly Bears"), (P1, "Hill Giant")],
                &[K::Flying],
            );
        }),
        ("Drunau Corpse Trawler", || {
            // "{2}{B}: Target Zombie gains deathtouch until end of turn."
            grant(
                "Drunau Corpse Trawler",
                "2B",
                "deathtouch",
                (P1, "Walking Corpse"),
                &[(P0, "Grizzly Bears"), (P1, "Barony Vampire")],
                &[K::Deathtouch],
            );
        }),
        ("Soraya the Falconer", || {
            // "{1}{W}: Target Bird creature gains banding until end of turn."
            grant(
                "Soraya the Falconer",
                "1W",
                "banding",
                (P0, "Storm Crow"),
                &[(P0, "Grizzly Bears"), (P1, "Wind Drake")],
                &[K::Banding],
            );
        }),
        ("Otepec Huntmaster", || {
            // "{T}: Target Dinosaur gains haste until end of turn."
            grant(
                "Otepec Huntmaster",
                "",
                "haste",
                (P0, "Gigantosaurus"),
                &[(P0, "Grizzly Bears"), (P1, "Craw Wurm")],
                &[K::Haste],
            );
        }),
        ("Brallin, Skyshark Rider", || {
            // "{R}: Target Shark gains trample until end of turn."
            grant(
                "Brallin, Skyshark Rider",
                "R",
                "trample",
                (P0, "Shabraz, the Skyshark"),
                &[(P0, "Storm Crow"), (P1, "Grizzly Bears")],
                &[K::Trample],
            );
        }),
        ("Air Marshal", || {
            // "{3}: Target Soldier gains flying until end of turn."
            grant(
                "Air Marshal",
                "3",
                "flying",
                (P1, "Devoted Hero"),
                &[(P0, "Grizzly Bears"), (P0, "Willow Elf")],
                &[K::Flying],
            );
        }),
        ("Olivia's Bloodsworn", || {
            // "{R}: Target Vampire gains haste until end of turn."
            grant(
                "Olivia's Bloodsworn",
                "R",
                "haste",
                (P0, "Barony Vampire"),
                &[(P0, "Walking Corpse"), (P1, "Grizzly Bears")],
                &[K::Haste],
            );
        }),
        ("Veteran Cathar", || {
            // "{3}{W}: Target Human gains double strike until end of turn."
            grant(
                "Veteran Cathar",
                "3W",
                "double strike",
                (P1, "Dromoka Warrior"),
                &[(P0, "Grizzly Bears"), (P1, "Hill Giant")],
                &[K::DoubleStrike],
            );
        }),
        ("Dwarven Pony", || {
            // "{1}{R}, {T}: Target Dwarf creature gains mountainwalk until end of turn."
            let (t, s, _) = grant_and(
                "Dwarven Pony",
                "1R",
                "mountainwalk",
                (P0, "Dwarven Trader"),
                &[(P0, "Grizzly Bears"), (P1, "Hill Giant")],
                &[K::Landwalk],
                |t, c| assert_eq!(walks(t, c), vec!["mountainwalk"]),
            );
            assert!(t.obj_now(s).tapped, "{{T}}");
        }),
        ("Ohran Yeti", || {
            // "{2}{S}: Target snow creature gains first strike until end of turn." {S} is
            // one mana from a snow source (CR 107.4h): three Wastes can't pay it.
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Ohran Yeti");
            t.lands(P0, "Wastes", 3);
            let b = t.battlefield(P0, "Grizzly Bears");
            let d = t.battlefield(P1, "Diamond Faerie");
            assert!(
                refused(&mut t, P0, s, "first strike", &[Entity::Object(d)]),
                "no snow source"
            );
            let snow = t.battlefield(P0, "Snow-Covered Forest");
            // The snow land is snow but no creature.
            pump_target(
                &mut t,
                P0,
                s,
                "first strike",
                d,
                &[b, snow],
                (0, 0),
                &[K::FirstStrike],
            );
            assert!(t.obj_now(snow).tapped, "{{S}} paid from the snow source");
        }),
    ];
    run_rows(rows);
}

#[test]
fn vg2a_target_keyword_grants_you_control() {
    cr!("602.2", "115.1", "611.2a", "514.2", "109.5", "602.5d", "702.16a", "702.12b");
    let rows: &[Row] = &[
        ("Crimson Mage", || {
            // "{R}: Target creature you control gains haste until end of turn."
            grant(
                "Crimson Mage",
                "R",
                "haste",
                (P0, "Grizzly Bears"),
                &[(P1, "Hill Giant")],
                &[K::Haste],
            );
        }),
        ("Somberwald Alpha", || {
            // "{1}{G}: Target creature you control gains trample until end of turn."
            grant(
                "Somberwald Alpha",
                "1G",
                "trample",
                (P0, "Grizzly Bears"),
                &[(P1, "Hill Giant")],
                &[K::Trample],
            );
        }),
        ("Raccoon Rallier", || {
            // "{T}: Target creature you control gains haste until end of turn. Activate
            // only as a sorcery."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Raccoon Rallier");
            let b = t.battlefield_sick(P0, "Grizzly Bears");
            let g = t.battlefield(P1, "Hill Giant");
            t.set_step(P0, Step::BeginningOfCombat);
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
                &[g],
                (0, 0),
                &[K::Haste],
                |t, b| {
                    assert!(t.g.can_attack(b), "haste lets it attack");
                },
            );
            assert!(t.obj_now(s).tapped, "{{T}}");
        }),
        ("Necrogen Rotpriest", || {
            // "{1}{B}{G}: Target creature you control with toxic gains deathtouch until
            // end of turn."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Necrogen Rotpriest");
            pay(&mut t, P0, "1BG");
            let b = t.battlefield(P0, "Grizzly Bears");
            let theirs = t.battlefield(P1, "Bloodroot Apothecary");
            let mine = t.battlefield(P0, "Bloodroot Apothecary");
            pump_target(
                &mut t,
                P0,
                s,
                "deathtouch",
                mine,
                &[b, theirs],
                (0, 0),
                &[K::Deathtouch],
            );
        }),
        ("Sylvan Safekeeper", || {
            // "Sacrifice a land: Target creature you control gains shroud until end of
            // turn."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Sylvan Safekeeper");
            let l = t.battlefield(P0, "Forest");
            let b = t.battlefield(P0, "Grizzly Bears");
            let g = t.battlefield(P1, "Hill Giant");
            pump_target(&mut t, P0, s, "shroud", b, &[g], (0, 0), &[K::Shroud]);
            assert!(!t.on_battlefield(l) && t.in_graveyard(P0, "Forest"));
        }),
        ("Paragon of New Dawns", || {
            // "{W}, {T}: Another target white creature you control gains vigilance until
            // end of turn."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Paragon of New Dawns");
            pay(&mut t, P0, "W");
            let l = t.battlefield(P0, "Savannah Lions");
            let b = t.battlefield(P0, "Grizzly Bears");
            let o = t.battlefield(P1, "Savannah Lions");
            pump_target(
                &mut t,
                P0,
                s,
                "vigilance",
                l,
                &[s, b, o],
                (0, 0),
                &[K::Vigilance],
            );
            assert!(t.obj_now(s).tapped, "{{T}}");
        }),
        ("Paragon of Fierce Defiance", || {
            // "{R}, {T}: Another target red creature you control gains haste until end of
            // turn."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Paragon of Fierce Defiance");
            pay(&mut t, P0, "R");
            let g = t.battlefield(P0, "Hill Giant");
            let b = t.battlefield(P0, "Grizzly Bears");
            let o = t.battlefield(P1, "Hill Giant");
            pump_target(&mut t, P0, s, "haste", g, &[s, b, o], (0, 0), &[K::Haste]);
        }),
        ("Paragon of Eternal Wilds", || {
            // "{G}, {T}: Another target green creature you control gains trample until end
            // of turn."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Paragon of Eternal Wilds");
            pay(&mut t, P0, "G");
            let b = t.battlefield(P0, "Grizzly Bears");
            let g = t.battlefield(P0, "Hill Giant");
            let o = t.battlefield(P1, "Grizzly Bears");
            pump_target(
                &mut t,
                P0,
                s,
                "trample",
                b,
                &[s, g, o],
                (0, 0),
                &[K::Trample],
            );
        }),
        ("Paragon of Open Graves", || {
            // "{2}{B}, {T}: Another target black creature you control gains deathtouch
            // until end of turn."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Paragon of Open Graves");
            pay(&mut t, P0, "2B");
            let z = t.battlefield(P0, "Walking Corpse");
            let b = t.battlefield(P0, "Grizzly Bears");
            let o = t.battlefield(P1, "Walking Corpse");
            pump_target(
                &mut t,
                P0,
                s,
                "deathtouch",
                z,
                &[s, b, o],
                (0, 0),
                &[K::Deathtouch],
            );
        }),
        ("The Destined Black Mage", || {
            // "{B}, {T}: Another target creature you control gains deathtouch until end of
            // turn."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "The Destined Black Mage");
            pay(&mut t, P0, "B");
            let b = t.battlefield(P0, "Grizzly Bears");
            let o = t.battlefield(P1, "Hill Giant");
            pump_target(
                &mut t,
                P0,
                s,
                "deathtouch",
                b,
                &[s, o],
                (0, 0),
                &[K::Deathtouch],
            );
        }),
        ("Selfless Savior", || {
            // "Sacrifice ~: Another target creature you control gains indestructible until
            // end of turn."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Selfless Savior");
            let b = t.battlefield(P0, "Grizzly Bears");
            let o = t.battlefield(P1, "Hill Giant");
            act(&mut t, P0, s, "indestructible", &[Entity::Object(b)]).unwrap();
            offers(&t, P0, &[b], &[s, o]);
            assert!(t.in_graveyard(P0, "Selfless Savior"), "sacrificed");
            t.resolve_all();
            assert!(t.obj_now(b).has_keyword(K::Indestructible));
            t.g.destroy(b, None);
            t.settle();
            assert!(t.on_battlefield(b), "not destroyed");
            next_turn(&mut t);
            assert!(!t.obj_now(b).has_keyword(K::Indestructible));
        }),
        ("Earth Kingdom Protectors", || {
            // "Sacrifice ~: Another target Ally you control gains indestructible until end
            // of turn."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Earth Kingdom Protectors");
            let a = t.battlefield(P0, "Expedition Envoy");
            let b = t.battlefield(P0, "Grizzly Bears");
            let o = t.battlefield(P1, "Expedition Envoy");
            act(&mut t, P0, s, "indestructible", &[Entity::Object(a)]).unwrap();
            offers(&t, P0, &[a], &[s, b, o]);
            assert!(t.in_graveyard(P0, "Earth Kingdom Protectors"));
            t.resolve_all();
            assert!(t.obj_now(a).has_keyword(K::Indestructible));
            next_turn(&mut t);
            assert!(!t.obj_now(a).has_keyword(K::Indestructible));
        }),
        ("Torch Courier", || {
            // "Sacrifice ~: Another target creature gains haste until end of turn." (any
            // other creature, the opponent's too)
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Torch Courier");
            let b = t.battlefield_sick(P0, "Grizzly Bears");
            let o = t.battlefield(P1, "Hill Giant");
            let a = t.battlefield(P1, "Mind Stone");
            act(&mut t, P0, s, "haste", &[Entity::Object(b)]).unwrap();
            offers(&t, P0, &[b, o], &[s, a]);
            assert!(t.in_graveyard(P0, "Torch Courier"));
            t.resolve_all();
            assert!(t.obj_now(b).has_keyword(K::Haste) && t.g.can_attack(b));
            next_turn(&mut t);
            assert!(!t.obj_now(b).has_keyword(K::Haste));
        }),
        ("Krovikan Elementalist", || {
            // "{U}{U}: Target creature you control gains flying until end of turn.
            // Sacrifice it at the beginning of the next end step."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Krovikan Elementalist");
            pay(&mut t, P0, "UU");
            let b = t.battlefield(P0, "Grizzly Bears");
            let o = t.battlefield(P1, "Hill Giant");
            act(&mut t, P0, s, "flying", &[Entity::Object(b)]).unwrap();
            offers(&t, P0, &[b], &[o]);
            t.resolve_all();
            assert!(t.obj_now(b).has_keyword(K::Flying));
            t.advance_to(P0, Step::End);
            t.resolve_all();
            assert!(!t.on_battlefield(b), "sacrificed at the end step");
            assert!(t.in_graveyard(P0, "Grizzly Bears"));
            assert!(t.on_battlefield(s));
        }),
        ("Patriot, Shield Wielder", || {
            // "{2}, {T}: Another target creature you control gets +2/+0 and gains hexproof
            // until end of turn."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Patriot, Shield Wielder");
            let l = pay(&mut t, P0, "2");
            let b = t.battlefield(P0, "Grizzly Bears");
            let o = t.battlefield(P1, "Hill Giant");
            pump_target(
                &mut t,
                P0,
                s,
                "hexproof",
                b,
                &[s, o],
                (2, 0),
                &[K::Hexproof],
            );
            assert!(all_tapped(&t, &l) && t.obj_now(s).tapped, "{{2}}, {{T}}");
        }),
        ("Eight-and-a-Half-Tails", || {
            // "{1}{W}: Target permanent you control gains protection from white until end
            // of turn."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Eight-and-a-Half-Tails");
            pay(&mut t, P0, "1W");
            let r = t.battlefield(P0, "Mind Stone");
            let o = t.battlefield(P1, "Mind Stone");
            pump_target_and(
                &mut t,
                P0,
                s,
                "protection from white",
                r,
                &[o],
                (0, 0),
                &[K::Protection],
                |t, r| {
                    protection(t, r, &["Savannah Lions"], &["Grizzly Bears"]);
                },
            );
        }),
        ("Armored Guardian", || {
            // "{1}{W}{W}: Target creature you control gains protection from the color of
            // your choice until end of turn."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Armored Guardian");
            pay(&mut t, P0, "1WW");
            let b = t.battlefield(P0, "Grizzly Bears");
            let o = t.battlefield(P1, "Hill Giant");
            color(&mut t, P0, ManaType::R);
            pump_target_and(
                &mut t,
                P0,
                s,
                "protection",
                b,
                &[o],
                (0, 0),
                &[K::Protection],
                |t, b| {
                    protection(t, b, &["Hill Giant"], &["Walking Corpse", "Savannah Lions"]);
                },
            );
        }),
        ("Moonlit Strider", || {
            // "Sacrifice ~: Target creature you control gains protection from the color of
            // your choice until end of turn."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Moonlit Strider");
            let b = t.battlefield(P0, "Grizzly Bears");
            let o = t.battlefield(P1, "Hill Giant");
            color(&mut t, P0, ManaType::B);
            act(&mut t, P0, s, "protection", &[Entity::Object(b)]).unwrap();
            offers(&t, P0, &[b], &[o]);
            assert!(!t.on_battlefield(s), "sacrificed");
            t.resolve_all();
            protection(&mut t, b, &["Walking Corpse"], &["Hill Giant"]);
            next_turn(&mut t);
            assert!(!t.obj_now(b).has_keyword(K::Protection));
        }),
        ("Sygg, River Guide", || {
            // "{1}{W}: Target Merfolk you control gains protection from the color of your
            // choice until end of turn."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Sygg, River Guide");
            pay(&mut t, P0, "1W");
            let m = t.battlefield(P0, "Sworn Guardian");
            let b = t.battlefield(P0, "Grizzly Bears");
            let o = t.battlefield(P1, "Sworn Guardian");
            color(&mut t, P0, ManaType::G);
            pump_target_and(
                &mut t,
                P0,
                s,
                "protection",
                m,
                &[b, o],
                (0, 0),
                &[K::Protection],
                |t, m| {
                    protection(t, m, &["Grizzly Bears"], &["Hill Giant"]);
                },
            );
        }),
        ("Alseid of Life's Bounty", || {
            // "{1}, Sacrifice ~: Target creature or enchantment you control gains
            // protection from the color of your choice until end of turn."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Alseid of Life's Bounty");
            pay(&mut t, P0, "1");
            let e = t.battlefield(P0, "Bitter Reunion");
            let b = t.battlefield(P0, "Grizzly Bears");
            let r = t.battlefield(P0, "Mind Stone");
            let o = t.battlefield(P1, "Hill Giant");
            color(&mut t, P0, ManaType::W);
            act(&mut t, P0, s, "protection", &[Entity::Object(e)]).unwrap();
            offers(&t, P0, &[e, b], &[r, o]);
            assert!(!t.on_battlefield(s), "sacrificed");
            t.resolve_all();
            protection(&mut t, e, &["Savannah Lions"], &["Hill Giant"]);
        }),
    ];
    run_rows(rows);
}

#[test]
fn vg2a_target_keyword_grants_by_quality() {
    cr!("602.2", "115.1", "611.2a", "514.2", "208.1", "602.5d", "702.14a");
    let rows: &[Row] = &[
        ("Beacon Behemoth", || {
            // "{1}: Target creature with power 5 or greater gains vigilance until end of
            // turn." Power exactly 5 is enough, 4 isn't.
            let (t, s, _) = grant(
                "Beacon Behemoth",
                "1",
                "vigilance",
                (P1, "Spined Wurm"),
                &[(P0, "Rumbling Baloth"), (P0, "Grizzly Bears")],
                &[K::Vigilance],
            );
            offers(&t, P0, &[s], &[]);
        }),
        ("Whalebone Glider", || {
            // "{2}, {T}: Target creature with power 3 or less gains flying until end of
            // turn."
            // Power exactly 3 is a target, 4 isn't.
            grant(
                "Whalebone Glider",
                "2",
                "flying",
                (P0, "Hill Giant"),
                &[(P1, "Craw Wurm"), (P1, "Rumbling Baloth")],
                &[K::Flying],
            );
        }),
        ("Cave People", || {
            // "{1}{R}{R}, {T}: Target creature gains mountainwalk until end of turn."
            grant_and(
                "Cave People",
                "1RR",
                "mountainwalk",
                (P1, "Grizzly Bears"),
                &[(P1, "Mind Stone")],
                &[K::Landwalk],
                |t, c| assert_eq!(walks(t, c), vec!["mountainwalk"]),
            );
        }),
        ("High-Flying Ace", || {
            // "{3}{W}: Target creature without flying gains flying until end of turn.
            // Activate only as a sorcery."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "High-Flying Ace");
            pay(&mut t, P0, "3W");
            let b = t.battlefield(P0, "Grizzly Bears");
            let d = t.battlefield(P1, "Wind Drake");
            t.set_step(P0, Step::BeginningOfCombat);
            assert!(
                refused(&mut t, P0, s, "flying", &[Entity::Object(b)]),
                "sorcery"
            );
            t.set_step(P0, Step::PrecombatMain);
            pump_target(&mut t, P0, s, "flying", b, &[d, s], (0, 0), &[K::Flying]);
        }),
    ];
    run_rows(rows);
}
