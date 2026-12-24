//! Booby Trap (formerly hand-written; compiled by `src/oracle/patterns/chosen_player_draws.rs` and `src/kw/reveal_drawn.rs`).

use mtg_engine::events::Event;
use mtg_engine::reveal::REVEALED;
use mtg_engine::testing::*;
use mtg_engine::*;

fn trap(t: &mut TestGame) -> ObjectId {
    let trap = t.battlefield(P0, "Booby Trap");
    t.g.objects[trap.0 as usize].choices.player = Some(P1);
    t.g.objects[trap.0 as usize].choices.card_name = Some("Lightning Bolt".into());
    t.g.recompute();
    trap
}

#[test]
fn drawing_the_chosen_card_sets_it_off() {
    cr!("603.2");
    ruling!(
        "Booby Trap",
        "it has to be on the battlefield when the trigger resolves"
    );
    let mut t = TestGame::new(2);
    let trap = trap(&mut t);
    t.library_top(P1, "Lightning Bolt");
    t.g.draw_cards(P1, 1);
    t.resolve_all();
    assert!(!t.on_battlefield(trap));
    assert_eq!(t.life(P1), 10);
}

#[test]
fn other_cards_and_players_dont() {
    cr!("603.2");
    let mut t = TestGame::new(2);
    let trap = trap(&mut t);
    t.library_top(P1, "Shock");
    t.g.draw_cards(P1, 1);
    t.library_top(P0, "Lightning Bolt");
    t.g.draw_cards(P0, 1);
    t.resolve_all();
    assert!(t.on_battlefield(trap));
    assert_eq!(t.life(P1), 20);
}

#[test]
fn the_chosen_player_reveals_each_card_drawn() {
    cr!("701.20a", "121.2");
    ruling!("Booby Trap", "each card is revealed as it’s drawn");
    let mut t = TestGame::new(2);
    trap(&mut t);
    let opt = t.library_top(P1, "Opt");
    let shock = t.library_top(P1, "Shock");
    t.g.draw_cards(P1, 2);
    assert!(t.dump_log().contains("reveals Shock"));
    assert!(t.dump_log().contains("reveals Opt"));
    // The other player doesn't.
    let theirs = t.library_top(P0, "Shock");
    t.g.draw_cards(P0, 1);
    assert_eq!(t.dump_log().matches("reveals Shock").count(), 1);
    // P1 shows each card to all players as it's drawn, before drawing the next one.
    t.settle();
    let seen: Vec<(&str, PlayerId, ObjectId)> =
        t.g.turn_events
            .iter()
            .filter_map(|e| match e {
                Event::Drew { player, card, .. } => Some(("draws", *player, *card)),
                Event::Custom {
                    name,
                    player: Some(p),
                    obj: Some(card),
                    ..
                } if name == REVEALED => Some(("reveals", *p, *card)),
                _ => None,
            })
            .collect();
    let [opt, shock, theirs] = [opt, shock, theirs].map(|c| t.g.current(c));
    assert_eq!(
        seen,
        [
            ("draws", P1, shock),
            ("reveals", P1, shock),
            ("draws", P1, opt),
            ("reveals", P1, opt),
            ("draws", P0, theirs),
        ]
    );
}

#[test]
fn two_of_the_chosen_card_drawn_set_it_off_once() {
    cr!("603.2", "603.3");
    ruling!(
        "Booby Trap",
        "If a single Booby Trap’s ability triggers multiple times, then only the first ability to resolve causes Booby Trap to be sacrificed and damage to be dealt."
    );
    ruling!(
        "Booby Trap",
        "If an effect causes the player to draw multiple cards, each card is revealed as it’s drawn."
    );
    let mut t = TestGame::new(2);
    let trap = trap(&mut t);
    t.library_top(P1, "Lightning Bolt");
    t.library_top(P1, "Lightning Bolt");
    t.g.draw_cards(P1, 2);
    assert_eq!(t.dump_log().matches("reveals Lightning Bolt").count(), 2);
    t.settle();
    // The draws are done: both abilities wait on the stack.
    assert_eq!(t.stack_len(), 2);
    t.resolve_all();
    assert!(!t.on_battlefield(trap));
    assert_eq!(t.life(P1), 10, "10 damage, once");
}
