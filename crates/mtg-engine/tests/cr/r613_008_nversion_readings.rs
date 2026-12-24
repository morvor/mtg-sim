//! The layer-system readings the clean-room reference implementation (`crates/mtg-layers-ref`)
//! flags as debatable (its README readings 2, 5 and 11), on boards of real cards, as the
//! differential harness (`mtg-tools layers-diff`, work item nversion-layers-2) compared them.

use crate::r105_util::card_from_text;
use crate::r613_audit_common::*;
use mtg_engine::object::*;
use mtg_engine::testing::*;
use mtg_engine::types::*;
use mtg_engine::*;

fn attach(t: &mut TestGame, aura: ObjectId, to: ObjectId) {
    t.g.attach(aura, Entity::Object(to));
    t.g.recompute();
}

fn saproling(t: &mut TestGame, p: PlayerId) -> ObjectId {
    let def = mtg_engine::card::CardDb::global()
        .token("Saproling")
        .expect("Saproling token");
    let id = t.place_def(p, def, Zone::Battlefield);
    t.g.objects[id.0 as usize].kind = ObjKind::Token;
    t.g.recompute();
    id
}

#[test]
fn a_dependency_loop_waits_for_what_its_oldest_member_depends_on() {
    // Life and Limb and Blood Moon depend on each other (Tropical Island is a nonbasic
    // Forest; the opponent's Saproling becomes a nonbasic land), and Life and Limb, the older,
    // depends on Prismatic Omen, which makes Gavony Township a Forest. The loop waits for the
    // Omen, then applies in timestamp order: Omen, Life and Limb, Blood Moon.
    cr!("613.8a", "613.8b", "613.8c", "305.7");
    interp!("dependency-loop-starts-with-its-oldest-member");
    // Blood Moon, last in the loop's timestamp order, takes the other land types away.
    ruling!(
        "Blood Moon",
        "Nonbasic lands will lose any other land types and abilities they had."
    );
    let mut t = TestGame::new(2);
    t.battlefield(P0, "Life and Limb");
    t.battlefield(P0, "Blood Moon");
    t.battlefield(P0, "Prismatic Omen");
    let trop = t.battlefield(P0, "Tropical Island");
    let township = t.battlefield(P0, "Gavony Township");
    let sap = saproling(&mut t, P1);
    t.g.recompute();
    for id in [township, trop] {
        // Life and Limb applied (it's a creature), then Blood Moon set its land types.
        assert!(is_type(&t, id, CardType::Creature));
        assert!(has_subtype(&t, id, "Saproling"));
        assert!(has_subtype(&t, id, "Mountain"));
        for basic in ["Plains", "Island", "Swamp", "Forest"] {
            assert!(!has_subtype(&t, id, basic), "{basic}");
        }
        assert_eq!(t.pt(id), (1, 1));
    }
    // The Saproling became a Forest land (Life and Limb), then a Mountain (Blood Moon).
    assert!(is_type(&t, sap, CardType::Land));
    assert!(has_subtype(&t, sap, "Mountain") && !has_subtype(&t, sap, "Forest"));
}

/// The choice of creature type `ty` as a permanent of P0's enters.
fn choose_creature_type(t: &mut TestGame, ty: &str) {
    let i = mtg_engine::types::subtype_lists()
        .creature
        .iter()
        .position(|c| c == ty)
        .expect("a creature type");
    t.answer(P0, DecisionKind::Option, Answer::Index(i));
}

