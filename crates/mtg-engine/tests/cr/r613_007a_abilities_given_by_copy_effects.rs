//! CR 613.7a with an ability a permanent has only because of a copy effect: its continuous
//! effect has the timestamp of the copy effect when that's later than the permanent's own.
//! Each board differs from the one before the copying only in that the permanent (Mirage
//! Mirror, which entered first of all) became a copy of a permanent whose effect an effect in
//! between had overwritten. The last tests have an ability from another effect (an exchange of
//! text boxes, an Aura), or one the permanent had all along (under a creature merged with it).

use crate::r613_audit_common::*;
use crate::r730_merging::mutate_with;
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

#[test]
fn the_copied_ability_and_one_granted_to_the_permanent_keep_their_order() {
    // Rune of Flight gives an Equipment "Equipped creature has flying."; Colossus Hammer has
    // "loses flying". On a Mirage Mirror that becomes the Hammer, whichever of the two
    // abilities an effect gave it last is the later one, and still is once the Mirror is
    // attached and both get its new timestamp (613.7a's second sentence).
    cr!("613.7a", "613.7e", "707.2");
    interp!("copied-static-ability-timestamped-from-the-copy-effect");
    for rune_first in [true, false] {
        let mut t = TestGame::new(2);
        let mirror = t.battlefield(P0, "Mirage Mirror");
        let bears = t.battlefield(P0, "Grizzly Bears");
        let hammer = t.battlefield(P1, "Colossus Hammer");
        let enchant = |t: &mut TestGame| {
            let rune = t.battlefield(P0, "Rune of Flight");
            assert!(t.g.attach(rune, Entity::Object(mirror)));
        };
        if rune_first {
            enchant(&mut t);
        }
        mirror_becomes(&mut t, P0, mirror, hammer);
        if !rune_first {
            enchant(&mut t);
        }
        assert!(t.g.attach(mirror, Entity::Object(bears)));
        t.g.recompute();
        assert!(has_ability_text(&t, mirror, "Equipped creature has flying"));
        assert_eq!(t.pt(bears), (12, 12));
        assert_eq!(has_kw(&t, bears, KeywordKind::Flying), !rune_first);
    }
}

#[test]
fn a_copy_turned_face_down_and_face_up_again() {
    // The Mirror as Godhead of Awe, then Kudo: 2/2. Face down, the Mirror has no abilities
    // (708.2). Turned face up it's still a copy of the Godhead, and the ability is as new as
    // the permanent, which has a new timestamp: 1/1.
    cr!("613.7a", "613.7f", "613.2b", "708.2");
    let mut t = TestGame::new(2);
    let mirror = t.battlefield(P0, "Mirage Mirror");
    let angel = t.battlefield(P0, "Serra Angel");
    let godhead = t.battlefield(P1, "Godhead of Awe");
    mirror_becomes(&mut t, P0, mirror, godhead);
    assert_eq!(t.pt(angel), (1, 1));
    t.battlefield(P1, "Kudo, King Among Bears");
    t.g.recompute();
    assert_eq!(t.pt(angel), (2, 2));
    cast_resolve(&mut t, P1, "Cyber Conversion", &[Entity::Object(mirror)]);
    t.g.recompute();
    assert_eq!((name(&t, mirror).as_str(), t.pt(mirror)), ("", (2, 2)));
    assert_eq!(t.pt(angel), (2, 2));
    cast_resolve(&mut t, P1, "Break Open", &[Entity::Object(mirror)]);
    t.g.recompute();
    assert_eq!(name(&t, mirror), "Godhead of Awe");
    assert_eq!(t.pt(angel), (1, 1));
}

