//! Structure-coverage tests (item `verified-gap-3`): triggered abilities on game events —
//! other creatures dying or entering, lands and artifacts entering, spells being cast,
//! life gained, cards drawn, discarded, scried or sacrificed, permanents becoming tapped
//! or untapped — each alone keeping a round-trip card from being verified. Each case
//! provokes its event (and, where cheap, a near miss that must not trigger it) and checks
//! the trigger's result.

use super::vg3_common::*;
use mtg_engine::events::MoveCause;
use mtg_engine::keywords::KeywordKind;
use mtg_engine::object::Zone;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::types::{CardType, Color};
use mtg_engine::*;

fn tapped(t: &TestGame, id: ObjectId) -> bool {
    t.obj_now(id).tapped
}

/// P1 casts `name` (Lightning Bolt aims at P0) during its own turn; it resolves.
fn p1_casts(t: &mut TestGame, name: &str) {
    t.set_step(P1, Step::PrecombatMain);
    let targets = if name == "Lightning Bolt" {
        vec![pl(P0)]
    } else {
        vec![]
    };
    cast_resolve(t, P1, name, &targets);
}

fn bolt_p1(t: &mut TestGame) {
    cast_resolve(t, P0, "Lightning Bolt", &[pl(P1)]);
}

#[test]
fn creatures_dying_or_entering() {
    cr!("603.2", "603.6a", "603.6c", "603.10a");
    cases(&[
        // "Whenever a creature dies, scry 1."
        ("Shadows of the Past", |t, n| {
            t.battlefield(P0, n);
            let r = t.battlefield(P1, "Sol Ring");
            kill(t, r);
            assert!(scries(t).is_empty(), "not a creature");
            let b = t.battlefield(P1, "Grizzly Bears");
            kill(t, b);
            assert_eq!(scries(t), vec![1]);
        }),
        // "Whenever another creature dies, tap this creature."
        ("Fleshmad Steed", |t, n| {
            let c = t.battlefield(P0, n);
            let r = t.battlefield(P1, "Sol Ring");
            kill(t, r);
            assert!(!tapped(t, c), "not a creature");
            let b = t.battlefield(P1, "Grizzly Bears");
            kill(t, b);
            assert!(tapped(t, c));
        }),
        // "Whenever a creature enters, destroy it."
        ("Lethal Vapors", |t, n| {
            t.battlefield(P0, n);
            let b = etb(t, P1, "Grizzly Bears");
            let f = etb(t, P1, "Forest");
            assert_eq!(t.zone(b), Zone::Graveyard(P1));
            assert!(t.on_battlefield(f));
        }),
        // "Whenever another creature dies, untap this creature."
        ("Galvanic Juggernaut", |t, n| {
            let c = t.battlefield(P0, n);
            t.g.tap(c);
            let r = t.battlefield(P1, "Sol Ring");
            kill(t, r);
            assert!(tapped(t, c), "not a creature");
            let b = t.battlefield(P1, "Grizzly Bears");
            kill(t, b);
            assert!(!tapped(t, c));
        }),
        // "Whenever another creature enters, untap this creature."
        ("Midnight Guard", |t, n| {
            let c = t.battlefield(P0, n);
            t.g.tap(c);
            etb(t, P1, "Sol Ring");
            assert!(tapped(t, c), "not a creature");
            etb(t, P1, "Grizzly Bears");
            assert!(!tapped(t, c));
        }),
        // "Whenever a creature enters, you may untap this artifact."
        ("Blasting Station", |t, n| {
            let c = t.battlefield(P0, n);
            t.g.tap(c);
            t.answer_yes(P0, true);
            etb(t, P1, "Sol Ring");
            assert!(tapped(t, c), "not a creature");
            etb(t, P1, "Grizzly Bears");
            assert!(!tapped(t, c));
            // Declined: nothing happens.
            let mut t2 = TestGame::new(2);
            let c = t2.battlefield(P0, n);
            t2.g.tap(c);
            t2.answer_yes(P0, false);
            etb(&mut t2, P1, "Grizzly Bears");
            assert!(tapped(&t2, c), "declined");
        }),
        // "Whenever a creature you control dies, scry 1."
        ("Phyrexian Vivisector", |t, n| {
            t.battlefield(P0, n);
            let theirs = t.battlefield(P1, "Grizzly Bears");
            kill(t, theirs);
            assert!(scries(t).is_empty(), "an opponent's creature");
            let b = t.battlefield(P0, "Grizzly Bears");
            kill(t, b);
            assert_eq!(scries(t), vec![1]);
        }),
        // "Whenever a Beast enters, you may gain 3 life."
        ("Totem Speaker", |t, n| {
            t.battlefield(P0, n);
            t.answer_yes(P0, true);
            etb(t, P1, "Grizzly Bears");
            assert_eq!(t.life(P0), 20, "not a Beast");
            t.answer_yes(P0, true);
            etb(t, P1, "Leopard-Spotted Jiao");
            assert_eq!(t.life(P0), 23);
            // Declined: nothing happens.
            let mut t2 = TestGame::new(2);
            t2.battlefield(P0, n);
            t2.answer_yes(P0, false);
            etb(&mut t2, P1, "Leopard-Spotted Jiao");
            assert_eq!(t2.life(P0), 20, "declined");
        }),
        // "Whenever a Beast enters, you may draw a card."
        ("Wirewood Savage", |t, n| {
            t.battlefield(P0, n);
            t.answer_yes(P0, true);
            etb(t, P0, "Grizzly Bears");
            assert_eq!(t.hand_size(P0), 0, "not a Beast");
            t.answer_yes(P0, true);
            etb(t, P1, "Leopard-Spotted Jiao");
            assert_eq!(t.hand_size(P0), 1);
            // Declined: nothing happens.
            let mut t2 = TestGame::new(2);
            t2.battlefield(P0, n);
            t2.answer_yes(P0, false);
            etb(&mut t2, P1, "Leopard-Spotted Jiao");
            assert_eq!(t2.hand_size(P0), 0, "declined");
        }),
        // "Whenever a Phyrexian you control dies, surveil 1."
        ("Gift of Compleation", |t, n| {
            t.battlefield(P0, n);
            let b = t.battlefield(P0, "Grizzly Bears");
            kill(t, b);
            assert!(surveils(t).is_empty(), "not a Phyrexian");
            let v = t.battlefield(P0, "Flameborn Viron");
            kill(t, v);
            assert_eq!(surveils(t), vec![1]);
        }),
        // "When a creature dies, destroy enchanted creature."
        ("Yoke of the Damned", |t, n| {
            let g = t.battlefield(P1, "Hill Giant");
            cast_resolve(t, P0, n, &[obj(g)]);
            let r = t.battlefield(P0, "Sol Ring");
            kill(t, r);
            assert!(t.on_battlefield(g), "not a creature");
            let b = t.battlefield(P0, "Grizzly Bears");
            kill(t, b);
            assert!(!t.on_battlefield(g));
        }),
        // "Whenever another creature enters, you lose 1 life."
        ("Wretched Anurid", |t, n| {
            t.battlefield(P0, n);
            etb(t, P1, "Grizzly Bears");
            etb(t, P0, "Sol Ring");
            assert_eq!(t.life(P0), 19);
        }),
        // "Whenever another creature you control dies, scry 1."
        ("Catacomb Sifter", |t, n| {
            let c = t.battlefield(P0, n);
            let theirs = t.battlefield(P1, "Grizzly Bears");
            kill(t, theirs);
            assert!(scries(t).is_empty());
            let b = t.battlefield(P0, "Grizzly Bears");
            kill(t, b);
            assert_eq!(scries(t), vec![1]);
            kill(t, c);
            assert_eq!(scries(t), vec![1], "another");
        }),
        // "Whenever another creature dies, you may gain 1 life."
        ("Deathgreeter", |t, n| {
            t.battlefield(P0, n);
            t.answer_yes(P0, true);
            let r = t.battlefield(P1, "Sol Ring");
            kill(t, r);
            assert_eq!(t.life(P0), 20, "not a creature");
            let b = t.battlefield(P1, "Grizzly Bears");
            kill(t, b);
            assert_eq!(t.life(P0), 21);
            // Declined: nothing happens.
            let mut t2 = TestGame::new(2);
            t2.battlefield(P0, n);
            let b = t2.battlefield(P1, "Grizzly Bears");
            t2.answer_yes(P0, false);
            kill(&mut t2, b);
            assert_eq!(t2.life(P0), 20, "declined");
        }),
        // "Whenever a creature dies, put a charge counter on this enchantment."
        ("Black Market", |t, n| {
            let c = t.battlefield(P0, n);
            let a = t.battlefield(P1, "Grizzly Bears");
            let b = t.battlefield(P0, "Grizzly Bears");
            let r = t.battlefield(P1, "Sol Ring");
            kill(t, a);
            kill(t, b);
            kill(t, r);
            assert_eq!(
                t.counters(c, "charge"),
                2,
                "two creatures, not the Sol Ring"
            );
        }),
        // "Whenever a green creature you control enters, scry 1."
        ("Sylvan Anthem", |t, n| {
            t.battlefield(P0, n);
            etb(t, P0, "Raging Goblin");
            etb(t, P1, "Grizzly Bears");
            assert!(scries(t).is_empty());
            etb(t, P0, "Grizzly Bears");
            assert_eq!(scries(t), vec![1]);
        }),
        // "Whenever another creature you control dies, investigate."
        ("Eloise, Nephalia Sleuth", |t, n| {
            t.battlefield(P0, n);
            let theirs = t.battlefield(P1, "Grizzly Bears");
            let b = t.battlefield(P0, "Grizzly Bears");
            kill(t, theirs);
            kill(t, b);
            assert_tokens(t, P0, 1, "Clue", None, &[], CardType::Artifact);
        }),
        // "When another creature enters, return this creature to its owner's hand."
        ("Timid Drake", |t, n| {
            let c = t.battlefield(P0, n);
            etb(t, P0, "Sol Ring");
            assert!(t.on_battlefield(c));
            etb(t, P1, "Grizzly Bears");
            assert_eq!(t.zone(c), Zone::Hand(P0));
        }),
        // "Whenever this creature or another Zombie dies, each opponent loses 1 life."
        ("Vengeful Dead", |t, n| {
            let c = t.battlefield(P0, n);
            let b = t.battlefield(P1, "Grizzly Bears");
            let z = t.battlefield(P1, "Warpath Ghoul");
            kill(t, b);
            kill(t, z);
            kill(t, c);
            assert_eq!((t.life(P0), t.life(P1)), (20, 18));
        }),
        // "Whenever another nontoken creature you control enters, untap Arni."
        ("Arni, Humble Scribe", |t, n| {
            let c = t.battlefield(P0, n);
            t.g.tap(c);
            etb(t, P1, "Grizzly Bears");
            assert!(tapped(t, c), "an opponent's");
            cast_resolve(t, P0, "Hard Evidence", &[]);
            assert_eq!(tokens(t, P0, "Crab").len(), 1);
            assert!(tapped(t, c), "a token");
            etb(t, P0, "Grizzly Bears");
            assert!(!tapped(t, c));
        }),
        // "Whenever this creature or another creature dies, target player mills a card."
        ("Selhoff Occultist", |t, n| {
            let c = t.battlefield(P0, n);
            let b = t.battlefield(P1, "Grizzly Bears");
            t.answer_targets(P0, &[pl(P1)]);
            kill(t, b);
            assert_eq!(t.graveyard_size(P1), 2, "the Bears and a milled card");
            assert_eq!(t.library_size(P1), 29);
            t.answer_targets(P0, &[pl(P1)]);
            kill(t, c);
            assert_eq!(t.library_size(P1), 28, "this creature died");
        }),
        // "When enchanted creature dies, create two Treasure tokens."
        ("Most Wanted", |t, n| {
            let b = t.battlefield(P1, "Grizzly Bears");
            cast_resolve(t, P0, n, &[obj(b)]);
            assert_eq!(t.pt(b), (4, 3));
            kill(t, b);
            assert_tokens(t, P0, 2, "Treasure", None, &[], CardType::Artifact);
            assert!(all_tokens(t, P1).is_empty());
        }),
        // "When enchanted creature dies, its controller draws a card."
        ("Fate Foretold", |t, n| {
            let b = t.battlefield(P1, "Grizzly Bears");
            cast_resolve(t, P0, n, &[obj(b)]);
            assert_eq!(t.hand_size(P0), 1, "its enters trigger");
            kill(t, b);
            assert_eq!((t.hand_size(P0), t.hand_size(P1)), (1, 1));
        }),
        // "Whenever a creature an opponent controls dies, you may gain 3 life."
        ("Sangromancer", |t, n| {
            t.battlefield(P0, n);
            let mine = t.battlefield(P0, "Grizzly Bears");
            let theirs = t.battlefield(P1, "Grizzly Bears");
            t.answer_yes(P0, true);
            kill(t, mine);
            assert_eq!(t.life(P0), 20);
            t.answer_yes(P0, true);
            kill(t, theirs);
            assert_eq!(t.life(P0), 23);
            // Declined: nothing happens.
            let mut t2 = TestGame::new(2);
            t2.battlefield(P0, n);
            let b = t2.battlefield(P1, "Grizzly Bears");
            t2.answer_yes(P0, false);
            kill(&mut t2, b);
            assert_eq!(t2.life(P0), 20, "declined");
        }),
    ]);
}

