//! Huge announced values: no panics, checked arithmetic, unpayable rather than wrapped.

use crate::helpers::*;
use mtg_costs_ref::*;
use mtg_data::cr;

#[test]
fn huge_x_is_unpayable_not_a_panic() {
    cr!("107.3a", "118.3");
    let mut g = Game::two_player();
    lands(&mut g, P0, 10, &[ManaType::R; 3]);
    let fb = card(1, "Fireball", "{X}{R}", &[CardType::Sorcery]);
    let out = total(&g, &fb, Zone::Hand, &ann_x(u64::MAX));
    assert_eq!(out.total.mana.generic, u64::MAX);
    assert_eq!(out.mana_value, u64::MAX, "mana value saturates");
    assert!(!can_pay(&g, &out.total).unwrap());
    assert!(payment_shapes(&g, &out.total, ShapeOptions::default())
        .unwrap()
        .is_empty());
    put_in_hand(&mut g, fb.clone());
    assert_eq!(
        cast(&g, P0, ObjId(1), &ann_x(u64::MAX), &mut Policy::First).unwrap_err(),
        CastError::Pay(PayError::Unpayable)
    );
    // {X}{X} with X past half of u64: the total doesn't fit.
    let xx = card(2, "Double", "{X}{X}{R}", &[CardType::Sorcery]);
    assert_eq!(
        try_total(&g, &xx, Zone::Hand, &ann_x(u64::MAX / 2 + 1)).unwrap_err(),
        CostError::Overflow
    );
    // An increase on top of a maximal X overflows.
    g.add_permanent(static_perm(
        60,
        P1,
        "Sphere of Resistance",
        &[CardType::Artifact],
        CostEffect::spells(SpellScope::default(), more(1)),
    ));
    assert_eq!(
        try_total(&g, &fb, Zone::Hand, &ann_x(u64::MAX)).unwrap_err(),
        CostError::Overflow
    );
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
    // Total power at the extremes of i64 saturates, and a negative total reduces nothing.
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
    let s = mana_str(&g, &gh, Zone::Hand, &ann());
    assert!(s == "{G}{G}" || s == "{10}{G}{G}", "{s}");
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