#[test]
fn a_copy_that_transforms() {
    // Like the example of 701.27d: a double-faced card that Cytoshape made a copy of a Human
    // transforms with Moonmist ("Transform all Humans.") and is still that copy, now with a
    // new timestamp (613.7g). "Creatures you control have flying." (Archetype of
    // Imagination) was older than Gravity Sphere and is newer then.
    cr!("613.7a", "613.7g", "701.27c", "701.27d");
    let mut t = TestGame::new(2);
    let delver = t.battlefield(P0, "Delver of Secrets");
    let bears = t.battlefield(P0, "Grizzly Bears");
    let archetype = t.battlefield(P0, "Archetype of Imagination");
    t.answer_choose(P0, &[Entity::Object(archetype)]);
    cast_resolve(&mut t, P0, "Cytoshape", &[Entity::Object(delver)]);
    t.battlefield(P1, "Gravity Sphere");
    t.g.recompute();
    assert_eq!(name(&t, delver), "Archetype of Imagination");
    assert!(!has_kw(&t, bears, KeywordKind::Flying));
    cast_resolve(&mut t, P0, "Moonmist", &[]);
    t.g.recompute();
    assert_eq!(name(&t, delver), "Archetype of Imagination");
    assert!(has_kw(&t, bears, KeywordKind::Flying));
    end_turn(&mut t);
    assert_eq!(name(&t, delver), "Insectile Aberration");
    assert!(!has_kw(&t, bears, KeywordKind::Flying));
}

#[test]
fn the_abilities_of_an_exchanged_text_box_are_as_new_as_the_exchange() {
    // Godhead of Awe, the Bears, then Kudo: 2/2. Exchange of Words gives the Bears the
    // Godhead's rules text, so the ability is later than Kudo's: 1/1. When it leaves, the
    // Godhead has its own text again, as old as before.
    cr!("613.7a", "613.7b", "612.2", "612.5", "701.12h");
    interp!("copied-static-ability-timestamped-from-the-copy-effect");
    let mut t = TestGame::new(2);
    let godhead = t.battlefield(P1, "Godhead of Awe");
    let bears = t.battlefield(P0, "Grizzly Bears");
    let angel = t.battlefield(P0, "Serra Angel");
    t.battlefield(P1, "Kudo, King Among Bears");
    t.g.recompute();
    assert_eq!((t.pt(angel), t.pt(godhead)), ((2, 2), (2, 2)));
    t.answer_targets(P0, &[Entity::Object(godhead), Entity::Object(bears)]);
    let words = t.enter(P0, "Exchange of Words");
    t.resolve_all();
    t.g.recompute();
    assert_eq!((t.pt(angel), t.pt(godhead)), ((1, 1), (1, 1)));
    assert_eq!(t.pt(bears), (2, 2), "not itself");
    t.g.destroy(t.g.current(words), None);
    t.g.recompute();
    assert_eq!((t.pt(angel), t.pt(godhead)), ((2, 2), (2, 2)));
    // Magus of the Moon ("Nonbasic lands are Mountains."), then Prismatic Omen: every basic
    // land type. The Bears get the Magus's text after the Omen: a Mountain and nothing else.
    // Mind Bend changes a word of that text, which creates no ability: an Island.
    let mut t = TestGame::new(2);
    let magus = t.battlefield(P1, "Magus of the Moon");
    let bears = t.battlefield(P0, "Grizzly Bears");
    let tomb = t.battlefield(P0, "Ancient Tomb");
    t.battlefield(P0, "Prismatic Omen");
    t.g.recompute();
    assert_eq!(basic_types(&t, tomb).len(), 5);
    t.answer_targets(P0, &[Entity::Object(magus), Entity::Object(bears)]);
    t.enter(P0, "Exchange of Words");
    t.resolve_all();
    t.g.recompute();
    assert_eq!(basic_types(&t, tomb), ["Mountain"]);
    // Of the five colors and the five basic land types, Mountain; of the other four, Island.
    t.answer(P0, DecisionKind::Option, Answer::Index(8));
    t.answer(P0, DecisionKind::Option, Answer::Index(1));
    cast_resolve(&mut t, P0, "Mind Bend", &[Entity::Object(bears)]);
    t.g.recompute();
    assert_eq!(basic_types(&t, tomb), ["Island"]);
}

