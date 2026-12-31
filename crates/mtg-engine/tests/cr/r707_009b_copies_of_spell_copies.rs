//! CR 707.9b: what a copy effect's exceptions ("except that the copy is red") make of the copy of a
//! spell is part of its copiable values, so a copy of that copy has it too, whatever it becomes as
//! it resolves (a token, or a component of a merged permanent: `r702_140_mutating_spell.rs`).

use crate::r614_audit_common::{cast, obj, supported};
use mtg_engine::mana::ManaType;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::types::*;
use mtg_engine::*;

/// P0's main phase, with much mana of each type.
fn main_phase() -> TestGame {
    let mut t = TestGame::new(2);
    t.set_step(P0, Step::PrecombatMain);
    let pool = &mut t.g.players[P0.idx()].mana_pool;
    for ty in [
        ManaType::W,
        ManaType::U,
        ManaType::B,
        ManaType::R,
        ManaType::G,
    ] {
        pool.add_type(ty, 12);
    }
    t
}

/// The spell or ability on top of the stack.
fn on_top(t: &TestGame) -> ObjectId {
    *t.g.stack.last().expect("something on the stack")
}

#[test]
fn a_copy_of_forks_copy_is_red() {
    cr!("707.2", "707.9b", "707.10");
    supported("Fork");
    supported("Twincast");
    // Fork: "Copy target instant or sorcery spell, except that the copy is red. ..." Twincast:
    // "Copy target instant or sorcery spell. ..."
    let mut t = main_phase();
    let bears = t.battlefield(P1, "Grizzly Bears");
    let unsummon = cast(&mut t, P0, "Unsummon", &[obj(bears)]);
    assert_eq!(t.obj(unsummon).chars.colors, ColorSet::single(Color::Blue));
    cast(&mut t, P0, "Fork", &[obj(unsummon)]);
    t.resolve();
    let red = on_top(&t);
    assert_eq!(t.obj(red).chars.colors, ColorSet::single(Color::Red));
    cast(&mut t, P0, "Twincast", &[obj(red)]);
    t.resolve();
    let second = on_top(&t);
    assert!(second != red);
    assert_eq!(t.obj(second).chars.colors, ColorSet::single(Color::Red));
    // A copy of the first spell is blue.
    cast(&mut t, P0, "Twincast", &[obj(unsummon)]);
    t.resolve();
    assert_eq!(
        t.obj(on_top(&t)).chars.colors,
        ColorSet::single(Color::Blue)
    );
}

#[test]
fn a_copy_of_a_nonlegendary_copy_becomes_a_nonlegendary_token() {
    cr!("608.3f", "704.5j", "707.9b", "707.10f");
    supported("Double Major");
    supported("Lithoform Engine");
    // Double Major: "Copy target creature spell you control, except it isn't legendary if the
    // spell is legendary." Lithoform Engine: "{4}, {T}: Copy target permanent spell you control."
    let isamaru = "Isamaru, Hound of Konda";
    let mut t = main_phase();
    let engine = t.battlefield(P0, "Lithoform Engine");
    let spell = cast(&mut t, P0, isamaru, &[]);
    cast(&mut t, P0, "Double Major", &[obj(spell)]);
    t.resolve();
    let copy = on_top(&t);
    t.g.turn.priority = Some(P0);
    t.activate(P0, engine, 2, &[obj(copy)]).expect("copy it");
    t.resolve_all();
    let there = t.named_on_battlefield(isamaru);
    assert_eq!(there.len(), 3, "{}", t.dump_log());
    let legendary = there
        .iter()
        .filter(|o| t.obj(**o).chars.supertypes.contains(Supertype::Legendary));
    let legendary: Vec<_> = legendary.collect();
    assert_eq!(legendary.len(), 1);
    assert!(!t.obj(*legendary[0]).is_token());
}
