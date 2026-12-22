//! CR 704.5y and 310.11: a battle whose protector can't be its protector gets a new one
//! even while it's being attacked — the reading the clean-room reference `mtg-settle-ref`
//! took as its reading 2, which the engine shares (nversion-settle-2).

use crate::r703_common::*;
use mtg_engine::ability::*;
use mtg_engine::battle;
use mtg_engine::decision::Answer;
use mtg_engine::object::Zone;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::types::*;
use mtg_engine::*;

/// A battle with no battle type and 3 defense: only its controller can protect it
/// (310.9a).
fn typeless_battle() -> mtg_engine::card::CardDef {
    let mut d = oracle_card("Test Battle", "Battle", "{0}", None, "");
    d.faces[0].chars.defense = Some(3);
    d
}

#[test]
fn a_protector_who_cant_protect_the_battle_is_replaced_even_while_it_is_attacked() {
    cr!("704.5y", "310.11", "310.12a");
    interp!("protector-replaced-while-the-battle-is-attacked");
    let mut t = TestGame::new(2);
    // P0's battle with no battle type: P0 is its protector.
    let b = t.custom(P0, typeless_battle(), Zone::Battlefield);
    t.g.objects[b.0 as usize]
        .counters
        .insert(counters::DEFENSE.into(), 3);
    t.settle();
    assert_eq!(battle::protector(&t.g, b), Some(P0));
    // P1 attacks it.
    let bears = t.battlefield(P1, "Grizzly Bears");
    t.set_step(P1, Step::BeginningOfCombat);
    t.answer(
        P1,
        DecisionKind::Attackers,
        Answer::Attackers(vec![(bears, Entity::Object(b))]),
    );
    t.advance_to(P1, Step::DeclareAttackers);
    assert!(t.g.is_attacking(bears));
    // It becomes a Siege while being attacked (no change of controller or protector, so
    // it isn't removed from combat, 506.4): P0, its controller, can't protect a Siege
    // (310.12a). 704.5y has no "isn't being attacked" condition, unlike 704.5x, so P0
    // chooses a new protector now, among their opponents, whatever 310.11's opening words
    // ("a battle that isn't being attacked") say.
    run_effect(
        &mut t,
        P0,
        None,
        Effect::Modify {
            what: Sel::Target(0),
            mods: vec![Modification::AddSubtypes(vec!["Siege".into()])],
            duration: Duration::EndOfTurn,
        },
        &[Entity::Object(b)],
    );
    assert!(t.obj(b).chars.has_subtype("Siege"));
    t.answer_choose(P0, &[Entity::Player(P1)]);
    t.settle();
    assert!(t.g.is_attacking(bears));
    assert_eq!(battle::protector(&t.g, b), Some(P1));
}
