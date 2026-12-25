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
    // The ruling explains which creatures "couldn't attack" and leaves out the card's
    // "untapped" (docs/RULING_DISCREPANCIES.md): both of these could have attacked.
    cr!("508.1a");
    ruling!(
        "Season of the Witch",
        "every creature that could have been declared as an attacker during that turn’s Declare Attackers Step but wasn’t will be destroyed"
    );
    let mut t = TestGame::new(2);
    t.battlefield(P0, "Season of the Witch");
    let idle = t.battlefield(P0, "Grizzly Bears");
    let untapped = t.battlefield(P0, "Hill Giant");
    t.advance_to(P0, Step::PostcombatMain);
    t.g.objects[idle.0 as usize].tapped = true;
    t.advance_to(P0, Step::End);
    t.resolve_all();
    assert!(t.on_battlefield(idle));
    assert!(!t.on_battlefield(untapped), "the ability resolved");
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
    cr!("118.12a", "603.2");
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
fn a_creature_that_could_attack_only_by_paying_is_spared() {
    interp!("could-attack-if-its-cost-to-attack-could-be-paid");
    cr!("508.1d", "508.1h");
    ruling!(
        "Season of the Witch",
        "A creature won’t be destroyed if it was unable to attack that turn, even if you had a way to enable it to attack."
    );
    // "Creatures can't attack you unless their controller pays {2} for each creature they
    // control that's attacking you.", whether or not P0 could have paid it.
    for lands in [0, 2] {
        let mut t = TestGame::new(2);
        t.battlefield(P0, "Season of the Witch");
        t.battlefield(P1, "Propaganda");
        let bears = t.battlefield(P0, "Grizzly Bears");
        t.lands(P0, "Plains", lands);
        t.advance_to(P0, Step::End);
        t.resolve_all();
        assert!(t.on_battlefield(bears), "{lands} lands");
    }
    // So is a cost to attack anything at all: Exalted Dragon "can't attack unless you
    // sacrifice a land".
    let mut t = TestGame::new(2);
    t.battlefield(P0, "Season of the Witch");
    let dragon = t.battlefield(P0, "Exalted Dragon");
    t.lands(P0, "Plains", 1);
    t.advance_to(P0, Step::End);
    t.resolve_all();
    assert!(t.on_battlefield(dragon));
}

#[test]
fn a_creature_that_could_attack_only_by_paying_zero_is_spared() {
    interp!("could-attack-if-its-cost-to-attack-could-be-paid");
    interp!("combat-tax-of-zero-is-a-cost");
    cr!("118.5", "508.1d");
    // Collective Restraint: "Creatures can't attack you unless their controller pays {X} for
    // each creature they control that's attacking you, where X is the number of basic land
    // types among lands you control." P1 controls no lands: {0} is still a cost.
    let mut t = TestGame::new(2);
    t.battlefield(P0, "Season of the Witch");
    t.battlefield(P1, "Collective Restraint");
    let bears = t.battlefield(P0, "Grizzly Bears");
    t.advance_to(P0, Step::End);
    t.resolve_all();
    assert!(t.on_battlefield(bears));
}

#[test]
fn a_creature_that_could_have_attacked_something_without_paying_isnt_spared() {
    interp!("could-attack-if-its-cost-to-attack-could-be-paid");
    cr!("508.1b", "508.1d");
    ruling!(
        "Propaganda",
        "a creature that can't attack you can still attack a planeswalker you control"
    );
    // Propaganda taxes attacks on P1 only: a planeswalker P1 controls, or another opponent,
    // could be attacked for nothing.
    for planeswalker in [true, false] {
        let mut t = TestGame::new(if planeswalker { 2 } else { 3 });
        t.battlefield(P0, "Season of the Witch");
        t.battlefield(P1, "Propaganda");
        if planeswalker {
            t.battlefield(P1, "Jace Beleren");
        }
        let bears = t.battlefield(P0, "Grizzly Bears");
        t.advance_to(P0, Step::End);
        t.resolve_all();
        assert!(!t.on_battlefield(bears), "planeswalker: {planeswalker}");
    }
    // A cost that's optional isn't needed to attack: "You may exert this creature as it
    // attacks." (Glory-Bound Initiate)
    let mut t = TestGame::new(2);
    t.battlefield(P0, "Season of the Witch");
    let initiate = t.battlefield(P0, "Glory-Bound Initiate");
    t.advance_to(P0, Step::End);
    t.resolve_all();
    assert!(!t.on_battlefield(initiate));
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
