//! CR 701.3d: "If an Aura, Equipment, or Fortification that was attached to an object or
//! player ceases to be attached to it, that counts as “becoming unattached [from that object
//! or player]”; this includes if that Aura, Equipment, or Fortification leaves the
//! battlefield, the object leaves the zone it was in, or that player leaves the game." An
//! Equipment whose creature dies becomes unattached as the creature leaves, in the check of
//! state-based actions that puts it into the graveyard — not by 704.5n in the next check —
//! and its "becomes unattached" ability triggers with that event (603.2e, 603.10c); an
//! Equipment with reconfigure is a creature again from then on (702.151b).
//!
//! Found by nversion-settle-3's review: the engine left the Equipment attached to the
//! creature that had left until the next check unattached it, one check after the
//! clean-room settle reference (its reading 33).

use crate::r603_audit_common::*;
use mtg_engine::object::Zone;
use mtg_engine::testing::*;
use mtg_engine::types::*;
use mtg_engine::*;

/// Marks lethal damage on `id`.
fn lethal(t: &mut TestGame, id: ObjectId, n: u32) {
    t.g.objects[id.0 as usize].damage = n;
    t.g.dirty = true;
}

#[test]
fn an_equipment_whose_creature_dies_is_unattached_by_that_check_and_its_ability_triggers() {
    cr!("701.3d", "603.2e", "603.10c", "704.5g");
    ruling!(
        "Grafted Wargear",
        "(It also becomes unattached if the equipped creature leaves the battlefield, but the triggered ability won't do anything in that case.)"
    );
    supported("Grafted Wargear");
    let mut t = TestGame::new(2);
    let bears = t.battlefield(P0, "Grizzly Bears");
    // Grafted Wargear: "Equipped creature gets +3/+2. Whenever this Equipment becomes
    // unattached from a permanent, sacrifice that permanent."
    let wargear = t.battlefield(P0, "Grafted Wargear");
    assert!(t.g.attach(wargear, Entity::Object(bears)));
    t.g.recompute();
    assert_eq!(t.pt(bears), (5, 4));
    lethal(&mut t, bears, 4);
    // One check: the Bears die, and as they leave the Wargear becomes unattached.
    assert!(t.g.check_sbas());
    assert_eq!(t.zone(bears), Zone::Graveyard(P0));
    assert_eq!(t.obj_now(wargear).attached_to, None, "{}", t.dump_log());
    // Its ability triggered with that event; the next check has nothing to do.
    t.g.flush_events();
    let waiting: Vec<ObjectId> = t.g.pending_triggers.iter().map(|p| p.source).collect();
    assert_eq!(waiting, vec![wargear], "{}", t.dump_log());
    assert!(!t.g.check_sbas(), "{}", t.dump_log());
    // It does nothing (the Bears are gone).
    t.settle();
    t.resolve_all();
    assert!(t.on_battlefield(wargear));
    assert_eq!(t.stack_len(), 0);
}

#[test]
fn an_equipment_with_reconfigure_is_a_creature_once_its_creature_has_left() {
    cr!("701.3d", "702.151b", "704.5f", "704.5g");
    ruling!(
        "Lizard Blades",
        "Attaching an Equipment with reconfigure to a creature causes that Equipment to stop being a creature until it becomes unattached."
    );
    supported("Lizard Blades");
    supported("Night of Souls' Betrayal");
    let mut t = TestGame::new(2);
    // Night of Souls' Betrayal: "All creatures get -1/-1."
    t.battlefield(P1, "Night of Souls' Betrayal");
    let bears = t.battlefield(P0, "Grizzly Bears");
    // Lizard Blades: a 1/1 Equipment creature with reconfigure ("While attached, this isn't
    // a creature."), attached to the Bears.
    let blades = t.battlefield(P0, "Lizard Blades");
    assert!(t.g.attach(blades, Entity::Object(bears)));
    t.g.recompute();
    assert!(!t.obj_now(blades).is(CardType::Creature));
    assert_eq!(t.pt(bears), (1, 1));
    lethal(&mut t, bears, 1);
    // The check that puts the Bears into the graveyard leaves the Blades unattached: a 0/0
    // creature from then on.
    assert!(t.g.check_sbas());
    t.g.recompute();
    assert_eq!(t.zone(bears), Zone::Graveyard(P0));
    assert_eq!(t.obj_now(blades).attached_to, None);
    assert!(t.obj_now(blades).is(CardType::Creature), "{}", t.dump_log());
    // So the next check puts it into its owner's graveyard (704.5f).
    assert!(t.g.check_sbas());
    assert_eq!(t.zone(blades), Zone::Graveyard(P0), "{}", t.dump_log());
}

