//! CR 702.76 Prowl.

use crate::common_k702_011_017::{assert_supported, attack_with};
use crate::common_k702_018_026::declare_blocks;
use crate::common_k702_027_037::can_cast;
use crate::common_k702_052_066::{destroy, run_effect};
use mtg_engine::ability::*;
use mtg_engine::keywords::KeywordKind;
use mtg_engine::object::CastMethod;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::*;

const PROWL: CastMethod = CastMethod::Keyword(KeywordKind::Prowl);

/// `attacker` (controlled by the active player) attacks P1 unblocked; stops in the
/// postcombat main phase.
fn hit(t: &mut TestGame, attacker: ObjectId) {
    attack_with(t, &[(attacker, Entity::Player(P1))]);
    declare_blocks(t, P1, &[]);
    let ap = t.g.turn.active;
    t.advance_to(ap, Step::PostcombatMain);
}

#[test]
fn prowl_is_available_after_a_rogue_you_control_dealt_combat_damage_to_a_player() {
    cr!("702.76", "702.76a");
    assert_supported("Morsel Theft");
    let mut t = TestGame::new(2);
    t.lands(P0, "Swamp", 2);
    let theft = t.hand(P0, "Morsel Theft");
    assert!(!can_cast(&mut t, P0, theft, PROWL));
    // Bane Alley Blackguard: a Human Rogue.
    let rogue = t.battlefield(P0, "Bane Alley Blackguard");
    hit(&mut t, rogue);
    assert_eq!(t.life(P1), 19);
    assert!(can_cast(&mut t, P0, theft, PROWL));
    let hand = t.hand_size(P0);
    t.cast(P0, theft).method(PROWL).target(P1).go();
    // Paid {1}{B} rather than {2}{B}{B}.
    assert_eq!(
        t.g.permanents()
            .filter(|o| o.tapped && o.chars.is_land())
            .count(),
        2
    );
    t.resolve_all();
    assert_eq!(t.life(P1), 16);
    assert_eq!(t.life(P0), 23);
    // "If ~'s prowl cost was paid, draw a card."
    assert_eq!(t.hand_size(P0), hand);
}

#[test]
fn a_spell_cast_for_its_mana_cost_doesnt_count_as_prowled() {
    cr!("702.76a");
    let mut t = TestGame::new(2);
    let rogue = t.battlefield(P0, "Bane Alley Blackguard");
    hit(&mut t, rogue);
    t.lands(P0, "Swamp", 4);
    let theft = t.hand(P0, "Morsel Theft");
    let hand = t.hand_size(P0);
    t.cast(P0, theft).target(P1).go();
    t.resolve_all();
    assert_eq!(t.life(P1), 16);
    assert_eq!(t.hand_size(P0), hand - 1);
}

#[test]
fn the_source_must_have_one_of_the_spells_creature_types() {
    cr!("702.76a");
    let mut t = TestGame::new(2);
    t.lands(P0, "Swamp", 2);
    let theft = t.hand(P0, "Morsel Theft");
    let bears = t.battlefield(P0, "Grizzly Bears");
    hit(&mut t, bears);
    assert_eq!(t.life(P1), 18);
    assert!(!can_cast(&mut t, P0, theft, PROWL));
}

#[test]
fn a_changeling_has_every_creature_type_for_prowl() {
    cr!("702.76a", "702.73a");
    let mut t = TestGame::new(2);
    t.lands(P0, "Swamp", 2);
    let theft = t.hand(P0, "Morsel Theft");
    let changeling = t.battlefield(P0, "Woodland Changeling");
    hit(&mut t, changeling);
    assert!(can_cast(&mut t, P0, theft, PROWL));
}

#[test]
fn the_source_must_have_been_under_your_control() {
    cr!("702.76a");
    let mut t = TestGame::new(2);
    let rogue = t.battlefield(P1, "Bane Alley Blackguard");
    t.set_step(P1, Step::PrecombatMain);
    attack_with(&mut t, &[(rogue, Entity::Player(P0))]);
    declare_blocks(&mut t, P0, &[]);
    t.advance_to(P1, Step::PostcombatMain);
    assert_eq!(t.life(P0), 19);
    // Thieves' Fortune: a Rogue instant with prowl. P0 can't prowl it; P1 can.
    assert_supported("Thieves' Fortune");
    let fortune = t.hand(P0, "Thieves' Fortune");
    t.lands(P0, "Island", 1);
    assert!(!can_cast(&mut t, P0, fortune, PROWL));
    t.lands(P1, "Island", 1);
    let theirs = t.hand(P1, "Thieves' Fortune");
    assert!(can_cast(&mut t, P1, theirs, PROWL));
}

