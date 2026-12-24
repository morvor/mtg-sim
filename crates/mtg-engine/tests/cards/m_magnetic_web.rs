//! Magnetic Web (both requirements compiled; its block requirement was hand-written, now
//! `src/oracle/patterns/restrictions_combat.rs`).

use mtg_engine::combat::{attack_declaration_legal, attack_options};
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::*;

fn magnet(t: &mut TestGame, id: ObjectId) {
    t.g.objects[id.0 as usize]
        .counters
        .insert("magnet".into(), 1);
}

/// Whether these creatures attacking P1, and no others, is a legal declaration.
fn legal(t: &TestGame, attackers: &[ObjectId]) -> bool {
    let decl: Vec<_> = attackers.iter().map(|a| (*a, Entity::Player(P1))).collect();
    attack_declaration_legal(&t.g, &attack_options(&t.g), &decl)
}

#[test]
fn one_magnetized_attacker_alone_is_illegal() {
    cr!("508.1d");
    interp!(
        "conditional-attack-requirements-in-force",
        "default-combat-declarations"
    );
    let mut t = TestGame::new(2);
    t.battlefield(P1, "Magnetic Web");
    let a = t.battlefield(P0, "Grizzly Bears");
    let b = t.battlefield(P0, "Grizzly Bears");
    magnet(&mut t, a);
    magnet(&mut t, b);
    t.set_step(P0, Step::BeginningOfCombat);
    // Attacking with only one of them doesn't obey the other's requirement; attacking with
    // both does, and with no attacker there is no requirement to obey.
    assert!(!legal(&t, &[a]) && !legal(&t, &[b]));
    assert!(legal(&t, &[a, b]) && legal(&t, &[]));
    // The engine declares a legal attack instead (here, none).
    t.attack(&[(a, Entity::Player(P1))], &[]);
    assert_eq!(t.life(P1), 20);
    assert!(!t.obj_now(a).tapped && !t.obj_now(b).tapped);
}

#[test]
fn magnetized_creatures_attack_together() {
    cr!("508.1d");
    let mut t = TestGame::new(2);
    t.battlefield(P1, "Magnetic Web");
    let a = t.battlefield(P0, "Grizzly Bears");
    let b = t.battlefield(P0, "Grizzly Bears");
    let _c = t.battlefield(P0, "Grizzly Bears");
    magnet(&mut t, a);
    magnet(&mut t, b);
    t.set_step(P0, Step::BeginningOfCombat);
    t.attack(&[(a, Entity::Player(P1)), (b, Entity::Player(P1))], &[]);
    assert_eq!(t.life(P1), 16);
}

#[test]
fn magnetized_creatures_block_a_magnetized_attacker() {
    cr!("509.1c");
    let mut t = TestGame::new(2);
    t.battlefield(P1, "Magnetic Web");
    let a = t.battlefield(P0, "Grizzly Bears");
    let giant = t.battlefield(P1, "Hill Giant");
    magnet(&mut t, a);
    magnet(&mut t, giant);
    t.set_step(P0, Step::BeginningOfCombat);
    // P1 declares no blocks; the requirement makes the Giant block.
    t.answer(P1, DecisionKind::Blockers, Answer::Blockers(vec![]));
    t.attack(&[(a, Entity::Player(P1))], &[]);
    assert_eq!(t.life(P1), 20);
    assert!(!t.on_battlefield(a));
}

#[test]
fn a_creature_given_a_magnet_counter_after_it_resolves_must_block() {
    // The requirement applies to the class "creatures with magnet counters on them" as
    // blockers are declared, not to the creatures in it as the ability resolves: it
    // modifies the rules of the game (CR 613.11), so it can affect objects that weren't
    // affected when it began (CR 611.2c).
    cr!("509.1c", "611.2c", "613.11");
    interp!("rule-modifying-requirement-follows-its-description");
    let mut t = TestGame::new(2);
    t.battlefield(P1, "Magnetic Web");
    let a = t.battlefield(P0, "Grizzly Bears");
    let giant = t.battlefield(P1, "Hill Giant");
    magnet(&mut t, a);
    t.set_step(P0, Step::BeginningOfCombat);
    t.answer(
        P0,
        DecisionKind::Attackers,
        Answer::Attackers(vec![(a, Entity::Player(P1))]),
    );
    t.advance_to(P0, Step::DeclareAttackers);
    t.resolve_all();
    // The Giant gets a magnet counter after the ability resolved: it must still block.
    magnet(&mut t, giant);
    t.answer(P1, DecisionKind::Blockers, Answer::Blockers(vec![]));
    t.advance_to(P0, Step::EndOfCombat);
    assert_eq!(t.life(P1), 20);
    assert!(!t.on_battlefield(a));
}

#[test]
fn a_creature_whose_magnet_counter_is_removed_before_blocks_neednt_block() {
    // The converse: a creature that had a magnet counter as the ability resolved but has
    // none as blockers are declared isn't in the class any more.
    cr!("509.1c", "611.2c", "613.11");
    interp!("rule-modifying-requirement-follows-its-description");
    let mut t = TestGame::new(2);
    t.battlefield(P1, "Magnetic Web");
    let a = t.battlefield(P0, "Grizzly Bears");
    let giant = t.battlefield(P1, "Hill Giant");
    magnet(&mut t, a);
    magnet(&mut t, giant);
    t.set_step(P0, Step::BeginningOfCombat);
    t.answer(
        P0,
        DecisionKind::Attackers,
        Answer::Attackers(vec![(a, Entity::Player(P1))]),
    );
    t.advance_to(P0, Step::DeclareAttackers);
    t.resolve_all();
    t.g.objects[giant.0 as usize].counters.remove("magnet");
    t.answer(P1, DecisionKind::Blockers, Answer::Blockers(vec![]));
    t.advance_to(P0, Step::EndOfCombat);
    assert_eq!(t.life(P1), 18);
    assert!(t.on_battlefield(a));
}

#[test]
fn puts_a_magnet_counter_on_target_creature() {
    cr!("122.1");
    let mut t = TestGame::new(2);
    let web = t.battlefield(P0, "Magnetic Web");
    let bear = t.battlefield(P1, "Grizzly Bears");
    t.lands(P0, "Plains", 1);
    t.activate(P0, web, 0, &[Entity::Object(bear)]).unwrap();
    t.resolve_all();
    assert_eq!(t.counters(bear, "magnet"), 1);
}
