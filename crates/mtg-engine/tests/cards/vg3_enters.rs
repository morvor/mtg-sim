//! Structure-coverage tests (item `verified-gap-3`): "When ~ enters, ..." triggered
//! abilities, each alone keeping a round-trip card from being verified. Each case puts its
//! card onto P0's battlefield through a real zone change and checks what the trigger did,
//! with a decoy for every target restriction (the candidates offered are checked) and for
//! every "each"/"all" filter (a permanent the effect must leave alone).

use super::vg3_common::*;
use mtg_engine::decision::Answer;
use mtg_engine::events::MoveCause;
use mtg_engine::keywords::KeywordKind;
use mtg_engine::object::Zone;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::types::{CardType, Color};
use mtg_engine::*;

fn offered(t: &TestGame) -> Vec<Entity> {
    target_choices(t, P0).pop().expect("no target choice")
}

fn tapped(t: &TestGame, id: ObjectId) -> bool {
    t.obj_now(id).tapped
}

#[test]
fn enters_tap_and_untap() {
    cr!("603.6a", "701.26a", "701.26b");
    cases(&[
        // "When this enchantment enters, tap all Islands."
        ("Curse of Marit Lage", |t, n| {
            let a = t.battlefield(P0, "Island");
            let b = t.battlefield(P1, "Island");
            let f = t.battlefield(P1, "Forest");
            etb(t, P0, n);
            assert!(tapped(t, a) && tapped(t, b));
            assert!(!tapped(t, f));
        }),
        // "When this enchantment enters, tap all red creatures."
        ("Wrath of Marit Lage", |t, n| {
            let g = t.battlefield(P1, "Raging Goblin");
            let b = t.battlefield(P1, "Grizzly Bears");
            etb(t, P0, n);
            assert!(tapped(t, g));
            assert!(!tapped(t, b));
        }),
        // "When this creature enters, tap all lands you control."
        ("Silt Crawler", |t, n| {
            let mine = t.lands(P0, "Forest", 2);
            let theirs = t.battlefield(P1, "Forest");
            etb(t, P0, n);
            assert!(mine.iter().all(|l| tapped(t, *l)));
            assert!(!tapped(t, theirs));
        }),
        // "When this creature enters, tap all nonwhite creatures."
        ("Ivory Giant", |t, n| {
            let b = t.battlefield(P1, "Grizzly Bears");
            let l = t.battlefield(P1, "Savannah Lions");
            let mine = t.battlefield(P0, "Grizzly Bears");
            let c = etb(t, P0, n);
            assert!(tapped(t, b) && tapped(t, mine));
            assert!(
                !tapped(t, l) && !tapped(t, c),
                "white creatures stay untapped"
            );
        }),
        // "When this Vehicle enters, tap up to one target creature."
        ("High-Speed Hoverbike", |t, n| {
            let b = t.battlefield(P1, "Grizzly Bears");
            let r = t.battlefield(P1, "Sol Ring");
            t.answer_targets(P0, &[obj(b)]);
            etb(t, P0, n);
            assert!(!offered(t).contains(&obj(r)), "a creature");
            assert!(tapped(t, b));
        }),
        // "Psychic Defense — When this creature enters, tap all creatures you don't
        // control."
        ("Githzerai Monk", |t, n| {
            let b = t.battlefield(P1, "Grizzly Bears");
            let mine = t.battlefield(P0, "Grizzly Bears");
            let r = t.battlefield(P1, "Sol Ring");
            etb(t, P0, n);
            assert!(tapped(t, b));
            assert!(!tapped(t, mine) && !tapped(t, r));
        }),
        // "When this creature enters, tap all lands target player controls."
        ("Gulf Squid", |t, n| {
            let theirs = t.lands(P1, "Forest", 2);
            let b = t.battlefield(P1, "Grizzly Bears");
            let mine = t.battlefield(P0, "Forest");
            t.answer_targets(P0, &[pl(P1)]);
            etb(t, P0, n);
            assert!(theirs.iter().all(|l| tapped(t, *l)));
            assert!(!tapped(t, mine) && !tapped(t, b));
        }),
        // "When this creature enters, you may tap or untap target permanent."
        ("Pestermite", |t, n| {
            let r = t.battlefield(P1, "Sol Ring");
            t.answer_yes(P0, true);
            t.answer(P0, DecisionKind::Option, Answer::Index(0));
            t.answer_targets(P0, &[obj(r)]);
            etb(t, P0, n);
            assert!(tapped(t, r), "tapped");
            let mut t2 = TestGame::new(2);
            let r = t2.battlefield(P1, "Sol Ring");
            t2.g.tap(r);
            t2.answer_yes(P0, true);
            t2.answer(P0, DecisionKind::Option, Answer::Index(1));
            t2.answer_targets(P0, &[obj(r)]);
            etb(&mut t2, P0, n);
            assert!(!t2.obj_now(r).tapped, "untapped");
            // Declined: nothing happens.
            let mut t3 = TestGame::new(2);
            let r = t3.battlefield(P1, "Sol Ring");
            t3.answer_yes(P0, false);
            t3.answer(P0, DecisionKind::Option, Answer::Index(0));
            t3.answer_targets(P0, &[obj(r)]);
            etb(&mut t3, P0, n);
            assert!(!t3.obj_now(r).tapped, "declined");
        }),
        // "When this creature enters, untap each other Merfolk you control."
        ("Deepway Navigator", |t, n| {
            let m = t.battlefield(P0, "Coral Merfolk");
            let theirs = t.battlefield(P1, "Coral Merfolk");
            let b = t.battlefield(P0, "Grizzly Bears");
            for id in [m, theirs, b] {
                t.g.tap(id);
            }
            etb(t, P0, n);
            assert!(!tapped(t, m));
            assert!(tapped(t, theirs) && tapped(t, b));
        }),
        // "When this creature enters, untap another target creature you control."
        ("Breaching Hippocamp", |t, n| {
            let b = t.battlefield(P0, "Grizzly Bears");
            let theirs = t.battlefield(P1, "Grizzly Bears");
            t.g.tap(b);
            t.g.tap(theirs);
            t.answer_targets(P0, &[obj(b)]);
            let c = etb(t, P0, n);
            let ch = offered(t);
            assert!(!ch.contains(&obj(theirs)) && !ch.contains(&obj(c)));
            assert!(!tapped(t, b));
        }),
        // "When this creature enters, untap target artifact or creature you control."
        ("Corridor Monitor", |t, n| {
            let r = t.battlefield(P0, "Sol Ring");
            let theirs = t.battlefield(P1, "Sol Ring");
            let f = t.battlefield(P0, "Forest");
            for id in [r, theirs, f] {
                t.g.tap(id);
            }
            t.answer_targets(P0, &[obj(r)]);
            etb(t, P0, n);
            let ch = offered(t);
            assert!(!ch.contains(&obj(theirs)) && !ch.contains(&obj(f)));
            assert!(!tapped(t, r));
        }),
    ]);
}