#[test]
fn an_equipment_whose_creature_a_spell_destroyed_is_unattached_for_the_next_check() {
    cr!("701.3d", "702.151b", "704.5f");
    ruling!(
        "Lizard Blades",
        "It also loses any creature subtypes it had."
    );
    supported("Lizard Blades");
    let mut t = TestGame::new(2);
    t.battlefield(P1, "Night of Souls' Betrayal");
    let bears = t.battlefield(P0, "Grizzly Bears");
    let blades = t.battlefield(P0, "Lizard Blades");
    assert!(t.g.attach(blades, Entity::Object(bears)));
    t.g.recompute();
    assert!(!t.obj_now(blades).chars.has_subtype("Lizard"));
    // A spell destroys the Bears: the Blades became unattached as they left, so the first
    // check sees a 0/0 Lizard creature and puts it into the graveyard.
    t.g.destroy(bears, None);
    t.g.flush_events();
    assert!(t.g.check_sbas());
    assert_eq!(t.zone(blades), Zone::Graveyard(P0), "{}", t.dump_log());
}

#[test]
fn an_equipment_on_a_creature_that_leaves_the_game_with_its_owner_is_unattached_in_that_check() {
    cr!("701.3d", "800.4a", "704.5a");
    // (Leaving the game with its owner is leaving the battlefield, CR 603.6c.)
    ruling!(
        "Grafted Wargear",
        "It also becomes unattached if the equipped creature leaves the battlefield"
    );
    supported("Grafted Wargear");
    supported("Control Magic");
    let mut t = TestGame::with_config(3, mtg_engine::game::GameConfig::free_for_all());
    // P2 controls P1's Bears (Control Magic) equipped with P2's Grafted Wargear.
    let bears = t.battlefield(P1, "Grizzly Bears");
    let magic = t.battlefield(P2, "Control Magic");
    assert!(t.g.attach(magic, Entity::Object(bears)));
    let wargear = t.battlefield(P2, "Grafted Wargear");
    t.g.recompute();
    assert_eq!(t.obj_now(bears).controller, P2);
    assert!(t.g.attach(wargear, Entity::Object(bears)));
    t.g.recompute();
    // P1 loses the game and leaves it: the Bears leave the game with their owner (800.4a),
    // and in the same check the Wargear has become unattached.
    t.g.players[1].life = 0;
    assert!(t.g.check_sbas());
    assert!(!t.g.player(P1).in_game());
    assert!(!t.g.is_live(bears));
    assert_eq!(t.obj_now(wargear).attached_to, None, "{}", t.dump_log());
    t.g.flush_events();
    assert!(
        t.g.pending_triggers.iter().any(|p| p.source == wargear),
        "{}",
        t.dump_log()
    );
}

/// An instruction of a resolving spell that moves the creature leaves the Equipment
/// unattached before the spell's next instruction, and what the game looks at in between
/// (state triggers, CR 603.8) sees it so.
#[test]
fn an_equipment_is_unattached_before_the_next_instruction_of_the_spell_that_moved_its_creature() {
    cr!("701.3d", "702.151b", "603.8");
    ruling!(
        "Lizard Blades",
        "Attaching an Equipment with reconfigure to a creature causes that Equipment to stop being a creature until it becomes unattached."
    );
    ruling!(
        "Emperor Crocodile",
        "only for a brief moment during the resolution of another spell or ability"
    );
    supported("Emperor Crocodile");
    supported("Vendetta");
    supported("Pongify");
    let mut t = TestGame::new(2);
    let bears = t.battlefield(P0, "Grizzly Bears");
    let blades = t.battlefield(P0, "Lizard Blades");
    assert!(t.g.attach(blades, Entity::Object(bears)));
    // Emperor Crocodile: "When you control no other creatures, sacrifice this creature."
    let crocodile = t.battlefield(P0, "Emperor Crocodile");
    t.g.recompute();
    assert!(!t.obj_now(blades).is(CardType::Creature));
    // Vendetta: "Destroy target nonblack creature. It can't be regenerated. You lose life
    // equal to that creature's toughness."
    t.lands(P1, "Swamp", 1);
    let spell = t.hand(P1, "Vendetta");
    t.cast(P1, spell).target(bears).go();
    t.resolve();
    assert_eq!(t.zone(bears), Zone::Graveyard(P0));
    assert_eq!(t.life(P1), 18);
    // As the Bears left, the Blades became unattached, a creature: P0 never controlled no
    // other creatures, not even between Vendetta's instructions.
    assert!(t.obj_now(blades).is(CardType::Creature));
    assert_eq!(triggers_of(&t, "Emperor Crocodile"), 0, "{}", t.dump_log());
    t.resolve_all();
    assert!(t.on_battlefield(crocodile));
    // The ability does trigger on a state that's there only between two instructions of a
    // spell. Pongify: "Destroy target creature. It can't be regenerated. Its controller
    // creates a 3/3 green Ape creature token." Without the Blades, P0 controls no other
    // creatures between them.
    for equipped in [true, false] {
        let mut t = TestGame::new(2);
        let bears = t.battlefield(P0, "Grizzly Bears");
        if equipped {
            let blades = t.battlefield(P0, "Lizard Blades");
            assert!(t.g.attach(blades, Entity::Object(bears)));
        }
        let crocodile = t.battlefield(P0, "Emperor Crocodile");
        t.g.recompute();
        t.lands(P1, "Island", 1);
        let spell = t.hand(P1, "Pongify");
        t.cast(P1, spell).target(bears).go();
        t.resolve();
        assert_eq!(t.zone(bears), Zone::Graveyard(P0));
        assert_eq!(t.g.permanents().filter(|o| o.is_token()).count(), 1);
        let triggers = triggers_of(&t, "Emperor Crocodile");
        assert_eq!(triggers, usize::from(!equipped), "{}", t.dump_log());
        t.resolve_all();
        assert_eq!(t.on_battlefield(crocodile), equipped);
    }
}

