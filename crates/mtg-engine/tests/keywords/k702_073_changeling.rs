//! CR 702.73 Changeling.

use crate::common_k702_011_017::assert_supported;
use crate::common_k702_052_066::{on_top, run_effect};
use crate::k702_001_010_common::grant;
use mtg_engine::ability::*;
use mtg_engine::decision::Decision;
use mtg_engine::eval::Ctx;
use mtg_engine::keywords::{Keyword, KeywordKind};
use mtg_engine::object::Zone;
use mtg_engine::testing::*;
use mtg_engine::*;
use smol_str::SmolStr;

/// Whether the object (followed across zones) matches "a [subtype]" as a filter would.
fn is_a(t: &TestGame, id: ObjectId, subtype: &str) -> bool {
    let id = t.g.current(id);
    t.g.matches(
        id,
        &Filter::Subtype(SmolStr::new(subtype)),
        &Ctx::new(None, P0),
    )
}

#[test]
fn a_changeling_is_every_creature_type() {
    cr!("702.73", "702.73a");
    ruling!(
        "Graveshifter",
        "A creature card with changeling is just as much a Kithkin, a Goblin, a Merfolk, and a Brushwagg as it is a Shapeshifter."
    );
    ruling!(
        "Masked Vandal",
        "A creature card with changeling is just as much an Elf, a Dwarf, a Sliver, a Goat, a Coward, and a Zombie as it is a Shapeshifter."
    );
    assert_supported("Woodland Changeling");
    let mut t = TestGame::new(2);
    let wc = t.battlefield(P0, "Woodland Changeling");
    for ty in [
        "Shapeshifter",
        "Elf",
        "Dwarf",
        "Sliver",
        "Goat",
        "Coward",
        "Zombie",
        "Time Lord",
        "Kithkin",
        "Goblin",
        "Merfolk",
        "Brushwagg",
    ] {
        assert!(t.obj_now(wc).chars.has_subtype(ty), "{ty}");
        assert!(is_a(&t, wc, ty), "{ty}");
    }
    // Not other kinds of subtypes.
    assert!(!is_a(&t, wc, "Forest"));
    assert!(!is_a(&t, wc, "Equipment"));
    // "Other Elf creatures you control get +1/+1."
    t.battlefield(P0, "Elvish Archdruid");
    assert_eq!(t.pt(wc), (3, 3));
}

#[test]
fn changeling_works_in_the_library() {
    cr!("702.73a");
    ruling!(
        "Masked Vandal",
        "Changeling is a characteristic-defining ability. It functions in all zones, not only while a card that has it is on the battlefield."
    );
    assert_supported("Goblin Matron");
    let mut t = TestGame::new(2);
    let wc = on_top(&mut t, P0, "Woodland Changeling");
    on_top(&mut t, P0, "Grizzly Bears");
    // "When this creature enters, you may search your library for a Goblin card ..."
    t.answer_yes(P0, true);
    t.answer_choose(P0, &[Entity::Object(wc)]);
    t.enter(P0, "Goblin Matron");
    t.resolve_all();
    let offered: Vec<Entity> = t
        .asked()
        .into_iter()
        .rev()
        .find_map(|(_, d)| match d {
            Decision::ChooseEntities {
                prompt, candidates, ..
            } if prompt.starts_with("Search") => Some(candidates),
            _ => None,
        })
        .unwrap_or_default();
    assert_eq!(offered, vec![Entity::Object(wc)]);
    assert!(t.in_hand(P0, "Woodland Changeling"));
}

#[test]
fn changeling_works_in_the_hand_even_on_a_kindred_card() {
    cr!("702.73a");
    ruling!(
        "Crib Swap",
        "Changeling applies in all zones, not just the battlefield."
    );
    assert_supported("Rustic Clachan");
    assert_supported("Crib Swap");
    let mut t = TestGame::new(2);
    // "As this land enters, you may reveal a Kithkin card from your hand. If you don't,
    // this land enters tapped."
    let swap = t.hand(P0, "Crib Swap");
    assert!(is_a(&t, swap, "Kithkin"));
    t.answer(
        P0,
        DecisionKind::OptionalCost,
        mtg_engine::decision::Answer::Bool(true),
    );
    t.answer_yes(P0, true);
    t.answer_choose(P0, &[Entity::Object(swap)]);
    let clachan = t.enter(P0, "Rustic Clachan");
    assert!(!t.obj_now(clachan).tapped);
}

#[test]
fn changeling_works_in_the_graveyard_and_outside_the_game() {
    cr!("702.73a");
    ruling!(
        "Yixlid Jailer",
        "If a card with changeling is in a graveyard, it still has all creature types."
    );
    let mut t = TestGame::new(2);
    let gy = t.graveyard(P0, "Woodland Changeling");
    assert!(is_a(&t, gy, "Merfolk"));
    let exiled = t.exile(P0, "Woodland Changeling");
    assert!(is_a(&t, exiled, "Giant"));
    let def = mtg_engine::card::card("Woodland Changeling");
    let outside = t.custom(P0, (*def).clone(), Zone::Outside(P0));
    t.g.recompute();
    assert!(t.obj_now(outside).chars.has_subtype("Wizard"));
}

