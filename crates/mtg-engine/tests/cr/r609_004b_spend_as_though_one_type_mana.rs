//! CR 609.4b in the automatic payment (`automatic-mana-payment`): mana spent as though it
//! were mana of another type is planned as the type it pays, but made as its own type.
//! "Add three mana of any one color." (Gilded Lotus) makes mana of one color, which may then
//! be spent as though it were another (Sunglasses of Urza: "You may spend white mana as
//! though it were red mana."): the Lotus is made as the one color that may be spent as every
//! symbol planned for it, and a source that makes one of several types is asked for the type
//! that pays, not the type it's spent as. Mana is spent as though it were another type only
//! where it has to be: a source that can make the type a symbol asks for makes that type, as
//! it would without the as-though effect (609.4b doesn't change what mana was spent, and a
//! spell can tell the difference).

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

#[test]
fn mana_is_spent_as_though_it_were_another_type_only_where_it_has_to_be() {
    cr!("609.4b", "601.2g", "605.3a");
    interp!("automatic-mana-payment");
    // Under Sunglasses of Urza, Birds of Paradise ("{T}: Add one mana of any color.") pays
    // Firespout's {R/G} with red mana, not with white spent as though it were red: Firespout
    // ({2}{R/G}: "... deals 3 damage to each creature without flying if {R} was spent to
    // cast this spell and 3 damage to each creature with flying if {G} was spent to cast
    // this spell.") sees the red, and only the red.
    let mut t = main_phase();
    t.battlefield(P0, "Sunglasses of Urza");
    let birds = t.battlefield(P0, "Birds of Paradise");
    t.lands(P0, "Wastes", 2);
    let bears = t.battlefield(P1, "Grizzly Bears");
    let spout = t.hand(P0, "Firespout");
    t.g.recompute();
    t.cast(P0, spout).go();
    assert!(t.g.obj(t.g.current(birds)).tapped);
    t.resolve_all();
    assert!(!t.on_battlefield(bears));
    assert!(t.on_battlefield(birds));
    // Gilded Lotus makes {R}{R}{R} for Lightning Bolt, as it would without the Sunglasses,
    // not {W}{W}{W}.
    let mut t = main_phase();
    t.battlefield(P0, "Sunglasses of Urza");
    t.battlefield(P0, "Gilded Lotus");
    let bolt = t.hand(P0, "Lightning Bolt");
    t.g.recompute();
    t.cast(P0, bolt).target(Entity::Player(P1)).go();
    let pool = &t.g.player(P0).mana_pool;
    assert_eq!((pool.total(), pool.count(ManaType::R)), (2, 2));
}

#[test]
fn gilded_lotus_makes_white_mana_for_colored_symbols_under_celestial_dawn() {
    cr!("609.4b", "601.2g", "605.3a");
    interp!("automatic-mana-payment");
    ruling!(
        "Celestial Dawn",
        "However, any colored mana may be spent only on the colorless part of costs."
    );
    // Celestial Dawn: "You may spend white mana as though it were mana of any color. You may
    // spend other mana only as though it were colorless mana." Gilded Lotus's one color
    // pays Coiling Oracle's {G}{U} only as white: green or blue mana would pay only generic
    // mana.
    let mut t = main_phase();
    t.battlefield(P0, "Celestial Dawn");
    let lotus = t.battlefield(P0, "Gilded Lotus");
    let oracle = t.hand(P0, "Coiling Oracle");
    t.g.recompute();
    assert!(offered(&mut t, P0, oracle));
    t.cast(P0, oracle).go();
    assert!(t.g.obj(t.g.current(lotus)).tapped);
    assert!(t
        .g
        .stack
        .iter()
        .any(|id| t.g.obj(*id).chars.name.as_str() == "Coiling Oracle"));
    let pool = &t.g.player(P0).mana_pool;
    assert_eq!((pool.total(), pool.count(ManaType::W)), (1, 1));
}
