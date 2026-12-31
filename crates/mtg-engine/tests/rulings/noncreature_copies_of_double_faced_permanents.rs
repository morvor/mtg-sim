//! "Except it's 1/1" on a token that's a copy of a double-faced permanent which is a
//! creature only because of a non-copy effect, or of whose faces one isn't a creature: the
//! token's faces are copied one by one (CR 707.8a), and the one that isn't a creature gets no
//! power and toughness from the copy effect, as a noncreature copy of anything else (Mindlink
//! Mech's ruling), so it's 0/0 if an effect that sets neither makes it a creature (CR 208.5),
//! and what copies it copies none (CR 707.3). A face the exceptions make a creature "in addition
//! to its other types" does get them.

use crate::r_p022_common::activated_index;
use crate::r_p212_common::back_face;
use crate::r_s01_common::{give_mana_for, supported};
use crate::r_s06_common::{attach_new, attached_to};
use crate::r_s17_common::transform;
use mtg_engine::keywords::KeywordKind;
use mtg_engine::object::StackKind;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::types::*;
use mtg_engine::*;

fn obj(id: ObjectId) -> Entity {
    Entity::Object(id)
}

/// The token named `name` that has entered since the battlefield was `before`.
fn new_token(t: &TestGame, before: &[ObjectId], name: &str) -> ObjectId {
    let v: Vec<ObjectId> = t
        .named_on_battlefield(name)
        .into_iter()
        .filter(|o| t.obj_now(*o).is_token() && !before.contains(o))
        .collect();
    assert_eq!(v.len(), 1, "{name} tokens");
    v[0]
}

/// The power and toughness another object that copies `id` copies.
fn copiable_pt(t: &TestGame, id: ObjectId) -> (Option<i32>, Option<i32>) {
    let c = &t.obj_now(id).copiable;
    (c.power, c.toughness)
}

/// The token `P0`'s Endless Evil enchanting `on` makes in their next upkeep, "a copy of
/// enchanted creature, except the token is 1/1".
fn endless_evil_token(t: &mut TestGame, on: ObjectId, name: &str) -> ObjectId {
    supported("Endless Evil");
    let before = t.g.battlefield.clone();
    attach_new(t, P0, "Endless Evil", on);
    t.set_step(P0, Step::Untap);
    t.advance_to(P0, Step::Upkeep);
    t.resolve_all();
    new_token(t, &before, name)
}

/// The token Cackling Counterpart makes: "a copy of target creature you control".
fn counterpart(t: &mut TestGame, on: ObjectId, name: &str) -> ObjectId {
    supported("Cackling Counterpart");
    let before = t.g.battlefield.clone();
    give_mana_for(t, P0, "Cackling Counterpart");
    let card = t.hand(P0, "Cackling Counterpart");
    t.cast(P0, card).target(on).go();
    t.resolve_all();
    new_token(t, &before, name)
}

#[test]
fn a_one_one_copy_of_a_double_faced_planeswalker_luxior_animated_is_0_0_with_luxior() {
    cr!("707.8a", "707.9b", "208.3", "208.5");
    ruling!(
        "Luxior, Giada's Gift",
        "Unless another effect is making that planeswalker a creature with a power and toughness, the equipped planeswalker has base power and toughness 0/0."
    );
    supported("Luxior, Giada's Gift");
    // Arlinn Kord (double-faced) and Jace Beleren (not): the same.
    for name in [
        "Arlinn Kord // Arlinn, Embraced by the Moon",
        "Jace Beleren",
    ] {
        supported(name);
        let mut t = TestGame::new(2);
        // "The 'legend rule' doesn't apply."
        t.battlefield(P0, "Mirror Gallery");
        let walker = t.battlefield(P0, name);
        let luxior = t.battlefield(P0, "Luxior, Giada's Gift");
        t.lands(P0, "Plains", 1);
        t.activate(P0, luxior, 0, &[obj(walker)]).unwrap();
        t.resolve_all();
        assert_eq!(t.pt(walker), (3, 3));
        let face = t.obj_now(walker).chars.name.to_string();
        let token = endless_evil_token(&mut t, walker, &face);
        let o = t.obj_now(token);
        assert!(o.is(CardType::Planeswalker) && !o.is(CardType::Creature));
        assert_eq!((o.chars.power, o.chars.toughness), (None, None));
        assert_eq!(copiable_pt(&t, token), (None, None), "{name}");
        assert_eq!(t.counters(token, "loyalty"), 3);
        // Luxior moves to it: 0/0, and +1/+1 for each of its three loyalty counters.
        t.advance_to(P0, Step::PrecombatMain);
        t.lands(P0, "Plains", 1);
        t.activate(P0, luxior, 0, &[obj(token)]).unwrap();
        t.resolve_all();
        assert_eq!(attached_to(&t, luxior), Some(obj(token)));
        assert!(t.obj_now(token).is_creature());
        assert_eq!(t.pt(token), (3, 3), "{name}");
    }
}

