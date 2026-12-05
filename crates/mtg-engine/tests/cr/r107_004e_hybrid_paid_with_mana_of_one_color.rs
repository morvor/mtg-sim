//! CR 107.4e in the automatic payment (`automatic-mana-payment`): a hybrid symbol can be paid
//! with mana of either of its halves, so mana of one color ("Add three mana of any one
//! color.", Gilded Lotus, `ManaSource::one_type`) pays a hybrid symbol as whichever half the
//! rest of that mana pays: the planner tries both halves, not only the first.

use crate::r105_util::{put_in_hand, vanilla};
use mtg_engine::decision::Action;
use mtg_engine::mana::ManaType;
use mtg_engine::object::CastMethod;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::*;

fn main_phase() -> TestGame {
    let mut t = TestGame::new(2);
    t.set_step(P0, Step::PrecombatMain);
    t
}

/// Whether casting `card` is among `p`'s legal actions.
fn offered(t: &mut TestGame, p: PlayerId, card: ObjectId) -> bool {
    t.g.turn.priority = Some(p);
    let card = t.g.current(card);
    t.g.legal_actions(p).contains(&Action::Cast {
        card,
        method: CastMethod::Normal,
    })
}

#[test]
fn gilded_lotus_pays_toluz_hybrid_symbols_as_blue() {
    cr!("107.4e", "601.2g", "605.3a");
    interp!("automatic-mana-payment");
    // Toluz, Clever Conductor ({W/U}{U}{U/B}): {U}{U}{U} pays every symbol. The {U} is
    // planned first, so the Lotus's one color is blue before the hybrid symbols' first
    // halves ({W}, {U}) come up.
    let mut t = main_phase();
    let lotus = t.battlefield(P0, "Gilded Lotus");
    let toluz = t.hand(P0, "Toluz, Clever Conductor");
    assert!(offered(&mut t, P0, toluz));
    t.cast(P0, toluz).go();
    assert!(t.g.obj(t.g.current(lotus)).tapped);
    assert_eq!(t.g.player(P0).mana_pool.total(), 0);
    t.resolve_all();
    assert_eq!(t.named_on_battlefield("Toluz, Clever Conductor").len(), 1);
}

#[test]
fn mana_of_one_color_pays_the_hybrid_half_the_rest_of_it_pays() {
    cr!("107.4e", "601.2g");
    interp!("automatic-mana-payment");
    // {W/U}{U/B}: Gilded Lotus paying the first symbol as {W} leaves no color for the
    // second, so it's paid as {U}: the Lotus makes {U}{U}{U}, one left.
    let mut t = main_phase();
    t.battlefield(P0, "Gilded Lotus");
    let bear = put_in_hand(&mut t, P0, vanilla("Hybrid Bear", "{W/U}{U/B}", 2, 2));
    assert!(offered(&mut t, P0, bear));
    t.cast(P0, bear).go();
    let pool = &t.g.player(P0).mana_pool;
    assert_eq!((pool.total(), pool.count(ManaType::U)), (1, 1));
    // No one color pays {W/U}{B/R}.
    let mut t = main_phase();
    t.battlefield(P0, "Gilded Lotus");
    let bear = put_in_hand(&mut t, P0, vanilla("Hybrid Bear", "{W/U}{B/R}", 2, 2));
    assert!(!offered(&mut t, P0, bear));
    assert!(t.cast(P0, bear).try_go().is_err());
}
