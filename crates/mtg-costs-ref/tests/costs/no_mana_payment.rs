//! CR 601.2g: mana abilities are activated during a payment only "if the total cost includes a
//! mana payment" (reading 29). Every entry point: `can_pay`, `payment_shapes`, `pay`, `cast`
//! and `activate`.

use crate::helpers::*;
use mtg_costs_ref::*;
use mtg_data::cr;

/// Lotus Petal: once sacrificed for mana, it's a card in the graveyard.
fn lotus_petal(id: u32) -> Permanent {
    oracle(
        "Lotus Petal",
        "{T}, Sacrifice this artifact: Add one mana of any color.",
    );
    let mut p = artifact(id, P0, "Lotus Petal");
    p.mana_abilities.push(ManaAbility {
        cost: ManaAbilityCost {
            tap: true,
            sacrifice_self: true,
            life: 0,
        },
        outputs: ManaAbility::tap_any_color().outputs,
        restriction: None,
    });
    p
}

/// A spell with this mana cost and "As an additional cost to cast this spell, exile a card
/// from your graveyard."
fn exiler(cost: &str) -> Card {
    let mut c = card(1, "Exiler", cost, &[CardType::Sorcery]);
    c.additional_costs
        .push(AddCostDef::mandatory(CostSpec::nothing().with(
            NonManaCost::ExileFromGraveyard {
                filter: Filter::any(),
                count: 1,
            },
        )));
    c
}

fn all_shapes(g: &Game, tc: &TotalCost) -> Vec<PaymentShape> {
    let opts = ShapeOptions {
        minimal: false,
        ..ShapeOptions::default()
    };
    payment_shapes(g, tc, opts).unwrap()
}

/// All entry points agree that the cost can't be paid.
fn assert_unpayable(g: &Game, c: &Card, a: &Announcement) {
    let tc = total(g, c, Zone::Hand, a).total;
    assert!(tc.mana.is_zero(), "{}", tc.mana);
    assert_eq!(can_pay(g, &tc), Ok(false));
    assert!(all_shapes(g, &tc).is_empty());
    assert_eq!(
        pay(g, &tc, &mut Policy::First).unwrap_err(),
        PayError::Unpayable
    );
    let mut g = g.clone();
    put_in_hand(&mut g, c.clone());
    assert_eq!(
        cast(&g, P0, c.id, a, &mut Policy::First).unwrap_err(),
        CastError::Pay(PayError::Unpayable)
    );
}

fn assert_petal_pays(g: &Game, c: &Card, a: &Announcement) {
    let tc = total(g, c, Zone::Hand, a).total;
    assert!(!tc.mana.is_zero());
    assert_eq!(can_pay(g, &tc), Ok(true));
    let p = pay(g, &tc, &mut Policy::First).unwrap();
    assert_eq!(p.shape.mana_abilities.len(), 1);
    assert_eq!(p.shape.exiled_from_graveyard, vec![ObjId(20)]);
}

#[test]
fn a_cost_of_zero_activates_no_mana_ability() {
    cr!("601.2g", "118.2", "107.4d", "118.5", "605.3a");
    let mut g = Game::two_player();
    g.add_permanent(lotus_petal(20));
    // With {1}, Lotus Petal pays the mana and is then the card exiled from the graveyard.
    assert_petal_pays(&g, &exiler("{1}"), &ann());
    // With {0} there is no mana payment, so it can't be sacrificed for mana.
    assert_unpayable(&g, &exiler("{0}"), &ann());
    // Nor for a spell cast without paying its mana cost.
    let mut free = exiler("{1}");
    free.alt_costs
        .push(AltCostDef::new("free", AltBase::WithoutPayingManaCost));
    let a = Announcement {
        alternative: Some(0),
        ..ann()
    };
    assert_unpayable(&g, &free, &a);
    // With a card already in the graveyard the {0} spell can be cast, and nothing is asked
    // about the Petal or a land, not even among the shapes that waste mana.
    put_in_graveyard(&mut g, card(100, "Card", "{1}", &[CardType::Artifact]));
    lands(&mut g, P0, 10, &[ManaType::G]);
    let tc = total(&g, &exiler("{0}"), Zone::Hand, &ann()).total;
    let sh = all_shapes(&g, &tc);
    assert_eq!(sh.len(), 1, "{sh:?}");
    assert!(sh[0].mana_abilities.is_empty());
    let p = pay(&g, &tc, &mut Policy::First).unwrap();
    assert_eq!(p.trace.len(), 1);
    assert!(matches!(
        p.trace[0].decision.kind,
        DecisionKind::ChooseObject { .. }
    ));
    assert!(!p.game.permanent(ObjId(20)).unwrap().tapped);
}

