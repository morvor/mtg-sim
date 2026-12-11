//! Structure-coverage tests (item `verified-gap-3`): static abilities, part 2 — keyword
//! grants to a class of creatures, conditional keywords and bonuses ("as long as ...",
//! "during your turn", "for each ..."), equipped and enchanted bonuses, targeting
//! restrictions and "enters tapped unless". Each case checks the affected objects and a
//! decoy each filter or condition must leave alone (the condition's false case).

use super::vg3_common::*;
use mtg_engine::keywords::KeywordKind;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::types::Color;
use mtg_engine::*;

fn kw(t: &TestGame, id: ObjectId, k: KeywordKind) -> bool {
    t.obj_now(id).has_keyword(k)
}

fn tapped(t: &TestGame, id: ObjectId) -> bool {
    t.obj_now(id).tapped
}

fn equip(t: &mut TestGame, creature: ObjectId) -> ObjectId {
    let e = t.battlefield(P0, "Bonesplitter");
    assert!(t.g.attach(e, obj(creature)));
    t.g.recompute();
    e
}

/// P0 declares `attackers` attacking P1; stops in the declare attackers step.
fn p0_declared(t: &mut TestGame, attackers: &[ObjectId]) {
    let a: Vec<_> = attackers.iter().map(|c| (*c, pl(P1))).collect();
    declare(t, &a);
    t.advance_to(P0, Step::DeclareAttackers);
    t.resolve_all();
}

/// The candidates P1 is offered for `spell` (cast during P1's turn, aimed at P0's
/// `target` when it's offered).
fn p1_spell_choices(t: &mut TestGame, spell: &str) -> Vec<Entity> {
    t.set_step(P1, Step::PrecombatMain);
    let c = pay(t, P1, spell);
    let _ = t.cast(P1, c).target(pl(P0)).try_go();
    target_choices(t, P1).pop().unwrap_or_default()
}

/// Rows of "<class> creatures you control have <keyword>": (card, member, non-member,
/// keyword).
fn class_keyword(name: &str, member: &str, other: &str, k: KeywordKind) {
    let mut t = TestGame::new(2);
    t.battlefield(P0, name);
    let m = t.battlefield(P0, member);
    let o = t.battlefield(P0, other);
    let theirs = t.battlefield(P1, member);
    assert!(kw(&t, m, k), "{member} has {k:?}");
    assert!(!kw(&t, o, k), "{other} doesn't");
    assert!(!kw(&t, theirs, k), "an opponent's {member} doesn't");
}

