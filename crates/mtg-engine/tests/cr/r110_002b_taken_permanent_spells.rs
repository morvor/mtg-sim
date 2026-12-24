//! CR 110.2b, 608.3a: a permanent spell another player gained control of. The permanent it
//! becomes enters under the control of the spell's controller, who makes the choices as it
//! enters; its controller by default is the player who put the spell onto the stack.

use crate::r614_audit_common::*;
use mtg_engine::decision::{Answer, Decision};
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::types::Color;
use mtg_engine::*;

/// P0 casts `name`, and P1 exchanges Perplexing Chimera for the spell. The game once
/// everything has resolved, and the permanent.
fn taken_with_a_chimera(t: &mut TestGame, name: &str) -> ObjectId {
    supported("Perplexing Chimera");
    let chimera = t.battlefield(P1, "Perplexing Chimera");
    t.set_step(P0, Step::PrecombatMain);
    t.answer_yes(P1, true);
    let spell = cast_resolve(t, P0, name, &[]);
    assert_eq!(controller(t, chimera), P0, "{}", t.dump_log());
    t.g.current(spell)
}

/// The players asked questions of the given kind.
fn who_was_asked(t: &TestGame, kind: fn(&Decision) -> bool) -> Vec<PlayerId> {
    t.asked()
        .iter()
        .filter(|(_, d)| kind(d))
        .map(|(p, _)| *p)
        .collect()
}

#[test]
fn the_player_who_took_the_spell_makes_the_choices_as_the_permanent_enters() {
    cr!("110.2b", "608.3a", "614.12a", "109.5");
    interp!("entering-would-be-controller-chooses");
    // "As this creature enters, choose a color."
    let mut t = TestGame::new(2);
    t.answer(P1, DecisionKind::Option, Answer::Index(2)); // black
    t.answer(P0, DecisionKind::Option, Answer::Index(0));
    let voice = taken_with_a_chimera(&mut t, "Voice of All");
    assert_eq!(controller(&mut t, voice), P1);
    assert_eq!(who_was_asked(&t, is_option), [P1]);
    assert_eq!(t.obj_now(voice).choices.color, Some(Color::Black));
    // "You may have this creature enter as a copy of any creature on the battlefield."
    let mut t = TestGame::new(2);
    let wurm = t.battlefield(P0, "Craw Wurm");
    let giant = t.battlefield(P1, "Hill Giant");
    t.answer_choose(P1, &[obj(giant)]);
    t.answer_choose(P0, &[obj(wurm)]);
    let clone = taken_with_a_chimera(&mut t, "Clone");
    assert_eq!(who_was_asked(&t, is_entities), [P1]);
    assert_eq!(t.obj_now(clone).chars.name, "Hill Giant");
    assert_eq!(controller(&mut t, clone), P1);
    // Devour 2: P1 sacrifices P1's own creature.
    let mut t = TestGame::new(2);
    let bears = t.battlefield(P0, "Grizzly Bears");
    let giant = t.battlefield(P1, "Hill Giant");
    t.answer_choose(P1, &[obj(giant)]);
    let mycoloth = taken_with_a_chimera(&mut t, "Mycoloth");
    assert_eq!(who_was_asked(&t, is_entities), [P1]);
    assert!(t.on_battlefield(bears) && !t.on_battlefield(giant));
    assert_eq!(plus_counters(&t, mycoloth), 2);
}

#[test]
fn once_the_player_who_took_the_spell_leaves_the_permanent_goes_to_its_default_controller() {
    cr!("110.2b", "800.4a", "400.7a");
    let mut t = TestGame::new(3);
    let bears = taken_with_a_chimera(&mut t, "Grizzly Bears");
    assert_eq!(controller(&mut t, bears), P1);
    t.g.lose_game(P1);
    t.settle();
    // P1's control ends with P1's game: P0 put the spell onto the stack.
    assert!(t.on_battlefield(bears));
    assert_eq!(controller(&mut t, bears), P0);
}

#[test]
fn guardian_beast_doesnt_keep_a_players_spells() {
    cr!("109.2", "110.2b", "400.7a", "608.3a");
    interp!("stopped-control-gain-isnt-retried");
    ruling!(
        "Perplexing Chimera",
        "You may exchange control of Perplexing Chimera and any spell cast by an opponent, not just one with targets."
    );
    supported("Guardian Beast");
    supported("Commandeer");
    // "... noncreature artifacts you control ... other players can't gain control of them":
    // artifacts on the battlefield. P1 takes P0's Sol Ring as a spell, and controls the
    // permanent it becomes from the start.
    let mut t = TestGame::new(2);
    t.battlefield(P0, "Guardian Beast");
    let ring = taken_with_a_chimera(&mut t, "Sol Ring");
    assert_eq!(controller(&mut t, ring), P1, "{}", t.dump_log());

    let mut t = TestGame::new(2);
    t.battlefield(P0, "Guardian Beast");
    t.set_step(P0, Step::PrecombatMain);
    let ring = cast(&mut t, P0, "Sol Ring", &[]);
    let commandeer = cast(&mut t, P1, "Commandeer", &[obj(ring)]);
    t.resolve();
    assert_ne!(t.g.current(commandeer), commandeer, "it has resolved");
    assert_eq!(controller(&mut t, ring), P1, "the spell");
    t.resolve_all();
    let ring = t.g.current(ring);
    assert!(t.on_battlefield(ring));
    assert_eq!(controller(&mut t, ring), P1, "{}", t.dump_log());
    // It isn't an artifact P0 controls, so the Beast doesn't stop P0 gaining control of it.
    cast_resolve(&mut t, P0, "Metallic Mastery", &[obj(ring)]);
    assert_eq!(controller(&mut t, ring), P0);
}