#[test]
fn enters_destroy_exile_and_bounce() {
    cr!("603.6a", "115.1", "701.8a");
    cases(&[
        // "When Hulk enters, destroy all artifacts."
        ("Hulk, Always Angry", |t, n| {
            let a = t.battlefield(P1, "Sol Ring");
            let b = t.battlefield(P0, "Bonesplitter");
            let c = t.battlefield(P1, "Grizzly Bears");
            etb(t, P0, n);
            assert!(!t.on_battlefield(a) && !t.on_battlefield(b));
            assert!(t.on_battlefield(c));
        }),
        // "When this artifact enters, destroy target creature."
        ("Anchovy & Banana Pizza", |t, n| {
            let b = t.battlefield(P1, "Grizzly Bears");
            let r = t.battlefield(P1, "Sol Ring");
            t.answer_targets(P0, &[obj(b)]);
            etb(t, P0, n);
            assert!(!offered(t).contains(&obj(r)));
            assert_eq!(t.zone(b), Zone::Graveyard(P1));
        }),
        // "When this creature enters, destroy target Equipment."
        ("Rustspore Ram", |t, n| {
            let e = t.battlefield(P1, "Bonesplitter");
            let r = t.battlefield(P1, "Sol Ring");
            t.answer_targets(P0, &[obj(e)]);
            etb(t, P0, n);
            assert!(!offered(t).contains(&obj(r)), "an Equipment");
            assert!(!t.on_battlefield(e) && t.on_battlefield(r));
        }),
        // "When this creature enters, you may destroy target Equipment."
        ("Acid Web Spider", |t, n| {
            let e = t.battlefield(P1, "Bonesplitter");
            let r = t.battlefield(P1, "Sol Ring");
            t.answer_targets(P0, &[obj(e)]);
            t.answer_yes(P0, true);
            etb(t, P0, n);
            assert!(!offered(t).contains(&obj(r)), "an Equipment");
            assert!(!t.on_battlefield(e));
            // Declined: nothing happens.
            let mut t2 = TestGame::new(2);
            let e = t2.battlefield(P1, "Bonesplitter");
            t2.answer_targets(P0, &[obj(e)]);
            t2.answer_yes(P0, false);
            etb(&mut t2, P0, n);
            assert!(t2.on_battlefield(e), "declined");
        }),
        // "When this creature enters, you may destroy target Aura."
        ("Setessan Starbreaker", |t, n| {
            let b = t.battlefield(P1, "Grizzly Bears");
            let anthem = t.battlefield(P1, "Glorious Anthem");
            cast_resolve(t, P0, "Pacifism", &[obj(b)]);
            let aura = t.named_on_battlefield("Pacifism")[0];
            t.answer_targets(P0, &[obj(aura)]);
            t.answer_yes(P0, true);
            etb(t, P0, n);
            assert!(!offered(t).contains(&obj(anthem)), "an Aura");
            assert!(!t.on_battlefield(aura));
            assert!(t.on_battlefield(anthem));
            // Declined: nothing happens.
            let mut t2 = TestGame::new(2);
            let b = t2.battlefield(P1, "Grizzly Bears");
            cast_resolve(&mut t2, P0, "Pacifism", &[obj(b)]);
            let aura = t2.named_on_battlefield("Pacifism")[0];
            t2.answer_targets(P0, &[obj(aura)]);
            t2.answer_yes(P0, false);
            etb(&mut t2, P0, n);
            assert!(t2.on_battlefield(aura), "declined");
        }),
        // "When this creature enters, destroy up to one target artifact."
        ("Powder Ganger", |t, n| {
            let r = t.battlefield(P1, "Sol Ring");
            let b = t.battlefield(P1, "Grizzly Bears");
            t.answer_targets(P0, &[obj(r)]);
            etb(t, P0, n);
            assert!(!offered(t).contains(&obj(b)));
            assert!(!t.on_battlefield(r));
        }),
        // "When this creature enters, destroy target creature with flying."
        ("Hammerheim Deadeye", |t, n| {
            let d = t.battlefield(P1, "Wind Drake");
            let b = t.battlefield(P1, "Grizzly Bears");
            t.answer_targets(P0, &[obj(d)]);
            etb(t, P0, n);
            assert!(!offered(t).contains(&obj(b)), "flying");
            assert!(!t.on_battlefield(d));
        }),
        // "When this creature enters, destroy target noncreature permanent."
        ("Woodfall Primus", |t, n| {
            let r = t.battlefield(P1, "Sol Ring");
            let b = t.battlefield(P1, "Grizzly Bears");
            t.answer_targets(P0, &[obj(r)]);
            etb(t, P0, n);
            assert!(!offered(t).contains(&obj(b)));
            assert!(!t.on_battlefield(r));
        }),
        // "When this creature enters, destroy target creature with defender."
        ("Ogre Gatecrasher", |t, n| {
            let w = t.battlefield(P1, "Wall of Stone");
            let b = t.battlefield(P1, "Grizzly Bears");
            t.answer_targets(P0, &[obj(w)]);
            etb(t, P0, n);
            assert!(!offered(t).contains(&obj(b)), "defender");
            assert!(!t.on_battlefield(w));
        }),
        // "When Koh enters, exile up to one other target creature."
        ("Koh, the Face Stealer", |t, n| {
            let b = t.battlefield(P1, "Grizzly Bears");
            t.answer_targets(P0, &[obj(b)]);
            let c = etb(t, P0, n);
            assert!(!offered(t).contains(&obj(c)), "other");
            assert_eq!(t.zone(b), Zone::Exile);
        }),
        // "When this creature enters, exile up to one target tapped creature."
        ("Atraxi Warden", |t, n| {
            let b = t.battlefield(P1, "Grizzly Bears");
            let g = t.battlefield(P1, "Hill Giant");
            t.g.tap(b);
            t.answer_targets(P0, &[obj(b)]);
            etb(t, P0, n);
            assert!(!offered(t).contains(&obj(g)), "tapped");
            assert_eq!(t.zone(b), Zone::Exile);
        }),
        // "When Splinter enters, destroy up to one target tapped creature."
        ("Splinter, Aging Champion", |t, n| {
            let b = t.battlefield(P1, "Grizzly Bears");
            let g = t.battlefield(P1, "Hill Giant");
            t.g.tap(b);
            t.answer_targets(P0, &[obj(b)]);
            etb(t, P0, n);
            assert!(!offered(t).contains(&obj(g)), "tapped");
            assert_eq!(t.zone(b), Zone::Graveyard(P1));
        }),
        // "When this creature enters, you may destroy target nonblack creature."
        ("Serpent Assassin", |t, n| {
            let b = t.battlefield(P1, "Grizzly Bears");
            let k = t.battlefield(P1, "Dross Crocodile");
            t.answer_targets(P0, &[obj(b)]);
            t.answer_yes(P0, true);
            etb(t, P0, n);
            assert!(!offered(t).contains(&obj(k)), "nonblack");
            assert!(!t.on_battlefield(b));
            // Declined: nothing happens.
            let mut t2 = TestGame::new(2);
            let b = t2.battlefield(P1, "Grizzly Bears");
            t2.answer_targets(P0, &[obj(b)]);
            t2.answer_yes(P0, false);
            etb(&mut t2, P0, n);
            assert!(t2.on_battlefield(b), "declined");
        }),
        // "When this creature enters, destroy target token an opponent controls."
        ("Kraul Whipcracker", |t, n| {
            etb(t, P1, "Attended Knight");
            etb(t, P0, "Attended Knight");
            let theirs = all_tokens(t, P1)[0];
            let mine = all_tokens(t, P0)[0];
            let knight = t.named_on_battlefield("Attended Knight")[0];
            t.answer_targets(P0, &[obj(theirs)]);
            etb(t, P0, n);
            let ch = offered(t);
            assert!(!ch.contains(&obj(mine)) && !ch.contains(&obj(knight)));
            assert!(!t.on_battlefield(theirs));
            assert!(t.on_battlefield(mine));
        }),
        // "When this creature enters, destroy target artifact, enchantment, or land."
        ("Acidic Slime", |t, n| {
            let f = t.battlefield(P1, "Forest");
            let b = t.battlefield(P1, "Grizzly Bears");
            t.answer_targets(P0, &[obj(f)]);
            etb(t, P0, n);
            assert!(!offered(t).contains(&obj(b)));
            assert!(!t.on_battlefield(f));
        }),
        // "When this creature enters, destroy up to one target noncreature artifact."
        ("Rock Soldiers", |t, n| {
            let r = t.battlefield(P1, "Sol Ring");
            let s = t.battlefield(P1, "Metallic Sliver");
            t.answer_targets(P0, &[obj(r)]);
            etb(t, P0, n);
            assert!(!offered(t).contains(&obj(s)), "noncreature");
            assert!(!t.on_battlefield(r));
        }),
        // "When this creature enters, destroy target nonbasic land an opponent controls."
        ("Obsidian Charmaw", |t, n| {
            let c = t.battlefield(P1, "Tranquil Cove");
            let f = t.battlefield(P1, "Forest");
            let mine = t.battlefield(P0, "Tranquil Cove");
            t.answer_targets(P0, &[obj(c)]);
            etb(t, P0, n);
            let ch = offered(t);
            assert!(!ch.contains(&obj(f)) && !ch.contains(&obj(mine)));
            assert!(!t.on_battlefield(c));
        }),
        // "When this creature enters, return target land to its owner's hand."
        ("Aven Fogbringer", |t, n| {
            let f = t.battlefield(P1, "Forest");
            let b = t.battlefield(P1, "Grizzly Bears");
            t.answer_targets(P0, &[obj(f)]);
            etb(t, P0, n);
            assert!(!offered(t).contains(&obj(b)));
            assert_eq!(t.zone(f), Zone::Hand(P1));
        }),
        // "When this creature enters, you may return target land to its owner's hand."
        ("Glowing Anemone", |t, n| {
            let f = t.battlefield(P1, "Forest");
            let b = t.battlefield(P1, "Grizzly Bears");
            t.answer_targets(P0, &[obj(f)]);
            t.answer_yes(P0, true);
            etb(t, P0, n);
            assert!(!offered(t).contains(&obj(b)));
            assert_eq!(t.zone(f), Zone::Hand(P1));
            // Declined: nothing happens.
            let mut t2 = TestGame::new(2);
            let l = t2.battlefield(P1, "Forest");
            t2.answer_targets(P0, &[obj(l)]);
            t2.answer_yes(P0, false);
            etb(&mut t2, P0, n);
            assert!(t2.on_battlefield(l), "declined");
        }),
        // "When this creature enters, return target Sliver to its owner's hand."
        ("Vedalken Aethermage", |t, n| {
            let s = t.battlefield(P1, "Metallic Sliver");
            let b = t.battlefield(P1, "Grizzly Bears");
            t.answer_targets(P0, &[obj(s)]);
            etb(t, P0, n);
            assert!(!offered(t).contains(&obj(b)), "a Sliver");
            assert_eq!(t.zone(s), Zone::Hand(P1));
        }),
        // "When this creature enters, return target permanent to its owner's hand."
        ("Riftwing Cloudskate", |t, n| {
            let r = t.battlefield(P1, "Sol Ring");
            t.answer_targets(P0, &[obj(r)]);
            etb(t, P0, n);
            assert_eq!(t.zone(r), Zone::Hand(P1));
        }),
        // "When this creature enters, you may return target artifact to its owner's
        // hand."
        ("Dispersal Technician", |t, n| {
            let r = t.battlefield(P1, "Sol Ring");
            let b = t.battlefield(P1, "Grizzly Bears");
            t.answer_targets(P0, &[obj(r)]);
            t.answer_yes(P0, true);
            etb(t, P0, n);
            assert!(!offered(t).contains(&obj(b)));
            assert_eq!(t.zone(r), Zone::Hand(P1));
            // Declined: nothing happens.
            let mut t2 = TestGame::new(2);
            let r = t2.battlefield(P1, "Sol Ring");
            t2.answer_targets(P0, &[obj(r)]);
            t2.answer_yes(P0, false);
            etb(&mut t2, P0, n);
            assert!(t2.on_battlefield(r), "declined");
        }),
        // "When this creature enters, put target artifact on top of its owner's library."
        ("Looming Hoverguard", |t, n| {
            let r = t.battlefield(P1, "Sol Ring");
            let b = t.battlefield(P1, "Grizzly Bears");
            t.answer_targets(P0, &[obj(r)]);
            etb(t, P0, n);
            assert!(!offered(t).contains(&obj(b)));
            assert_eq!(top(t, P1), t.g.current(r));
        }),
        // "When this enchantment enters, sacrifice all creatures you control."
        ("Death Pit Offering", |t, n| {
            let mine = t.battlefield(P0, "Grizzly Bears");
            let theirs = t.battlefield(P1, "Grizzly Bears");
            etb(t, P0, n);
            assert_eq!(t.zone(mine), Zone::Graveyard(P0));
            assert!(t.on_battlefield(theirs));
            assert_eq!(t.pt(theirs), (2, 2));
        }),
        // "When this creature enters, counter target spell."
        ("Mystic Snake", |t, n| {
            t.set_step(P1, Step::PrecombatMain);
            t.lands(P1, "Mountain", 1);
            let b = t.hand(P1, "Lightning Bolt");
            t.cast(P1, b).target(pl(P0)).go();
            etb(t, P0, n);
            assert!(t.in_graveyard(P1, "Lightning Bolt"));
            assert_eq!(t.life(P0), 20, "countered");
        }),
    ]);
}

