//! CR 608.2c: "each player who controls the most [objects]" is every player tied for the most,
//! but not a player who controls none; "the fewest" can be none.

use crate::r107_planechase::{add_planar_deck, planechase_game};
use crate::r700_common::run;
use crate::r703_common::supported;
use mtg_engine::ability::{Effect, PlayerRef, Value};
use mtg_engine::planechase;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::*;

/// `p` creates `n` Food tokens.
fn create_foods(t: &mut TestGame, p: PlayerId, n: i32) {
    let effect = Effect::CreateToken {
        spec: mtg_engine::tokens::predefined("Food").expect("Food"),
        count: Value::c(n),
        controller: PlayerRef::You,
        tapped: false,
        attacking: false,
    };
    run(t, p, None, effect);
}

#[test]
fn waffle_hovel_with_no_food_has_nobody_draw() {
    cr!("608.2c", "603.10g");
    interp!("controls-the-most-with-none");
    // "When you planeswalk away from here, each player who controls the most Food tokens draws
    // two cards."
    supported("Waffle Hovel");
    for (foods, drawn) in [([0, 0], [0, 0]), ([1, 0], [2, 0]), ([2, 2], [2, 2])] {
        let mut t = planechase_game(2, false);
        add_planar_deck(&mut t, P0, &["Waffle Hovel", "Goldmeadow"]);
        planechase::set_starting_plane(&mut t.g);
        for (p, n) in [P0, P1].into_iter().zip(foods) {
            for _ in 0..4 {
                t.library_top(p, "Forest");
            }
            create_foods(&mut t, p, n);
        }
        let before = [P0, P1].map(|p| t.hand_size(p));
        planechase::planeswalk(&mut t.g, P0);
        t.settle();
        t.resolve_all();
        let after = [P0, P1].map(|p| t.hand_size(p));
        assert_eq!([0, 1].map(|i| after[i] - before[i]), drawn, "{foods:?}");
    }
}

#[test]
fn a_player_with_no_creatures_controls_the_fewest() {
    cr!("608.2c");
    interp!("controls-the-most-with-none");
    // Gor Muldrak, Amphinologist: "At the beginning of your end step, each player who controls
    // the fewest creatures creates a 4/3 blue Salamander Warrior creature token."
    supported("Gor Muldrak, Amphinologist");
    let mut t = TestGame::new(3);
    t.battlefield(P0, "Gor Muldrak, Amphinologist");
    t.battlefield(P1, "Grizzly Bears");
    t.set_step(P0, Step::PostcombatMain);
    t.advance_to(P0, Step::End);
    t.resolve_all();
    let salamanders = [P0, P1, P2].map(|p| {
        t.g.permanents()
            .filter(|o| o.controller == p && o.chars.has_subtype("Salamander"))
            .count()
    });
    assert_eq!(salamanders, [0, 0, 1]);
}