#[test]
fn an_older_member_of_a_dependency_loop_doesnt_wait_for_what_a_younger_one_depends_on() {
    // Conspiracy naming Saproling and Life and Limb depend on each other (Life and Limb makes
    // Stomping Ground a creature; Conspiracy makes the Kobolds Saprolings), and Life and Limb
    // also depends on Blood Moon (Stomping Ground stops being a Forest). Conspiracy, the
    // oldest, depends on nothing outside the loop, so it applies first; then Life and Limb,
    // then Blood Moon.
    cr!("613.8a", "613.8b", "613.8c", "305.7");
    interp!("dependency-loop-starts-with-its-oldest-member");
    ruling!(
        "Blood Moon",
        "Nonbasic lands will lose any other land types and abilities they had."
    );
    let mut t = TestGame::new(2);
    choose_creature_type(&mut t, "Saproling");
    t.enter(P0, "Conspiracy");
    t.battlefield(P0, "Life and Limb");
    t.battlefield(P0, "Blood Moon");
    let ground = t.battlefield(P0, "Stomping Ground");
    let kobolds = t.battlefield(P0, "Crimson Kobolds");
    t.g.recompute();
    for id in [ground, kobolds] {
        assert!(is_type(&t, id, CardType::Creature) && is_type(&t, id, CardType::Land));
        assert!(has_subtype(&t, id, "Saproling") && has_subtype(&t, id, "Mountain"));
        assert!(!has_subtype(&t, id, "Forest"));
        assert_eq!(t.pt(id), (1, 1));
    }
}

#[test]
fn maskwood_nexus_life_and_limb_and_a_newer_yavimaya() {
    // Life and Limb depends on Maskwood Nexus (your creatures are every creature type) and on
    // Yavimaya, Cradle of Growth ("Each land is a Forest in addition to its other land
    // types."). With a basic Forest, which it makes a creature, the Nexus depends on it too;
    // but the Nexus, the older of that loop, depends on nothing else, so it applies first
    // either way. Then Life and Limb makes the Bears, by now a Saproling, a land, so Yavimaya
    // depends on it in turn: a loop in which Life and Limb is the older. Nexus, Life and Limb,
    // Yavimaya: the Plains is a Forest only once Life and Limb has applied, so it's no
    // creature, whether or not a basic Forest is there.
    cr!("613.8a", "613.8b", "613.8c");
    interp!("dependency-loop-starts-with-its-oldest-member");
    ruling!(
        "Life and Limb",
        "Each Forest and Saproling will have the card types creature and land, and the subtypes Forest and Saproling."
    );
    for basic_forest in [false, true] {
        let mut t = TestGame::new(2);
        t.battlefield(P0, "Maskwood Nexus");
        t.battlefield(P0, "Life and Limb");
        t.battlefield(P0, "Yavimaya, Cradle of Growth");
        let bears = t.battlefield(P0, "Grizzly Bears");
        let plains = t.battlefield(P0, "Plains");
        let forest = basic_forest.then(|| t.battlefield(P0, "Forest"));
        t.g.recompute();
        assert!(!is_type(&t, plains, CardType::Creature), "{basic_forest}");
        assert!(has_subtype(&t, plains, "Plains") && has_subtype(&t, plains, "Forest"));
        assert!(has_subtype(&t, bears, "Goblin"));
        // (The ruling is about those that are one as Life and Limb applies.)
        for id in [Some(bears), forest].into_iter().flatten() {
            assert!(is_type(&t, id, CardType::Creature) && is_type(&t, id, CardType::Land));
            assert!(has_subtype(&t, id, "Forest") && has_subtype(&t, id, "Saproling"));
            assert_eq!(t.pt(id), (1, 1));
        }
    }
}

#[test]
fn a_dependent_effect_waits_but_doesnt_jump_ahead_of_an_earlier_independent_one() {
    // Life and Limb (latest) depends on Prismatic Omen (the Omen makes the Plains a Forest);
    // Lignify, between them, depends on neither. Omen, then Lignify (earliest effect free to
    // apply), then Life and Limb: the Arbor is a Treefolk Saproling.
    cr!("613.7", "613.8b", "613.8c");
    interp!("dependent-effect-waits-without-jumping-ahead");
    // Life and Limb's creature type, from an effect with a later timestamp than Lignify's.
    ruling!(
        "Lignify",
        "Lignify overwrites previous effects that changed the enchanted creature's creature types. Any such effects that apply after Lignify enters will work normally."
    );
    let mut t = TestGame::new(2);
    let arbor = t.battlefield(P0, "Dryad Arbor");
    t.battlefield(P0, "Prismatic Omen");
    let lignify = t.battlefield(P1, "Lignify");
    attach(&mut t, lignify, arbor);
    let plains = t.battlefield(P0, "Plains");
    t.battlefield(P0, "Life and Limb");
    t.g.recompute();
    assert!(has_subtype(&t, arbor, "Treefolk"));
    assert!(has_subtype(&t, arbor, "Saproling"));
    assert!(!has_subtype(&t, arbor, "Dryad"));
    // Life and Limb's P/T (7b) is later than Lignify's.
    assert_eq!(t.pt(arbor), (1, 1));
    // The Plains became a Forest before Life and Limb applied.
    assert!(is_type(&t, plains, CardType::Creature));
}

