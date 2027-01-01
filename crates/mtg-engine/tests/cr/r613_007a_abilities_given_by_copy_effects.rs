//! CR 613.7a with an ability a permanent has only because of a copy effect: its continuous
//! effect has the timestamp of the copy effect when that's later than the permanent's own.
//! Each board differs from the one before the copying only in that the permanent (Mirage
//! Mirror, which entered first of all) became a copy of a permanent whose effect an effect in
//! between had overwritten.

use crate::r613_audit_common::*;
use mtg_engine::keywords::KeywordKind;
use mtg_engine::object::*;
use mtg_engine::testing::*;
use mtg_engine::types::*;
use mtg_engine::*;

/// `p`'s Mirage Mirror becomes a copy of `what` until end of turn.
fn mirror_becomes(t: &mut TestGame, p: PlayerId, mirror: ObjectId, what: ObjectId) {
    t.lands(p, "Wastes", 2);
    t.g.turn.priority = Some(p);
    t.activate(p, mirror, 0, &[Entity::Object(what)])
        .expect("Mirage Mirror's ability");
    t.resolve_all();
    t.g.recompute();
    assert_eq!(name(t, mirror), name(t, what));
}

/// The basic land types `land` has.
fn basic_types(t: &TestGame, land: ObjectId) -> Vec<&'static str> {
    let all = ["Plains", "Island", "Swamp", "Mountain", "Forest"];
    all.into_iter()
        .filter(|s| has_subtype(t, land, s))
        .collect()
}

/// P1's Spreading Seas ("Enchanted land is an Island.") on `land`.
fn spreading_seas(t: &mut TestGame, land: ObjectId) {
    let aura = t.battlefield(P1, "Spreading Seas");
    assert!(t.g.attach(aura, Entity::Object(land)));
}

#[test]
fn mirage_mirror_becoming_levitation_after_gravity_sphere_gives_flying() {
    // The board of CR 613.9's first example: of a flying granted and a flying lost to all
    // creatures, "the one that was generated last" wins. The Mirror's effect is generated as
    // the Mirror becomes Levitation, after the Sphere.
    cr!("613.7a", "613.7b", "613.7d", "613.9", "707.2");
    interp!("copied-static-ability-timestamped-from-the-copy-effect");
    let mut t = TestGame::new(2);
    let mirror = t.battlefield(P0, "Mirage Mirror");
    let bears = t.battlefield(P0, "Grizzly Bears");
    let giant = t.battlefield(P1, "Hill Giant");
    let levitation = t.battlefield(P1, "Levitation");
    t.battlefield(P1, "Gravity Sphere");
    t.g.recompute();
    assert!(
        !has_kw(&t, giant, KeywordKind::Flying),
        "the Sphere is later"
    );
    mirror_becomes(&mut t, P0, mirror, levitation);
    assert!(has_kw(&t, bears, KeywordKind::Flying));
    assert!(
        !has_kw(&t, giant, KeywordKind::Flying),
        "the opponent's own Levitation is as old as it was"
    );
    end_turn(&mut t);
    assert_eq!(name(&t, mirror), "Mirage Mirror");
    assert!(!has_kw(&t, bears, KeywordKind::Flying));
}

#[test]
fn copy_enchantment_entering_as_levitation_after_gravity_sphere_gives_flying() {
    // A permanent that enters as a copy is as new as the copying (613.7d): here both
    // readings of 613.7a give the same.
    cr!("613.7a", "613.7d", "707.5");
    let mut t = TestGame::new(2);
    let bears = t.battlefield(P0, "Grizzly Bears");
    let levitation = t.battlefield(P1, "Levitation");
    t.battlefield(P1, "Gravity Sphere");
    t.answer_yes(P0, true);
    t.answer_choose(P0, &[Entity::Object(levitation)]);
    let copy = t.enter(P0, "Copy Enchantment");
    t.settle();
    t.g.recompute();
    assert_eq!(name(&t, copy), "Levitation");
    assert!(has_kw(&t, bears, KeywordKind::Flying));
    // And a Sphere that enters after that copy takes the flying away, so it isn't counted as
    // newer than it is.
    t.battlefield(P0, "Gravity Sphere");
    t.g.recompute();
    assert!(!has_kw(&t, bears, KeywordKind::Flying));
}

