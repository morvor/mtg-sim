//! The Aetherspark (compiled; was hand-written): `GameRule::CantBeAttacked` with the
//! condition "as long as ~ is attached to a creature".

use mtg_engine::combat::{attack_options, attack_targets};
use mtg_engine::mana::ManaType;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::*;

#[test]
fn cant_be_attacked_while_attached_to_a_creature() {
    cr!("508.1b", "508.1c");
    let mut t = TestGame::new(2);
    let spark = t.battlefield(P1, "The Aetherspark");
    t.set_step(P0, Step::BeginningOfCombat);
    assert!(attack_targets(&t.g).contains(&Entity::Object(spark)));
    let bear = t.battlefield(P1, "Grizzly Bears");
    t.g.attach(spark, Entity::Object(bear));
    t.g.recompute();
    assert!(!attack_targets(&t.g).contains(&Entity::Object(spark)));
}

#[test]
fn gains_loyalty_from_the_equipped_creatures_combat_damage() {
    cr!("603.2", "510.3a");
    let mut t = TestGame::new(2);
    let spark = t.battlefield(P0, "The Aetherspark");
    let bear = t.battlefield(P0, "Grizzly Bears");
    t.g.attach(spark, Entity::Object(bear));
    t.g.recompute();
    let before = t.counters(spark, "loyalty");
    t.answer(
        P0,
        DecisionKind::Attackers,
        Answer::Attackers(vec![(bear, Entity::Player(P1))]),
    );
    t.advance_to(P0, Step::CombatDamage);
    t.settle();
    // The damage is dealt, and the ability that triggered on it is on the stack.
    assert_eq!(t.life(P1), 18);
    assert_eq!(t.stack_len(), 1);
    assert_eq!(t.counters(spark, "loyalty"), before);
    t.resolve_all();
    assert_eq!(t.counters(spark, "loyalty"), before + 2);
}

#[test]
fn can_be_attacked_again_once_unattached() {
    cr!("508.1b", "508.1c", "701.3d");
    let mut t = TestGame::new(2);
    let spark = t.battlefield(P1, "The Aetherspark");
    let bear = t.battlefield(P1, "Grizzly Bears");
    t.g.attach(spark, Entity::Object(bear));
    t.g.recompute();
    let giant = t.battlefield(P0, "Hill Giant");
    t.set_step(P0, Step::BeginningOfCombat);
    assert!(!attack_targets(&t.g).contains(&Entity::Object(spark)));
    let options = attack_options(&t.g);
    assert_eq!(options, vec![(giant, vec![Entity::Player(P1)])]);
    t.g.destroy(bear, None);
    t.settle();
    t.g.recompute();
    assert!(t.on_battlefield(spark));
    assert_eq!(t.obj_now(spark).attached_to, None);
    assert!(attack_targets(&t.g).contains(&Entity::Object(spark)));
    let loyalty = t.counters(spark, "loyalty");
    t.attack(&[(giant, Entity::Object(spark))], &[]);
    assert_eq!(t.counters(spark, "loyalty"), loyalty - 3);
    assert_eq!(t.life(P1), 20);
}

#[test]
fn plus_one_attaches_it_and_minus_ten_adds_ten_mana() {
    cr!("606.3", "606.4", "701.3a");
    let mut t = TestGame::new(2);
    let spark = t.battlefield(P0, "The Aetherspark");
    let bear = t.battlefield(P0, "Grizzly Bears");
    let before = t.counters(spark, "loyalty");
    t.activate(P0, spark, 0, &[Entity::Object(bear)]).unwrap();
    t.resolve_all();
    assert_eq!(t.obj_now(spark).attached_to, Some(Entity::Object(bear)));
    assert_eq!(t.counters(bear, "+1/+1"), 1);
    assert_eq!(t.counters(spark, "loyalty"), before + 1);
    // Its loyalty would now pay for −5, but it has had its one activation this turn.
    assert_eq!(t.counters(spark, "loyalty"), 5);
    assert!(t.activate(P0, spark, 1, &[]).is_err());
    // Next turn, with ten loyalty: ten mana of one color.
    t.advance_to(P1, Step::Upkeep);
    t.advance_to(P0, Step::PrecombatMain);
    let spark = t.g.current(spark);
    t.g.objects[spark.0 as usize]
        .counters
        .insert("loyalty".into(), 10);
    // Red: the options are the colors in the order W, U, B, R, G.
    t.answer(P0, DecisionKind::Option, Answer::Index(3));
    t.activate(P0, spark, 2, &[]).unwrap();
    t.resolve_all();
    assert_eq!(t.g.player(P0).mana_pool.total(), 10);
    assert_eq!(t.g.player(P0).mana_pool.count(ManaType::R), 10);
}

