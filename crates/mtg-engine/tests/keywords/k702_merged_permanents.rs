//! Keyword abilities that find the object a permanent becomes as it leaves the battlefield find
//! each of the cards a merged one becomes, and do to each what they do to "it" or "this card"
//! (CR 731.3c): haunt, champion, persist, undying, craft and warp.

use crate::common_k702_140_152::{ability_uid, activate_uid, add_mana};
use mtg_engine::keywords::KeywordKind;
use mtg_engine::mana::ManaType;
use mtg_engine::object::{CastMethod, Zone};
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::*;

/// P0 casts Gemrazer (4/4; "Mutate {1}{G}{G}") for its mutate cost onto their `creature`, on top
/// of it or under it.
fn mutate_gemrazer(t: &mut TestGame, creature: ObjectId, on_top: bool) {
    let gemrazer = t.hand(P0, "Gemrazer");
    add_mana(t, P0, ManaType::G, 3);
    t.g.turn.priority = Some(P0);
    t.cast(P0, gemrazer)
        .method(CastMethod::Keyword(KeywordKind::Mutate))
        .target(creature)
        .go();
    t.answer(
        P0,
        DecisionKind::Option,
        Answer::Index(usize::from(!on_top)),
    );
    t.resolve_all();
    assert!(merge::is_merged(&t.g, creature), "{}", t.dump_log());
}

/// It's P0's main phase, and P0 controls `name` with Gemrazer merged with it.
fn merged(name: &str, on_top: bool) -> (TestGame, ObjectId) {
    let mut t = TestGame::new(2);
    t.set_step(P0, Step::PrecombatMain);
    let c = t.battlefield(P0, name);
    mutate_gemrazer(&mut t, c, on_top);
    (t, c)
}

/// P0 casts Murder ("Destroy target creature.") on `creature`; the abilities that trigger target
/// `then`.
fn murder(t: &mut TestGame, creature: ObjectId, then: &[Entity]) {
    let murder = t.hand(P0, "Murder");
    add_mana(t, P0, ManaType::B, 3);
    t.g.turn.priority = Some(P0);
    t.cast(P0, murder).target(creature).go();
    if !then.is_empty() {
        t.answer_targets(P0, then);
    }
    t.resolve_all();
}

/// P0 casts the creature card `name` with `n` mana; it champions `what`.
fn champion(t: &mut TestGame, name: &str, ty: ManaType, n: u32, what: ObjectId) {
    let c = t.hand(P0, name);
    add_mana(t, P0, ty, n);
    t.g.turn.priority = Some(P0);
    t.cast(P0, c).go();
    t.answer_choose(P0, &[Entity::Object(what)]);
    t.resolve();
    t.resolve();
    t.settle();
}

/// P0 activates the craft ability of `what` with these materials, and it resolves.
fn craft(t: &mut TestGame, what: ObjectId, materials: &[ObjectId]) {
    let uid = ability_uid(t, what, "Craft");
    let materials: Vec<Entity> = materials.iter().map(|o| Entity::Object(*o)).collect();
    t.answer_choose(P0, &materials);
    activate_uid(t, P0, what, uid).expect("craft");
    t.resolve_all();
}

/// The number of cards with each name in exile.
fn exiled(t: &TestGame, names: [&str; 2]) -> [usize; 2] {
    names.map(|n| t.g.find_in_zone(Zone::Exile, n).len())
}

#[test]
fn each_card_of_a_merged_creature_with_haunt_haunts() {
    cr!("702.55a", "702.55b", "702.55c", "731.3c");
    // Blind Hunter: "Haunt. When this creature enters or the creature it haunts dies, target
    // player loses 2 life and you gain 2 life."
    for on_top in [true, false] {
        let (mut t, hunter) = merged("Blind Hunter", on_top);
        let giant = t.battlefield(P1, "Hill Giant");
        murder(&mut t, hunter, &[giant.into()]);
        assert_eq!(exiled(&t, ["Blind Hunter", "Gemrazer"]), [1, 1]);
        // Blind Hunter's ability triggers in exile, once.
        murder(&mut t, giant, &[P1.into()]);
        assert_eq!((t.life(P0), t.life(P1)), (22, 18));
    }
}

#[test]
fn a_merged_creature_is_championed_once_and_returns_as_each_of_its_cards() {
    cr!("702.72a", "702.72c", "731.3c");
    for on_top in [true, false] {
        let (mut t, bears) = merged("Grizzly Bears", on_top);
        champion(&mut t, "Changeling Titan", ManaType::G, 5, bears);
        assert_eq!(exiled(&t, ["Grizzly Bears", "Gemrazer"]), [1, 1]);
        let titan = t.named_on_battlefield("Changeling Titan")[0];
        murder(&mut t, titan, &[]);
        assert_eq!(t.named_on_battlefield("Grizzly Bears").len(), 1);
        assert_eq!(t.named_on_battlefield("Gemrazer").len(), 1);
    }
    // Mistbind Clique: "Champion a Faerie. When a Faerie is championed with this creature, tap
    // all lands target player controls." The merged creature is a Faerie, and is one permanent.
    let (mut t, sprite) = merged("Spellstutter Sprite", false);
    champion(&mut t, "Mistbind Clique", ManaType::U, 4, sprite);
    assert_eq!(exiled(&t, ["Spellstutter Sprite", "Gemrazer"]), [1, 1]);
    assert_eq!(t.stack_len(), 1, "{}", t.dump_log());
}