#[test]
fn noncombat_damage_and_damage_to_creatures_dont_enable_prowl() {
    cr!("702.76a");
    let mut t = TestGame::new(2);
    t.lands(P0, "Swamp", 2);
    let theft = t.hand(P0, "Morsel Theft");
    let rogue = t.battlefield(P0, "Krovikan Scoundrel");
    run_effect(
        &mut t,
        None,
        P0,
        Effect::DealDamage {
            source: Sel::Target(0),
            amount: Value::c(2),
            to: Sel::Players(PlayerRef::Player(P1)),
        },
        &[Entity::Object(rogue)],
    );
    assert_eq!(t.life(P1), 18);
    assert!(!can_cast(&mut t, P0, theft, PROWL));
    // Blocked: combat damage to a creature only.
    let wall = t.battlefield(P1, "Wall of Wood");
    attack_with(&mut t, &[(rogue, Entity::Player(P1))]);
    declare_blocks(&mut t, P1, &[(wall, rogue)]);
    t.advance_to(P0, Step::PostcombatMain);
    assert!(!can_cast(&mut t, P0, theft, PROWL));
}

#[test]
fn what_counts_is_the_source_as_it_dealt_the_damage() {
    cr!("702.76a");
    let mut t = TestGame::new(2);
    t.lands(P0, "Swamp", 2);
    let theft = t.hand(P0, "Morsel Theft");
    let rogue = t.battlefield(P0, "Krovikan Scoundrel");
    hit(&mut t, rogue);
    // It stops being a Rogue, then leaves the battlefield: it was a Rogue then.
    run_effect(
        &mut t,
        None,
        P0,
        Effect::Modify {
            what: Sel::Target(0),
            mods: vec![Modification::RemoveAllCreatureTypes],
            duration: Duration::EndOfTurn,
        },
        &[Entity::Object(rogue)],
    );
    assert!(!t.obj_now(rogue).chars.has_subtype("Rogue"));
    assert!(can_cast(&mut t, P0, theft, PROWL));
    destroy(&mut t, rogue);
    t.resolve_all();
    assert!(can_cast(&mut t, P0, theft, PROWL));
    // Not next turn.
    t.advance_to(P1, Step::Upkeep);
    t.advance_to(P0, Step::PrecombatMain);
    assert!(!can_cast(&mut t, P0, theft, PROWL));
}

#[test]
fn a_prowled_creatures_enters_ability_sees_its_prowl_cost_paid() {
    cr!("702.76a");
    assert_supported("Latchkey Faerie");
    let mut t = TestGame::new(2);
    let rogue = t.battlefield(P0, "Krovikan Scoundrel");
    hit(&mut t, rogue);
    t.lands(P0, "Island", 3);
    let faerie = t.hand(P0, "Latchkey Faerie");
    let hand = t.hand_size(P0);
    t.cast(P0, faerie).method(PROWL).go();
    t.resolve_all();
    assert_eq!(t.named_on_battlefield("Latchkey Faerie").len(), 1);
    // "When this creature enters, if its prowl cost was paid, draw a card."
    assert_eq!(t.hand_size(P0), hand);
}

#[test]
fn prowl_works_only_from_a_zone_the_card_could_be_cast_from() {
    cr!("702.76a");
    let mut t = TestGame::new(2);
    let rogue = t.battlefield(P0, "Krovikan Scoundrel");
    hit(&mut t, rogue);
    t.lands(P0, "Swamp", 2);
    let in_gy = t.graveyard(P0, "Morsel Theft");
    assert!(!can_cast(&mut t, P0, in_gy, PROWL));
}