#[test]
fn the_noncreature_back_of_a_one_one_copy_has_no_power_and_toughness() {
    cr!("707.8a", "707.9b", "208.3", "208.5");
    supported("Serah Farron // Crystallized Serah");
    let mut t = TestGame::new(2);
    t.battlefield(P0, "Mirror Gallery");
    // Serah Farron, a 2/2 legendary creature: the token's front face is 1/1.
    let serah = t.battlefield(P0, "Serah Farron // Crystallized Serah");
    t.battlefield(P0, "Isamaru, Hound of Konda");
    t.battlefield(P0, "Isamaru, Hound of Konda");
    let token = endless_evil_token(&mut t, serah, "Serah Farron");
    assert_eq!(t.pt(token), (1, 1));
    assert_eq!(copiable_pt(&t, token), (Some(1), Some(1)));
    // Luxior keeps it a creature once it has transformed into Crystallized Serah, a legendary
    // artifact: 0/0, and +2/+2 as a legendary creature.
    attach_new(&mut t, P0, "Luxior, Giada's Gift", token);
    t.advance_to(P0, Step::PrecombatMain);
    // At the beginning of combat both Serahs may transform: one does, before the other's
    // trigger resolves.
    t.advance_to(P0, Step::BeginningOfCombat);
    t.settle();
    assert_eq!(t.stack_len(), 2);
    for _ in 0..2 {
        let top = *t.g.stack.last().unwrap();
        let its = matches!(
            t.g.obj(top).stack.as_ref().map(|s| &s.kind),
            Some(StackKind::Triggered { source, .. }) if *source == token
        );
        t.answer_yes(P0, its);
        t.resolve();
    }
    let o = t.obj_now(token);
    assert_eq!(o.chars.name, "Crystallized Serah");
    assert!(o.is(CardType::Artifact) && o.is(CardType::Creature));
    assert_eq!(copiable_pt(&t, token), (None, None));
    assert_eq!(t.pt(token), (2, 2));
    // A copy of it has its back face up too, and is no creature; the front faces are 1/1.
    let copy = counterpart(&mut t, token, "Crystallized Serah");
    assert!(!t.obj_now(copy).is_creature());
    for id in [token, copy] {
        assert_eq!(copiable_pt(&t, id), (None, None));
        transform(&mut t, id);
        assert_eq!(t.obj_now(id).chars.name, "Serah Farron");
        assert_eq!(copiable_pt(&t, id), (Some(1), Some(1)));
        transform(&mut t, id);
        assert_eq!(copiable_pt(&t, id), (None, None));
    }
}