#[test]
fn a_later_effect_still_overwrites_the_copied_ability_and_a_new_copy_effect_renews_it() {
    // The Mirror becomes Levitation before the Sphere enters: the Sphere is later. Becoming
    // Levitation again, it has the ability from the new copy effect.
    cr!("613.7a", "613.7b", "613.2a");
    interp!("copied-static-ability-timestamped-from-the-copy-effect");
    let mut t = TestGame::new(2);
    let mirror = t.battlefield(P0, "Mirage Mirror");
    let bears = t.battlefield(P0, "Grizzly Bears");
    let levitation = t.battlefield(P1, "Levitation");
    let activate = |t: &mut TestGame| {
        t.lands(P0, "Wastes", 2);
        t.g.turn.priority = Some(P0);
        t.activate(P0, mirror, 0, &[Entity::Object(levitation)])
            .expect("Mirage Mirror's ability");
    };
    // Both activations while it is a Mirage Mirror; the Sphere enters between the
    // resolutions.
    activate(&mut t);
    activate(&mut t);
    t.resolve();
    t.g.recompute();
    assert!(has_kw(&t, bears, KeywordKind::Flying));
    t.battlefield(P1, "Gravity Sphere");
    t.g.recompute();
    assert!(!has_kw(&t, bears, KeywordKind::Flying));
    t.resolve();
    t.g.recompute();
    assert!(has_kw(&t, bears, KeywordKind::Flying));
}

#[test]
fn mirage_mirror_becoming_a_copy_of_a_copy() {
    // The opponent's Mirror became Levitation before the Sphere entered; yours becomes a copy
    // of it afterwards. Each one's ability is as old as the effect that made it a copy.
    cr!("613.7a", "707.2", "707.3");
    interp!("copied-static-ability-timestamped-from-the-copy-effect");
    let mut t = TestGame::new(2);
    let mine = t.battlefield(P0, "Mirage Mirror");
    let theirs = t.battlefield(P1, "Mirage Mirror");
    let bears = t.battlefield(P0, "Grizzly Bears");
    let giant = t.battlefield(P1, "Hill Giant");
    let levitation = t.battlefield(P1, "Levitation");
    mirror_becomes(&mut t, P1, theirs, levitation);
    t.battlefield(P1, "Gravity Sphere");
    mirror_becomes(&mut t, P0, mine, theirs);
    assert!(has_kw(&t, bears, KeywordKind::Flying));
    assert!(!has_kw(&t, giant, KeywordKind::Flying));
}

#[test]
fn mirage_mirror_becoming_kudo_after_godhead_of_awe() {
    // Base power and toughness, layer 7b. Kudo, then Godhead of Awe: 1/1. The Mirror as Kudo
    // is later than both: 2/2 for every other creature, the opponent's Kudo and Godhead
    // (which Kudo makes 2/2 in any case: its own effect doesn't apply to it) included.
    cr!("613.7a", "613.4b", "613.9");
    interp!("copied-static-ability-timestamped-from-the-copy-effect");
    let mut t = TestGame::new(2);
    let mirror = t.battlefield(P0, "Mirage Mirror");
    let angel = t.battlefield(P0, "Serra Angel");
    let kudo = t.battlefield(P1, "Kudo, King Among Bears");
    let godhead = t.battlefield(P1, "Godhead of Awe");
    t.g.recompute();
    assert_eq!((t.pt(angel), t.pt(kudo)), ((1, 1), (1, 1)));
    assert_eq!(t.pt(godhead), (2, 2));
    mirror_becomes(&mut t, P0, mirror, kudo);
    assert_eq!((t.pt(angel), t.pt(kudo)), ((2, 2), (2, 2)));
    assert_eq!(t.pt(godhead), (2, 2));
    // The Mirror itself: the Godhead (1/1), then the older Kudo's effect is before that.
    assert_eq!(t.pt(mirror), (1, 1));
    end_turn(&mut t);
    assert_eq!((t.pt(angel), t.pt(kudo)), ((1, 1), (1, 1)));
}