#[test]
fn a_changeling_that_loses_all_abilities_is_still_every_creature_type() {
    cr!("702.73a", "613.1d");
    ruling!(
        "Graveshifter",
        "If an effect causes a creature with changeling to lose all abilities, it will remain all creature types, even though it will no longer have changeling."
    );
    let mut t = TestGame::new(2);
    let wc = t.battlefield(P0, "Woodland Changeling");
    run_effect(
        &mut t,
        None,
        P0,
        Effect::Modify {
            what: Sel::Target(0),
            mods: vec![Modification::RemoveAllAbilities],
            duration: Duration::EndOfTurn,
        },
        &[Entity::Object(wc)],
    );
    assert!(!t.obj_now(wc).chars.has_keyword(KeywordKind::Changeling));
    assert!(is_a(&t, wc, "Elf"));
    assert!(is_a(&t, wc, "Goblin"));
}

#[test]
fn an_effect_setting_its_creature_type_overwrites_changeling() {
    cr!("702.73a");
    ruling!(
        "Masked Vandal",
        "If an effect causes a creature with changeling to become a new creature type, it will be only that new creature type."
    );
    ruling!(
        "Graveshifter",
        "It will still have changeling; the effect making it all creature types will simply be overwritten."
    );
    let mut t = TestGame::new(2);
    let wc = t.battlefield(P0, "Woodland Changeling");
    run_effect(
        &mut t,
        None,
        P0,
        Effect::Modify {
            what: Sel::Target(0),
            mods: vec![Modification::SetTypes {
                types: vec![mtg_engine::types::CardType::Creature],
                subtypes: vec![SmolStr::new("Treefolk")],
            }],
            duration: Duration::EndOfTurn,
        },
        &[Entity::Object(wc)],
    );
    assert!(t.obj_now(wc).chars.has_keyword(KeywordKind::Changeling));
    assert!(is_a(&t, wc, "Treefolk"));
    assert!(!is_a(&t, wc, "Elf"));
}

#[test]
fn lignify_makes_a_changeling_only_a_treefolk() {
    cr!("702.73a");
    ruling!(
        "Lignify",
        "or that specify its creature types (such as changeling does)"
    );
    assert_supported("Lignify");
    let mut t = TestGame::new(2);
    let wc = t.battlefield(P1, "Woodland Changeling");
    t.lands(P0, "Forest", 2);
    let lignify = t.hand(P0, "Lignify");
    t.cast(P0, lignify).target(wc).go();
    t.resolve_all();
    assert!(is_a(&t, wc, "Treefolk"));
    assert!(!is_a(&t, wc, "Elf"));
    assert_eq!(t.pt(wc), (0, 4));
}

#[test]
fn a_creature_given_changeling_by_an_effect_is_not_every_creature_type() {
    // Changeling granted by an effect other than token creation, a copy effect or a
    // text-changing effect isn't a characteristic-defining ability (CR 604.3a(2)): it's
    // added in layer 6 (CR 613.1f), after creature types were set in layer 4 (CR 613.1d).
    cr!("604.3a", "613.1d", "613.1f");
    interp!("changeling-cda-only");
    let mut t = TestGame::new(2);
    let bears = t.battlefield(P0, "Grizzly Bears");
    t.battlefield(P0, "Goblin King");
    let arch = t.battlefield(P0, "Archpriest of Iona");
    assert_eq!(t.pt(bears), (2, 2));
    assert_eq!(
        t.pt(arch).0,
        1,
        "only the Archpriest (a Cleric) is in the party"
    );
    grant(&mut t, bears, Keyword::new(KeywordKind::Changeling));
    assert!(t.obj_now(bears).has_keyword(KeywordKind::Changeling));
    // Not a Goblin: no creature-type filter matches it and the Goblin lord doesn't pump it.
    assert!(!is_a(&t, bears, "Goblin"));
    assert!(!t.obj_now(bears).chars.has_subtype("Goblin"));
    assert!(is_a(&t, bears, "Bear"));
    assert_eq!(t.pt(bears), (2, 2));
    // Not a Rogue, Warrior or Wizard for the party (CR 700.8).
    assert_eq!(t.pt(arch).0, 1);
    // Unlike a printed changeling.
    let colossus = t.battlefield(P0, "Chameleon Colossus");
    assert!(is_a(&t, colossus, "Goblin"));
    assert_eq!(t.pt(colossus), (5, 5), "pumped by the Goblin King");
    assert_eq!(t.pt(arch).0, 2);
}