#[test]
fn enters_draw_discard_mill_and_life() {
    cr!("603.6a", "121.1", "119.3");
    cases(&[
        // "When this creature enters, draw a card, then scry 2."
        ("Serum Visionary", |t, n| {
            etb(t, P0, n);
            assert_eq!(t.hand_size(P0), 1);
            assert_eq!(scries(t), vec![2]);
        }),
        // "When this creature enters, each player draws a card."
        ("Soaring Show-Off", |t, n| {
            etb(t, P0, n);
            assert_eq!((t.hand_size(P0), t.hand_size(P1)), (1, 1));
        }),
        // "When this creature enters, discard a card at random."
        ("Spellgorger Barbarian", |t, n| {
            let b = t.hand(P0, "Grizzly Bears");
            t.hand(P1, "Grizzly Bears");
            etb(t, P0, n);
            assert_eq!(t.zone(b), Zone::Graveyard(P0));
            assert_eq!(t.hand_size(P1), 1);
        }),
        // "When this land enters, target player loses 1 life."
        ("Piranha Marsh", |t, n| {
            t.answer_targets(P0, &[pl(P1)]);
            etb(t, P0, n);
            assert_eq!((t.life(P0), t.life(P1)), (20, 19));
        }),
        // "When this creature enters, you gain 2 life and scry 1."
        ("Holy Cow", |t, n| {
            etb(t, P0, n);
            assert_eq!(t.life(P0), 22);
            assert_eq!(scries(t), vec![1]);
        }),
        // "When this creature enters, target opponent mills two cards."
        ("Nimana Skydancer", |t, n| {
            etb(t, P0, n);
            assert_eq!(offered(t), vec![pl(P1)]);
            assert_eq!((t.graveyard_size(P1), t.library_size(P1)), (2, 28));
            assert_eq!(t.library_size(P0), 30);
        }),
        // "When this creature enters, you gain 2 life and mill two cards."
        ("Doom's Servo-Guards", |t, n| {
            etb(t, P0, n);
            assert_eq!(t.life(P0), 22);
            assert_eq!((t.graveyard_size(P0), t.library_size(P0)), (2, 28));
        }),
        // "When this creature enters, draw a card. Each player loses 1 life."
        ("Conciliator's Duelist", |t, n| {
            etb(t, P0, n);
            assert_eq!(t.hand_size(P0), 1);
            assert_eq!((t.life(P0), t.life(P1)), (19, 19));
        }),
        // "When this creature enters, target player discards a card at random."
        ("Sanity Gnawers", |t, n| {
            t.hand(P1, "Grizzly Bears");
            t.hand(P0, "Grizzly Bears");
            t.answer_targets(P0, &[pl(P1)]);
            etb(t, P0, n);
            assert_eq!((t.hand_size(P0), t.hand_size(P1)), (1, 0));
        }),
        // "When Edgar enters, draw a card for each artifact you control."
        ("Edgar, King of Figaro", |t, n| {
            t.battlefield(P0, "Sol Ring");
            t.battlefield(P0, "Bonesplitter");
            t.battlefield(P1, "Sol Ring");
            etb(t, P0, n);
            assert_eq!(t.hand_size(P0), 2);
        }),
        // "When this creature enters, you gain 2 life for each Gate you control."
        ("Archway Angel", |t, n| {
            t.lands(P0, "Azorius Guildgate", 2);
            t.battlefield(P0, "Forest");
            t.battlefield(P1, "Azorius Guildgate");
            etb(t, P0, n);
            assert_eq!(t.life(P0), 24);
        }),
        // "When this creature enters, target player draws a card and loses 1 life."
        ("Vault Plunderer", |t, n| {
            t.answer_targets(P0, &[pl(P1)]);
            etb(t, P0, n);
            assert_eq!((t.hand_size(P0), t.hand_size(P1)), (0, 1));
            assert_eq!((t.life(P0), t.life(P1)), (20, 19));
        }),
        // "When this creature enters, it deals 1 damage to you and you draw a card."
        ("Blade Juggler", |t, n| {
            etb(t, P0, n);
            assert_eq!(t.life(P0), 19);
            assert_eq!(t.hand_size(P0), 1);
        }),
        // "Morbid — When this creature enters, if a creature died this turn, you gain 5
        // life."
        ("Hollowhenge Scavenger", |t, n| {
            etb(t, P0, n);
            assert_eq!(t.life(P0), 20, "no creature died");
            let b = t.battlefield(P1, "Grizzly Bears");
            kill(t, b);
            etb(t, P0, n);
            assert_eq!(t.life(P0), 25);
            next_turn(t);
            etb(t, P0, n);
            assert_eq!(t.life(P0), 25, "a creature died last turn, none this turn");
        }),
        // "Raid — When this creature enters, you lose 4 life unless you attacked this
        // turn."
        ("Bellowing Saddlebrute", |t, n| {
            etb(t, P0, n);
            assert_eq!(t.life(P0), 16);
            let mut t2 = TestGame::new(2);
            let b = t2.battlefield(P0, "Grizzly Bears");
            attack_p1(&mut t2, &[b]);
            etb(&mut t2, P0, n);
            assert_eq!(t2.life(P0), 20, "attacked this turn");
            t2.advance_to(P1, Step::Upkeep);
            t2.advance_to(P0, Step::PrecombatMain);
            etb(&mut t2, P0, n);
            assert_eq!(t2.life(P0), 16, "attacked last turn, not this one");
        }),
        // "When this creature enters, if you control another Spirit, you gain 3 life."
        ("Apothecary Geist", |t, n| {
            t.battlefield(P1, "Kami of Ancient Law");
            etb(t, P0, n);
            assert_eq!(t.life(P0), 20, "an opponent's Spirit");
            t.battlefield(P0, "Kami of Ancient Law");
            etb(t, P0, n);
            assert_eq!(t.life(P0), 23);
        }),
        // "When this creature enters, target player mills two cards. You gain 2 life."
        ("Watcher of the Wayside", |t, n| {
            t.answer_targets(P0, &[pl(P1)]);
            etb(t, P0, n);
            assert_eq!(t.graveyard_size(P1), 2);
            assert_eq!(t.graveyard_size(P0), 0);
            assert_eq!(t.life(P0), 22);
        }),
        // "When this creature enters, discard your hand, then investigate four times."
        ("Carnage Interpreter", |t, n| {
            t.hand(P0, "Grizzly Bears");
            t.hand(P0, "Hill Giant");
            etb(t, P0, n);
            assert_eq!(t.hand_size(P0), 0);
            assert_eq!(t.graveyard_size(P0), 2);
            assert_tokens(t, P0, 4, "Clue", None, &[], CardType::Artifact);
        }),
        // "When Ramirez DePietro enters, you lose 2 life and create two Treasure tokens."
        ("Ramirez DePietro, Pillager", |t, n| {
            etb(t, P0, n);
            assert_eq!(t.life(P0), 18);
            assert_tokens(t, P0, 2, "Treasure", None, &[], CardType::Artifact);
        }),
        // "When this creature enters, you gain 1 life for each card in your graveyard."
        ("Ancestor's Chosen", |t, n| {
            for _ in 0..3 {
                t.graveyard(P0, "Grizzly Bears");
            }
            t.graveyard(P1, "Grizzly Bears");
            etb(t, P0, n);
            assert_eq!(t.life(P0), 23);
        }),
        // "When this creature enters, draw a card for each other Dinosaur you control."
        ("Earthshaker Dreadmaw", |t, n| {
            t.battlefield(P0, "Colossal Dreadmaw");
            t.battlefield(P0, "Colossal Dreadmaw");
            t.battlefield(P1, "Colossal Dreadmaw");
            etb(t, P0, n);
            assert_eq!(t.hand_size(P0), 2);
        }),
        // "When this creature enters, if you control two or more Gates, you gain 7 life."
        ("Saruli Gatekeepers", |t, n| {
            t.battlefield(P0, "Azorius Guildgate");
            t.battlefield(P1, "Azorius Guildgate");
            etb(t, P0, n);
            assert_eq!(t.life(P0), 20, "one Gate");
            t.battlefield(P0, "Azorius Guildgate");
            etb(t, P0, n);
            assert_eq!(t.life(P0), 27);
        }),
        // "When this enchantment enters, you draw a card and each opponent discards a
        // card."
        ("Disinformation Campaign", |t, n| {
            t.hand(P1, "Grizzly Bears");
            etb(t, P0, n);
            assert_eq!(t.hand_size(P0), 1);
            assert_eq!(t.hand_size(P1), 0);
            assert!(t.in_graveyard(P1, "Grizzly Bears"));
        }),
    ]);
}