#[test]
fn lands_and_artifacts_entering() {
    cr!("603.2", "603.6a");
    cases(&[
        // "Whenever a land enters, you may gain 1 life."
        ("Lifegift", |t, n| {
            t.battlefield(P0, n);
            t.answer_yes(P0, true);
            etb(t, P1, "Forest");
            t.answer_yes(P0, true);
            etb(t, P0, "Grizzly Bears");
            assert_eq!(t.life(P0), 21);
            // Declined: nothing happens.
            let mut t2 = TestGame::new(2);
            t2.battlefield(P0, n);
            t2.answer_yes(P0, false);
            etb(&mut t2, P1, "Forest");
            assert_eq!(t2.life(P0), 20, "declined");
        }),
        // "Landfall — Whenever a land you control enters, untap this creature."
        ("Stone-Seeder Hierophant", |t, n| {
            let c = t.battlefield(P0, n);
            t.g.tap(c);
            etb(t, P1, "Forest");
            assert!(tapped(t, c), "an opponent's land");
            etb(t, P0, "Forest");
            assert!(!tapped(t, c));
        }),
        // "Whenever an artifact you control enters, untap this creature."
        ("Steelfin Whale", |t, n| {
            let c = t.battlefield(P0, n);
            t.g.tap(c);
            etb(t, P1, "Sol Ring");
            assert!(tapped(t, c));
            etb(t, P0, "Sol Ring");
            assert!(!tapped(t, c));
        }),
        // "Whenever an artifact enters, you may gain 1 life."
        ("Leonin Elder", |t, n| {
            t.battlefield(P0, n);
            t.answer_yes(P0, true);
            etb(t, P1, "Sol Ring");
            t.answer_yes(P0, true);
            etb(t, P0, "Grizzly Bears");
            assert_eq!(t.life(P0), 21);
            // Declined: nothing happens.
            let mut t2 = TestGame::new(2);
            t2.battlefield(P0, n);
            t2.answer_yes(P0, false);
            etb(&mut t2, P1, "Sol Ring");
            assert_eq!(t2.life(P0), 20, "declined");
        }),
        // "Whenever an artifact you control enters, surveil 1."
        ("Golbez, Crystal Collector", |t, n| {
            t.battlefield(P0, n);
            etb(t, P1, "Sol Ring");
            assert!(surveils(t).is_empty());
            etb(t, P0, "Sol Ring");
            assert_eq!(surveils(t), vec![1]);
        }),
        // "Landfall — Whenever a land you control enters, you may draw a card."
        ("Aesi, Tyrant of Gyre Strait", |t, n| {
            t.battlefield(P0, n);
            t.answer_yes(P0, true);
            etb(t, P1, "Forest");
            assert_eq!(t.hand_size(P0), 0);
            t.answer_yes(P0, true);
            etb(t, P0, "Forest");
            assert_eq!(t.hand_size(P0), 1);
            // Declined: nothing happens.
            let mut t2 = TestGame::new(2);
            t2.battlefield(P0, n);
            t2.answer_yes(P0, false);
            etb(&mut t2, P0, "Forest");
            assert_eq!(t2.hand_size(P0), 0, "declined");
        }),
        // "Landfall — Whenever a land you control enters, you may gain 2 life."
        ("Grazing Gladehart", |t, n| {
            t.battlefield(P0, n);
            t.answer_yes(P0, true);
            etb(t, P1, "Forest");
            t.answer_yes(P0, true);
            etb(t, P0, "Forest");
            assert_eq!(t.life(P0), 22);
            // Declined: nothing happens.
            let mut t2 = TestGame::new(2);
            t2.battlefield(P0, n);
            t2.answer_yes(P0, false);
            etb(&mut t2, P0, "Forest");
            assert_eq!(t2.life(P0), 20, "declined");
        }),
        // "Whenever an artifact enters, remove a +1/+1 counter from this creature."
        ("Karstoderm", |t, n| {
            let c = with_p1p1(t, P0, n, 5);
            etb(t, P1, "Sol Ring");
            etb(t, P0, "Grizzly Bears");
            assert_eq!(t.counters(c, "+1/+1"), 4);
            assert_eq!(t.pt(c), (4, 4));
        }),
        // "Whenever a land an opponent controls enters, you may gain 3 life."
        ("Shattered Angel", |t, n| {
            t.battlefield(P0, n);
            t.answer_yes(P0, true);
            etb(t, P0, "Forest");
            assert_eq!(t.life(P0), 20, "my land");
            t.answer_yes(P0, true);
            etb(t, P1, "Forest");
            assert_eq!(t.life(P0), 23);
            // Declined: nothing happens.
            let mut t2 = TestGame::new(2);
            t2.battlefield(P0, n);
            t2.answer_yes(P0, false);
            etb(&mut t2, P1, "Forest");
            assert_eq!(t2.life(P0), 20, "declined");
        }),
        // "Whenever a player plays a land, return this creature to its owner's hand."
        ("Pangosaur", |t, n| {
            let c = t.battlefield(P0, n);
            etb(t, P0, "Forest");
            assert!(t.on_battlefield(c), "put onto the battlefield, not played");
            let f = t.hand(P0, "Forest");
            t.play_land(P0, f).unwrap();
            t.resolve_all();
            assert_eq!(t.zone(c), Zone::Hand(P0));
        }),
    ]);
}

