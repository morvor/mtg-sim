//! Huge announced values: no panics, checked arithmetic, unpayable rather than wrapped.

use crate::helpers::*;
use mtg_costs_ref::*;
use mtg_data::cr;

#[test]
fn huge_x_is_unpayable_not_a_panic() {
    cr!("107.3a", "118.3");
    let mut g = Game::two_player();
    lands(&mut g, P0, 10, &[ManaType::R; 3]);
    // Endless One ({X}) with X = 2^64 - 1: the total fits exactly; no resources pay it.
    let endless = card(3, "Endless One", "{X}", &[CardType::Creature]);
    let out = total(&g, &endless, Zone::Hand, &ann_x(u64::MAX));
    assert_eq!(out.total.mana.generic, u64::MAX);
    assert_eq!(out.mana_value, u64::MAX);
    assert!(!can_pay(&g, &out.total).unwrap());
    assert!(payment_shapes(&g, &out.total, ShapeOptions::default())
        .unwrap()
        .is_empty());
    put_in_hand(&mut g, endless);
    assert_eq!(
        cast(&g, P0, ObjId(3), &ann_x(u64::MAX), &mut Policy::First).unwrap_err(),
        CastError::Pay(PayError::Unpayable)
    );
    // Fireball ({X}{R}) with that X: 2^64 mana in all doesn't fit (reading 27).
    let fb = card(1, "Fireball", "{X}{R}", &[CardType::Sorcery]);
    assert_eq!(
        try_total(&g, &fb, Zone::Hand, &ann_x(u64::MAX)).unwrap_err(),
        CostError::Overflow
    );
    put_in_hand(&mut g, fb.clone());
    assert_eq!(
        cast(&g, P0, ObjId(1), &ann_x(u64::MAX), &mut Policy::First).unwrap_err(),
        CastError::Cost(CostError::Overflow)
    );
    // {X}{X} with X past half of u64: the generic component doesn't fit.
    let xx = card(2, "Double", "{X}{X}{R}", &[CardType::Sorcery]);
    assert_eq!(
        try_total(&g, &xx, Zone::Hand, &ann_x(u64::MAX / 2 + 1)).unwrap_err(),
        CostError::Overflow
    );
    // Reduced by {1}, the total fits again; the mana value (2^64) saturates.
    let mut helm_game = g.clone();
    helm_game.add_permanent(static_perm(
        61,
        P1,
        "Helm of Awakening",
        &[CardType::Artifact],
        CostEffect::spells(SpellScope::default(), less(1)),
    ));
    let out = total(&helm_game, &fb, Zone::Hand, &ann_x(u64::MAX));
    assert_eq!(out.total.mana.generic, u64::MAX - 1);
    assert_eq!(out.total.mana.colored[Color::R.index()], 1);
    assert_eq!(out.mana_value, u64::MAX, "mana value saturates");
    assert!(!can_pay(&helm_game, &out.total).unwrap());
    // An increase on top of a maximal X overflows the generic component.
    g.add_permanent(static_perm(
        60,
        P1,
        "Sphere of Resistance",
        &[CardType::Artifact],
        CostEffect::spells(SpellScope::default(), more(1)),
    ));
    assert_eq!(
        try_total(&g, &endless_card(), Zone::Hand, &ann_x(u64::MAX)).unwrap_err(),
        CostError::Overflow
    );
}

fn endless_card() -> Card {
    card(3, "Endless One", "{X}", &[CardType::Creature])
}

#[test]
fn many_symbols_display_compactly() {
    cr!("107.4");
    let g = Game::two_player();
    let mut c = card(1, "Many", "{W}", &[CardType::Sorcery]);
    c.additional_costs
        .push(AddCostDef::multikicker(CostSpec::mana(mc("{W}{S}"))));
    let a = Announcement {
        additional: vec![99],
        ..ann()
    };
    let tc = total(&g, &c, Zone::Hand, &a).total;
    assert_eq!(tc.mana.colored[Color::W.index()], 100);
    assert_eq!(tc.mana.to_string(), "{S}×99{W}×100");
    let a = Announcement {
        additional: vec![2],
        ..ann()
    };
    assert_eq!(mana_str(&g, &c, Zone::Hand, &a), "{S}{S}{W}{W}{W}");
}