#[test]
fn spells_given_prowl_can_be_cast_for_that_prowl_cost() {
    cr!("702.76a");
    ruling!(
        "Hunting Velociraptor",
        "Prowl compares the creature types of the spell with the creature types of the creatures that dealt combat damage to players this turn."
    );
    assert_supported("Hunting Velociraptor");
    // "Dinosaur spells you cast have prowl {2}{R}."
    let mut t = TestGame::new(2);
    t.battlefield(P0, "Hunting Velociraptor");
    let rogue = t.battlefield(P0, "Krovikan Scoundrel");
    t.lands(P0, "Mountain", 3);
    let dreadmaw = t.hand(P0, "Colossal Dreadmaw");
    // A Rogue dealt combat damage: not a Dinosaur.
    hit(&mut t, rogue);
    assert!(!can_cast(&mut t, P0, dreadmaw, PROWL));
    // A Dinosaur does.
    let mut t = TestGame::new(2);
    let raptor = t.battlefield(P0, "Hunting Velociraptor");
    t.lands(P0, "Mountain", 3);
    let dreadmaw = t.hand(P0, "Colossal Dreadmaw");
    assert!(!can_cast(&mut t, P0, dreadmaw, PROWL));
    hit(&mut t, raptor);
    assert!(can_cast(&mut t, P0, dreadmaw, PROWL));
    t.cast(P0, dreadmaw).method(PROWL).go();
    t.resolve_all();
    assert_eq!(t.named_on_battlefield("Colossal Dreadmaw").len(), 1);
    assert_eq!(
        t.g.permanents()
            .filter(|o| o.tapped && o.chars.is_land())
            .count(),
        3
    );
    // A spell that isn't a Dinosaur doesn't have prowl.
    t.lands(P0, "Mountain", 3);
    let giant = t.hand(P0, "Hill Giant");
    assert!(!can_cast(&mut t, P0, giant, PROWL));
}

/// Puts `card` onto the battlefield under P0's control with the creature type `ty` chosen.
fn enter_naming(t: &mut TestGame, card: &str, ty: &str) {
    assert_supported(card);
    let types = &mtg_engine::types::subtype_lists().creature;
    let i = types.iter().position(|s| s == ty).unwrap();
    t.answer(P0, DecisionKind::Option, Answer::Index(i));
    t.enter(P0, card);
}

/// Muldrotha lets Earwig Squad, a Goblin Rogue, be cast from the graveyard. "Any of this spell's
/// creature types": Ashes of the Fallen ("Each creature card in your graveyard has the chosen
/// creature type in addition to its other types.") makes a Zombie of the card there, not of the
/// spell it is once it's on the stack; Arcane Adaptation ("The same is true for creature spells
/// you control and creature cards you own that aren't on the battlefield.") does.
#[test]
fn a_creature_type_the_card_has_only_in_the_graveyard_isnt_one_of_the_spells() {
    cr!("702.76a", "601.2a");
    ruling!(
        "Hunting Velociraptor",
        "Prowl compares the creature types of the spell with the creature types of the creatures that dealt combat damage to players this turn."
    );
    assert_supported("Earwig Squad");
    for (attacker, types, prowls) in [
        ("Bane Alley Blackguard", None, true),
        ("Walking Corpse", None, false),
        ("Walking Corpse", Some("Ashes of the Fallen"), false),
        ("Walking Corpse", Some("Arcane Adaptation"), true),
    ] {
        let mut t = TestGame::new(2);
        t.battlefield(P0, "Muldrotha, the Gravetide");
        if let Some(c) = types {
            enter_naming(&mut t, c, "Zombie");
        }
        let attacking = t.battlefield(P0, attacker);
        t.lands(P0, "Swamp", 5);
        let squad = t.graveyard(P0, "Earwig Squad");
        hit(&mut t, attacking);
        let what = format!("{attacker} dealt combat damage, with {types:?}");
        assert!(
            can_cast(&mut t, P0, squad, CastMethod::Normal),
            "{what}: for its mana cost"
        );
        assert_eq!(can_cast(&mut t, P0, squad, PROWL), prowls, "{what}");
        let spell = t.cast(P0, squad).method(PROWL).try_go();
        assert_eq!(spell.is_ok(), prowls, "{what}");
    }
}

/// Hunting Velociraptor: "Dinosaur spells you cast have prowl {2}{R}." Hill Giant, a Dinosaur
/// only while it's in the graveyard, isn't one.
#[test]
fn a_spell_is_given_prowl_for_the_types_it_has_on_the_stack() {
    cr!("702.76a", "601.2a");
    for (types, prowls) in [("Ashes of the Fallen", false), ("Arcane Adaptation", true)] {
        let mut t = TestGame::new(2);
        t.battlefield(P0, "Muldrotha, the Gravetide");
        t.battlefield(P0, "Hunting Velociraptor");
        enter_naming(&mut t, types, "Dinosaur");
        let attacking = t.battlefield(P0, "Hill Giant");
        t.lands(P0, "Mountain", 4);
        let giant = t.graveyard(P0, "Hill Giant");
        hit(&mut t, attacking);
        assert!(can_cast(&mut t, P0, giant, CastMethod::Normal), "{types}");
        assert_eq!(can_cast(&mut t, P0, giant, PROWL), prowls, "{types}");
        let spell = t.cast(P0, giant).method(PROWL).try_go();
        assert_eq!(spell.is_ok(), prowls, "{types}");
    }
}