#[test]
fn spells_being_cast() {
    cr!("601.2i", "603.2");
    cases(&[
        // "Whenever a player casts a spell, tap this creature."
        ("Ogre Recluse", |t, n| {
            let c = t.battlefield(P0, n);
            p1_casts(t, "Lightning Bolt");
            assert!(tapped(t, c));
        }),
        // "Whenever you cast a kicked spell, scry 2."
        ("Merfolk Falconer", |t, n| {
            t.battlefield(P0, n);
            bolt_p1(t);
            assert!(scries(t).is_empty(), "not kicked");
            let b = pay(t, P0, "Burst Lightning");
            t.lands(P0, "Wastes", 4);
            t.cast(P0, b).target(pl(P1)).kicked(true).go();
            t.resolve_all();
            assert_eq!(scries(t), vec![2]);
            assert_eq!(t.life(P1), 13);
        }),
        // "Whenever you cast a spell, you may untap this creature."
        ("Leonin Battlemage", |t, n| {
            let c = t.battlefield(P0, n);
            t.g.tap(c);
            t.answer_yes(P0, true);
            bolt_p1(t);
            assert!(!tapped(t, c));
            // Declined: nothing happens.
            let mut t2 = TestGame::new(2);
            let c = t2.battlefield(P0, n);
            t2.g.tap(c);
            t2.answer_yes(P0, false);
            cast_resolve(&mut t2, P0, "Lightning Bolt", &[pl(P1)]);
            assert!(tapped(&t2, c), "declined");
        }),
        // "Whenever you cast a Hero spell, draw a card."
        ("Jarvis, Earth's Mightiest Butler", |t, n| {
            t.battlefield(P0, n);
            cast_resolve(t, P0, "Grizzly Bears", &[]);
            assert_eq!(t.hand_size(P0), 0);
            cast_resolve(t, P0, "Guerrilla Gorilla", &[]);
            assert_eq!(t.hand_size(P0), 1);
        }),
        // "Whenever you cast a colorless spell, untap this creature."
        ("Nettle Drone", |t, n| {
            let c = t.battlefield(P0, n);
            t.g.tap(c);
            bolt_p1(t);
            assert!(tapped(t, c));
            cast_resolve(t, P0, "Sol Ring", &[]);
            assert!(!tapped(t, c));
        }),
        // "Whenever you cast an artifact spell, investigate."
        ("Forensic Gadgeteer", |t, n| {
            t.battlefield(P0, n);
            cast_resolve(t, P0, "Grizzly Bears", &[]);
            cast_resolve(t, P0, "Sol Ring", &[]);
            assert_tokens(t, P0, 1, "Clue", None, &[], CardType::Artifact);
        }),
        // "Heroic — Whenever you cast a spell that targets this creature, scry 1."
        ("Chorus of the Tides", |t, n| {
            let c = t.battlefield(P0, n);
            let b = t.battlefield(P0, "Grizzly Bears");
            cast_resolve(t, P0, "Giant Growth", &[obj(b)]);
            assert!(scries(t).is_empty());
            cast_resolve(t, P0, "Giant Growth", &[obj(c)]);
            assert_eq!(scries(t), vec![1]);
        }),
        // "Whenever you cast a Wizard spell, you may untap this creature."
        ("Inspired Sprite", |t, n| {
            let c = t.battlefield(P0, n);
            t.g.tap(c);
            t.answer_yes(P0, true);
            cast_resolve(t, P0, "Grizzly Bears", &[]);
            assert!(tapped(t, c));
            t.answer_yes(P0, true);
            cast_resolve(t, P0, "Prodigal Sorcerer", &[]);
            assert!(!tapped(t, c));
            // Declined: nothing happens.
            let mut t2 = TestGame::new(2);
            let c = t2.battlefield(P0, n);
            t2.g.tap(c);
            t2.answer_yes(P0, false);
            cast_resolve(&mut t2, P0, "Prodigal Sorcerer", &[]);
            assert!(tapped(&t2, c), "declined");
        }),
        // "Whenever you cast a Spirit or Arcane spell, untap this creature."
        ("Innocence Kami", |t, n| {
            let c = t.battlefield(P0, n);
            t.g.tap(c);
            cast_resolve(t, P0, "Grizzly Bears", &[]);
            assert!(tapped(t, c));
            cast_resolve(t, P0, "Gnarled Mass", &[]);
            assert!(!tapped(t, c));
        }),
        // "When an opponent casts a creature spell, sacrifice this creature."
        ("Straw Golem", |t, n| {
            let c = t.battlefield(P0, n);
            cast_resolve(t, P0, "Grizzly Bears", &[]);
            p1_casts(t, "Lightning Bolt");
            assert!(t.on_battlefield(c));
            p1_casts(t, "Grizzly Bears");
            assert_eq!(t.zone(c), Zone::Graveyard(P0));
        }),
        // "Whenever you cast a Druid spell, you may draw a card."
        ("Gilt-Leaf Archdruid", |t, n| {
            t.battlefield(P0, n);
            t.answer_yes(P0, true);
            cast_resolve(t, P0, "Grizzly Bears", &[]);
            assert_eq!(t.hand_size(P0), 0);
            t.answer_yes(P0, true);
            cast_resolve(t, P0, "Llanowar Elves", &[]);
            assert_eq!(t.hand_size(P0), 1);
            // Declined: nothing happens.
            let mut t2 = TestGame::new(2);
            t2.battlefield(P0, n);
            t2.answer_yes(P0, false);
            cast_resolve(&mut t2, P0, "Llanowar Elves", &[]);
            assert_eq!(t2.hand_size(P0), 0, "declined");
        }),
        // "Whenever you cast a creature spell, you may draw a card."
        ("Primordial Sage", |t, n| {
            t.battlefield(P0, n);
            t.answer_yes(P0, true);
            bolt_p1(t);
            assert_eq!(t.hand_size(P0), 0);
            t.answer_yes(P0, true);
            cast_resolve(t, P0, "Grizzly Bears", &[]);
            assert_eq!(t.hand_size(P0), 1);
            // Declined: nothing happens.
            let mut t2 = TestGame::new(2);
            t2.battlefield(P0, n);
            t2.answer_yes(P0, false);
            cast_resolve(&mut t2, P0, "Grizzly Bears", &[]);
            assert_eq!(t2.hand_size(P0), 0, "declined");
        }),
        // "Whenever you cast an artifact or creature spell, untap Traxos."
        ("Traxos, Scourge Eternal", |t, n| {
            let c = t.battlefield(P0, n);
            t.g.tap(c);
            bolt_p1(t);
            assert!(tapped(t, c));
            cast_resolve(t, P0, "Sol Ring", &[]);
            assert!(!tapped(t, c));
        }),
        // "Heroic — Whenever you cast a spell that targets this creature, you gain 2 life."
        ("Setessan Battle Priest", |t, n| {
            let c = t.battlefield(P0, n);
            let b = t.battlefield(P0, "Grizzly Bears");
            cast_resolve(t, P0, "Giant Growth", &[obj(b)]);
            assert_eq!(t.life(P0), 20);
            cast_resolve(t, P0, "Giant Growth", &[obj(c)]);
            assert_eq!(t.life(P0), 22);
        }),
        // "Whenever an opponent casts a green spell, you draw a card."
        ("Insight", |t, n| {
            t.battlefield(P0, n);
            cast_resolve(t, P0, "Grizzly Bears", &[]);
            p1_casts(t, "Lightning Bolt");
            assert_eq!(t.hand_size(P0), 0);
            p1_casts(t, "Grizzly Bears");
            assert_eq!(t.hand_size(P0), 1);
        }),
        // "Whenever you cast an instant or sorcery spell, investigate."
        ("Trail of Evidence", |t, n| {
            t.battlefield(P0, n);
            cast_resolve(t, P0, "Grizzly Bears", &[]);
            bolt_p1(t);
            assert_tokens(t, P0, 1, "Clue", None, &[], CardType::Artifact);
        }),
        // "Whenever a player casts a spell, that player discards a card."
        ("Oppression", |t, n| {
            t.battlefield(P0, n);
            t.hand(P0, "Hill Giant");
            t.hand(P1, "Hill Giant");
            p1_casts(t, "Lightning Bolt");
            assert_eq!((t.hand_size(P0), t.hand_size(P1)), (1, 0));
            assert!(t.in_graveyard(P1, "Hill Giant"));
        }),
        // "Whenever a player casts a noncreature spell, they lose 2 life."
        ("Mai, Scornful Striker", |t, n| {
            t.battlefield(P0, n);
            p1_casts(t, "Grizzly Bears");
            assert_eq!(t.life(P1), 20);
            p1_casts(t, "Lightning Bolt");
            assert_eq!((t.life(P0), t.life(P1)), (17, 18));
        }),
        // "Whenever you cast an instant or sorcery spell, you may untap this creature."
        ("Gelectrode", |t, n| {
            let c = t.battlefield(P0, n);
            t.g.tap(c);
            t.answer_yes(P0, true);
            cast_resolve(t, P0, "Grizzly Bears", &[]);
            assert!(tapped(t, c), "a creature spell");
            bolt_p1(t);
            assert!(!tapped(t, c));
            // Declined: nothing happens.
            let mut t2 = TestGame::new(2);
            let c = t2.battlefield(P0, n);
            t2.g.tap(c);
            t2.answer_yes(P0, false);
            cast_resolve(&mut t2, P0, "Lightning Bolt", &[pl(P1)]);
            assert!(tapped(&t2, c), "declined");
        }),
        // "Whenever an opponent casts a spell, that player mills two cards."
        ("Memory Erosion", |t, n| {
            t.battlefield(P0, n);
            bolt_p1(t);
            assert_eq!(t.graveyard_size(P0), 1, "only the Bolt");
            p1_casts(t, "Lightning Bolt");
            assert_eq!(t.library_size(P1), 28);
        }),
        // "Whenever you cast a Spirit or Arcane spell, you may draw a card."
        ("Sire of the Storm", |t, n| {
            t.battlefield(P0, n);
            t.answer_yes(P0, true);
            cast_resolve(t, P0, "Grizzly Bears", &[]);
            assert_eq!(t.hand_size(P0), 0);
            t.answer_yes(P0, true);
            cast_resolve(t, P0, "Gnarled Mass", &[]);
            assert_eq!(t.hand_size(P0), 1);
            // Declined: nothing happens.
            let mut t2 = TestGame::new(2);
            t2.battlefield(P0, n);
            t2.answer_yes(P0, false);
            cast_resolve(&mut t2, P0, "Gnarled Mass", &[]);
            assert_eq!(t2.hand_size(P0), 0, "declined");
        }),
    ]);
}

