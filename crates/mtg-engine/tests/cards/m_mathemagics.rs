//! Mathemagics (formerly hand-written; compiled by `Value::Pow`, read by `oracle::phrases::parse_number`): draws 2^X cards.

use mtg_engine::testing::*;
use mtg_engine::*;

#[test]
fn draws_two_to_the_x() {
    cr!("121.2");
    for (x, n) in [(0, 1), (1, 2), (3, 8)] {
        let mut t = TestGame::new(2);
        t.lands(P0, "Island", 2 + 2 * x as usize);
        let m = t.hand(P0, "Mathemagics");
        t.cast(P0, m).x(x).target(P1).go();
        t.resolve();
        assert_eq!(t.hand_size(P1), n, "X = {x}");
    }
}

#[test]
fn the_power_is_capped() {
    // 2ˣ for an X large enough to overflow is capped: more than any number of cards a
    // player could draw from a library.
    cr!("107.1");
    interp!("power-value-capped");
    use mtg_engine::ability::{Value, POW_CAP};
    let t = TestGame::new(2);
    let ctx = mtg_engine::eval::Ctx::new(None, P0);
    let pow = |b: i32, e: i32| Value::Pow(Box::new(Value::Const(b)), Box::new(Value::Const(e)));
    assert_eq!(t.g.eval_value(&pow(2, 3), &ctx), 8);
    assert_eq!(t.g.eval_value(&pow(2, 0), &ctx), 1);
    assert_eq!(t.g.eval_value(&pow(2, 16), &ctx), POW_CAP);
    assert_eq!(t.g.eval_value(&pow(2, 40), &ctx), POW_CAP);
    assert_eq!(t.g.eval_value(&pow(2, 100), &ctx), POW_CAP);
}