#[test]
fn a_changeling_card_that_loses_its_abilities_in_the_graveyard_keeps_every_type() {
    cr!("702.73a");
    ruling!(
        "Yixlid Jailer",
        "If a card with changeling is in a graveyard, it still has all creature types."
    );
    let mut t = TestGame::new(2);
    let gy = t.graveyard(P0, "Woodland Changeling");
    // As with Yixlid Jailer's "Cards in graveyards lose all abilities."
    run_effect(
        &mut t,
        None,
        P0,
        Effect::Modify {
            what: Sel::Target(0),
            mods: vec![Modification::RemoveAllAbilities],
            duration: Duration::EndOfTurn,
        },
        &[Entity::Object(gy)],
    );
    assert!(!t.obj_now(gy).chars.has_keyword(KeywordKind::Changeling));
    assert!(is_a(&t, gy, "Kithkin"));
}

#[test]
fn a_changeling_spell_is_a_spell_of_every_creature_type_for_mana_restrictions() {
    cr!("702.73a");
    assert_supported("Unclaimed Territory");
    // "Spend this mana only to cast a creature spell of the chosen type." (Elf): one green
    // from it and a Forest pay for Woodland Changeling ({1}{G}).
    let with_elf_mana = || {
        let mut t = TestGame::new(2);
        t.set_step(P0, mtg_engine::turn::Step::PrecombatMain);
        let i = mtg_engine::types::subtype_lists()
            .creature
            .iter()
            .position(|s| s == "Elf")
            .expect("creature type");
        t.answer(
            P0,
            DecisionKind::Option,
            mtg_engine::decision::Answer::Index(i),
        );
        let land = t.enter(P0, "Unclaimed Territory");
        let now = t.g.current(land);
        // Green.
        t.answer(
            P0,
            DecisionKind::Any,
            mtg_engine::decision::Answer::Index(4),
        );
        t.activate(P0, now, 1, &[]).unwrap();
        t.lands(P0, "Forest", 1);
        t
    };
    let mut t = with_elf_mana();
    let wc = t.hand(P0, "Woodland Changeling");
    assert!(t.cast(P0, wc).try_go().is_ok());
    assert!(t.g.player(P0).mana_pool.mana.is_empty());
    // A creature spell that isn't an Elf can't use the mana.
    let mut t = with_elf_mana();
    let bears = t.hand(P0, "Grizzly Bears");
    assert!(t.cast(P0, bears).try_go().is_err());
}

#[test]
fn changeling_acquired_through_token_creation_or_a_copy_effect_is_every_creature_type() {
    // CR 604.3a(2): changeling granted to a token by the effect creating it, or acquired
    // through a copy effect, is a characteristic-defining ability (unlike one granted by
    // any other effect), so the object is every creature type.
    cr!("604.3a", "702.73a");
    interp!("changeling-cda-only");
    assert_supported("Irregular Cohort");
    assert_supported("Clone");
    assert_supported("Omni-Changeling");
    assert_supported("Moritte of the Frost");
    let mut t = TestGame::new(2);
    t.battlefield(P0, "Goblin King");
    // "When this creature enters, create a 2/2 colorless Shapeshifter creature token with
    // changeling."
    t.enter(P0, "Irregular Cohort");
    t.resolve_all();
    let token =
        t.g.battlefield
            .iter()
            .copied()
            .find(|id| t.obj(*id).is_token())
            .expect("the Shapeshifter token");
    assert!(is_a(&t, token, "Goblin"));
    assert_eq!(t.pt(token), (3, 3), "pumped by the Goblin King");
    // A Clone copying a printed changeling copies its characteristic-defining ability.
    let wc = t.battlefield(P1, "Woodland Changeling");
    t.answer_yes(P0, true);
    t.answer_choose(P0, &[Entity::Object(wc)]);
    let clone = t.enter(P0, "Clone");
    assert_eq!(t.obj_now(clone).chars.name.as_str(), "Woodland Changeling");
    assert!(is_a(&t, clone, "Goblin"));
    assert_eq!(t.pt(clone), (3, 3), "pumped by the Goblin King");
    // "... except it has changeling" (Omni-Changeling) and "... and has changeling"
    // (Moritte of the Frost), copying a non-changeling creature.
    for name in ["Omni-Changeling", "Moritte of the Frost"] {
        let bears = t.battlefield(P0, "Grizzly Bears");
        assert!(!is_a(&t, bears, "Goblin"));
        t.answer_yes(P0, true);
        t.answer_choose(P0, &[Entity::Object(bears)]);
        let copy = t.enter(P0, name);
        assert_eq!(
            t.obj_now(copy).chars.name.as_str(),
            "Grizzly Bears",
            "{name}"
        );
        assert!(is_a(&t, copy, "Goblin"), "{name}");
        assert!(is_a(&t, copy, "Bear"), "{name}");
    }
}
