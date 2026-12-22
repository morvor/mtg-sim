//! Structure-coverage tests (item `verified-gap-1`, half B): triggered-ability structures
//! that alone kept round-trip cards from being verified. Table-driven where several cards
//! share a family; each row names its card, its setup and its own expected outcome.

use super::vg1b_common::*;
use mtg_engine::keywords::KeywordKind;
use mtg_engine::object::Zone;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::*;

/// Moves from P0's precombat main phase to P0's beginning of combat step, with `targets`
/// queued for the triggers that go on the stack there, and resolves them.
fn beginning_of_combat(t: &mut TestGame, targets: &[Entity]) {
    go_to(t, Step::BeginningOfCombat);
    for e in targets {
        t.answer_targets(P0, &[*e]);
    }
    t.resolve_all();
}

// ---------------------------------------------------------------------------
// "Whenever ~ attacks, ..."
// ---------------------------------------------------------------------------

#[test]
fn whenever_this_attacks_mill() {
    cr!("508.1m", "603.2", "701.17a");
    // "Whenever ~ attacks, mill N cards."
    rows(
        &[
            ("Mysterio's Phantasm", 1),
            ("Screaming Phantom", 1),
            ("Winter, Cynical Opportunist", 3),
        ],
        |r| r.0,
        |&(name, n)| {
            supported(name);
            let mut t = TestGame::new(2);
            let c = t.battlefield(P0, name);
            t.attack(&[(c, Entity::Player(P1))], &[]);
            assert_eq!(t.graveyard_size(P0), n);
            assert_eq!(t.library_size(P0), 30 - n);
            assert_eq!(t.graveyard_size(P1), 0);
        },
    );
}

#[test]
fn whenever_this_attacks_other_creatures_you_control_get_plus_one() {
    cr!("508.1m", "603.2", "611.2c", "613.4c");
    // "Whenever ~ attacks, other creatures you control get +1/+1 until end of turn."
    rows(
        &["Syr Alin, the Lion's Claw", "Soltari Champion"],
        |r| *r,
        |&name| {
            supported(name);
            let mut t = TestGame::new(2);
            let c = t.battlefield(P0, name);
            let base = t.pt(c);
            let home = t.battlefield(P0, "Grizzly Bears");
            let theirs = t.battlefield(P1, "Grizzly Bears");
            t.attack(&[(c, Entity::Player(P1))], &[]);
            assert_eq!(t.pt(home), (3, 3), "a creature that didn't attack too");
            assert_eq!(t.pt(c), base, "other creatures");
            assert_eq!(t.pt(theirs), (2, 2));
            // A creature that comes under P0's control later isn't affected (CR 611.2c).
            let late = t.battlefield(P0, "Hill Giant");
            assert_eq!(t.pt(late), (3, 3));
            next_turn(&mut t);
            assert_eq!(t.pt(home), (2, 2));
        },
    );
}

#[test]
fn whenever_this_attacks_other_attacking_creatures_get_plus_one_power() {
    cr!("508.1m", "603.2", "613.4c");
    // "Whenever ~ attacks, each other attacking creature gets +1/+0 until end of turn." /
    // "... other attacking creatures get +1/+0 ..."
    rows(
        &[
            "Renegade Warlord",
            "Honored Crop-Captain",
            "Wingnut, Bat on the Belfry",
        ],
        |r| *r,
        |&name| {
            supported(name);
            let mut t = TestGame::new(2);
            let c = t.battlefield(P0, name);
            let base = t.pt(c);
            let other = t.battlefield(P0, "Grizzly Bears");
            let home = t.battlefield(P0, "Hill Giant");
            t.attack(&[(c, Entity::Player(P1)), (other, Entity::Player(P1))], &[]);
            assert_eq!(t.pt(other), (3, 2));
            assert_eq!(t.pt(home), (3, 3), "not attacking");
            assert_eq!(t.pt(c), base, "other attacking creatures");
            assert_eq!(t.life(P1), 20 - 3 - base.0);
        },
    );
}

// ---------------------------------------------------------------------------
// "When ~ enters, ..."
// ---------------------------------------------------------------------------

#[test]
fn when_this_enters_create_tapped_treasures() {
    cr!("603.6a", "111.10a", "111.1");
    // "When ~ enters, create N tapped Treasure tokens."
    rows(
        &[("Alchemist's Talent", 2), ("Long-Bodied Grey Dog", 1)],
        |r| r.0,
        |&(name, n)| {
            supported(name);
            let mut t = TestGame::new(2);
            etb(&mut t, P0, name);
            let tr = tokens(&t, P0, "Treasure");
            assert_eq!(tr.len(), n);
            for x in tr {
                let o = t.obj_now(x);
                assert!(o.tapped, "enters tapped");
                assert!(o.is(mtg_engine::types::CardType::Artifact));
            }
        },
    );
}

#[test]
fn when_this_enters_it_deals_damage_to_opponents_creature_or_planeswalker() {
    cr!("603.6a", "115.1", "120.3e", "120.3c");
    // "When ~ enters, it deals N damage to target creature or planeswalker an opponent
    // controls."
    supported("Annie Joins Up");
    let mut t = TestGame::new(2);
    let wurm = t.battlefield(P1, "Craw Wurm");
    let walker = t.battlefield(P1, "Ajani Goldmane");
    let mine = t.battlefield(P0, "Grizzly Bears");
    t.answer_targets(P0, &[obj(wurm)]);
    etb(&mut t, P0, "Annie Joins Up");
    let ch = target_choices(&t, P0).pop().unwrap();
    assert!(ch.contains(&obj(wurm)) && ch.contains(&obj(walker)));
    assert!(!ch.contains(&obj(mine)) && !ch.contains(&Entity::Player(P1)));
    assert!(!t.on_battlefield(wurm), "5 damage to a 6/4");

    // Iroas's Blessing is an Aura: cast it on P0's creature; the ETB hits the walker.
    supported("Iroas's Blessing");
    let mut t = TestGame::new(2);
    let walker = t.battlefield(P1, "Ajani Goldmane");
    let mine = t.battlefield(P0, "Grizzly Bears");
    let c = pay(&mut t, P0, "Iroas's Blessing");
    t.cast(P0, c).target(mine).go();
    t.answer_targets(P0, &[obj(walker)]);
    t.resolve_all();
    assert!(!t.on_battlefield(walker), "4 damage removes 4 loyalty");
    assert_eq!(t.pt(mine), (3, 3), "enchanted creature gets +1/+1");
}

