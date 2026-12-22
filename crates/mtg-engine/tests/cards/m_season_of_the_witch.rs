//! Season of the Witch (compiled: `Filter::CouldAttackThisTurn`).

use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::*;

#[test]
fn destroys_creatures_that_could_have_attacked_but_didnt() {
    interp!("could-attack-is-an-attack-option-as-attackers-are-declared");
    cr!("508.1a", "603.2");
    ruling!(
        "Season of the Witch",
        "could have been declared as an attacker during that turn"
    );
    let mut t = TestGame::new(2);
    t.battlefield(P0, "Season of the Witch");
    let idle = t.battlefield(P0, "Grizzly Bears");
    let attacker = t.battlefield(P0, "Hill Giant");
    let sick = t.battlefield_sick(P0, "Craw Wurm");
    let wall = t.battlefield(P0, "Wall of Stone");
    let theirs = t.battlefield(P1, "Grizzly Bears");
    t.attack(&[(attacker, Entity::Player(P1))], &[]);
    // The attacker untaps (it didn't attack? it did: it isn't destroyed either way).
    t.g.objects[attacker.0 as usize].tapped = false;
    t.advance_to(P0, Step::End);
    t.resolve_all();
    assert!(!t.on_battlefield(idle), "could attack and didn't");
    assert!(t.on_battlefield(attacker), "attacked");
    assert!(t.on_battlefield(sick), "summoning sick: couldn't attack");
    assert!(t.on_battlefield(wall), "defender: couldn't attack");
    assert!(
        t.on_battlefield(theirs),
        "not its controller's turn: couldn't attack"
    );
}

#[test]
fn tapped_creatures_survive() {
    cr!("603.2");
    let mut t = TestGame::new(2);
    t.battlefield(P0, "Season of the Witch");
    let idle = t.battlefield(P0, "Grizzly Bears");
    t.advance_to(P0, Step::PostcombatMain);
    t.g.objects[idle.0 as usize].tapped = true;
    t.advance_to(P0, Step::End);
    t.resolve_all();
    assert!(t.on_battlefield(idle));
}

#[test]
fn creatures_that_arrived_after_attackers_were_declared_survive() {
    interp!("could-attack-is-an-attack-option-as-attackers-are-declared");
    cr!("508.1a");
    ruling!(
        "Season of the Witch",
        "A creature won’t be destroyed if it was unable to attack that turn"
    );
    let mut t = TestGame::new(2);
    t.battlefield(P0, "Season of the Witch");
    let idle = t.battlefield(P0, "Grizzly Bears");
    t.advance_to(P0, Step::PostcombatMain);
    let late = t.battlefield(P0, "Hill Giant");
    t.advance_to(P0, Step::End);
    t.resolve_all();
    assert!(!t.on_battlefield(idle));
    assert!(t.on_battlefield(late));
}

#[test]
fn it_triggers_at_each_end_step_for_the_active_players_creatures() {
    interp!("could-attack-is-an-attack-option-as-attackers-are-declared");
    cr!("508.1a", "603.2");
    ruling!(
        "Season of the Witch",
        "At the beginning of every end step, regardless of whose turn it is"
    );
    let mut t = TestGame::new(2);
    t.battlefield(P0, "Season of the Witch");
    let mine = t.battlefield(P0, "Grizzly Bears");
    let theirs = t.battlefield(P1, "Grizzly Bears");
    t.set_step(P0, Step::End);
    t.advance_to(P1, Step::End);
    t.resolve_all();
    assert!(
        !t.on_battlefield(theirs),
        "could attack during P1's turn and didn't"
    );
    assert!(t.on_battlefield(mine), "couldn't attack during P1's turn");
}

#[test]
fn its_upkeep_cost_is_two_life() {
    cr!("118.12", "603.2");
    let mut t = TestGame::new(2);
    let season = t.battlefield(P0, "Season of the Witch");
    t.set_step(P1, Step::End);
    t.answer_yes(P0, true);
    t.advance_to(P0, Step::Draw);
    t.resolve_all();
    assert_eq!(t.life(P0), 18);
    assert!(t.on_battlefield(season));
}

#[test]
fn a_creature_whose_cost_to_attack_could_be_paid_could_attack() {
    interp!("could-attack-if-its-cost-to-attack-could-be-paid");
    cr!("508.1", "508.1h");
    let mut t = TestGame::new(2);
    t.battlefield(P0, "Season of the Witch");
    // "Creatures can't attack you unless their controller pays {2} for each creature they
    // control that's attacking you."
    t.battlefield(P1, "Propaganda");
    let bears = t.battlefield(P0, "Grizzly Bears");
    t.lands(P0, "Plains", 2);
    t.advance_to(P0, Step::End);
    t.resolve_all();
    assert!(
        !t.on_battlefield(bears),
        "P0 could have paid {{2}} to attack with it"
    );
}

#[test]
fn a_creature_whose_cost_to_attack_couldnt_be_paid_couldnt_attack() {
    interp!("could-attack-if-its-cost-to-attack-could-be-paid");
    cr!("508.1", "508.1j");
    let mut t = TestGame::new(2);
    t.battlefield(P0, "Season of the Witch");
    t.battlefield(P1, "Propaganda");
    let bears = t.battlefield(P0, "Grizzly Bears");
    // No mana: declaring it as an attacker would have been illegal.
    t.advance_to(P0, Step::End);
    t.resolve_all();
    assert!(t.on_battlefield(bears));
}

#[test]
fn a_creature_tapped_as_attackers_were_declared_couldnt_attack() {
    interp!("could-attack-is-an-attack-option-as-attackers-are-declared");
    cr!("508.1a");
    let mut t = TestGame::new(2);
    t.battlefield(P0, "Season of the Witch");
    let bears = t.battlefield(P0, "Grizzly Bears");
    // Tapped through the declare attackers step, untapped again before the end step.
    t.g.tap(bears);
    t.advance_to(P0, Step::PostcombatMain);
    t.g.untap(bears);
    t.advance_to(P0, Step::End);
    t.resolve_all();
    assert!(t.on_battlefield(bears));
}