/// The same between the instructions every player performs one after another ("each player
/// ...", CR 608.2e).
#[test]
fn an_equipment_is_unattached_before_the_next_instruction_each_player_performs() {
    cr!("701.3d", "608.2e", "603.8");
    supported("Smallpox");
    let mut t = TestGame::new(2);
    let bears = t.battlefield(P0, "Grizzly Bears");
    let blades = t.battlefield(P0, "Lizard Blades");
    assert!(t.g.attach(blades, Entity::Object(bears)));
    // Emperor Crocodile: "When you control no other creatures, sacrifice this creature."
    let crocodile = t.battlefield(P0, "Emperor Crocodile");
    t.g.recompute();
    // Smallpox: "Each player loses 1 life, discards a card, sacrifices a creature of their
    // choice, then sacrifices a land of their choice." P0 casts it and sacrifices the Bears.
    t.lands(P0, "Swamp", 2);
    let spell = t.hand(P0, "Smallpox");
    t.answer_choose(P0, &[Entity::Object(bears)]);
    t.cast(P0, spell).go();
    t.resolve();
    assert_eq!(t.zone(bears), Zone::Graveyard(P0), "{}", t.dump_log());
    assert!(t.in_graveyard(P0, "Swamp"));
    // The Blades became unattached as the Bears left, before the lands were sacrificed.
    assert!(t.obj_now(blades).is(CardType::Creature));
    assert_eq!(triggers_of(&t, "Emperor Crocodile"), 0, "{}", t.dump_log());
    t.resolve_all();
    assert!(t.on_battlefield(crocodile));
}

/// The same after a cost: the creature sacrificed to Ashnod's Altar left the Equipment
/// unattached as it left, before anything looks at the state the settle loop starts from.
#[test]
fn an_equipment_whose_creature_was_sacrificed_as_a_cost_is_unattached_before_anything_looks() {
    cr!("701.3d", "702.151b", "603.8");
    supported("Emperor Crocodile");
    supported("Ashnod's Altar");
    let mut t = TestGame::new(2);
    let bears = t.battlefield(P0, "Grizzly Bears");
    let blades = t.battlefield(P0, "Lizard Blades");
    assert!(t.g.attach(blades, Entity::Object(bears)));
    // Emperor Crocodile: "When you control no other creatures, sacrifice this creature."
    let crocodile = t.battlefield(P0, "Emperor Crocodile");
    // Ashnod's Altar: "Sacrifice a creature: Add {C}{C}." P0 sacrifices the Bears.
    let altar = t.battlefield(P0, "Ashnod's Altar");
    t.g.recompute();
    t.answer_choose(P0, &[Entity::Object(bears)]);
    t.activate(P0, altar, 0, &[]).expect("Ashnod's Altar");
    assert_eq!(t.zone(bears), Zone::Graveyard(P0));
    t.settle();
    assert!(t.obj_now(blades).is(CardType::Creature));
    assert_eq!(triggers_of(&t, "Emperor Crocodile"), 0, "{}", t.dump_log());
    assert!(t.on_battlefield(crocodile));
}