#[test]
fn statics_class_keyword_grants() {
    cr!("604.2", "613.1f");
    cases(&[
        // "Other creatures you control have extort."
        ("Pontiff of Blight", |_, n| {
            class_keyword(n, "Grizzly Bears", "Sol Ring", KeywordKind::Extort)
        }),
        // "Black creatures you control have wither."
        ("Corrosive Mentor", |_, n| {
            class_keyword(n, "Dross Crocodile", "Grizzly Bears", KeywordKind::Wither)
        }),
        // "Green creatures you control have trample."
        ("Roughshod Mentor", |_, n| {
            class_keyword(n, "Grizzly Bears", "Raging Goblin", KeywordKind::Trample)
        }),
        // "Sliver creatures you control have exalted."
        ("First Sliver's Chosen", |_, n| {
            class_keyword(n, "Metallic Sliver", "Grizzly Bears", KeywordKind::Exalted)
        }),
        // "Artifact creatures you control have haste."
        ("Thopter Engineer", |_, n| {
            class_keyword(n, "Metallic Sliver", "Grizzly Bears", KeywordKind::Haste)
        }),
        // "Other Elementals you control have trample."
        ("Thicket Crasher", |_, n| {
            class_keyword(n, "Scoria Elemental", "Grizzly Bears", KeywordKind::Trample)
        }),
        // "Red creatures you control have first strike."
        ("Bloodmark Mentor", |_, n| {
            class_keyword(
                n,
                "Raging Goblin",
                "Grizzly Bears",
                KeywordKind::FirstStrike,
            )
        }),
        // "Other Knights you control have horsemanship."
        ("Herald of Hoofbeats", |_, n| {
            class_keyword(
                n,
                "Attended Knight",
                "Grizzly Bears",
                KeywordKind::Horsemanship,
            )
        }),
        // "Other Minotaurs you control have first strike."
        ("Neheb, the Worthy", |_, n| {
            class_keyword(
                n,
                "Felhide Minotaur",
                "Grizzly Bears",
                KeywordKind::FirstStrike,
            )
        }),
        // "Multicolored creatures you control have haste." (and flying, trample,
        // vigilance, deathtouch)
        ("Maze Rusher", |_, n| {
            class_keyword(n, "Woolly Thoctar", "Grizzly Bears", KeywordKind::Haste)
        }),
        ("Maze Glider", |_, n| {
            class_keyword(n, "Woolly Thoctar", "Grizzly Bears", KeywordKind::Flying)
        }),
        ("Maze Behemoth", |_, n| {
            class_keyword(n, "Woolly Thoctar", "Grizzly Bears", KeywordKind::Trample)
        }),
        ("Maze Sentinel", |_, n| {
            class_keyword(n, "Woolly Thoctar", "Grizzly Bears", KeywordKind::Vigilance)
        }),
        ("Maze Abomination", |_, n| {
            class_keyword(
                n,
                "Woolly Thoctar",
                "Grizzly Bears",
                KeywordKind::Deathtouch,
            )
        }),
        // "Other legendary creatures you control have menace."
        ("Shanid, Sleepers' Scourge", |_, n| {
            class_keyword(
                n,
                "Isamaru, Hound of Konda",
                "Grizzly Bears",
                KeywordKind::Menace,
            )
        }),
        // "Other Minotaur creatures you control have deathtouch."
        ("Felhide Petrifier", |_, n| {
            class_keyword(
                n,
                "Felhide Minotaur",
                "Grizzly Bears",
                KeywordKind::Deathtouch,
            )
        }),
        // "Other artifact creatures you control have hexproof."
        ("Cryptothrall", |_, n| {
            class_keyword(n, "Metallic Sliver", "Grizzly Bears", KeywordKind::Hexproof)
        }),
        // "Creatures you control have double strike and lifelink."
        ("True Conviction", |t, n| {
            t.battlefield(P0, n);
            let b = t.battlefield(P0, "Grizzly Bears");
            let theirs = t.battlefield(P1, "Grizzly Bears");
            assert!(kw(t, b, KeywordKind::DoubleStrike) && kw(t, b, KeywordKind::Lifelink));
            assert!(!kw(t, theirs, KeywordKind::DoubleStrike));
            attack_p1(t, &[b]);
            assert_eq!((t.life(P0), t.life(P1)), (24, 16));
        }),
        // "Other creatures you control have trample and ward {2}."
        ("Giant Ankheg", |t, n| {
            let c = t.battlefield(P0, n);
            let b = t.battlefield(P0, "Grizzly Bears");
            let theirs = t.battlefield(P1, "Grizzly Bears");
            assert!(kw(t, b, KeywordKind::Trample) && kw(t, b, KeywordKind::Ward));
            assert!(!kw(t, theirs, KeywordKind::Ward));
            let _ = c;
            // P1 can't pay {2} more: its Bolt at the Bears is countered.
            t.set_step(P1, Step::PrecombatMain);
            t.lands(P1, "Mountain", 1);
            let bolt = t.hand(P1, "Lightning Bolt");
            t.cast(P1, bolt).target(b).go();
            t.resolve_all();
            assert!(t.on_battlefield(b));
            assert_eq!(damage(t, b), 0);
        }),
        // "Wall creatures you control get +1/+0 and have banding."
        ("Fortified Area", |t, n| {
            t.battlefield(P0, n);
            let w = t.battlefield(P0, "Wall of Wood");
            let b = t.battlefield(P0, "Grizzly Bears");
            let theirs = t.battlefield(P1, "Wall of Wood");
            assert_eq!(t.pt(w), (1, 3));
            assert!(kw(t, w, KeywordKind::Banding));
            assert_eq!(t.pt(b), (2, 2));
            assert!(!kw(t, b, KeywordKind::Banding));
            assert_eq!(t.pt(theirs), (0, 3), "an opponent's Wall");
            assert!(!kw(t, theirs, KeywordKind::Banding));
        }),
        // "Skeletons you control get +1/+0 and have haste."
        ("Corpses of the Lost", |t, n| {
            t.battlefield(P0, n);
            let s = t.battlefield(P0, "Drudge Skeletons");
            let b = t.battlefield(P0, "Grizzly Bears");
            let theirs = t.battlefield(P1, "Drudge Skeletons");
            assert_eq!(t.pt(s), (2, 1));
            assert!(kw(t, s, KeywordKind::Haste));
            assert!(!kw(t, b, KeywordKind::Haste));
            assert_eq!(t.pt(theirs), (1, 1), "an opponent's Skeleton");
            assert!(!kw(t, theirs, KeywordKind::Haste));
        }),
        // "Other Merfolk you control get +1/+0 and have flying."
        ("Mist Dancer", |t, n| {
            t.battlefield(P0, n);
            let m = t.battlefield(P0, "Coral Merfolk");
            let theirs = t.battlefield(P1, "Coral Merfolk");
            assert_eq!(t.pt(m), (3, 1));
            assert!(kw(t, m, KeywordKind::Flying));
            assert_eq!(t.pt(theirs), (2, 1));
            assert!(!kw(t, theirs, KeywordKind::Flying));
        }),
        // "Creatures you control get +0/+1 and have reach."
        ("Spidersilk Armor", |t, n| {
            t.battlefield(P0, n);
            let b = t.battlefield(P0, "Grizzly Bears");
            let theirs = t.battlefield(P1, "Grizzly Bears");
            assert_eq!(t.pt(b), (2, 3));
            assert!(kw(t, b, KeywordKind::Reach));
            assert_eq!(t.pt(theirs), (2, 2));
        }),
    ]);
}

