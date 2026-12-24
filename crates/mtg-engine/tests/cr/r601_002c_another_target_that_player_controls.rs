//! "Another target creature that player controls": whether a spell can be cast with targets
//! one of which is described by another (CR 601.2c).

use mtg_engine::card::card;
use mtg_engine::decision::Action;
use mtg_engine::object::CastMethod;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::*;

#[test]
fn a_spell_is_offered_when_some_first_target_leaves_another_one() {
    // Mutiny: "Target creature an opponent controls deals damage equal to its power to another
    // target creature that player controls." Breaking of the Fellowship: the same, "The Ring
    // tempts you."
    cr!("601.2c", "115.3");
    for (name, land, n) in [
        ("Mutiny", "Mountain", 1),
        ("Breaking of the Fellowship", "Mountain", 2),
    ] {
        assert!(card(name).is_fully_supported());
        // The creatures of P0, P1 and P2, and whether it can be cast.
        for (yours, first, second, can) in [
            (0, 2, 0, true),
            (0, 0, 2, true),
            (0, 1, 0, false),
            (0, 1, 1, false),
            (2, 1, 1, false),
            (2, 0, 0, false),
        ] {
            let mut t = TestGame::new(3);
            t.set_step(P0, Step::PrecombatMain);
            t.lands(P0, land, n);
            let mut bears = vec![];
            for (p, k) in [(P0, yours), (P1, first), (P2, second)] {
                for _ in 0..k {
                    bears.push(t.battlefield(p, "Grizzly Bears"));
                }
            }
            let c = t.hand(P0, name);
            let cast = Action::Cast {
                card: c,
                method: CastMethod::Normal,
            };
            let at = (yours, first, second);
            assert_eq!(t.g.legal_actions(P0).contains(&cast), can, "{name}: {at:?}");
            if can {
                t.cast(P0, c).target(bears[0]).target(bears[1]).go();
                t.resolve_all();
                assert!(t.on_battlefield(bears[0]) && !t.on_battlefield(bears[1]));
            }
        }
    }
}
