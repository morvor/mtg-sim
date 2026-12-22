//! North Star (compiled; was hand-written: `GameRule::SpendAnyTypeForOneSpell`): "{4}, {T}: For one spell this
//! turn, you may spend mana as though it were mana of any type to pay that spell's mana
//! cost. (Additional costs are still paid normally.)"

use mtg_engine::object::Zone;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::*;

/// P0 in their main phase activates North Star with four Mountains, and has `more`
/// untapped Mountains left.
fn activated(more: usize) -> TestGame {
    let mut t = TestGame::new(2);
    t.set_step(P0, Step::PrecombatMain);
    let star = t.battlefield(P0, "North Star");
    t.lands(P0, "Mountain", 4);
    t.activate(P0, star, 0, &[]).unwrap();
    t.resolve_all();
    assert!(t.obj_now(star).tapped);
    t.lands(P0, "Mountain", more);
    t
}

#[test]
fn north_star_compiles() {
    let def = mtg_engine::card::card("North Star");
    assert!(
        def.unsupported_text().is_empty(),
        "{:?}",
        def.unsupported_text()
    );
}

#[test]
fn one_spell_may_be_paid_for_with_mana_of_any_type_once() {
    cr!("609.4b", "601.2h");
    let mut t = activated(6);
    // Divination ({2}{U}) paid with red mana.
    let div = t.hand(P0, "Divination");
    t.library_top(P0, "Island");
    t.library_top(P0, "Island");
    t.answer_yes(P0, true);
    t.cast(P0, div).go();
    t.resolve_all();
    assert!(t.in_graveyard(P0, "Divination"));
    assert_eq!(t.hand_size(P0), 2);
    // The permission is used up: a second blue spell can't be paid for with red mana.
    let div2 = t.hand(P0, "Divination");
    assert!(t.cast(P0, div2).try_go().is_err());
    assert_eq!(t.zone(div2), Zone::Hand(P0));
}

#[test]
fn any_type_includes_colorless_and_the_player_chooses_the_spell() {
    interp!("one-spell-spend-permission");
    cr!("609.4b", "107.4c");
    let mut t = activated(4);
    let bears = t.battlefield(P1, "Grizzly Bears");
    // P0 declines the permission for a red spell it can pay for anyway ...
    let shock = t.hand(P0, "Shock");
    t.answer_yes(P0, false);
    t.cast(P0, shock).target(Entity::Player(P1)).go();
    t.resolve_all();
    assert_eq!(t.life(P1), 18);
    // ... and uses it for Spatial Contortion's {C}, paid with red mana.
    let sc = t.hand(P0, "Spatial Contortion");
    t.answer_yes(P0, true);
    t.cast(P0, sc).target(Entity::Object(bears)).go();
    t.resolve_all();
    assert!(t.in_graveyard(P1, "Grizzly Bears"));
}

#[test]
fn additional_costs_are_still_paid_normally() {
    interp!("one-spell-spend-permission");
    cr!("609.4b", "601.2f");
    // Into the Roil ({1}{U}, kicker {1}{U}) with only red mana: its mana cost may be paid
    // with it, its kicker cost can't, so it isn't offered.
    let mut t = activated(4);
    let bears = t.battlefield(P1, "Grizzly Bears");
    let roil = t.hand(P0, "Into the Roil");
    t.answer_yes(P0, true);
    t.cast(P0, roil)
        .target(Entity::Object(bears))
        .kicked(true)
        .go();
    t.resolve_all();
    assert!(t.in_hand(P1, "Grizzly Bears"));
    assert!(t.hand_size(P0) == 0, "not kicked: no card drawn");

    // With an Island, kicked: the Island pays the kicker's {U}, red mana the rest
    // ({1}{U} of the mana cost as though any type, and the kicker's {1}).
    let mut t = activated(3);
    let island = t.battlefield(P0, "Island");
    let bears = t.battlefield(P1, "Grizzly Bears");
    t.library_top(P0, "Plains");
    let roil = t.hand(P0, "Into the Roil");
    t.answer_yes(P0, true);
    t.cast(P0, roil)
        .target(Entity::Object(bears))
        .kicked(true)
        .go();
    t.resolve_all();
    assert!(t.obj_now(island).tapped);
    assert!(t.in_hand(P1, "Grizzly Bears"));
    assert!(t.in_hand(P0, "Plains"), "kicked: P0 draws a card");
}

#[test]
fn the_permission_lasts_only_this_turn() {
    cr!("609.4b", "514.2");
    let mut t = activated(0);
    t.advance_to(P1, Step::Upkeep);
    t.set_step(P0, Step::PrecombatMain);
    t.lands(P0, "Mountain", 3);
    let div = t.hand(P0, "Divination");
    assert!(t.cast(P0, div).try_go().is_err());
}

#[test]
fn not_for_a_spell_cast_for_an_alternative_cost() {
    interp!("one-spell-spend-permission");
    cr!("118.9", "609.4b");
    // Mulldrifter's evoke cost {2}{U} is paid rather than its mana cost: red mana can't
    // pay its {U}, and the permission isn't used up ...
    let mut t = activated(5);
    let md = t.hand(P0, "Mulldrifter");
    assert!(t
        .cast(P0, md)
        .method(mtg_engine::object::CastMethod::Keyword(
            mtg_engine::keywords::KeywordKind::Evoke
        ))
        .try_go()
        .is_err());
    assert_eq!(t.zone(md), Zone::Hand(P0));
    // ... so it can still pay its mana cost {4}{U} with red mana.
    t.answer_yes(P0, true);
    t.library_top(P0, "Island");
    t.library_top(P0, "Island");
    t.cast(P0, md).go();
    t.resolve_all();
    assert_eq!(t.hand_size(P0), 2, "Mulldrifter entered and drew two cards");
}