#[test]
fn statics_conditional_keywords_and_bonuses() {
    cr!("604.2", "613.4c", "611.3a");
    cases(&[
        // "As long as this creature is equipped, it gets +0/+2."
        ("Dwarfhold Champion", |t, n| {
            let c = t.battlefield(P0, n);
            assert_eq!(t.pt(c), (3, 1));
            equip(t, c);
            assert_eq!(t.pt(c), (5, 3), "+2/+0 from Bonesplitter, +0/+2");
        }),
        // "As long as this creature is equipped, it has menace."
        ("Armory Veteran", |t, n| {
            let c = t.battlefield(P0, n);
            assert!(!kw(t, c, KeywordKind::Menace));
            equip(t, c);
            assert!(kw(t, c, KeywordKind::Menace));
        }),
        // "As long as this creature is equipped, it gets +1/+1."
        ("Leonin Lightbringer", |t, n| {
            let c = t.battlefield(P0, n);
            assert_eq!(t.pt(c), (3, 2));
            equip(t, c);
            assert_eq!(t.pt(c), (6, 3));
        }),
        // "As long as this creature is equipped, it has haste."
        ("Fireblade Charger", |t, n| {
            let c = t.battlefield_sick(P0, n);
            assert!(!kw(t, c, KeywordKind::Haste));
            equip(t, c);
            assert!(kw(t, c, KeywordKind::Haste));
        }),
        // "This creature gets +1/+1 for each age counter on it."
        ("Earthen Goo", |t, n| {
            let c = t.battlefield(P0, n);
            t.g.add_counters(obj(c), "age", 2, None);
            t.g.recompute();
            assert_eq!(t.pt(c), (4, 4));
        }),
        // "Attacking Pirates you control get +2/+0."
        ("Dire Fleet Neckbreaker", |t, n| {
            t.battlefield(P0, n);
            let p = t.battlefield(P0, "Swab Goblin");
            let home = t.battlefield(P0, "Swab Goblin");
            let b = t.battlefield(P0, "Grizzly Bears");
            assert_eq!(t.pt(p), (2, 2));
            p0_declared(t, &[p, b]);
            assert_eq!(t.pt(p), (4, 2));
            assert_eq!(t.pt(home), (2, 2));
            assert_eq!(t.pt(b), (2, 2));
        }),
        // "Legendary creatures you control get +1/+0."
        ("Rising of the Day", |t, n| {
            t.battlefield(P0, n);
            let l = t.battlefield(P0, "Isamaru, Hound of Konda");
            let b = t.battlefield(P0, "Grizzly Bears");
            let theirs = t.battlefield(P1, "Isamaru, Hound of Konda");
            assert_eq!(t.pt(l), (3, 2));
            assert_eq!(t.pt(b), (2, 2));
            assert_eq!(t.pt(theirs), (2, 2));
        }),
        // "Enchanted creatures you control get +2/+2."
        ("A Tale for the Ages", |t, n| {
            t.battlefield(P0, n);
            let b = t.battlefield(P0, "Grizzly Bears");
            let o = t.battlefield(P0, "Grizzly Bears");
            let theirs = t.battlefield(P1, "Hill Giant");
            cast_resolve(t, P0, "Messenger's Speed", &[obj(b)]);
            cast_resolve(t, P0, "Pacifism", &[obj(theirs)]);
            assert_eq!(t.pt(b), (4, 4));
            assert_eq!(t.pt(o), (2, 2));
            assert_eq!(t.pt(theirs), (3, 3), "an opponent's");
        }),
        // "Enchanted creature has trample and haste."
        ("Messenger's Speed", |t, n| {
            let b = t.battlefield_sick(P0, "Grizzly Bears");
            cast_resolve(t, P0, n, &[obj(b)]);
            assert!(kw(t, b, KeywordKind::Trample) && kw(t, b, KeywordKind::Haste));
        }),
        // "Enchanted creature gets +3/+1 and is black."
        ("Sinister Strength", |t, n| {
            let b = t.battlefield(P0, "Grizzly Bears");
            cast_resolve(t, P0, n, &[obj(b)]);
            assert_eq!(t.pt(b), (5, 3));
            let cs: Vec<Color> = t.obj_now(b).chars.colors.iter().collect();
            assert_eq!(cs, vec![Color::Black], "black instead of green");
        }),
        // "Enchanted creature gets -1/-1 and has fear."
        ("Cursed Flesh", |t, n| {
            let b = t.battlefield(P0, "Hill Giant");
            cast_resolve(t, P0, n, &[obj(b)]);
            assert_eq!(t.pt(b), (2, 2));
            assert!(kw(t, b, KeywordKind::Fear));
        }),
        // "Enchanted creature gets +1/+0 and has fear."
        ("Dragon Shadow", |t, n| {
            let b = t.battlefield(P0, "Grizzly Bears");
            cast_resolve(t, P0, n, &[obj(b)]);
            assert_eq!(t.pt(b), (3, 2));
            assert!(kw(t, b, KeywordKind::Fear));
        }),
        // "Enchanted creature has defender and flying."
        ("Zephyr Net", |t, n| {
            let b = t.battlefield(P1, "Grizzly Bears");
            cast_resolve(t, P0, n, &[obj(b)]);
            assert!(kw(t, b, KeywordKind::Defender) && kw(t, b, KeywordKind::Flying));
            assert!(!t.g.can_attack(b));
        }),
        // "Enchanted creature gets +0/+1 and has flying."
        ("Soar", |t, n| {
            let b = t.battlefield(P0, "Grizzly Bears");
            cast_resolve(t, P0, n, &[obj(b)]);
            assert_eq!(t.pt(b), (2, 3));
            assert!(kw(t, b, KeywordKind::Flying));
        }),
        // "Adelbert Steiner gets +1/+1 for each Equipment you control."
        ("Adelbert Steiner", |t, n| {
            let c = t.battlefield(P0, n);
            t.battlefield(P0, "Bonesplitter");
            t.battlefield(P0, "Bonesplitter");
            t.battlefield(P1, "Bonesplitter");
            assert_eq!(t.pt(c), (4, 3));
        }),
        // "Multicolored creatures you control get +1/+1."
        ("Glass of the Guildpact", |t, n| {
            t.battlefield(P0, n);
            let m = t.battlefield(P0, "Woolly Thoctar");
            let b = t.battlefield(P0, "Grizzly Bears");
            let theirs = t.battlefield(P1, "Woolly Thoctar");
            assert_eq!(t.pt(m), (6, 5));
            assert_eq!(t.pt(b), (2, 2));
            assert_eq!(t.pt(theirs), (5, 4));
        }),
        // "This creature gets +2/+0 as long as you control an Island."
        ("Coastal Bulwark", |t, n| {
            let c = t.battlefield(P0, n);
            t.battlefield(P1, "Island");
            assert_eq!(t.pt(c), (1, 3));
            t.battlefield(P0, "Island");
            assert_eq!(t.pt(c), (3, 3));
        }),
        // "This creature has banding as long as you control a Plains."
        ("Dire Wolves", |t, n| {
            let c = t.battlefield(P0, n);
            t.battlefield(P1, "Plains");
            assert!(!kw(t, c, KeywordKind::Banding));
            t.battlefield(P0, "Plains");
            assert!(kw(t, c, KeywordKind::Banding));
        }),
        // "This creature gets +4/+4 for each other Giant you control."
        ("Borderland Behemoth", |t, n| {
            let c = t.battlefield(P0, n);
            t.battlefield(P0, "Hill Giant");
            t.battlefield(P0, "Lowland Giant");
            t.battlefield(P1, "Hill Giant");
            assert_eq!(t.pt(c), (12, 12));
        }),
        // "Other nonblack creatures you control get +1/+1."
        ("Angel of Jubilation", |t, n| {
            let c = t.battlefield(P0, n);
            let b = t.battlefield(P0, "Grizzly Bears");
            let k = t.battlefield(P0, "Dross Crocodile");
            let theirs = t.battlefield(P1, "Grizzly Bears");
            assert_eq!(t.pt(b), (3, 3));
            assert_eq!(t.pt(k), (5, 1));
            assert_eq!(t.pt(theirs), (2, 2));
            assert_eq!(t.pt(c), (3, 3), "other");
        }),
        // "This creature gets +2/+0 for each other Goblin you control."
        ("Boneclub Berserker", |t, n| {
            let c = t.battlefield(P0, n);
            t.battlefield(P0, "Raging Goblin");
            t.battlefield(P0, "Goblin Piker");
            t.battlefield(P1, "Goblin Piker");
            assert_eq!(t.pt(c), (6, 4));
        }),
        // "This creature has flying as long as you control an artifact."
        ("Aeronaut Tinkerer", |t, n| {
            let c = t.battlefield(P0, n);
            t.battlefield(P1, "Sol Ring");
            assert!(!kw(t, c, KeywordKind::Flying));
            t.battlefield(P0, "Sol Ring");
            assert!(kw(t, c, KeywordKind::Flying));
        }),
        // "Leonardo gets +1/+0 for each other creature you control."
        ("Leonardo, Big Brother", |t, n| {
            let c = t.battlefield(P0, n);
            t.battlefield(P0, "Grizzly Bears");
            t.battlefield(P0, "Grizzly Bears");
            t.battlefield(P1, "Grizzly Bears");
            t.battlefield(P0, "Sol Ring");
            assert_eq!(t.pt(c), (3, 3));
        }),
        // "This creature has trample as long as you control a snow land."
        ("Woolly Mammoths", |t, n| {
            let c = t.battlefield(P0, n);
            t.battlefield(P0, "Forest");
            t.battlefield(P1, "Snow-Covered Forest");
            assert!(!kw(t, c, KeywordKind::Trample));
            t.battlefield(P0, "Snow-Covered Forest");
            assert!(kw(t, c, KeywordKind::Trample));
        }),
        // "Hellbent — This creature has shadow as long as you have no cards in hand."
        ("Cutthroat il-Dal", |t, n| {
            let c = t.battlefield(P0, n);
            assert!(kw(t, c, KeywordKind::Shadow));
            t.hand(P0, "Grizzly Bears");
            assert!(!kw(t, c, KeywordKind::Shadow));
        }),
        // "Other enchantment creatures you control get +1/+1."
        ("Weaver of Harmony", |t, n| {
            let c = t.battlefield(P0, n);
            let e = t.battlefield(P0, "Nyxborn Marauder");
            let b = t.battlefield(P0, "Grizzly Bears");
            let theirs = t.battlefield(P1, "Nyxborn Marauder");
            assert_eq!(t.pt(e), (5, 4));
            assert_eq!(t.pt(b), (2, 2));
            assert_eq!(t.pt(theirs), (4, 3));
            assert_eq!(t.pt(c), (2, 2), "other");
        }),
        // "This creature has double strike as long as you control a Gate."
        ("Garrison Sergeant", |t, n| {
            let c = t.battlefield(P0, n);
            t.battlefield(P1, "Azorius Guildgate");
            assert!(!kw(t, c, KeywordKind::DoubleStrike));
            t.battlefield(P0, "Azorius Guildgate");
            assert!(kw(t, c, KeywordKind::DoubleStrike));
        }),
        // "This creature has menace as long as you control another Pirate."
        ("Headstrong Brute", |t, n| {
            let c = t.battlefield(P0, n);
            t.battlefield(P1, "Swab Goblin");
            assert!(!kw(t, c, KeywordKind::Menace));
            t.battlefield(P0, "Swab Goblin");
            assert!(kw(t, c, KeywordKind::Menace));
        }),
        // "This creature has flying as long as you control another Merfolk."
        ("Shaper Apprentice", |t, n| {
            let c = t.battlefield(P0, n);
            t.battlefield(P1, "Coral Merfolk");
            assert!(!kw(t, c, KeywordKind::Flying));
            t.battlefield(P0, "Coral Merfolk");
            assert!(kw(t, c, KeywordKind::Flying));
        }),
        // "This creature has haste as long as an opponent controls a Human."
        ("Night Revelers", |t, n| {
            let c = t.battlefield_sick(P0, n);
            t.battlefield(P0, "Elite Vanguard");
            assert!(!kw(t, c, KeywordKind::Haste));
            t.battlefield(P1, "Elite Vanguard");
            assert!(kw(t, c, KeywordKind::Haste));
        }),
        // "During your turn, this creature has first strike and deathtouch."
        ("Tonberry", |t, n| {
            let c = t.battlefield(P0, n);
            assert!(kw(t, c, KeywordKind::FirstStrike) && kw(t, c, KeywordKind::Deathtouch));
            t.advance_to(P1, Step::Upkeep);
            assert!(!kw(t, c, KeywordKind::FirstStrike) && !kw(t, c, KeywordKind::Deathtouch));
        }),
        // "This creature has fear as long as you control no untapped lands."
        ("Fen Stalker", |t, n| {
            let c = t.battlefield(P0, n);
            let l = t.battlefield(P0, "Swamp");
            assert!(!kw(t, c, KeywordKind::Fear));
            t.g.tap(l);
            t.g.recompute();
            assert!(kw(t, c, KeywordKind::Fear));
        }),
        // "This creature has reach as long as it has a +1/+1 counter on it."
        ("Ainok Artillerist", |t, n| {
            let c = t.battlefield(P0, n);
            assert!(!kw(t, c, KeywordKind::Reach));
            t.g.add_counters(obj(c), "+1/+1", 1, None);
            t.g.recompute();
            assert!(kw(t, c, KeywordKind::Reach));
        }),
        // "During your turn, this creature gets +2/+0 and has first strike."
        ("Prickleboar", |t, n| {
            let c = t.battlefield(P0, n);
            assert_eq!(t.pt(c), (5, 3));
            assert!(kw(t, c, KeywordKind::FirstStrike));
            t.advance_to(P1, Step::Upkeep);
            assert_eq!(t.pt(c), (3, 3));
            assert!(!kw(t, c, KeywordKind::FirstStrike));
        }),
        // "This creature gets +2/+0 as long as you control a blue creature."
        ("Gearsmith Guardian", |t, n| {
            let c = t.battlefield(P0, n);
            t.battlefield(P1, "Wind Drake");
            t.battlefield(P0, "Grizzly Bears");
            assert_eq!(t.pt(c), (3, 5));
            t.battlefield(P0, "Wind Drake");
            assert_eq!(t.pt(c), (5, 5));
        }),
        // "As long as you control a Goblin or Orc, this creature gets +1/+0."
        ("Snarling Warg", |t, n| {
            let c = t.battlefield(P0, n);
            t.battlefield(P1, "Goblin Piker");
            assert_eq!(t.pt(c), (3, 4));
            t.battlefield(P0, "Goblin Piker");
            assert_eq!(t.pt(c), (4, 4));
        }),
        // "This creature gets +1/+1 as long as you control another artifact."
        ("Court Homunculus", |t, n| {
            let c = t.battlefield(P0, n);
            t.battlefield(P1, "Sol Ring");
            assert_eq!(t.pt(c), (1, 1));
            t.battlefield(P0, "Sol Ring");
            assert_eq!(t.pt(c), (2, 2));
        }),
        // "This creature gets +1/+1 as long as you control a white creature."
        ("Minotaur Tactician", |t, n| {
            let c = t.battlefield(P0, n);
            t.battlefield(P1, "Savannah Lions");
            assert_eq!(t.pt(c), (1, 1));
            t.battlefield(P0, "Savannah Lions");
            assert_eq!(t.pt(c), (2, 2));
        }),
        // "During your turn, this creature has base power and toughness 5/2."
        ("Snowmelt Stag", |t, n| {
            let c = t.battlefield(P0, n);
            assert_eq!(t.pt(c), (5, 2));
            t.advance_to(P1, Step::Upkeep);
            assert_eq!(t.pt(c), (2, 5));
        }),
        // "This creature has indestructible as long as it entered this turn."
        ("Crew Captain", |t, n| {
            let c = etb(t, P0, n);
            assert!(kw(t, c, KeywordKind::Indestructible));
            t.advance_to(P1, Step::Upkeep);
            assert!(!kw(t, c, KeywordKind::Indestructible));
        }),
        // "This creature gets +2/+0 as long as you control another artifact."
        ("Ramroller", |t, n| {
            let c = t.battlefield(P0, n);
            t.battlefield(P1, "Sol Ring");
            assert_eq!(t.pt(c), (2, 3));
            t.battlefield(P0, "Sol Ring");
            assert_eq!(t.pt(c), (4, 3));
        }),
        // "This creature gets +1/+0 for each legendary creature you control."
        ("Benalish Honor Guard", |t, n| {
            let c = t.battlefield(P0, n);
            t.battlefield(P0, "Isamaru, Hound of Konda");
            t.battlefield(P1, "Isamaru, Hound of Konda");
            assert_eq!(t.pt(c), (3, 2));
        }),
        // "This creature has deathtouch as long as you control another Rogue."
        ("Expedition Skulker", |t, n| {
            let c = t.battlefield(P0, n);
            t.battlefield(P1, "Pestermite");
            assert!(!kw(t, c, KeywordKind::Deathtouch));
            t.battlefield(P0, "Pestermite");
            assert!(kw(t, c, KeywordKind::Deathtouch));
        }),
        // "This creature gets +1/+1 for each creature your opponents control."
        ("Scourge of Geier Reach", |t, n| {
            let c = t.battlefield(P0, n);
            t.battlefield(P1, "Grizzly Bears");
            t.battlefield(P1, "Grizzly Bears");
            t.battlefield(P0, "Grizzly Bears");
            assert_eq!(t.pt(c), (5, 5));
        }),
        // "This creature gets +1/+0 for each artifact card in your graveyard."
        ("Salvage Slasher", |t, n| {
            let c = t.battlefield(P0, n);
            t.graveyard(P0, "Sol Ring");
            t.graveyard(P0, "Metallic Sliver");
            t.graveyard(P0, "Grizzly Bears");
            t.graveyard(P1, "Sol Ring");
            assert_eq!(t.pt(c), (3, 1));
        }),
        // "This creature has shroud as long as you control no untapped lands."
        ("Vintara Snapper", |t, n| {
            let c = t.battlefield(P0, n);
            let l = t.battlefield(P0, "Forest");
            assert!(!kw(t, c, KeywordKind::Shroud));
            t.g.tap(l);
            t.g.recompute();
            assert!(kw(t, c, KeywordKind::Shroud));
        }),
        // "This creature has trample as long as it has a -1/-1 counter on it."
        ("Thunderblust", |t, n| {
            let c = t.battlefield(P0, n);
            assert!(!kw(t, c, KeywordKind::Trample));
            t.g.add_counters(obj(c), "-1/-1", 1, None);
            t.g.recompute();
            assert!(kw(t, c, KeywordKind::Trample));
        }),
        // "Creatures with flying your opponents control get -1/-0."
        ("One-Eyed Scarecrow", |t, n| {
            t.battlefield(P0, n);
            let d = t.battlefield(P1, "Wind Drake");
            let mine = t.battlefield(P0, "Wind Drake");
            let b = t.battlefield(P1, "Grizzly Bears");
            assert_eq!(t.pt(d), (1, 2));
            assert_eq!(t.pt(mine), (2, 2));
            assert_eq!(t.pt(b), (2, 2));
        }),
        // "Creatures with flying your opponents control get -1/-1."
        ("Smog Elemental", |t, n| {
            t.battlefield(P0, n);
            let a = t.battlefield(P1, "Serra Angel");
            let mine = t.battlefield(P0, "Wind Drake");
            let b = t.battlefield(P1, "Grizzly Bears");
            assert_eq!(t.pt(a), (3, 3));
            assert_eq!(t.pt(mine), (2, 2));
            assert_eq!(t.pt(b), (2, 2));
        }),
    ]);
}