#[test]
fn a_one_one_copy_of_an_animated_land_is_one_one_only_as_the_creature_it_transforms_into() {
    cr!("707.8a", "707.9b", "208.3");
    supported("Westvale Abbey // Ormendahl, Profane Prince");
    let mut t = TestGame::new(2);
    let abbey = t.battlefield(P0, "Westvale Abbey // Ormendahl, Profane Prince");
    // "Enchanted land is a 2/2 blue Elemental creature with flying. It's still a land."
    attach_new(&mut t, P0, "Wind Zendikon", abbey);
    assert_eq!(t.pt(abbey), (2, 2));
    let token = endless_evil_token(&mut t, abbey, "Westvale Abbey");
    assert!(!t.obj_now(token).is_creature());
    assert_eq!(copiable_pt(&t, token), (None, None));
    // Ormendahl, a 9/7 creature.
    transform(&mut t, token);
    assert_eq!(t.obj_now(token).chars.name, "Ormendahl, Profane Prince");
    assert_eq!(t.pt(token), (1, 1));
    transform(&mut t, token);
    assert_eq!(copiable_pt(&t, token), (None, None));
}

#[test]
fn a_face_the_exceptions_make_a_creature_has_the_power_and_toughness_they_set() {
    cr!("707.8a", "707.9b", "707.3");
    ruling!(
        "Astral Dragon",
        "Except for power, toughness, types, and the flying ability, the token copies exactly what was printed on the original permanent and nothing else"
    );
    supported("Astral Dragon");
    supported("Treasure Map // Treasure Cove");
    let mut t = TestGame::new(2);
    let map = t.battlefield(P0, "Treasure Map // Treasure Cove");
    // "Create two tokens that are copies of target noncreature permanent, except they're 3/3
    // Dragon creatures in addition to their other types, and they have flying."
    t.answer_targets(P0, &[obj(map)]);
    t.enter(P0, "Astral Dragon");
    t.resolve_all();
    let named = t.named_on_battlefield("Treasure Map");
    let dragons: Vec<ObjectId> = named.into_iter().filter(|o| *o != map).collect();
    assert_eq!(dragons.len(), 2);
    let small = endless_evil_token(&mut t, dragons[0], "Treasure Map");
    for name in ["Treasure Map", "Treasure Cove"] {
        for (id, pt) in [(dragons[0], 3), (dragons[1], 3), (small, 1)] {
            let o = t.obj_now(id);
            assert_eq!(o.chars.name, name);
            assert!(o.is_creature() && o.chars.has_subtype("Dragon"), "{name}");
            assert!(o.has_keyword(KeywordKind::Flying), "{name}");
            assert_eq!(t.pt(id), (pt, pt), "{name}");
            assert_eq!(copiable_pt(&t, id), (Some(pt), Some(pt)), "{name}");
            transform(&mut t, id);
        }
    }
}

#[test]
fn a_one_one_copy_of_a_spacecraft_has_only_the_power_and_toughness_its_station_ability_gives() {
    cr!("707.9b", "208.3", "722.2b");
    supported("Wedgelight Rammer");
    let mut t = TestGame::new(2);
    // "9+ | Flying, first strike [3/4]": a creature only while it has nine charge counters,
    // which a copy doesn't have. The power and toughness are part of that ability.
    let rammer = t.battlefield(P0, "Wedgelight Rammer");
    t.g.add_counters(obj(rammer), counters::CHARGE, 9, None);
    t.g.recompute();
    assert_eq!(t.pt(rammer), (3, 4));
    let token = endless_evil_token(&mut t, rammer, "Wedgelight Rammer");
    assert!(!t.obj_now(token).is_creature());
    assert_eq!(copiable_pt(&t, token), (None, None));
    t.g.add_counters(obj(token), counters::CHARGE, 9, None);
    t.g.recompute();
    assert!(t.obj_now(token).is_creature());
    assert_eq!(t.pt(token), (3, 4));
}