/// "Can't be attacked" restricts the declaration of attackers (508.1c). A creature put onto
/// the battlefield attacking isn't affected by such restrictions (508.4c), nor is one whose
/// attack is reselected (508.7b).
#[test]
fn a_creature_entering_attacking_or_reselected_may_attack_it_while_attached() {
    cr!("508.4", "508.4c", "508.7b");
    interp!("permanent-cant-be-attacked-at-declaration");
    ruling!(
        "Hero of Bladehold",
        "You choose which opponent or planeswalker an opponent controls that each token is attacking when it is put onto the battlefield."
    );
    ruling!(
        "Portal Mage",
        "Reselecting which player or planeswalker a creature is attacking ignores all requirements, restrictions, and costs associated with attacking."
    );
    // Hero of Bladehold: "Whenever this creature attacks, create two 1/1 white Soldier
    // creature tokens that are tapped and attacking."
    let mut t = TestGame::new(2);
    let spark = t.battlefield(P1, "The Aetherspark");
    let bear = t.battlefield(P1, "Grizzly Bears");
    t.g.attach(spark, Entity::Object(bear));
    let hero = t.battlefield(P0, "Hero of Bladehold");
    let loyalty = t.counters(spark, "loyalty");
    t.advance_to(P0, Step::BeginningOfCombat);
    // It can't be declared as attacking The Aetherspark (508.1c).
    let options = mtg_engine::combat::attack_options(&t.g);
    assert_eq!(options, vec![(hero, vec![Entity::Player(P1)])]);
    t.answer_choose(P0, &[Entity::Object(spark)]);
    t.answer_choose(P0, &[Entity::Player(P1)]);
    t.attack(&[(hero, Entity::Player(P1))], &[]);
    // One token (2/1 with battle cry, or 1/1, as its triggers are stacked) attacked each.
    let lost = loyalty - t.counters(spark, "loyalty");
    assert!((1..=2).contains(&lost), "{lost}: {}", t.dump_log());
    assert_eq!(t.life(P1), 20 - 3 - lost as i32, "{}", t.dump_log());

    // Portal Mage: "When this creature enters during the declare attackers step, you may
    // reselect which player or permanent target attacking creature is attacking."
    let mut t = TestGame::new(2);
    let spark = t.battlefield(P1, "The Aetherspark");
    let bear = t.battlefield(P1, "Grizzly Bears");
    t.g.attach(spark, Entity::Object(bear));
    let giant = t.battlefield(P0, "Hill Giant");
    t.advance_to(P0, Step::BeginningOfCombat);
    t.answer(
        P0,
        DecisionKind::Attackers,
        mtg_engine::decision::Answer::Attackers(vec![(giant, Entity::Player(P1))]),
    );
    t.advance_to_step(Step::DeclareAttackers);
    let options = mtg_engine::kw::reselect_attack::reselect_options(&t.g, giant);
    assert_eq!(options, vec![Entity::Object(spark)]);
    let loyalty = t.counters(spark, "loyalty");
    t.lands(P0, "Island", 3);
    let mage = t.hand(P0, "Portal Mage");
    t.answer_targets(P0, &[Entity::Object(giant)]);
    t.answer_choose(P0, &[Entity::Object(spark)]);
    t.cast(P0, mage).go();
    t.resolve_all();
    t.advance_to(P0, Step::EndOfCombat);
    assert_eq!(t.counters(spark, "loyalty"), loyalty - 3);
    assert_eq!(t.life(P1), 20);
}

/// The same of a restriction on how many creatures may attack a planeswalker, which has a
/// ruling: Tomik's stops a second creature only from being declared as attacking it.
#[test]
fn tomik_limits_only_the_declaration_of_attackers() {
    cr!("508.1c", "508.4c");
    interp!("permanent-cant-be-attacked-at-declaration");
    ruling!(
        "Tomik, Orzhov Lawmage",
        "An effect can still cause another creature to enter attacking a planeswalker you control that's already being attacked by a creature"
    );
    // Hero of Bladehold attacks Karn, and so do the two Soldiers it makes: 3 damage and 1 or
    // 2 from each token (as battle cry and the tokens are stacked).
    let mut t = TestGame::new(2);
    t.battlefield(P1, "Tomik, Orzhov Lawmage");
    let karn = t.battlefield(P1, "Karn Liberated");
    t.g.add_counters(Entity::Object(karn), "loyalty", 20, None);
    let hero = t.battlefield(P0, "Hero of Bladehold");
    let bear = t.battlefield(P0, "Grizzly Bears");
    let loyalty = t.counters(karn, "loyalty");
    t.advance_to(P0, Step::BeginningOfCombat);
    let at = |x| (x, Entity::Object(karn));
    let options = mtg_engine::combat::attack_options(&t.g);
    let legal = |a: &[_]| mtg_engine::combat::attack_declaration_legal(&t.g, &options, a);
    assert!(legal(&[at(hero)]));
    assert!(!legal(&[at(hero), at(bear)]));
    t.answer_choose(P0, &[Entity::Object(karn)]);
    t.answer_choose(P0, &[Entity::Object(karn)]);
    t.attack(&[at(hero)], &[]);
    let lost = loyalty - t.counters(karn, "loyalty");
    assert!((5..=7).contains(&lost), "{lost}: {}", t.dump_log());
    assert_eq!(t.life(P1), 20, "{}", t.dump_log());
}
