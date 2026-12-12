//! "Another target" chosen for each player: a per-player instance of "target" that must be
//! a different object from another required one (CR 115.3, 601.2c).

use mtg_engine::ability::*;
use mtg_engine::decision::{Action, Decision};
use mtg_engine::object::Zone;
use mtg_engine::testing::*;
use mtg_engine::types::*;
use mtg_engine::*;

/// A sorcery compiled from oracle text with the real compiler.
fn sorcery(name: &str, text: &str) -> mtg_engine::card::CardDef {
    use mtg_engine::oracle::{self, CompileContext};
    let tl = TypeLine::parse("Sorcery");
    let ctx = CompileContext {
        card_name: name,
        full_name: name,
        type_line: &tl,
        layout: mtg_engine::card::Layout::Normal,
        face_index: 0,
        keywords: &[],
        power: None,
        toughness: None,
    };
    let compiled = oracle::compile(text, &ctx);
    assert!(
        compiled.unsupported.is_empty(),
        "{:?}",
        compiled.unsupported
    );
    mtg_engine::card::CardDef::custom(mtg_engine::object::Characteristics {
        name: smol_str::SmolStr::new(name),
        mana_cost: mtg_engine::mana::ManaCost::parse("{0}"),
        card_types: tl.card_types,
        abilities: compiled.abilities,
        rules_text: std::sync::Arc::from(text),
        ..Default::default()
    })
}

fn obj(o: ObjectId) -> Entity {
    Entity::Object(o)
}

const TWIN_PURGE: &str =
    "Destroy target creature. For each opponent, destroy another target creature that player controls.";

/// Whether `p`'s legal actions include casting `card`.
fn castable(t: &mut TestGame, p: PlayerId, card: ObjectId) -> bool {
    t.g.turn.priority = Some(p);
    t.g.recompute();
    t.g.legal_actions(p)
        .iter()
        .any(|a| matches!(a, Action::Cast { card: c, .. } if *c == card))
}

/// The candidates of each target choice asked since `from`.
fn target_candidates(t: &TestGame, from: usize) -> Vec<Vec<Entity>> {
    t.asked()[from..]
        .iter()
        .filter_map(|(_, d)| match d {
            Decision::ChooseTargets { candidates, .. } => Some(candidates.clone()),
            _ => None,
        })
        .collect()
}

#[test]
fn a_spell_whose_per_player_target_must_differ_needs_enough_objects() {
    cr!("115.3", "601.2c");
    interp!("per-player-required-targets");
    // The opponent's Grizzly Bears is the only creature: it can't be both the first target
    // and another target for the opponent, so the spell can't be cast.
    let mut t = TestGame::new(2);
    t.battlefield(P1, "Grizzly Bears");
    let card = t.custom(P0, sorcery("Twin Purge", TWIN_PURGE), Zone::Hand(P0));
    assert!(!castable(&mut t, P0, card));
    // With a creature of P0's too, it can.
    t.battlefield(P0, "Hill Giant");
    assert!(castable(&mut t, P0, card));
}

#[test]
fn a_target_that_would_leave_a_player_without_their_other_target_isnt_offered() {
    cr!("115.3", "601.2c");
    interp!("per-player-required-targets");
    // P0's Hill Giant and P1's Grizzly Bears: the Bears is the only creature P1 controls,
    // needed for P1's "another target creature", so it isn't offered for the first target.
    let mut t = TestGame::new(2);
    let giant = t.battlefield(P0, "Hill Giant");
    let bears = t.battlefield(P1, "Grizzly Bears");
    let card = t.custom(P0, sorcery("Twin Purge", TWIN_PURGE), Zone::Hand(P0));
    let from = t.asked().len();
    t.g.turn.priority = Some(P0);
    t.cast(P0, card).go();
    let asked = target_candidates(&t, from);
    assert_eq!(asked.first(), Some(&vec![obj(giant)]), "{asked:?}");
    t.resolve_all();
    assert!(!t.on_battlefield(giant) && !t.on_battlefield(bears));
}

#[test]
fn a_per_player_target_that_would_leave_a_later_target_nothing_isnt_offered() {
    cr!("115.3", "601.2c");
    interp!("per-player-required-targets");
    // The per-player instance first: "For each opponent, tap target creature that player
    // controls. Destroy another target creature with power 3 or greater." P1's Grizzly
    // Bears (2/2) and Hill Giant (3/3): the Giant is the only creature the second target
    // can be, so P1's target must be the Bears. An answer naming the Giant isn't one of the
    // candidates offered (the default, the Bears, is taken instead).
    let d = sorcery(
        "Twin Tap",
        "For each opponent, tap target creature that player controls. Destroy another target creature with power 3 or greater.",
    );
    let mut t = TestGame::new(2);
    let bears = t.battlefield(P1, "Grizzly Bears");
    let giant = t.battlefield(P1, "Hill Giant");
    let card = t.custom(P0, d, Zone::Hand(P0));
    let from = t.asked().len();
    t.answer_targets(P0, &[obj(giant)]);
    t.g.turn.priority = Some(P0);
    t.cast(P0, card).go();
    let asked = target_candidates(&t, from);
    assert_eq!(asked.first(), Some(&vec![obj(bears)]), "{asked:?}");
    t.resolve_all();
    assert!(t.on_battlefield(bears) && t.obj_now(bears).tapped);
    assert!(!t.on_battlefield(giant));
}
