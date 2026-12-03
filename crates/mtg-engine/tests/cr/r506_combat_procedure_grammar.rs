//! Combat procedures and the rules around them (CR 506–511) compiled from neutral
//! wordings (custom cards, not the cards the wordings come from): the grammar of
//! `oracle/patterns/combat_procedures.rs` with other subjects, qualities, costs and
//! instructions than the printed cards use. Each checks the compiled ability and, where
//! cheap, its behaviour in a game.

use super::r600_common::compile_def;
use mtg_engine::ability::*;
use mtg_engine::object::Zone;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::*;

/// The compiled definition of a custom card with `text`, none of it unsupported.
fn compiled(name: &str, type_line: &str, text: &str) -> mtg_engine::card::CardDef {
    let def = compile_def(name, type_line, "{1}", text);
    assert!(
        !def.faces[0]
            .chars
            .abilities
            .iter()
            .any(|a| matches!(a.kind, AbilityKind::Unsupported(_))),
        "{text}: {:?}",
        def.faces[0].chars.abilities
    );
    def
}

/// The compiled definition of a custom card with `text`, which the compiler doesn't
/// understand.
fn not_compiled(name: &str, type_line: &str, text: &str) -> bool {
    let def = compile_def(name, type_line, "{1}", text);
    def.faces[0]
        .chars
        .abilities
        .iter()
        .any(|a| matches!(a.kind, AbilityKind::Unsupported(_)))
}

#[test]
fn equipped_creature_cant_be_blocked_unless_attacking_its_owner() {
    cr!("509.1b", "506.2");
    let def = compiled(
        "Homing Saddle",
        "Artifact — Equipment",
        "Equipped creature gets +1/+0 and can't be blocked unless it's attacking its owner.\nEquip {1}",
    );
    let statics: Vec<&StaticAbility> = def.faces[0]
        .chars
        .abilities
        .iter()
        .filter_map(|a| match &a.kind {
            AbilityKind::Static(s) => Some(s),
            _ => None,
        })
        .collect();
    // The bonus is unconditional; only the restriction has the condition.
    assert!(statics.iter().any(|s| s.condition.is_none()
        && matches!(s.effect, StaticEffect::Continuous { .. })));
    assert!(statics.iter().any(|s| matches!(
        &s.condition,
        Some(Condition::Not(c)) if matches!(c.as_ref(),
            Condition::SelMatches(Sel::AttachedTo, Filter::AttackingOwner { permanents: false }))
    ) && matches!(s.effect, StaticEffect::Restriction(Restriction::CantBeBlocked(_)))));
}

#[test]
fn source_and_another_creature_attacking_different_players() {
    cr!("508.3");
    let def = compiled(
        "Split Courier",
        "Creature — Human",
        "Whenever this creature and another creature attack different players, you gain 1 life.",
    );
    assert!(def.faces[0].chars.abilities.iter().any(|a| matches!(&a.kind,
        AbilityKind::Triggered(t) if matches!(t.trigger, TriggerCond::AttackDifferentPlayers { .. }))));
}

#[test]
fn this_turn_and_next_turn_one_restriction() {
    cr!("611.2a", "508.1c");
    let def = compiled(
        "Brief Truce",
        "Instant",
        "This turn and next turn, players can't be the targets of spells or activated abilities.",
    );
    let AbilityKind::Spell(s) = &def.faces[0].chars.abilities[0].kind else {
        panic!("not a spell");
    };
    assert!(matches!(
        &s.body.effect,
        Effect::AddRestriction {
            restriction: Restriction::PlayerCantBeTargeted {
                by: TargetRestriction::SpellsOrActivatedAbilities,
                ..
            },
            duration: Duration::ThisTurnAndNextTurn,
        }
    ));
    let mut t = TestGame::new(2);
    let c = t.custom(P0, def, Zone::Hand(P0));
    t.lands(P0, "Plains", 1);
    t.cast(P0, c).go();
    t.resolve();
    // Players can't be targeted (with no other target, the spell can't be cast)...
    t.lands(P0, "Mountain", 2);
    let b1 = t.hand(P0, "Lightning Bolt");
    assert!(t.cast(P0, b1).target(P1).try_go().is_err());
    // ... but permanents can.
    let bears = t.battlefield(P1, "Grizzly Bears");
    t.cast(P0, b1).target(bears).go();
    t.resolve();
    assert!(!t.on_battlefield(bears));
}

