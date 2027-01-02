//! cards7-trek: Borg Cube and the two cards of a merged permanent it exiled (CR 731.3c).

use mtg_engine::events::Event;
use mtg_engine::keywords::KeywordKind;
use mtg_engine::mana::ManaType;
use mtg_engine::object::{CastMethod, Zone};
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::types::*;
use mtg_engine::*;

fn add_mana(t: &mut TestGame, mana: &[(ManaType, u32)]) {
    for (kind, n) in mana {
        t.g.players[P0.idx()].mana_pool.add_type(*kind, *n);
    }
}

/// P0's Grizzly Bears with Gemrazer merged with it, on top or under it, in P0's main phase.
fn merged_bears(on_top: bool) -> (TestGame, ObjectId) {
    let mut t = TestGame::new(2);
    let bears = t.battlefield(P0, "Grizzly Bears");
    let gemrazer = t.hand(P0, "Gemrazer");
    t.set_step(P0, Step::PrecombatMain);
    add_mana(&mut t, &[(ManaType::C, 1), (ManaType::G, 2)]);
    let mutate = CastMethod::Keyword(KeywordKind::Mutate);
    t.cast(P0, gemrazer).method(mutate).target(bears).go();
    let place = Answer::Index(if on_top { 0 } else { 1 });
    t.answer(P0, DecisionKind::Option, place);
    t.resolve_all();
    (t, bears)
}

#[test]
fn borg_cube_assimilates_one_card_of_a_merged_permanent_it_exiled() {
    cr!("701.72b", "731.3c", "607.2a");
    // "Assimilate a creature card exiled with it": one of the two cards, whichever P0 chooses.
    for on_top in [true, false] {
        for (chosen, other) in [("Gemrazer", "Grizzly Bears"), ("Grizzly Bears", "Gemrazer")] {
            let (mut t, bears) = merged_bears(on_top);
            let cube = t.hand(P0, "Borg Cube");
            let cost = [(ManaType::C, 5), (ManaType::W, 1), (ManaType::B, 1)];
            add_mana(&mut t, &cost);
            t.answer_targets(P0, &[bears.into()]);
            t.cast(P0, cube).go();
            t.resolve_all();
            let on_field = |t: &TestGame, name| t.named_on_battlefield(name).len();
            assert_eq!(on_field(&t, chosen) + on_field(&t, other), 0);
            let cube = t.g.current(cube);
            t.g.add_counters(cube.into(), "charge", 12, None);
            t.g.objects[cube.0 as usize].summoning_sick = false;
            let card = t.g.find_in_zone(Zone::Exile, chosen)[0];
            t.answer_choose(P0, &[card.into()]);
            // It attacks P1.
            let o = t.g.obj(cube);
            let as_declared = vec![(std::sync::Arc::new(o.chars.clone()), o.controller)];
            t.g.emit(Event::AttackersDeclared {
                player: P0,
                attackers: vec![(cube, P1.into())],
                as_declared,
            });
            t.resolve_all();
            assert_eq!((on_field(&t, chosen), on_field(&t, other)), (1, 0));
            assert!(t.in_exile(other), "{other}");
        }
    }
}