#[test]
fn when_you_control_no_swamps_sacrifice_this() {
    cr!("603.8", "701.21a");
    // "When you control no Swamps, sacrifice ~."
    rows(
        &["Barbarian Outcast", "Bog Serpent"],
        |r| *r,
        |&name| {
            supported(name);
            let mut t = TestGame::new(2);
            let c = t.battlefield(P0, name);
            let swamp = t.battlefield(P0, "Swamp");
            t.battlefield(P1, "Swamp");
            t.resolve_all();
            assert!(t.on_battlefield(c), "P0 controls a Swamp");
            assert_eq!(waiting(&t), 0);
            t.g.destroy(swamp, None);
            t.resolve_all();
            assert!(!t.on_battlefield(c), "sacrificed");
            assert_eq!(t.zone(c), Zone::Graveyard(P0));
        },
    );
}

#[test]
fn when_this_dies_investigate() {
    cr!("603.6c", "701.16a", "111.10f");
    // "When ~ dies, investigate."
    rows(
        &["Cold Case Cracker", "Byway Courier"],
        |r| *r,
        |&name| {
            supported(name);
            let mut t = TestGame::new(2);
            let c = t.battlefield(P0, name);
            kill(&mut t, c);
            let clues = tokens(&t, P0, "Clue");
            assert_eq!(clues.len(), 1);
            assert!(tokens(&t, P1, "Clue").is_empty());
        },
    );
}

// ---------------------------------------------------------------------------
// "At the beginning of combat on your turn, ..."
// ---------------------------------------------------------------------------

#[test]
fn beginning_of_combat_counters_on_another_target_creature_you_control() {
    cr!("603.2b", "115.1", "122.1");
    // "At the beginning of combat on your turn, put N +1/+1 counters on another target
    // creature you control."
    rows(
        &[
            ("Loxodon Battle Priest", 1),
            ("Avabruck Caretaker // Hollowhenge Huntmaster", 2),
        ],
        |r| r.0,
        |&(name, n)| {
            supported(name);
            let mut t = TestGame::new(2);
            let c = t.battlefield(P0, name);
            let bears = t.battlefield(P0, "Grizzly Bears");
            let theirs = t.battlefield(P1, "Grizzly Bears");
            beginning_of_combat(&mut t, &[obj(bears)]);
            let ch = target_choices(&t, P0).pop().unwrap();
            assert_eq!(ch, vec![obj(bears)], "another creature you control");
            assert!(!ch.contains(&obj(c)) && !ch.contains(&obj(theirs)));
            assert_eq!(t.counters(bears, "+1/+1"), n);
        },
    );
}

#[test]
fn beginning_of_combat_target_creature_you_control_gets_power_and_vigilance() {
    cr!("603.2b", "115.1", "611.2a", "702.20b");
    // "At the beginning of combat on your turn, target creature you control gets +N/+0
    // and gains vigilance until end of turn."
    rows(
        &[("Combat Professor", 1), ("Might of the Ancestors", 2)],
        |r| r.0,
        |&(name, n)| {
            supported(name);
            let mut t = TestGame::new(2);
            t.battlefield(P0, name);
            let bears = t.battlefield(P0, "Grizzly Bears");
            let theirs = t.battlefield(P1, "Grizzly Bears");
            beginning_of_combat(&mut t, &[obj(bears)]);
            let ch = target_choices(&t, P0).pop().unwrap();
            assert!(ch.contains(&obj(bears)) && !ch.contains(&obj(theirs)));
            assert_eq!(t.pt(bears), (2 + n, 2));
            assert!(t.obj_now(bears).has_keyword(KeywordKind::Vigilance));
            declare(&mut t, &[(bears, Entity::Player(P1))]);
            t.advance_to(P0, Step::EndOfCombat);
            assert!(!t.obj_now(bears).tapped, "vigilance");
            assert_eq!(t.life(P1), 20 - 2 - n);
        },
    );
}

// ---------------------------------------------------------------------------
// "Whenever a creature you control enters, ..."
// ---------------------------------------------------------------------------

#[test]
fn whenever_a_creature_you_control_enters_gain_one_life() {
    cr!("603.6a", "603.2", "119.3");
    // "Whenever a creature you control enters, you gain 1 life."
    rows(
        &["Ajani's Welcome", "Case of the Uneaten Feast"],
        |r| *r,
        |&name| {
            supported(name);
            let mut t = TestGame::new(2);
            t.battlefield(P0, name);
            etb(&mut t, P0, "Grizzly Bears");
            assert_eq!(t.life(P0), 21);
            etb(&mut t, P1, "Grizzly Bears");
            assert_eq!(t.life(P0), 21, "an opponent's creature");
            etb(&mut t, P0, "Sol Ring");
            assert_eq!(t.life(P0), 21, "not a creature");
            assert_eq!(t.life(P1), 20);
        },
    );
}