#[test]
fn mirage_mirror_becoming_blood_moon() {
    // Land types, layer 4. Neither effect changes what the other applies to or does, so they
    // aren't dependent (613.8a). Blood Moon, then Prismatic Omen: every basic land type; the
    // Mirror as Blood Moon is later: a Mountain and nothing else.
    cr!("613.7a", "613.8a", "305.7");
    interp!("copied-static-ability-timestamped-from-the-copy-effect");
    let mut t = TestGame::new(2);
    let mirror = t.battlefield(P0, "Mirage Mirror");
    let tomb = t.battlefield(P0, "Ancient Tomb");
    let moon = t.battlefield(P1, "Blood Moon");
    t.battlefield(P0, "Prismatic Omen");
    t.g.recompute();
    assert_eq!(basic_types(&t, tomb).len(), 5);
    mirror_becomes(&mut t, P0, mirror, moon);
    assert_eq!(basic_types(&t, tomb), ["Mountain"]);
    end_turn(&mut t);
    assert_eq!(basic_types(&t, tomb).len(), 5);
    // The same after Spreading Seas: an Island, then a Mountain.
    let mut t = TestGame::new(2);
    let mirror = t.battlefield(P0, "Mirage Mirror");
    let tomb = t.battlefield(P0, "Ancient Tomb");
    let moon = t.battlefield(P1, "Blood Moon");
    spreading_seas(&mut t, tomb);
    t.g.recompute();
    assert_eq!(basic_types(&t, tomb), ["Island"]);
    mirror_becomes(&mut t, P0, mirror, moon);
    assert_eq!(basic_types(&t, tomb), ["Mountain"]);
}

#[test]
fn mirage_mirror_becoming_urborg_after_spreading_seas() {
    // Urborg, then Spreading Seas: the Forest is an Island. The Mirror as Urborg is later:
    // an Island Swamp. (The Urborgs have different controllers: no legend rule.)
    cr!("613.7a", "305.7");
    interp!("copied-static-ability-timestamped-from-the-copy-effect");
    let mut t = TestGame::new(2);
    let mirror = t.battlefield(P0, "Mirage Mirror");
    let forest = t.battlefield(P0, "Forest");
    let urborg = t.battlefield(P1, "Urborg, Tomb of Yawgmoth");
    spreading_seas(&mut t, forest);
    t.g.recompute();
    assert_eq!(basic_types(&t, forest), ["Island"]);
    mirror_becomes(&mut t, P0, mirror, urborg);
    assert_eq!(basic_types(&t, forest), ["Island", "Swamp"]);
    end_turn(&mut t);
    assert_eq!(basic_types(&t, forest), ["Island"]);
}

#[test]
fn a_permanents_own_ability_is_as_old_as_before_once_the_copy_effect_ends() {
    // Godhead of Awe, then Kudo: 2/2. Cytoshape makes the Godhead a Serra Angel until end of
    // turn; afterwards it has its own ability again, with its own timestamp, before Kudo's.
    cr!("613.7a", "613.7d", "611.2a");
    interp!("copied-static-ability-timestamped-from-the-copy-effect");
    let mut t = TestGame::new(2);
    let angel = t.battlefield(P0, "Serra Angel");
    let godhead = t.battlefield(P0, "Godhead of Awe");
    let kudo = t.battlefield(P1, "Kudo, King Among Bears");
    t.g.recompute();
    assert_eq!((t.pt(angel), t.pt(kudo)), ((2, 2), (1, 1)));
    t.answer_choose(P0, &[Entity::Object(angel)]);
    cast_resolve(&mut t, P0, "Cytoshape", &[Entity::Object(godhead)]);
    t.g.recompute();
    assert_eq!(name(&t, godhead), "Serra Angel");
    assert_eq!((t.pt(angel), t.pt(kudo)), ((2, 2), (2, 2)));
    end_turn(&mut t);
    assert_eq!(name(&t, godhead), "Godhead of Awe");
    assert_eq!((t.pt(angel), t.pt(kudo)), ((2, 2), (1, 1)));
}