#[test]
fn enters_damage_pumps_and_tokens() {
    cr!("603.6a", "120.3a", "611.2a", "111.1");
    cases(&[
        // "When this creature enters, it gets +2/+0 until end of turn."
        ("Minotaur Skullcleaver", |t, n| {
            let c = etb(t, P0, n);
            assert_eq!(t.pt(c), (4, 2));
            next_turn(t);
            assert_eq!(t.pt(c), (2, 2));
        }),
        // "When this creature enters, it gets +2/+2 until end of turn."
        ("Viashino Firstblade", |t, n| {
            let c = etb(t, P0, n);
            assert_eq!(t.pt(c), (4, 4));
            next_turn(t);
            assert_eq!(t.pt(c), (2, 2));
        }),
        // "When this creature enters, target creature can't be blocked this turn."
        ("Neurok Invisimancer", |t, n| {
            let b = t.battlefield(P0, "Grizzly Bears");
            let w = t.battlefield(P1, "Wall of Stone");
            t.answer_targets(P0, &[obj(b)]);
            etb(t, P0, n);
            t.attack(&[(b, pl(P1))], &[(w, b)]);
            assert_eq!(t.life(P1), 18, "it couldn't be blocked");
            assert_eq!(damage(t, w), 0);
            // This turn only: blocked in P0's next combat.
            t.advance_to(P1, Step::Upkeep);
            t.advance_to(P0, Step::PrecombatMain);
            t.attack(&[(b, pl(P1))], &[(w, b)]);
            assert_eq!(t.life(P1), 18, "blocked");
            assert_eq!(damage(t, w), 2);
        }),
        // "When this creature enters, target creature gains fear until end of turn."
        ("Spiderwig Boggart", |t, n| {
            let b = t.battlefield(P0, "Grizzly Bears");
            let o = t.battlefield(P0, "Grizzly Bears");
            t.answer_targets(P0, &[obj(b)]);
            etb(t, P0, n);
            assert!(t.obj_now(b).has_keyword(KeywordKind::Fear));
            assert!(!t.obj_now(o).has_keyword(KeywordKind::Fear));
            next_turn(t);
            assert!(!t.obj_now(b).has_keyword(KeywordKind::Fear));
        }),
        // "When this creature enters, Goblin creatures get +3/+0 until end of turn."
        ("Goblin Pyromancer", |t, n| {
            let g = t.battlefield(P0, "Goblin Piker");
            let theirs = t.battlefield(P1, "Goblin Piker");
            let b = t.battlefield(P0, "Grizzly Bears");
            let c = etb(t, P0, n);
            assert_eq!(t.pt(g), (5, 1));
            assert_eq!(t.pt(theirs), (5, 1));
            assert_eq!(t.pt(c), (5, 2));
            assert_eq!(t.pt(b), (2, 2));
            // Gone before the end step: the Goblins survive it, and the bonus ends with the
            // turn.
            ruling!(
                "Goblin Pyromancer",
                "It only destroys goblins if it is on the battlefield at the end of turn."
            );
            t.g.move_object(c, Zone::Exile, MoveCause::Effect, None);
            next_turn(t);
            assert_eq!(t.pt(g), (2, 1), "until end of turn");
            assert_eq!(t.pt(theirs), (2, 1));
            // Still there at the end step: it destroys all Goblins, itself too.
            let mut t2 = TestGame::new(2);
            let g2 = t2.battlefield(P0, "Goblin Piker");
            let b2 = t2.battlefield(P0, "Grizzly Bears");
            let c2 = etb(&mut t2, P0, n);
            p0_end(&mut t2);
            assert!(!t2.on_battlefield(g2) && !t2.on_battlefield(c2));
            assert!(t2.on_battlefield(b2));
        }),
        // "When this creature enters, it deals 6 damage to each creature with flying."
        ("Tornado Elemental", |t, n| {
            let a = t.battlefield(P1, "Serra Angel");
            let w = t.battlefield(P1, "Craw Wurm");
            etb(t, P0, n);
            assert!(!t.on_battlefield(a));
            assert_eq!(damage(t, w), 0);
        }),
        // "When this creature enters, you may have it deal 2 damage to target creature."
        ("Igneous Elemental", |t, n| {
            let b = t.battlefield(P1, "Grizzly Bears");
            t.answer_targets(P0, &[obj(b)]);
            t.answer_yes(P0, true);
            etb(t, P0, n);
            assert!(!t.on_battlefield(b));
            assert_eq!(t.life(P1), 20);
            // Declined: nothing happens.
            let mut t2 = TestGame::new(2);
            let b = t2.battlefield(P1, "Grizzly Bears");
            t2.answer_targets(P0, &[obj(b)]);
            t2.answer_yes(P0, false);
            etb(&mut t2, P0, n);
            assert!(t2.on_battlefield(b), "declined");
            assert_eq!(damage(&t2, b), 0);
        }),
        // "When this creature enters, it deals 3 damage to target creature you control."
        ("Whiptail Moloch", |t, n| {
            let w = t.battlefield(P0, "Craw Wurm");
            let theirs = t.battlefield(P1, "Grizzly Bears");
            t.answer_targets(P0, &[obj(w)]);
            etb(t, P0, n);
            assert!(!offered(t).contains(&obj(theirs)));
            assert_eq!(damage(t, w), 3);
        }),
        // "When this creature enters, it deals 3 damage to each creature without flying."
        ("Thunder Dragon", |t, n| {
            let g = t.battlefield(P1, "Hill Giant");
            let d = t.battlefield(P1, "Wind Drake");
            let c = etb(t, P0, n);
            assert!(!t.on_battlefield(g));
            assert_eq!(damage(t, d), 0);
            assert_eq!(damage(t, c), 0, "it has flying");
            assert_eq!(t.life(P1), 20);
        }),
        // "When this creature enters, it deals 2 damage to each creature and each player."
        ("Magma Giant", |t, n| {
            let b = t.battlefield(P1, "Grizzly Bears");
            let c = etb(t, P0, n);
            assert!(!t.on_battlefield(b));
            assert_eq!(damage(t, c), 2);
            assert_eq!((t.life(P0), t.life(P1)), (18, 18));
        }),
        // "When this creature enters, create two 0/1 green Dinosaur Egg creature tokens."
        ("Palani's Hatcher", |t, n| {
            etb(t, P0, n);
            let es = assert_tokens(
                t,
                P0,
                2,
                "Egg",
                Some((0, 1)),
                &[Color::Green],
                CardType::Creature,
            );
            assert!(t.obj_now(es[0]).chars.has_subtype("Dinosaur"));
        }),
        // "When this enchantment enters, create a 1/1 red Soldier creature token with
        // haste."
        ("Frontline Heroism", |t, n| {
            etb(t, P0, n);
            let s = assert_tokens(
                t,
                P0,
                1,
                "Soldier",
                Some((1, 1)),
                &[Color::Red],
                CardType::Creature,
            );
            assert!(t.obj_now(s[0]).has_keyword(KeywordKind::Haste));
        }),
    ]);
}
