//! March of the World Ooze: "Creatures you control have base power and toughness 6/6 and are
//! Oozes in addition to their other types. / Whenever an opponent casts a spell, if it's not
//! their turn, you create a 3/3 green Elephant creature token."

use super::vg4d_common::*;

#[test]
fn an_opponents_spell_on_another_players_turn_makes_an_elephant() {
    cr!("603.2", "603.4", "613.4b");
    let mut t = TestGame::new(3);
    t.battlefield(P0, "March of the World Ooze");
    let elephants = |t: &TestGame| t.named_on_battlefield("Elephant Token");
    // P0's turn: P0's own spell makes none, each opponent's makes one.
    cast_resolve(&mut t, P0, "Bandage", &[pl(P0)]);
    assert_eq!(elephants(&t).len(), 0, "your own spell");
    cast_resolve(&mut t, P1, "Bandage", &[pl(P1)]);
    assert_eq!(elephants(&t).len(), 1);
    // P1's turn: not for P1's spell, but for P2's.
    next_main(&mut t, P1);
    cast_resolve(&mut t, P1, "Grizzly Bears", &[]);
    assert_eq!(elephants(&t).len(), 1, "it's their turn");
    cast_resolve(&mut t, P2, "Bandage", &[pl(P2)]);
    assert_eq!(elephants(&t).len(), 2);
    // They're P0's, and the first ability makes them 6/6.
    for e in elephants(&t) {
        assert_eq!(t.g.obj(e).controller, P0);
        assert_eq!(t.pt(e), (6, 6));
    }
}