#[test]
fn a_creature_metamorphic_alteration_made_a_copy() {
    // The copy effect of a static ability has the Aura's timestamp (613.7a, 613.7e), and the
    // ability it gives the Bears is as new: later than Kudo, which is later than the Bears.
    cr!("613.7a", "613.7e", "613.2a");
    interp!("copied-static-ability-timestamped-from-the-copy-effect");
    let mut t = TestGame::new(2);
    let godhead = t.battlefield(P1, "Godhead of Awe");
    let bears = t.battlefield(P0, "Grizzly Bears");
    let angel = t.battlefield(P0, "Serra Angel");
    t.battlefield(P1, "Kudo, King Among Bears");
    t.g.recompute();
    assert_eq!(t.pt(angel), (2, 2));
    t.answer_choose(P0, &[Entity::Object(godhead)]);
    cast_resolve(
        &mut t,
        P0,
        "Metamorphic Alteration",
        &[Entity::Object(bears)],
    );
    t.g.recompute();
    assert_eq!(name(&t, bears), "Godhead of Awe");
    assert_eq!(t.pt(angel), (1, 1));
}

#[test]
fn a_copied_ability_about_its_controller_applies_in_timestamp_order_too() {
    // Continuous effects on a player's maximum hand size also apply in timestamp order
    // (613.11): the Mirror as Null Profusion is later than Spellbook.
    cr!("613.7a", "613.11");
    interp!("copied-static-ability-timestamped-from-the-copy-effect");
    let mut t = TestGame::new(2);
    let mirror = t.battlefield(P0, "Mirage Mirror");
    let profusion = t.battlefield(P0, "Null Profusion");
    t.battlefield(P0, "Spellbook");
    t.g.recompute();
    assert_eq!(t.g.player(P0).max_hand_size, None);
    mirror_becomes(&mut t, P0, mirror, profusion);
    assert_eq!(t.g.player(P0).max_hand_size, Some(2));
    end_turn(&mut t);
    assert_eq!(t.g.player(P0).max_hand_size, None);
}

#[test]
fn a_new_timestamp_of_the_permanent_makes_the_copied_abilitys_effect_newer() {
    // 613.7a's second sentence: the Mirror as Colossus Hammer ("loses flying") is attached
    // after Jump gave the Bears flying, so its effect is later than Jump's (613.7e).
    cr!("613.7a", "613.7e");
    let mut t = TestGame::new(2);
    let mirror = t.battlefield(P0, "Mirage Mirror");
    let bears = t.battlefield(P0, "Grizzly Bears");
    let hammer = t.battlefield(P1, "Colossus Hammer");
    mirror_becomes(&mut t, P0, mirror, hammer);
    cast_resolve(&mut t, P0, "Jump", &[Entity::Object(bears)]);
    t.g.recompute();
    assert!(has_kw(&t, bears, KeywordKind::Flying));
    t.lands(P0, "Wastes", 8);
    t.g.turn.priority = Some(P0);
    t.activate(P0, mirror, 0, &[Entity::Object(bears)])
        .expect("equip");
    t.resolve_all();
    t.g.recompute();
    assert_eq!(t.pt(bears), (12, 12));
    assert!(!has_kw(&t, bears, KeywordKind::Flying));
}