#[test]
fn life_cards_and_tapping() {
    cr!("603.2", "603.2c", "119.3", "121.1", "701.9a");
    cases(&[
        // "Whenever you scry or surveil, draw a card."
        ("Matoya, Archon Elder", |t, n| {
            t.battlefield(P0, n);
            cast_resolve(t, P0, "Opt", &[]);
            assert_eq!(t.hand_size(P0), 2, "Opt's draw and Matoya's");
            cast_resolve(t, P0, "Consider", &[]);
            assert_eq!(surveils(t), vec![1]);
            assert_eq!(t.hand_size(P0), 4, "Consider's draw and Matoya's");
        }),
        // "Whenever you scry, put a verse counter on this enchantment."
        ("Lost Isle Calling", |t, n| {
            let c = t.battlefield(P0, n);
            cast_resolve(t, P0, "Opt", &[]);
            assert_eq!(t.counters(c, "verse"), 1);
        }),
        // "Inspired — Whenever this creature becomes untapped, draw a card."
        ("Sphinx's Disciple", |t, n| {
            let c = t.battlefield(P0, n);
            t.g.tap(c);
            t.advance_to(P0, Step::Upkeep);
            t.resolve_all();
            assert_eq!(t.hand_size(P0), 1, "untapped in the untap step");
        }),
        // "Whenever this creature becomes tapped, create a Lander token."
        ("Seedship Agrarian", |t, n| {
            let c = t.battlefield(P0, n);
            t.attack(&[(c, pl(P1))], &[]);
            t.resolve_all();
            assert_tokens(t, P0, 1, "Lander", None, &[], CardType::Artifact);
        }),
        // "Whenever you gain life, this creature gains flying until end of turn."
        ("Kalastria Nightwatch", |t, n| {
            let c = t.battlefield(P0, n);
            t.g.gain_life(P1, 1);
            t.resolve_all();
            assert!(!t.obj_now(c).has_keyword(KeywordKind::Flying));
            t.g.gain_life(P0, 1);
            t.resolve_all();
            assert!(t.obj_now(c).has_keyword(KeywordKind::Flying));
            next_turn(t);
            assert!(!t.obj_now(c).has_keyword(KeywordKind::Flying));
            ruling!(
                "Kalastria Nightwatch",
                "The ability triggers just once for each life-gaining event"
            );
            t.g.gain_life(P0, 7);
            t.settle();
            assert_eq!(t.stack_len(), 1, "7 life: one event, one trigger");
        }),
        // "Whenever you gain life, put that many +1/+1 counters on this creature."
        ("Ageless Entity", |t, n| {
            let c = t.battlefield(P0, n);
            t.g.gain_life(P1, 2);
            t.resolve_all();
            assert_eq!(t.counters(c, "+1/+1"), 0, "an opponent gained it");
            t.g.gain_life(P0, 3);
            t.resolve_all();
            assert_eq!(t.counters(c, "+1/+1"), 3);
        }),
        // "Whenever you gain life, this creature gains deathtouch until end of turn."
        ("Nirkana Assassin", |t, n| {
            let c = t.battlefield(P0, n);
            t.g.gain_life(P1, 1);
            t.resolve_all();
            assert!(!t.obj_now(c).has_keyword(KeywordKind::Deathtouch));
            t.g.gain_life(P0, 1);
            t.resolve_all();
            assert!(t.obj_now(c).has_keyword(KeywordKind::Deathtouch));
            next_turn(t);
            assert!(
                !t.obj_now(c).has_keyword(KeywordKind::Deathtouch),
                "until end of turn"
            );
            ruling!(
                "Nirkana Assassin",
                "The ability triggers just once for each life-gaining event"
            );
            t.g.gain_life(P0, 7);
            t.settle();
            assert_eq!(t.stack_len(), 1, "7 life: one event, one trigger");
        }),
        // "Whenever an opponent discards a card, you may draw a card."
        ("Geth's Grimoire", |t, n| {
            t.battlefield(P0, n);
            t.hand(P1, "Grizzly Bears");
            t.hand(P1, "Grizzly Bears");
            t.answer_yes(P0, true);
            t.answer_yes(P0, true);
            cast_resolve(t, P0, "Mind Rot", &[pl(P1)]);
            assert_eq!(t.hand_size(P0), 2);
            // I discard: no draw.
            let mut t2 = TestGame::new(2);
            t2.battlefield(P0, n);
            t2.hand(P0, "Grizzly Bears");
            t2.hand(P0, "Grizzly Bears");
            t2.answer_yes(P0, true);
            t2.set_step(P1, Step::PrecombatMain);
            cast_resolve(&mut t2, P1, "Mind Rot", &[pl(P0)]);
            assert_eq!(t2.hand_size(P0), 0);
            assert_eq!(t2.library_size(P0), 30);
            // Declined: no card.
            let mut t3 = TestGame::new(2);
            t3.battlefield(P0, n);
            t3.hand(P1, "Grizzly Bears");
            t3.answer_yes(P0, false);
            cast_resolve(&mut t3, P0, "Mind Rot", &[pl(P1)]);
            assert_eq!(t3.hand_size(P0), 0, "declined");
        }),
        // "Whenever a player discards a card, you may gain 1 life."
        ("Confessor", |t, n| {
            t.battlefield(P0, n);
            t.hand(P1, "Grizzly Bears");
            t.hand(P1, "Grizzly Bears");
            t.answer_yes(P0, true);
            t.answer_yes(P0, true);
            cast_resolve(t, P0, "Mind Rot", &[pl(P1)]);
            assert_eq!(t.life(P0), 22);
            // Declined: nothing happens.
            let mut t2 = TestGame::new(2);
            t2.battlefield(P0, n);
            t2.hand(P1, "Grizzly Bears");
            t2.answer_yes(P0, false);
            cast_resolve(&mut t2, P0, "Mind Rot", &[pl(P1)]);
            assert_eq!(t2.life(P0), 20, "declined");
        }),
        // "Whenever an opponent discards a card, you may gain 3 life."
        ("Sangromancer", |t, n| {
            t.battlefield(P0, n);
            t.hand(P1, "Grizzly Bears");
            t.hand(P1, "Grizzly Bears");
            t.answer_yes(P0, true);
            t.answer_yes(P0, true);
            cast_resolve(t, P0, "Mind Rot", &[pl(P1)]);
            assert_eq!(t.life(P0), 26);
            t.hand(P0, "Grizzly Bears");
            t.set_step(P1, Step::PrecombatMain);
            t.answer_yes(P0, true);
            cast_resolve(t, P1, "Mind Rot", &[pl(P0)]);
            assert_eq!(t.life(P0), 26, "I discarded");
            // Declined: no life.
            let mut t3 = TestGame::new(2);
            t3.battlefield(P0, n);
            t3.hand(P1, "Grizzly Bears");
            t3.answer_yes(P0, false);
            cast_resolve(&mut t3, P0, "Mind Rot", &[pl(P1)]);
            assert_eq!(t3.life(P0), 20, "declined");
        }),
        // "Whenever you cycle or discard another card, scry 1."
        ("Curator of Mysteries", |t, n| {
            t.battlefield(P0, n);
            t.hand(P0, "Grizzly Bears");
            t.hand(P0, "Grizzly Bears");
            t.set_step(P1, Step::PrecombatMain);
            cast_resolve(t, P1, "Mind Rot", &[pl(P0)]);
            assert_eq!(scries(t), vec![1, 1]);
            ruling!(
                "Curator of Mysteries",
                "triggers only once if you cycle a card"
            );
            let mut t2 = TestGame::new(2);
            t2.battlefield(P0, n);
            let w = t2.hand(P0, "Street Wraith");
            t2.activate(P0, w, 0, &[]).unwrap();
            t2.resolve_all();
            assert_eq!(scries(&t2), vec![1], "cycled: one scry");
            assert_eq!(t2.hand_size(P0), 1, "cycling's draw");
        }),
        // "Whenever this creature becomes tapped, target opponent gains 2 life."
        ("Soldevi Steam Beast", |t, n| {
            let c = t.battlefield(P0, n);
            declare(t, &[(c, pl(P1))]);
            t.advance_to(P0, Step::DeclareAttackers);
            t.resolve_all();
            assert_eq!((t.life(P0), t.life(P1)), (20, 22), "tapped by attacking");
            t.advance_to(P0, Step::EndOfCombat);
            assert_eq!(t.life(P1), 22 - 4);
            assert_eq!(t.life(P0), 20);
        }),
        // "Whenever Wylie Duke becomes tapped, you gain 1 life and draw a card."
        ("Wylie Duke, Atiin Hero", |t, n| {
            let c = t.battlefield(P0, n);
            t.g.tap(c);
            t.resolve_all();
            assert_eq!(t.life(P0), 21);
            assert_eq!(t.hand_size(P0), 1);
        }),
        // "Whenever you discard a noncreature, nonland card, draw a card."
        ("Bone Miser", |t, n| {
            t.battlefield(P0, n);
            t.hand(P0, "Lightning Bolt");
            t.hand(P0, "Sol Ring");
            t.set_step(P1, Step::PrecombatMain);
            cast_resolve(t, P1, "Mind Rot", &[pl(P0)]);
            assert_eq!(t.hand_size(P0), 2, "a card for each");
            let mut t2 = TestGame::new(2);
            t2.battlefield(P0, n);
            t2.hand(P0, "Lightning Bolt");
            t2.hand(P0, "Grizzly Bears");
            t2.set_step(P1, Step::PrecombatMain);
            cast_resolve(&mut t2, P1, "Mind Rot", &[pl(P0)]);
            assert_eq!(
                t2.hand_size(P0),
                1,
                "the Bolt's card only: a creature card isn't one"
            );
            assert_eq!(tokens(&t2, P0, "Zombie").len(), 1);
        }),
        // "Whenever you draw a card, put a +1/+1 counter on target creature."
        ("Lyla, Holographic Assistant", |t, n| {
            t.battlefield(P0, n);
            let b = t.battlefield(P0, "Grizzly Bears");
            t.g.draw_cards(P1, 1);
            t.resolve_all();
            assert!(target_choices(t, P0).is_empty(), "an opponent drew");
            t.answer_targets(P0, &[obj(b)]);
            t.g.draw_cards(P0, 1);
            t.resolve_all();
            assert_eq!(t.counters(b, "+1/+1"), 1);
        }),
        // "Whenever you sacrifice a creature, you may draw a card."
        ("Dragon Appeasement", |t, n| {
            t.battlefield(P0, n);
            let r = t.battlefield(P0, "Sol Ring");
            t.g.sacrifice(r, P0);
            t.resolve_all();
            assert_eq!(t.hand_size(P0), 0);
            let b = t.battlefield(P0, "Grizzly Bears");
            t.answer_yes(P0, true);
            t.g.sacrifice(b, P0);
            t.resolve_all();
            assert_eq!(t.hand_size(P0), 1);
            // Declined: nothing happens.
            let mut t2 = TestGame::new(2);
            t2.battlefield(P0, n);
            let b = t2.battlefield(P0, "Grizzly Bears");
            t2.answer_yes(P0, false);
            t2.g.sacrifice(b, P0);
            t2.resolve_all();
            assert_eq!(t2.hand_size(P0), 0, "declined");
        }),
        // "Whenever you sacrifice a Clue, you gain 3 life."
        ("Graf Mole", |t, n| {
            t.battlefield(P0, n);
            etb(t, P0, "Forensic Gadgeteer");
            cast_resolve(t, P0, "Sol Ring", &[]);
            let clue = all_tokens(t, P0)[0];
            let r = t.named_on_battlefield("Sol Ring")[0];
            t.g.sacrifice(r, P0);
            t.resolve_all();
            assert_eq!(t.life(P0), 20);
            t.g.sacrifice(clue, P0);
            t.resolve_all();
            assert_eq!(t.life(P0), 23);
        }),
        // "Whenever one or more cards leave your graveyard, scry 1."
        ("Stonebound Mentor", |t, n| {
            t.battlefield(P0, n);
            let a = t.graveyard(P0, "Grizzly Bears");
            let b = t.graveyard(P0, "Grizzly Bears");
            let theirs = t.graveyard(P1, "Grizzly Bears");
            t.g.move_object(theirs, Zone::Exile, MoveCause::Effect, None);
            t.resolve_all();
            assert!(scries(t).is_empty(), "an opponent's graveyard");
            t.g.move_object(a, Zone::Exile, MoveCause::Effect, None);
            t.resolve_all();
            assert_eq!(scries(t), vec![1]);
            ruling!(
                "Stonebound Mentor",
                "If multiple cards leave your graveyard as part of the same event"
            );
            t.graveyard(P0, "Grizzly Bears");
            cast_resolve(t, P0, "Morningtide", &[]);
            assert_eq!(t.zone(b), Zone::Exile);
            assert_eq!(scries(t), vec![1, 1], "two cards, one event: one trigger");
        }),
    ]);
}