#[test]
fn huge_multikicker_and_any_amount() {
    cr!("702.33c", "118.8");
    let g = Game::two_player();
    let mut chalice = card(1, "Everflowing Chalice", "{0}", &[CardType::Artifact]);
    chalice
        .additional_costs
        .push(AddCostDef::multikicker(CostSpec::mana(mc("{2}"))));
    let a = Announcement {
        additional: vec![u64::MAX],
        ..ann()
    };
    assert_eq!(
        try_total(&g, &chalice, Zone::Hand, &a).unwrap_err(),
        CostError::Overflow
    );
    // A hybrid multikicker needs one announcement per symbol paid: a huge count is refused
    // without looping.
    let mut hyb = card(2, "Hybrid Kicker", "{1}", &[CardType::Artifact]);
    hyb.additional_costs
        .push(AddCostDef::multikicker(CostSpec::mana(mc("{G/W}"))));
    let a = Announcement {
        additional: vec![u64::MAX],
        ..ann()
    };
    assert!(matches!(
        try_total(&g, &hyb, Zone::Hand, &a),
        Err(CostError::HybridChoices { .. })
    ));
    // Multikicker with a sacrifice: the count doesn't fit in a u32.
    let mut sac = card(3, "Sac Kicker", "{1}", &[CardType::Sorcery]);
    sac.additional_costs
        .push(AddCostDef::multikicker(CostSpec::nothing().with(
            NonManaCost::Sacrifice {
                filter: Filter::any(),
                count: 1,
            },
        )));
    let a = Announcement {
        additional: vec![u64::from(u32::MAX) + 1],
        ..ann()
    };
    assert_eq!(
        try_total(&g, &sac, Zone::Hand, &a).unwrap_err(),
        CostError::Overflow
    );
}

#[test]
fn huge_reductions_and_counts_saturate() {
    cr!("601.2f");
    let mut g = Game::two_player();
    let mut c = card(1, "Thing", "{5}{R}", &[CardType::Sorcery]);
    c.self_effects
        .push(CostEffect::this_spell(EffectKind::ReduceGeneric {
            amount: u64::MAX,
            per: Count::Fixed(u64::MAX),
            max: None,
            floor_one: false,
        }));
    c.self_effects
        .push(CostEffect::this_spell(EffectKind::ReduceMana {
            cost: mc("{R}{2}"),
            per: Count::Fixed(u64::MAX),
            colored_only: false,
        }));
    assert_eq!(mana_str(&g, &c, Zone::Hand, &ann()), "{0}");
    // Total power at the extremes of i64 is summed exactly: 2 × (2^63 − 1) − 2^63 is
    // positive (a saturating sum would reach −1 and reduce nothing), and a negative total
    // reduces nothing.
    g.add_permanent(creature(20, P0, "Huge", &[], i64::MAX));
    g.add_permanent(creature(21, P0, "Huge", &[], i64::MAX));
    g.add_permanent(creature(22, P0, "Tiny", &[], i64::MIN));
    let mut gh = card(2, "Ghalta", "{10}{G}{G}", &[CardType::Creature]);
    gh.self_effects
        .push(CostEffect::this_spell(EffectKind::ReduceGeneric {
            amount: 1,
            per: Count::TotalPower(Filter::types(&[CardType::Creature]).yours()),
            max: None,
            floor_one: false,
        }));
    assert_eq!(mana_str(&g, &gh, Zone::Hand, &ann()), "{G}{G}");
    g.permanent_mut(ObjId(21)).unwrap().power = i64::MIN;
    assert_eq!(mana_str(&g, &gh, Zone::Hand, &ann()), "{10}{G}{G}");
}

#[test]
fn huge_loyalty_x() {
    cr!("606.4", "107.3a");
    let mut g = Game::two_player();
    let mut p = Permanent::new(20, P0, "Walker", &[CardType::Planeswalker]);
    p.counters.insert("loyalty".into(), u64::MAX);
    p.abilities.push(ActivatedAbility::new(
        "minusX",
        CostSpec::nothing().with_loyalty_minus_x(),
    ));
    g.add_permanent(p);
    assert_eq!(
        ability_total_cost(&g, P0, ObjId(20), 0, &ann_x(u64::MAX), &mut Policy::First).unwrap_err(),
        CostError::Overflow
    );
    let x = i64::MAX as u64;
    let out = activate(&g, P0, ObjId(20), 0, &ann_x(x), &mut Policy::First).unwrap();
    assert_eq!(
        out.game.permanent(ObjId(20)).unwrap().counter("loyalty"),
        u64::MAX - x
    );
}

#[test]
fn huge_life_costs() {
    cr!("119.4", "118.3");
    let mut g = Game::two_player();
    let mut d = card(1, "Toxic Deluge", "{2}{B}", &[CardType::Sorcery]);
    d.additional_costs.push(AddCostDef::mandatory(
        CostSpec::nothing().with_life(Amount::X),
    ));
    lands(&mut g, P0, 10, &[ManaType::B; 3]);
    let tc = total(&g, &d, Zone::Hand, &ann_x(u64::MAX)).total;
    assert!(!can_pay(&g, &tc).unwrap());
    g.player_mut(P0).unwrap().life = i64::MAX;
    let tc = total(&g, &d, Zone::Hand, &ann_x(i64::MAX as u64)).total;
    let p = pay(&g, &tc, &mut Policy::First).unwrap();
    assert_eq!(p.game.player(P0).unwrap().life, 0);
}