#[test]
fn statics_targeting_evasion_and_entering() {
    cr!("604.2", "115.4", "601.2c", "509.1b", "614.1d");
    cases(&[
        // "Creatures can't be the targets of spells."
        ("Dense Foliage", |t, n| {
            t.battlefield(P0, n);
            let b = t.battlefield(P0, "Grizzly Bears");
            let ch = p1_spell_choices(t, "Lightning Bolt");
            assert!(!ch.contains(&obj(b)));
            assert!(ch.contains(&pl(P0)));
            // Abilities can still target creatures.
            let mut t2 = TestGame::new(2);
            t2.battlefield(P0, n);
            let b = t2.battlefield(P0, "Grizzly Bears");
            let s = t2.battlefield(P1, "Prodigal Sorcerer");
            t2.set_step(P1, Step::PrecombatMain);
            let _ = t2.activate(P1, s, 0, &[pl(P0)]);
            let ch = target_choices(&t2, P1).pop().unwrap();
            assert!(ch.contains(&obj(b)), "an ability's target");
        }),
        // "This creature can't be the target of blue or black spells."
        ("Karplusan Strider", |t, n| {
            let c = t.battlefield(P0, n);
            let b = t.battlefield(P0, "Grizzly Bears");
            let mut t2 = TestGame::new(2);
            let c2 = t2.battlefield(P0, n);
            let mut t3 = TestGame::new(2);
            let c3 = t3.battlefield(P0, n);
            let blue = p1_spell_choices(t, "Unsummon");
            assert!(!blue.contains(&obj(c)) && blue.contains(&obj(b)));
            let black = p1_spell_choices(&mut t2, "Doom Blade");
            assert!(!black.contains(&obj(c2)));
            let red = p1_spell_choices(&mut t3, "Lightning Bolt");
            assert!(red.contains(&obj(c3)), "a red spell can");
        }),
        // "Artifacts and enchantments you control have shroud."
        ("Fountain Watch", |t, n| {
            let c = t.battlefield(P0, n);
            let r = t.battlefield(P0, "Sol Ring");
            let a = t.battlefield(P0, "Glorious Anthem");
            let theirs = t.battlefield(P1, "Sol Ring");
            assert!(kw(t, r, KeywordKind::Shroud) && kw(t, a, KeywordKind::Shroud));
            assert!(!kw(t, theirs, KeywordKind::Shroud));
            assert!(!kw(t, c, KeywordKind::Shroud), "a creature");
        }),
        // "Enchanted creatures you control have shroud."
        ("Greater Auramancy", |t, n| {
            let g1 = t.battlefield(P0, n);
            let b = t.battlefield(P0, "Grizzly Bears");
            let o = t.battlefield(P0, "Grizzly Bears");
            let theirs = t.battlefield(P1, "Grizzly Bears");
            cast_resolve(t, P0, "Dragon Shadow", &[obj(b)]);
            cast_resolve(t, P0, "Dragon Shadow", &[obj(theirs)]);
            assert!(kw(t, b, KeywordKind::Shroud));
            assert!(!kw(t, o, KeywordKind::Shroud));
            assert!(
                !kw(t, theirs, KeywordKind::Shroud),
                "a creature I don't control"
            );
            ruling!("Greater Auramancy", "If you have two on the battlefield");
            assert!(
                !kw(t, g1, KeywordKind::Shroud),
                "alone, it doesn't grant itself shroud"
            );
            let g2 = t.battlefield(P0, n);
            assert!(kw(t, g1, KeywordKind::Shroud) && kw(t, g2, KeywordKind::Shroud));
        }),
        // "Blue creatures you control can't be blocked."
        ("Deepchannel Mentor", |t, n| {
            let c = t.battlefield(P0, n);
            let g = t.battlefield(P0, "Grizzly Bears");
            let blocker = t.battlefield(P1, "Giant Spider");
            p0_declared(t, &[c, g]);
            assert!(!t.g.can_block(blocker, c));
            assert!(t.g.can_block(blocker, g));
            // An opponent's blue creature can be blocked.
            let mut t2 = TestGame::new(2);
            t2.battlefield(P0, n);
            let mine = t2.battlefield(P0, "Grizzly Bears");
            t2.set_step(P1, Step::PrecombatMain);
            let theirs = t2.battlefield(P1, "Coral Merfolk");
            declare(&mut t2, &[(theirs, pl(P0))]);
            t2.advance_to(P1, Step::DeclareAttackers);
            t2.resolve_all();
            assert!(t2.g.can_block(mine, theirs), "an opponent's");
        }),
        // "Enchanted creature can't be blocked by Spirits."
        ("Field of Reality", |t, n| {
            let a = t.battlefield(P0, "Grizzly Bears");
            cast_resolve(t, P0, n, &[obj(a)]);
            let spirit = t.battlefield(P1, "Gnarled Mass");
            let b = t.battlefield(P1, "Grizzly Bears");
            p0_declared(t, &[a]);
            assert!(!t.g.can_block(spirit, a));
            assert!(t.g.can_block(b, a));
        }),
        // "This creature can't be blocked except by creatures with defender."
        ("Noggle Bandit", |t, n| {
            let c = t.battlefield(P0, n);
            let w = t.battlefield(P1, "Wall of Wood");
            let b = t.battlefield(P1, "Grizzly Bears");
            p0_declared(t, &[c]);
            assert!(t.g.can_block(w, c));
            assert!(!t.g.can_block(b, c));
        }),
        // "This land enters tapped unless you control a Swamp or a Forest."
        ("Woodland Cemetery", |t, n| {
            t.battlefield(P0, "Island");
            t.battlefield(P1, "Forest");
            let a = etb(t, P0, n);
            assert!(tapped(t, a));
            t.battlefield(P0, "Swamp");
            let b = etb(t, P0, n);
            assert!(!tapped(t, b));
        }),
    ]);
}