#[test]
fn a_copy_of_a_noncreature_one_one_copy_has_no_power_and_toughness_to_copy() {
    cr!("707.3", "707.8a", "707.9b", "208.5", "704.5f");
    ruling!(
        "Mindlink Mech",
        "If a player crews Mindlink Mech with a nonlegendary permanent that is not normally a creature or Vehicle, the resulting permanent Mindlink Mech becomes is a 0/0 artifact creature and will usually be put into its owner's graveyard. This is because a copy effect can't set the power and toughness of a permanent if being a creature isn't part of that permanent's copiable characteristics."
    );
    supported("Mindlink Mech");
    supported("Treasure Map // Treasure Cove");
    let mut t = TestGame::new(2);
    let map = t.battlefield(P0, "Treasure Map // Treasure Cove");
    attach_new(&mut t, P0, "Ensoul Artifact", map);
    assert_eq!(t.pt(map), (5, 5));
    let token = endless_evil_token(&mut t, map, "Treasure Map");
    assert!(!t.obj_now(token).is_creature());
    // Made a 5/5 creature too, the token crews Mindlink Mech, which becomes a copy of it,
    // "except it's 4/3": of a Treasure Map, no creature, that has no power and toughness.
    attach_new(&mut t, P0, "Ensoul Artifact", token);
    assert_eq!(t.pt(token), (5, 5));
    let mech = t.battlefield(P0, "Mindlink Mech");
    t.g.objects[token.0 as usize].summoning_sick = false;
    t.answer_choose(P0, &[obj(token)]);
    t.answer_targets(P0, &[obj(token)]);
    let crew = activated_index(&t, mech, "Crew");
    t.activate(P0, mech, crew, &[]).expect("crew");
    t.resolve_all();
    assert!(t.obj_now(token).tapped);
    assert!(t.in_graveyard(P0, "Mindlink Mech"), "a 0/0 Treasure Map");
}

#[test]
fn echoing_assaults_copy_of_toralfs_hammer_has_no_power_and_toughness() {
    cr!("707.8a", "707.9b", "208.3", "506.3a");
    ruling!(
        "Echoing Assault",
        "any non-copy effects that have changed its types, color, or so on"
    );
    supported("Echoing Assault");
    supported("Toralf, God of Fury // Toralf's Hammer");
    let mut t = TestGame::new(2);
    t.battlefield(P0, "Mirror Gallery");
    t.battlefield(P0, "Echoing Assault");
    // Toralf's Hammer, a 5/5 creature with Ensoul Artifact, attacks.
    let hammer = back_face(&mut t, P0, "Toralf, God of Fury // Toralf's Hammer");
    attach_new(&mut t, P0, "Ensoul Artifact", hammer);
    assert_eq!(t.pt(hammer), (5, 5));
    t.answer_targets(P0, &[obj(hammer)]);
    t.answer(
        P0,
        DecisionKind::Attackers,
        Answer::Attackers(vec![(hammer, Entity::Player(P1))]),
    );
    t.advance_to(P0, Step::DeclareBlockers);
    let token = new_token(&t, &[], "Toralf's Hammer");
    // The token is no creature, so it isn't attacking.
    let o = t.obj_now(token);
    assert!(!o.is_creature() && o.tapped);
    assert_eq!((o.chars.power, o.chars.toughness), (None, None));
    assert_eq!(copiable_pt(&t, token), (None, None));
    let combat = t.g.combat.as_ref().unwrap();
    assert!(combat.attackers.iter().all(|a| a.id != token));
}

#[test]
fn a_one_one_copy_of_a_double_faced_vehicle_is_one_one_once_crewed() {
    cr!("707.8a", "707.9b", "208.3");
    supported("Waterlogged Hulk // Watertight Gondola");
    let mut t = TestGame::new(2);
    // Watertight Gondola is a Vehicle with a printed power and toughness, which the token's
    // copiable values have too, as the exception sets them.
    let gondola = back_face(&mut t, P0, "Waterlogged Hulk // Watertight Gondola");
    attach_new(&mut t, P0, "Ensoul Artifact", gondola);
    let token = endless_evil_token(&mut t, gondola, "Watertight Gondola");
    assert!(!t.obj_now(token).is_creature());
    assert_eq!(copiable_pt(&t, token), (Some(1), Some(1)));
    let bears = t.battlefield(P0, "Grizzly Bears");
    t.answer_choose(P0, &[obj(bears)]);
    let crew = activated_index(&t, token, "Crew");
    t.activate(P0, token, crew, &[]).expect("crew");
    t.resolve_all();
    assert_eq!(t.pt(token), (1, 1));
}