#[test]
fn an_effect_that_started_applying_continues_after_its_condition_stops_holding() {
    // The custom creature's flying (layer 6) applies while the Wurm's power is 6; Diminish
    // makes the Wurm 1/1 in layer 7b; the +1/+1 (7c) still applies.
    cr!("613.6", "613.4b", "613.4c");
    interp!("started-effect-continues-after-its-condition-stops");
    let mut t = TestGame::new(2);
    let wurm = t.battlefield(P0, "Craw Wurm");
    let def = card_from_text(
        "Conditional Aerialist",
        "{1}{U}",
        "Creature — Bird",
        Some((2, 2)),
        "As long as you control a creature with power 4 or greater, this creature gets +1/+1 and has flying.",
    );
    let bird = t.custom(P0, def, Zone::Battlefield);
    t.g.recompute();
    assert_eq!(t.pt(bird), (3, 3));
    cast_resolve(&mut t, P1, "Diminish", &[Entity::Object(wurm)]);
    t.g.recompute();
    assert_eq!(t.pt(wurm), (1, 1));
    assert!(has_kw(&t, bird, mtg_engine::keywords::KeywordKind::Flying));
    assert_eq!(t.pt(bird), (3, 3));
}

#[test]
fn a_god_that_stopped_being_a_creature_is_no_god_once_opalescence_animates_it() {
    // Heliod's own ability removes its creature card type (devotion 3) and the God type with
    // it; Opalescence, later, makes it a creature again, but the God type stays removed.
    cr!("205.1a", "613.1d", "613.7");
    interp!("subtypes-removed-with-a-card-type-stay-removed-once-it-returns");
    ruling!(
        "Heliod, God of the Sun",
        "If a God stops being a creature, it loses the type creature and the creature type God."
    );
    let mut t = TestGame::new(2);
    let heliod = t.battlefield(P0, "Heliod, God of the Sun");
    t.battlefield(P0, "Opalescence");
    t.g.recompute();
    assert!(is_type(&t, heliod, CardType::Creature));
    assert!(!has_subtype(&t, heliod, "God"));
    assert_eq!(t.pt(heliod), (4, 4));
}

#[test]
fn every_creature_type_given_to_a_noncreature_counts_once_it_becomes_a_creature() {
    // Amorphous Axe's "is every creature type" applies to a Heliod that isn't a creature;
    // Opalescence, later in layer 4, makes Heliod a creature. A static ability's subtypes
    // are checked against the object's card types at the end of layer 4 (CR 205.3d applied
    // continuously), so Heliod is every creature type, whether the Axe's effect, the older
    // one, applies first or it depends on Opalescence and waits for it (CR 613.8a-b). The
    // clean-room reference doesn't give a subtype to an object that lacks the card type as the
    // effect applies.
    cr!("205.3d", "613.1d");
    interp!("subtype-gained-only-if-it-corresponds-as-the-effect-begins");
    let mut t = TestGame::new(2);
    let heliod = t.battlefield(P0, "Heliod, God of the Sun");
    let axe = t.battlefield(P0, "Amorphous Axe");
    // Attached while Heliod's devotion made it a creature: the Axe's timestamp is earlier
    // than Opalescence's (a state equipping can't reach now that Heliod's devotion is 3).
    t.g.objects[axe.0 as usize].attached_to = Some(Entity::Object(heliod));
    t.battlefield(P0, "Opalescence");
    t.g.recompute();
    assert!(is_type(&t, heliod, CardType::Creature));
    assert!(t.obj_now(heliod).chars.all_creature_types);
}
