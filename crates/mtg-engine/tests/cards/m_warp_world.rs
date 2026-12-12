//! Warp World (compiled: `Effect::Procedure`, `oracle/patterns/procedures.rs`).

use mtg_engine::events::MoveCause;
use mtg_engine::mana::{Mana, ManaType};
use mtg_engine::object::Zone;
use mtg_engine::testing::*;
use mtg_engine::*;

fn empty_library(t: &mut TestGame, p: PlayerId) {
    for c in t.g.player(p).library.clone() {
        t.g.move_object(c, Zone::Exile, MoveCause::Effect, None);
    }
}

#[test]
fn permanents_are_shuffled_away_and_replaced() {
    cr!("701.24a");
    ruling!("Warp World", "All of these cards enter at the same time");
    ruling!(
        "Warp World",
        "Each player puts all enchantment cards revealed this way onto the battlefield"
    );
    let mut t = TestGame::new(2);
    empty_library(&mut t, P0);
    empty_library(&mut t, P1);
    // P0 owns three permanents and has an empty library, so the same three cards are
    // revealed.
    let bears = t.battlefield(P0, "Grizzly Bears");
    t.battlefield(P0, "Forest");
    t.battlefield(P0, "Glorious Anthem");
    // P1 owns one permanent and has an empty library.
    t.battlefield(P1, "Hill Giant");
    t.g.add_mana(P0, vec![Mana::new(ManaType::R); 7], None);
    let warp = t.hand(P0, "Warp World");
    t.cast(P0, warp).go();
    t.resolve_all();
    let back = t.named_on_battlefield("Grizzly Bears");
    assert_eq!(back.len(), 1);
    // A new object: it went through the library.
    assert_ne!(back[0], bears);
    // Glorious Anthem came back after the creatures and applies to them.
    assert_eq!(t.pt(back[0]), (3, 3));
    assert_eq!(t.named_on_battlefield("Forest").len(), 1);
    assert_eq!(t.named_on_battlefield("Hill Giant").len(), 1);
    assert!(t.g.player(P0).library.is_empty());
}

/// The revealed cards that don't go onto the battlefield (here two planeswalker cards) go
/// to the bottom of their owner's library in the order that player chooses (CR 401.4).
#[test]
fn the_rest_go_to_the_bottom_in_the_order_their_owner_chooses() {
    cr!("401.4");
    ruling!("Warp World", "on the bottom of their library in any order");
    for reversed in [false, true] {
        let mut t = TestGame::new(2);
        empty_library(&mut t, P0);
        empty_library(&mut t, P1);
        t.battlefield(P0, "Jace Beleren");
        t.battlefield(P0, "Liliana Vess");
        if reversed {
            // (The order the permanents go into the library to be shuffled, then the
            // bottom's.)
            t.answer(P0, DecisionKind::Order, Answer::Indices(vec![0, 1]));
            t.answer(P0, DecisionKind::Order, Answer::Indices(vec![1, 0]));
        }
        t.g.add_mana(P0, vec![Mana::new(ManaType::R); 8], None);
        let warp = t.hand(P0, "Warp World");
        t.cast(P0, warp).go();
        t.resolve_all();
        assert!(t.named_on_battlefield("Jace Beleren").is_empty());
        let items = t
            .asked()
            .into_iter()
            .find_map(|(p, d)| match d {
                Decision::Order { items, prompt } if p == P0 && prompt.contains("bottom") => {
                    Some(items)
                }
                _ => None,
            })
            .expect("P0 orders the cards");
        // Listed top first: the last one listed is at the very bottom.
        let bottom = t.g.obj(t.g.player(P0).library[0]).chars.name.to_string();
        assert_eq!(t.library_size(P0), 2);
        assert_eq!(
            bottom,
            if reversed {
                items[0].clone()
            } else {
                items[1].clone()
            }
        );
    }
}