#[test]
fn upkeep_and_end_step() {
    cr!("503.1a", "513.1a", "603.2");
    cases(&[
        // "At the beginning of your upkeep, tap this creature."
        ("Tiger-Seal", |t, n| {
            let c = t.battlefield(P0, n);
            t.advance_to(P1, Step::Upkeep);
            t.resolve_all();
            assert!(!tapped(t, c), "an opponent's upkeep");
            p0_upkeep(t);
            assert!(tapped(t, c));
        }),
        // "At the beginning of your upkeep, investigate."
        ("Morska, Undersea Sleuth", |t, n| {
            t.battlefield(P0, n);
            p0_upkeep(t);
            assert_tokens(t, P0, 1, "Clue", None, &[], CardType::Artifact);
        }),
        // "At the beginning of your upkeep, sacrifice this artifact."
        ("Goblin Boom Keg", |t, n| {
            let c = t.battlefield(P0, n);
            t.advance_to(P1, Step::Upkeep);
            t.resolve_all();
            assert!(t.on_battlefield(c), "an opponent's upkeep");
            t.answer_targets(P0, &[pl(P1)]);
            p0_upkeep(t);
            assert_eq!(t.zone(c), Zone::Graveyard(P0));
            assert_eq!(t.life(P1), 17);
        }),
        // "At the beginning of your end step, you lose 4 life."
        ("Dross Harvester", |t, n| {
            t.battlefield(P0, n);
            p0_end(t);
            assert_eq!((t.life(P0), t.life(P1)), (16, 20));
            t.advance_to(P1, Step::End);
            t.resolve_all();
            assert_eq!(t.life(P0), 16, "an opponent's end step");
        }),
        // "At the beginning of each upkeep, tap enchanted creature."
        ("Curse of Chains", |t, n| {
            let b = t.battlefield(P1, "Grizzly Bears");
            cast_resolve(t, P0, n, &[obj(b)]);
            t.advance_to(P1, Step::Upkeep);
            t.resolve_all();
            assert!(
                tapped(t, b),
                "tapped in its controller's upkeep after the untap step"
            );
        }),
        // "At the beginning of your upkeep, each player draws a card."
        ("Scrawling Crawler", |t, n| {
            t.battlefield(P0, n);
            p0_upkeep(t);
            assert_eq!(t.hand_size(P0), 1);
            assert_eq!(t.hand_size(P1), 2, "its own draw step and the trigger");
            assert_eq!(t.life(P1), 18, "its other trigger: P1 drew two cards");
        }),
        // "At the beginning of your upkeep, you get a poison counter."
        ("Phyrexian Vatmother", |t, n| {
            t.battlefield(P0, n);
            p0_upkeep(t);
            assert_eq!(t.g.player(P0).counters.get("poison").copied(), Some(1));
            assert_eq!(t.g.player(P1).counters.get("poison").copied(), None);
        }),
        // "At the beginning of your upkeep, put a -1/-1 counter on this creature."
        ("Magmaroth", |t, n| {
            let c = t.battlefield(P0, n);
            p0_upkeep(t);
            assert_eq!(t.counters(c, "-1/-1"), 1);
            assert_eq!(t.pt(c), (4, 4));
        }),
        // "At the beginning of your end step, create a Treasure token."
        ("Trove of Temptation", |t, n| {
            t.battlefield(P0, n);
            p0_end(t);
            assert_tokens(t, P0, 1, "Treasure", None, &[], CardType::Artifact);
            t.advance_to(P1, Step::End);
            t.resolve_all();
            assert_eq!(all_tokens(t, P0).len(), 1, "an opponent's end step");
        }),
        // "At the beginning of your upkeep, target player loses 1 life."
        ("Smoldering Tar", |t, n| {
            t.battlefield(P0, n);
            t.answer_targets(P0, &[pl(P1)]);
            p0_upkeep(t);
            assert_eq!((t.life(P0), t.life(P1)), (20, 19));
        }),
        // "At the beginning of your upkeep, each opponent draws a card."
        ("Master of the Feast", |t, n| {
            t.battlefield(P0, n);
            p0_upkeep(t);
            assert_eq!(t.hand_size(P0), 0);
            assert_eq!(t.hand_size(P1), 2, "its draw step and the trigger");
        }),
        // "At the beginning of your end step, tap all lands you control."
        ("Troublesome Spirit", |t, n| {
            t.battlefield(P0, n);
            let mine = t.lands(P0, "Island", 2);
            let theirs = t.battlefield(P1, "Island");
            p0_end(t);
            assert!(mine.iter().all(|l| tapped(t, *l)));
            assert!(!tapped(t, theirs));
            for l in &mine {
                t.g.untap(*l);
            }
            t.advance_to(P1, Step::End);
            t.resolve_all();
            assert!(
                mine.iter().all(|l| !tapped(t, *l)),
                "an opponent's end step"
            );
        }),
        // "At the beginning of your end step, untap all lands you control."
        ("Wilderness Reclamation", |t, n| {
            t.battlefield(P0, n);
            let mine = t.lands(P0, "Forest", 2);
            let theirs = t.battlefield(P1, "Forest");
            for l in mine.iter().chain([&theirs]) {
                t.g.tap(*l);
            }
            p0_end(t);
            assert!(mine.iter().all(|l| !tapped(t, *l)));
            assert!(tapped(t, theirs));
            for l in &mine {
                t.g.tap(*l);
            }
            t.advance_to(P1, Step::End);
            t.resolve_all();
            assert!(mine.iter().all(|l| tapped(t, *l)), "an opponent's end step");
        }),
        // "At the beginning of your upkeep, remove a -1/-1 counter from this creature."
        ("Lichenthrope", |t, n| {
            let c = t.battlefield(P0, n);
            t.g.add_counters(obj(c), "-1/-1", 2, None);
            p0_upkeep(t);
            assert_eq!(t.counters(c, "-1/-1"), 1);
        }),
        // "At the beginning of your upkeep, this enchantment deals 5 damage to any target."
        ("Form of the Dragon", |t, n| {
            t.battlefield(P0, n);
            let w = t.battlefield(P1, "Craw Wurm");
            t.advance_to(P1, Step::Upkeep);
            t.resolve_all();
            assert!(target_choices(t, P0).is_empty(), "an opponent's upkeep");
            assert_eq!(damage(t, w), 0);
            t.answer_targets(P0, &[obj(w)]);
            p0_upkeep(t);
            assert!(!t.on_battlefield(w));
        }),
        // "At the beginning of your end step, untap all tokens you control."
        ("Jiang Yanggu, Never Alone", |t, n| {
            t.battlefield(P0, n);
            etb(t, P0, "Attended Knight");
            etb(t, P1, "Attended Knight");
            let mine = all_tokens(t, P0)[0];
            let theirs = all_tokens(t, P1)[0];
            let k = t.named_on_battlefield("Attended Knight")[0];
            for id in [mine, theirs, k] {
                t.g.tap(id);
            }
            p0_end(t);
            assert!(!tapped(t, mine));
            assert!(tapped(t, theirs) && tapped(t, k));
            t.g.tap(mine);
            t.advance_to(P1, Step::End);
            t.resolve_all();
            assert!(tapped(t, mine), "an opponent's end step");
        }),
        // "At the beginning of your upkeep, this creature deals 1 damage to each player."
        ("Rumbling Slum", |t, n| {
            t.battlefield(P0, n);
            p0_upkeep(t);
            assert_eq!((t.life(P0), t.life(P1)), (19, 19));
        }),
        // "At the beginning of each upkeep, untap all creatures and lands."
        ("Awakening", |t, n| {
            t.battlefield(P0, n);
            let b = t.battlefield(P0, "Grizzly Bears");
            let r = t.battlefield(P0, "Sol Ring");
            t.advance_to(P1, Step::PrecombatMain);
            t.g.tap(b);
            t.g.tap(r);
            t.advance_to(P0, Step::Upkeep);
            // P0's untap step untaps everything anyway: tap again and check P1's upkeep.
            t.resolve_all();
            t.advance_to(P0, Step::PrecombatMain);
            t.g.tap(b);
            t.g.tap(r);
            t.advance_to(P1, Step::Upkeep);
            t.resolve_all();
            assert!(!tapped(t, b), "untapped in the other player's upkeep");
            assert!(tapped(t, r), "not a creature or land");
        }),
        // "At the beginning of each end step, discard your hand."
        ("Pyromancer's Swath", |t, n| {
            t.battlefield(P0, n);
            t.hand(P0, "Grizzly Bears");
            t.hand(P0, "Grizzly Bears");
            t.hand(P1, "Grizzly Bears");
            p0_end(t);
            assert_eq!((t.hand_size(P0), t.hand_size(P1)), (0, 1));
            t.hand(P0, "Grizzly Bears");
            t.advance_to(P1, Step::End);
            t.resolve_all();
            assert_eq!(t.hand_size(P0), 0, "an opponent's end step too");
            assert_eq!(t.hand_size(P1), 2, "its controller's hand only");
        }),
    ]);
}