#[test]
fn a_mana_cost_reduced_to_zero_activates_no_mana_ability() {
    cr!("601.2f", "601.2g", "118.7");
    let mut g = Game::two_player();
    g.add_permanent(lotus_petal(20));
    assert_petal_pays(&g, &exiler("{1}"), &ann());
    g.add_permanent(static_perm(
        60,
        P0,
        "Helm of Awakening",
        &[CardType::Artifact],
        CostEffect::spells(SpellScope::default(), less(1)),
    ));
    assert_unpayable(&g, &exiler("{1}"), &ann());
}

/// How a Phyrexian symbol is paid is announced (601.2b) before the total cost is determined
/// (601.2f): announced as 2 life, it leaves no mana payment.
#[test]
fn phyrexian_symbols_all_paid_with_life_are_no_mana_payment() {
    cr!("107.4f", "118.13a", "601.2b", "601.2f", "601.2g");
    let mut g = Game::two_player();
    g.add_permanent(lotus_petal(20));
    let with = |phyrexian: Vec<PhyPay>| Announcement { phyrexian, ..ann() };
    let c = exiler("{B/P}{B/P}");
    let black = PhyPay::Mana(Color::B);
    assert_petal_pays(&g, &c, &with(vec![black, PhyPay::Life]));
    assert_unpayable(&g, &c, &with(vec![PhyPay::Life, PhyPay::Life]));
}

/// Convoke, improvise and delve apply once the total cost is determined (702.51b, 702.66b,
/// 702.126b): the total cost still includes a mana payment when they pay all of it.
#[test]
fn a_mana_payment_convoke_pays_for_still_allows_mana_abilities() {
    cr!("601.2g", "702.51a", "702.51b", "118.3a");
    let mut g = Game::two_player();
    g.add_permanent(lotus_petal(20));
    g.add_permanent(creature(30, P0, "Bear", &[Color::G], 2));
    let mut c = exiler("{1}");
    c.convoke = true;
    let tc = total(&g, &c, Zone::Hand, &ann()).total;
    assert!(all_shapes(&g, &tc).iter().any(|s| s.convoked.len() == 1
        && s.exiled_from_graveyard == vec![ObjId(20)]
        && s.mana_left.len() == 1));
}

/// 602.2b: activating an ability follows 601.2g too. A permanent tapped for mana can pay
/// `{1}, {Q}`, but not `{Q}` alone.
#[test]
fn activation_costs_without_mana_activate_no_mana_ability() {
    cr!("601.2g", "602.2b", "107.6");
    let mut g = Game::two_player();
    let mut p = artifact(20, P0, "Untapper");
    p.mana_abilities.push(ManaAbility::tap_for(&[ManaType::C]));
    p.abilities.push(ActivatedAbility::new(
        "mana",
        CostSpec::mana(mc("{1}")).with(NonManaCost::UntapSelf),
    ));
    p.abilities.push(ActivatedAbility::new(
        "free",
        CostSpec::nothing().with(NonManaCost::UntapSelf),
    ));
    g.add_permanent(p);
    let try_it = |g: &Game, i: usize| activate(g, P0, ObjId(20), i, &ann(), &mut Policy::First);
    let out = try_it(&g, 0).unwrap();
    assert_eq!(out.payment.shape.mana_abilities.len(), 1);
    assert_eq!(out.payment.shape.untapped, vec![ObjId(20)]);
    assert_eq!(
        try_it(&g, 1).unwrap_err(),
        ActivationError::Pay(PayError::Unpayable)
    );
    g.permanent_mut(ObjId(20)).unwrap().tapped = true;
    assert!(try_it(&g, 1).is_ok());
}