#[test]
fn a_granted_ability_about_its_controller_is_as_new_as_the_effect_that_granted_it() {
    // Nerd Rage: "Enchanted creature has "You have no maximum hand size" ...". Null Profusion,
    // "Your maximum hand size is two.", is later than the Bears in both games; the ability is
    // later than it when the Aura is, and not when it isn't.
    cr!("613.7a", "613.7e", "613.11");
    ruling!(
        "Null Profusion",
        "If multiple effects modify your hand size, apply them in timestamp order"
    );
    for (rage_first, max_hand_size) in [(true, Some(2)), (false, None)] {
        let mut t = TestGame::new(2);
        let bears = t.battlefield(P0, "Grizzly Bears");
        let enchant = |t: &mut TestGame| {
            let rage = t.battlefield(P0, "Nerd Rage");
            assert!(t.g.attach(rage, Entity::Object(bears)));
        };
        if rage_first {
            enchant(&mut t);
        }
        t.battlefield(P0, "Null Profusion");
        if !rage_first {
            enchant(&mut t);
        }
        t.g.recompute();
        assert_eq!(t.g.player(P0).max_hand_size, max_hand_size);
    }
}

#[test]
fn abilities_about_a_player_keep_their_order_when_the_permanent_gets_a_new_timestamp() {
    // 613.7a's second sentence outside the layers. March of the Machines and Opalescence make
    // the Mirror a creature, whatever it is. Nerd Rage gives it "You have no maximum hand
    // size", then it becomes Null Profusion ("Your maximum hand size is two."), the later
    // ability of the two. Turned face down it has only Nerd Rage's (708.2); face up again
    // both are as new as the permanent, and the copied one still comes second.
    cr!("613.7a", "613.7f", "613.11");
    interp!("copied-static-ability-timestamped-from-the-copy-effect");
    let mut t = TestGame::new(2);
    t.battlefield(P0, "March of the Machines");
    t.battlefield(P0, "Opalescence");
    let profusion = t.battlefield(P0, "Null Profusion");
    let mirror = t.battlefield(P0, "Mirage Mirror");
    let rage = t.battlefield(P0, "Nerd Rage");
    assert!(t.g.attach(rage, Entity::Object(mirror)));
    t.g.recompute();
    assert_eq!(t.g.player(P0).max_hand_size, None);
    mirror_becomes(&mut t, P0, mirror, profusion);
    assert_eq!(t.g.player(P0).max_hand_size, Some(2));
    cast_resolve(&mut t, P1, "Cyber Conversion", &[Entity::Object(mirror)]);
    t.g.recompute();
    assert_eq!((name(&t, mirror).as_str(), t.pt(mirror)), ("", (2, 2)));
    assert_eq!(t.g.player(P0).max_hand_size, None);
    cast_resolve(&mut t, P1, "Break Open", &[Entity::Object(mirror)]);
    t.g.recompute();
    assert_eq!(name(&t, mirror), "Null Profusion");
    assert!(has_ability_text(&t, mirror, "no maximum hand size"));
    assert_eq!(t.g.player(P0).max_hand_size, Some(2));
}

#[test]
fn an_ability_the_permanent_had_before_a_merge_is_as_old_as_it_was() {
    // Merging is a copiable effect with a timestamp of its own (731.2a), but it isn't what
    // created the ability of a card that was there before: Godhead of Awe, then Kudo: 2/2,
    // and still 2/2 with Gemrazer on top of the Godhead.
    cr!("613.7a", "702.140e", "731.2a", "731.2c");
    interp!("copied-static-ability-timestamped-from-the-copy-effect");
    let mut t = TestGame::new(2);
    let godhead = t.battlefield(P0, "Godhead of Awe");
    let angel = t.battlefield(P0, "Serra Angel");
    t.battlefield(P1, "Kudo, King Among Bears");
    mutate_with(&mut t, P0, "Gemrazer", godhead, true);
    assert_eq!(name(&t, godhead), "Gemrazer");
    assert!(has_ability_text(
        &t,
        godhead,
        "Other creatures have base power and toughness 1/1"
    ));
    assert_eq!(t.pt(angel), (2, 2));
}
