//! Structure-coverage tests (item `verified-gap-1`, half B): backup (CR 702.165) with each
//! ability it grants, and "When ~ enters, if it was kicked, destroy target <filter>" (CR
//! 702.33) across filters — structures that each alone kept a round-trip card from being
//! verified. Each row names its card and checks its own result.

use super::vg1b_common::*;
use mtg_engine::keywords::KeywordKind;
use mtg_engine::testing::*;
use mtg_engine::*;

#[test]
fn backup_puts_counters_and_grants_its_keyword_until_end_of_turn() {
    cr!("702.165a", "122.1", "611.2a");
    // "Backup N (When this creature enters, put N +1/+1 counters on target creature. If
    // that's another creature, it gains the following ability until end of turn.)"
    rows(
        &[
            ("Sigiled Sentinel", 1, KeywordKind::Vigilance),
            ("Saiba Cryptomancer", 1, KeywordKind::Hexproof),
            ("Consuming Aetherborn", 1, KeywordKind::Lifelink),
            ("Redcap Heelslasher", 1, KeywordKind::FirstStrike),
            ("Cragsmasher Yeti", 2, KeywordKind::Trample),
            ("Golden-Scale Aeronaut", 1, KeywordKind::Flying),
            ("Gloomfang Mauler", 2, KeywordKind::Menace),
            ("Serpent-Blade Assailant", 1, KeywordKind::Deathtouch),
        ],
        |r| r.0,
        |&(name, n, kw)| {
            supported(name);
            let mut t = TestGame::new(2);
            let bears = t.battlefield(P0, "Grizzly Bears");
            t.answer_targets(P0, &[obj(bears)]);
            let c = etb(&mut t, P0, name);
            assert_eq!(t.counters(bears, "+1/+1"), n);
            assert!(t.obj_now(bears).has_keyword(kw), "{kw:?} until end of turn");
            assert!(t.obj_now(c).has_keyword(kw), "the creature keeps its own");
            next_turn(&mut t);
            assert!(!t.obj_now(bears).has_keyword(kw));
            assert_eq!(t.counters(bears, "+1/+1"), n, "the counters stay");
        },
    );
}

#[test]
fn backup_grants_a_nonkeyword_ability_until_end_of_turn() {
    cr!("702.165a", "613.1f");
    // Chomping Kavu: "~ can't be blocked by creatures with power 2 or less." /
    // Streetwise Negotiator: "~ assigns combat damage equal to its toughness rather than
    // its power." / Scorn-Blade Berserker: "{1}, Sacrifice ~: Draw a card." / Emergent
    // Woodwurm (backup 3) and Doomskar Warrior: attack and combat damage triggers.
    rows(
        &[
            ("Chomping Kavu", 1, "can't be blocked"),
            (
                "Streetwise Negotiator",
                1,
                "toughness rather than its power",
            ),
            ("Scorn-Blade Berserker", 1, "Draw a card"),
            ("Emergent Woodwurm", 3, "Whenever"),
            ("Doomskar Warrior", 1, "Whenever"),
        ],
        |r| r.0,
        |&(name, n, text)| {
            supported(name);
            let mut t = TestGame::new(2);
            let bears = t.battlefield(P0, "Grizzly Bears");
            let before = t.obj_now(bears).chars.abilities.len();
            t.answer_targets(P0, &[obj(bears)]);
            etb(&mut t, P0, name);
            assert_eq!(t.counters(bears, "+1/+1"), n);
            let b = t.obj_now(bears);
            assert!(b.chars.abilities.len() > before, "it gained an ability");
            assert!(
                b.chars.abilities.iter().any(|a| a.text.contains(text)),
                "{text}"
            );
            next_turn(&mut t);
            assert_eq!(t.obj_now(bears).chars.abilities.len(), before);
        },
    );
}

#[test]
fn backup_streetwise_negotiator_grant_changes_damage_assignment() {
    cr!("702.165a", "510.1a");
    // A 2/4 Giant Spider with Streetwise Negotiator's ability and a counter: a 3/5 that
    // assigns 5.
    supported("Streetwise Negotiator");
    let mut t = TestGame::new(2);
    let spider = t.battlefield(P0, "Giant Spider");
    t.answer_targets(P0, &[obj(spider)]);
    etb(&mut t, P0, "Streetwise Negotiator");
    assert_eq!(t.pt(spider), (3, 5));
    t.attack(&[(spider, Entity::Player(P1))], &[]);
    assert_eq!(t.life(P1), 15, "damage equal to its toughness");
}

/// Mana for any of the kicker costs below (one of each basic land and two Wastes).
fn kicker_mana(t: &mut TestGame) {
    for l in [
        "Plains", "Island", "Swamp", "Mountain", "Forest", "Wastes", "Wastes",
    ] {
        t.battlefield(P0, l);
    }
}

#[test]
fn kicked_enters_destroy_target_permanent_of_a_kind() {
    cr!("702.33a", "702.33d", "702.33e", "603.4", "701.8a");
    // "Kicker [cost]" / "When ~ enters, if it was kicked, destroy target <filter>."
    rows(
        &[
            ("Kor Sanctifiers", "Glorious Anthem", "Grizzly Bears"),
            ("Goblin Ruinblaster", "Bayou", "Forest"),
            ("Oran-Rief Recluse", "Serra Angel", "Grizzly Bears"),
            ("Heartstabber Mosquito", "Grizzly Bears", "Sol Ring"),
            ("Mold Shambler", "Sol Ring", "Grizzly Bears"),
            ("Shivan Emissary", "Grizzly Bears", "Walking Corpse"),
            ("Benalish Emissary", "Forest", "Grizzly Bears"),
            ("Verduran Emissary", "Sol Ring", "Grizzly Bears"),
            ("Tolarian Emissary", "Glorious Anthem", "Sol Ring"),
        ],
        |r| r.0,
        |&(name, legal, illegal)| {
            supported(name);
            // Kicked: the trigger destroys the target.
            let mut t = TestGame::new(2);
            let l = t.battlefield(P1, legal);
            let i = t.battlefield(P1, illegal);
            kicker_mana(&mut t);
            let c = pay(&mut t, P0, name);
            t.cast(P0, c).kicked(true).go();
            t.answer_targets(P0, &[obj(l)]);
            t.resolve_all();
            let ch = target_choices(&t, P0).pop().unwrap();
            assert!(ch.contains(&obj(l)), "{legal}");
            assert!(!ch.contains(&obj(i)), "not {illegal}");
            assert!(!t.on_battlefield(l), "{legal} destroyed");
            assert!(t.on_battlefield(i));
            // Not kicked: no trigger.
            let mut t = TestGame::new(2);
            let l = t.battlefield(P1, legal);
            kicker_mana(&mut t);
            let c = pay(&mut t, P0, name);
            t.cast(P0, c).kicked(false).go();
            t.answer_targets(P0, &[obj(l)]);
            t.resolve_all();
            assert!(t.on_battlefield(l), "not kicked");
            assert!(target_choices(&t, P0).is_empty());
        },
    );
}