#[test]
fn x_in_the_mana_cost_is_generic_and_colored_symbols_are_covered() {
    interp!("one-spell-spend-permission");
    cr!("609.4b", "107.3");
    // Blue Sun's Zenith ({X}{U}{U}{U}) with X=1, paid with four red mana.
    let mut t = activated(4);
    t.library_top(P0, "Island");
    let z = t.hand(P0, "Blue Sun's Zenith");
    t.answer_yes(P0, true);
    t.cast(P0, z).target(Entity::Player(P0)).x(1).go();
    t.resolve_all();
    assert!(t.in_hand(P0, "Island"));
}

#[test]
fn a_phyrexian_symbol_may_be_paid_with_mana_of_any_type_or_still_with_life() {
    interp!("one-spell-spend-permission");
    cr!("107.4f", "609.4b");
    // Gitaxian Probe ({U/P}) with only red mana and 1 life: with the permission, red mana
    // pays its {U/P} (it's a blue mana symbol, CR 107.4f).
    let mut t = activated(1);
    t.g.players[P0.idx()].life = 1;
    t.library_top(P0, "Island");
    let probe = t.hand(P0, "Gitaxian Probe");
    t.answer_yes(P0, true);
    t.cast(P0, probe).target(Entity::Player(P1)).go();
    t.resolve_all();
    assert!(t.in_graveyard(P0, "Gitaxian Probe"));
    assert!(t.in_hand(P0, "Island"));
    assert_eq!(t.life(P0), 1, "paid with red mana, not life");

    // 2 life still pays it: with no untapped land and the permission used for the spell,
    // P0 announces paying 2 life (the way's index stays the one for {U/P}).
    let mut t = activated(0);
    t.library_top(P0, "Island");
    let probe = t.hand(P0, "Gitaxian Probe");
    t.answer_yes(P0, true);
    t.answer(P0, DecisionKind::Option, Answer::Index(2));
    t.cast(P0, probe).target(Entity::Player(P1)).go();
    t.resolve_all();
    assert!(t.in_hand(P0, "Island"));
    assert_eq!(t.life(P0), 18);
}

#[test]
fn a_hybrid_phyrexian_symbol_may_be_paid_with_mana_of_any_type() {
    interp!("one-spell-spend-permission");
    cr!("107.4f", "609.4b");
    // Ajani, Sleeper Agent ({1}{G}{G/W/P}{W}) with four red mana and 1 life.
    let mut t = activated(4);
    t.g.players[P0.idx()].life = 1;
    let ajani = t.hand(P0, "Ajani, Sleeper Agent");
    t.answer_yes(P0, true);
    t.cast(P0, ajani).go();
    t.resolve_all();
    assert_eq!(t.named_on_battlefield("Ajani, Sleeper Agent").len(), 1);
    assert_eq!(t.life(P0), 1);

    // The way announced for {G/W/P} as Ajani was cast (CR 601.2b) still holds under the
    // permission: announced 2 life (the fourth option, after "either way", {G} and {W}),
    // P0 pays 2 life though four red mana could pay the whole cost; announced {W}, mana of
    // any type pays it.
    for (way, life, untapped) in [(3, 18, 1), (2, 20, 0)] {
        let mut t = activated(4);
        let ajani = t.hand(P0, "Ajani, Sleeper Agent");
        t.answer(P0, DecisionKind::Option, Answer::Index(way));
        t.answer_yes(P0, true);
        t.cast(P0, ajani).go();
        t.resolve_all();
        assert_eq!(t.named_on_battlefield("Ajani, Sleeper Agent").len(), 1);
        assert_eq!(t.life(P0), life, "announced way {way}");
        let mountains =
            t.g.permanents()
                .filter(|o| o.chars.name == "Mountain" && !o.tapped)
                .count();
        assert_eq!(mountains, untapped, "announced way {way}");
    }
}

#[test]
fn krrik_still_lets_life_pay_a_black_symbol_mana_of_any_type_may_pay() {
    cr!("609.4b");
    ruling!(
        "K'rrik, Son of Yawgmoth",
        "K'rrik's ability doesn't modify or reduce costs you pay. It changes only how you may pay those costs."
    );
    // Doom Blade ({1}{B}) with K'rrik, the permission and one Mountain: the permission
    // doesn't change the cost, so {B} is still a {B} that K'rrik lets 2 life pay, and the
    // Mountain pays {1}.
    let mut t = activated(1);
    t.battlefield(P0, "K'rrik, Son of Yawgmoth");
    let bears = t.battlefield(P1, "Grizzly Bears");
    let blade = t.hand(P0, "Doom Blade");
    t.answer_yes(P0, true);
    t.cast(P0, blade).target(Entity::Object(bears)).go();
    assert_eq!(t.life(P0), 18);
    t.resolve_all();
    assert!(t.in_graveyard(P1, "Grizzly Bears"));
    // With two Mountains, red mana may pay {B} as well (as mana of any type).
    let mut t = activated(2);
    t.battlefield(P0, "K'rrik, Son of Yawgmoth");
    let bears = t.battlefield(P1, "Grizzly Bears");
    let blade = t.hand(P0, "Doom Blade");
    t.answer_yes(P0, true);
    t.cast(P0, blade).target(Entity::Object(bears)).go();
    t.resolve_all();
    assert!(t.in_graveyard(P1, "Grizzly Bears"));
    assert_eq!(t.life(P0), 20);
}