#[test]
fn each_card_of_a_merged_creature_returns_with_persist_and_undying() {
    cr!("702.79a", "702.93a", "731.3c");
    for (name, counter) in [("Putrid Goblin", "-1/-1"), ("Butcher Ghoul", "+1/+1")] {
        for on_top in [true, false] {
            let (mut t, c) = merged(name, on_top);
            murder(&mut t, c, &[]);
            for card in [name, "Gemrazer"] {
                let back = t.named_on_battlefield(card);
                assert_eq!(back.len(), 1, "{card}");
                assert_eq!(t.obj(back[0]).counter(counter), 1, "{card}");
            }
        }
    }
}

#[test]
fn each_card_of_a_merged_permanent_exiled_as_a_material_was_used_to_craft_it() {
    cr!("702.167c", "731.3c");
    ruling!(
        "Saheeli's Lattice // Mastercraft Raptor",
        "This refers to the cards exiled as part of the cost of the craft ability of the front face."
    );
    // Saheeli's Lattice: "Craft with one or more Dinosaurs {4}{R}." Mastercraft Raptor's power is
    // equal to the total power of the exiled cards used to craft it: Colossal Dreadmaw's 6 and
    // Gemrazer's 4.
    let (mut t, dreadmaw) = merged("Colossal Dreadmaw", false);
    let lattice = t.battlefield(P0, "Saheeli's Lattice");
    t.lands(P0, "Mountain", 5);
    craft(&mut t, lattice, &[dreadmaw]);
    assert_eq!(exiled(&t, ["Colossal Dreadmaw", "Gemrazer"]), [1, 1]);
    let raptor = t.named_on_battlefield("Mastercraft Raptor")[0];
    assert_eq!(t.pt(raptor), (10, 4));
}

#[test]
fn a_merged_permanent_is_crafted_whichever_of_its_cards_is_on_top() {
    cr!("702.167a", "712.11a", "731.3c");
    // Tetzin, Gnome Champion, an artifact creature: "Craft with six artifacts {4}." Gemrazer isn't
    // a double-faced card, so it stays in exile.
    for on_top in [true, false] {
        let (mut t, tetzin) = merged("Tetzin, Gnome Champion", on_top);
        let six: Vec<ObjectId> = (0..6).map(|_| t.battlefield(P0, "Ornithopter")).collect();
        t.lands(P0, "Mountain", 4);
        craft(&mut t, tetzin, &six);
        let colossus = t.named_on_battlefield("The Golden-Gear Colossus");
        assert_eq!(colossus.len(), 1, "{}", t.dump_log());
        assert_eq!(exiled(&t, ["Ornithopter", "Gemrazer"]), [6, 1]);
    }
}

#[test]
fn the_other_card_of_a_crafted_merged_permanent_was_exiled_to_pay_the_cost_too() {
    cr!("702.167a", "702.167c", "731.3c");
    // Saheeli's Lattice as a creature (Ensoul Artifact), merged with Gemrazer: "Exile this
    // permanent" is part of the activation cost, so Mastercraft Raptor's power is Ranging
    // Raptors' 2 and Gemrazer's 4.
    for on_top in [true, false] {
        let mut t = TestGame::new(2);
        t.set_step(P0, Step::PrecombatMain);
        let lattice = t.battlefield(P0, "Saheeli's Lattice");
        let ensoul = t.hand(P0, "Ensoul Artifact");
        add_mana(&mut t, P0, ManaType::U, 2);
        t.g.turn.priority = Some(P0);
        t.cast(P0, ensoul).target(lattice).go();
        t.resolve_all();
        mutate_gemrazer(&mut t, lattice, on_top);
        let raptors = t.graveyard(P0, "Ranging Raptors");
        t.lands(P0, "Mountain", 5);
        craft(&mut t, lattice, &[raptors]);
        assert_eq!(exiled(&t, ["Ranging Raptors", "Gemrazer"]), [1, 1]);
        let raptor = t.named_on_battlefield("Mastercraft Raptor")[0];
        assert_eq!(t.pt(raptor), (6, 4));
    }
}

#[test]
fn each_card_of_a_merged_creature_exiled_by_warp_may_be_cast_later() {
    cr!("702.185a", "702.185b", "731.3c");
    // Starbreach Whale: "Warp {1}{U}."
    for on_top in [true, false] {
        let mut t = TestGame::new(2);
        t.set_step(P0, Step::PrecombatMain);
        let whale = t.hand(P0, "Starbreach Whale");
        add_mana(&mut t, P0, ManaType::U, 2);
        t.g.turn.priority = Some(P0);
        t.cast(P0, whale)
            .method(CastMethod::Keyword(KeywordKind::Warp))
            .go();
        t.resolve_all();
        let whale = t.named_on_battlefield("Starbreach Whale")[0];
        mutate_gemrazer(&mut t, whale, on_top);
        t.advance_to(P0, Step::End);
        t.resolve_all();
        assert_eq!(exiled(&t, ["Starbreach Whale", "Gemrazer"]), [1, 1]);
        let try_cast = |t: &mut TestGame, name: &str, ty| {
            let c = t.g.find_in_zone(Zone::Exile, name)[0];
            add_mana(t, P0, ty, 5);
            t.g.turn.priority = Some(P0);
            let cast = t.cast(P0, c).try_go().is_ok();
            t.resolve_all();
            cast
        };
        // On a later turn.
        t.advance_to(P0, Step::PrecombatMain);
        assert!(try_cast(&mut t, "Starbreach Whale", ManaType::U));
        assert!(try_cast(&mut t, "Gemrazer", ManaType::G));
        assert_eq!(t.named_on_battlefield("Starbreach Whale").len(), 1);
        assert_eq!(t.named_on_battlefield("Gemrazer").len(), 1);
    }
}