#[test]
fn destroy_except_creatures_that_couldnt_attack_with_another_group() {
    cr!("508.1a");
    let def = compiled(
        "Idle Hands",
        "Enchantment",
        "At the beginning of your end step, destroy all creatures that didn't attack this turn, except for creatures that couldn't attack.",
    );
    let AbilityKind::Triggered(tr) = &def.faces[0].chars.abilities[0].kind else {
        panic!("not a triggered ability");
    };
    assert!(format!("{:?}", tr.body.effect).contains("CouldAttackThisTurn"));
}

#[test]
fn objects_tapped_to_pay_for_its_abilities_of_another_type() {
    cr!("602.2b");
    let def = compiled(
        "Drill Sergeant",
        "Creature — Human",
        "Tap an untapped Soldier you control: This creature gets +1/+1 until end of turn.\nWhen this creature dies, destroy all Soldiers tapped this turn to pay for its abilities.",
    );
    assert!(format!("{:?}", def.faces[0].chars.abilities)
        .contains("TappedToPayForAbilitiesOf(This)"));
}

#[test]
fn three_way_payment_with_other_costs_and_instructions() {
    cr!("118.12", "608.2c");
    let def = compiled(
        "Toll of Frost",
        "Instant",
        "Choose two target creatures. For each of those creatures, its controller may pay {1} or {3}. If that player doesn't, tap that creature. If that player pays only {1}, that creature gets -1/-0 until end of turn.",
    );
    let AbilityKind::Spell(s) = &def.faces[0].chars.abilities[0].kind else {
        panic!("not a spell");
    };
    assert!(matches!(&s.body.effect, Effect::ForEach { effect, .. }
        if matches!(effect.as_ref(), Effect::PayOptional { otherwise, .. }
            if matches!(otherwise.as_ref(), Effect::PayOptional { otherwise: x, .. }
                if matches!(x.as_ref(), Effect::Tap { .. })))));
}

#[test]
fn cant_attack_a_player_unless_they_cast_a_spell_last_turn() {
    cr!("508.1c");
    let def = compiled(
        "Quiet Grove",
        "Enchantment",
        "Creatures can't attack a player unless that player cast a spell during their last turn.",
    );
    assert!(format!("{:?}", def.faces[0].chars.abilities).contains("CastSpell"));
    // A land played doesn't count with this wording.
    let mut t = TestGame::new(2);
    t.custom(P0, def, Zone::Battlefield);
    let b = t.battlefield(P1, "Grizzly Bears");
    t.set_step(P1, Step::End);
    t.advance_to(P0, Step::PrecombatMain);
    let land = t.hand(P0, "Forest");
    t.play_land(P0, land).unwrap();
    t.advance_to(P1, Step::BeginningOfCombat);
    t.attack(&[(b, Entity::Player(P0))], &[]);
    assert_eq!(t.life(P0), 20);
}

#[test]
fn wordings_the_engine_doesnt_implement_stay_unsupported() {
    cr!("508.1c");
    // Another subject or other actions than the grammar knows.
    assert!(not_compiled(
        "Odd Grove",
        "Enchantment",
        "Creatures can't attack a player unless that player drew a card during their last turn.",
    ));
    assert!(not_compiled(
        "Odd Courier",
        "Creature — Human",
        "Whenever this creature and another Human attack different players, draw a card.",
    ));
}
