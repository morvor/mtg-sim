//! CR 609.4b in the automatic payment (`automatic-mana-payment`): mana spent as though it
//! were mana of another type is planned as the type it pays, but made as its own type.
//! "Add three mana of any one color." (Gilded Lotus) makes mana of one color, which may then
//! be spent as though it were another (Sunglasses of Urza: "You may spend white mana as
//! though it were red mana."): the Lotus is made as the one color that may be spent as every
//! symbol planned for it, and a source that makes one of several types is asked for the type
//! that pays, not the type it's spent as.

use mtg_engine::decision::{Action, Decision};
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
fn gilded_lotus_white_mana_pays_lightning_helix_with_sunglasses_of_urza() {
    cr!("609.4b", "601.2g", "601.2h", "605.3a");
    interp!("automatic-mana-payment");
    let mut t = main_phase();
    let lotus = t.battlefield(P0, "Gilded Lotus");
    let helix = t.hand(P0, "Lightning Helix");
    // Without the Sunglasses, one color can't pay {R}{W}.
    assert!(!offered(&mut t, P0, helix));
    t.battlefield(P0, "Sunglasses of Urza");
    t.g.recompute();
    // {W}{W}{W}: one white pays {R} as though it were red.
    assert!(offered(&mut t, P0, helix));
    t.cast(P0, helix).target(Entity::Player(P1)).go();
    t.resolve_all();
    assert_eq!(t.life(P1), 17);
    assert_eq!(t.life(P0), 23);
    assert!(t.g.obj(t.g.current(lotus)).tapped);
    // The Lotus made {W}{W}{W}, not {R}{R}{R} (which couldn't pay {W}): one {W} is left.
    let pool = &t.g.player(P0).mana_pool;
    assert_eq!((pool.total(), pool.count(ManaType::W)), (1, 1));
    // Not {G}{U}: no one color may be spent as both.
    let oracle = t.hand(P0, "Coiling Oracle");
    t.g.players[P0.idx()].mana_pool = Default::default();
    t.g.untap(t.g.current(lotus));
    assert!(!offered(&mut t, P0, oracle));
    assert!(t.cast(P0, oracle).try_go().is_err());
}

#[test]
fn a_dual_land_planned_to_pay_red_with_sunglasses_of_urza_is_tapped_for_white() {
    cr!("609.4b", "601.2g", "605.3a");
    interp!("automatic-mana-payment");
    // Azorius Guildgate ("{T}: Add {W} or {U}.") pays Lightning Bolt's {R} only as white
    // mana: the payment makes {W}, with no question that could make {U} instead.
    let mut t = main_phase();
    t.battlefield(P0, "Sunglasses of Urza");
    t.battlefield(P0, "Azorius Guildgate");
    let bolt = t.hand(P0, "Lightning Bolt");
    t.g.recompute();
    assert!(offered(&mut t, P0, bolt));
    // An agent asked which type to make would be free to answer {U}.
    t.answer(P0, DecisionKind::Option, Answer::Index(1));
    t.cast(P0, bolt).target(Entity::Player(P1)).go();
    t.resolve_all();
    assert_eq!(t.life(P1), 17);
    assert!(!t.asked().iter().any(|(_, d)| matches!(
        d,
        Decision::ChooseOption { prompt, .. } if prompt == "Choose mana type"
    )));
}
