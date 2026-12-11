//! Reductions by mana symbols (CR 118.7b–g), hybrid and Phyrexian announcements, and
//! readings of the README exercised directly.

use crate::helpers::*;
use mtg_costs_ref::*;
use mtg_data::cr;

fn reducer(cost: &str, colored_only: bool) -> Permanent {
    static_perm(
        60,
        P0,
        "Reducer",
        &[CardType::Artifact],
        CostEffect::spells(
            SpellScope::default(),
            EffectKind::ReduceMana {
                cost: mc(cost),
                per: Count::One,
                colored_only,
            },
        ),
    )
}

fn totals(g: &Game, c: &Card) -> Vec<String> {
    let s = SpellCast {
        game: g,
        caster: P0,
        card: c,
        zone: Zone::Hand,
    };
    let mut v: Vec<String> = all_spell_total_costs(&s, &ann())
        .unwrap()
        .iter()
        .map(|t| t.mana.to_string())
        .collect();
    v.sort();
    v
}

#[test]
fn colored_and_colorless_reductions_spill_into_generic() {
    cr!("118.7b", "118.7c", "118.7d");
    let mut g = Game::two_player();
    g.add_permanent(reducer("{W}", false));
    assert_eq!(
        mana_str(
            &g,
            &card(1, "A", "{2}{W}", &[CardType::Sorcery]),
            Zone::Hand,
            &ann()
        ),
        "{2}"
    );
    assert_eq!(
        mana_str(
            &g,
            &card(2, "B", "{2}{U}", &[CardType::Sorcery]),
            Zone::Hand,
            &ann()
        ),
        "{1}{U}"
    );
    let mut g = Game::two_player();
    g.add_permanent(reducer("{C}{C}", false));
    assert_eq!(
        mana_str(
            &g,
            &card(3, "C", "{2}{C}", &[CardType::Artifact]),
            Zone::Hand,
            &ann()
        ),
        "{1}"
    );
    assert_eq!(
        mana_str(
            &g,
            &card(4, "D", "{3}", &[CardType::Artifact]),
            Zone::Hand,
            &ann()
        ),
        "{1}"
    );
}

#[test]
fn hybrid_reduction_half_is_chosen() {
    cr!("118.7e", "601.2f");
    let mut g = Game::two_player();
    g.add_permanent(reducer("{W/U}", false));
    // Choosing {W} reduces the {W}; choosing {U} (not required) reduces generic.
    assert_eq!(
        totals(&g, &card(1, "A", "{1}{W}", &[CardType::Sorcery])),
        vec!["{1}", "{W}"]
    );
    let mut g = Game::two_player();
    g.add_permanent(reducer("{2/W}", false));
    assert_eq!(
        totals(&g, &card(2, "B", "{3}{W}", &[CardType::Sorcery])),
        vec!["{1}{W}", "{3}"]
    );
    // The decision is recorded.
    let s_card = card(3, "C", "{1}{W}", &[CardType::Sorcery]);
    let s = SpellCast {
        game: &g,
        caster: P0,
        card: &s_card,
        zone: Zone::Hand,
    };
    let out = spell_total_cost(
        &s,
        &ann(),
        &mut Policy::scripted([Choice::ReductionHalf(HybridHalf::Color(Color::W))]),
    )
    .unwrap();
    assert_eq!(out.total.mana.to_string(), "{1}");
    assert_eq!(out.trace.len(), 1);
}

#[test]
fn phyrexian_and_snow_reductions() {
    cr!("118.7f", "118.7g");
    let mut g = Game::two_player();
    g.add_permanent(reducer("{B/P}", false));
    assert_eq!(
        mana_str(
            &g,
            &card(1, "A", "{1}{B}", &[CardType::Sorcery]),
            Zone::Hand,
            &ann()
        ),
        "{1}"
    );
    assert_eq!(
        mana_str(
            &g,
            &card(2, "B", "{1}{R}", &[CardType::Sorcery]),
            Zone::Hand,
            &ann()
        ),
        "{R}"
    );
    // A Phyrexian symbol announced as 2 life isn't mana: a {B} reduction doesn't touch it
    // (reading 13).
    let life = Announcement {
        phyrexian: vec![PhyPay::Life],
        ..ann()
    };
    let tc = total(
        &g,
        &card(3, "C", "{1}{B/P}", &[CardType::Sorcery]),
        Zone::Hand,
        &life,
    )
    .total;
    assert_eq!((tc.mana.to_string(), tc.life), ("{0}".to_string(), 2));
    // A hybrid Phyrexian reduction is either of its colors (reading 13).
    let mut g = Game::two_player();
    g.add_permanent(reducer("{B/G/P}", true));
    assert_eq!(
        totals(&g, &card(4, "D", "{1}{B}{G}", &[CardType::Sorcery])),
        vec!["{1}{B}", "{1}{G}"]
    );
}

#[test]
fn hybrid_phyrexian_and_colorless_hybrid_announcements() {
    cr!("107.4", "107.4e", "107.4f", "601.2b");
    let g = Game::two_player();
    let c = card(1, "Ajani-ish", "{1}{G/W/P}", &[CardType::Sorcery]);
    let with = |p: PhyPay| Announcement {
        phyrexian: vec![p],
        ..ann()
    };
    assert_eq!(
        mana_str(&g, &c, Zone::Hand, &with(PhyPay::Mana(Color::G))),
        "{1}{G}"
    );
    assert_eq!(
        mana_str(&g, &c, Zone::Hand, &with(PhyPay::Mana(Color::W))),
        "{1}{W}"
    );
    assert_eq!(total(&g, &c, Zone::Hand, &with(PhyPay::Life)).total.life, 2);
    assert!(try_total(&g, &c, Zone::Hand, &with(PhyPay::Mana(Color::U))).is_err());
    let ul = card(2, "Ulalek-ish", "{C/W}", &[CardType::Creature]);
    let h = |x: HybridHalf| Announcement {
        hybrid: vec![x],
        ..ann()
    };
    assert_eq!(
        mana_str(&g, &ul, Zone::Hand, &h(HybridHalf::Colorless)),
        "{C}"
    );
    assert_eq!(
        mana_str(&g, &ul, Zone::Hand, &h(HybridHalf::Color(Color::W))),
        "{W}"
    );
}

#[test]
fn trinisphere_with_omniscience() {
    // Reading 9: "without paying its mana cost" costs {0}, less than three: {3}.
    cr!("601.2f");
    let mut g = Game::two_player();
    g.add_permanent(static_perm(
        60,
        P1,
        "Trinisphere",
        &[CardType::Artifact],
        CostEffect::spells(SpellScope::default(), EffectKind::MinimumTotalMana(3)),
    ));
    let mut alt = AltCostDef::new("Omniscience", AltBase::WithoutPayingManaCost);
    alt.zone = Some(Zone::Hand);
    let scope = SpellScope {
        spell: Filter::any().yours(),
        ..SpellScope::default()
    };
    g.add_permanent(static_perm(
        61,
        P0,
        "Omniscience",
        &[CardType::Enchantment],
        CostEffect::spells(scope, EffectKind::GrantAlternative(alt)),
    ));
    let c = card(1, "Big", "{9}{U}", &[CardType::Sorcery]);
    let a = Announcement {
        alternative: Some(0),
        ..ann()
    };
    assert_eq!(mana_str(&g, &c, Zone::Hand, &a), "{3}");
    // An unpayable cost stays unpayable (118.6a).
    let none = Card::new(2, P0, "No Cost", None, &[CardType::Sorcery]);
    assert!(total(&g, &none, Zone::Hand, &ann()).total.unpayable);
}

#[test]
fn convoke_then_sacrifice_the_same_creature() {
    // Reading 7: tapping a creature for convoke and then sacrificing it are both costs paid
    // in 601.2h, in any order.
    cr!("601.2h", "702.51a");
    let mut g = Game::two_player();
    g.add_permanent(creature(20, P0, "Only Creature", &[Color::B], 1));
    let mut c = card(1, "Convoke Reap", "{1}{B}", &[CardType::Instant]);
    c.convoke = true;
    c.additional_costs
        .push(AddCostDef::mandatory(CostSpec::nothing().with(
            NonManaCost::Sacrifice {
                filter: Filter::types(&[CardType::Creature]),
                count: 1,
            },
        )));
    lands(&mut g, P0, 10, &[ManaType::B]);
    put_in_hand(&mut g, c);
    let out = cast(&g, P0, ObjId(1), &ann(), &mut Policy::First).unwrap();
    assert_eq!(out.payment.shape.convoked.len(), 1);
    assert_eq!(out.payment.shape.sacrificed, vec![ObjId(20)]);
}

#[test]
fn a_mana_ability_is_activated_at_most_once_per_payment() {
    // Reading 8.
    cr!("601.2g");
    let mut g = Game::two_player();
    let mut ritual_land = Permanent::new(10, P0, "Life Font", &[CardType::Artifact]);
    ritual_land.mana_abilities.push(ManaAbility {
        cost: ManaAbilityCost {
            life: 1,
            ..Default::default()
        },
        outputs: vec![vec![ManaType::B]],
        restriction: None,
    });
    g.add_permanent(ritual_land);
    let one = card(1, "One", "{B}", &[CardType::Sorcery]);
    let two = card(2, "Two", "{B}{B}", &[CardType::Sorcery]);
    assert!(can_pay(&g, &total(&g, &one, Zone::Hand, &ann()).total).unwrap());
    assert!(!can_pay(&g, &total(&g, &two, Zone::Hand, &ann()).total).unwrap());
}

#[test]
fn life_payments_combine() {
    cr!("118.3b", "119.4");
    let mut g = Game::two_player();
    let mut c = card(1, "Phyrexian Life", "{B/P}", &[CardType::Sorcery]);
    c.additional_costs.push(AddCostDef::mandatory(
        CostSpec::nothing().with_life(Amount::Fixed(1)),
    ));
    let life = Announcement {
        phyrexian: vec![PhyPay::Life],
        ..ann()
    };
    let tc = total(&g, &c, Zone::Hand, &life).total;
    assert_eq!(tc.life, 3);
    g.player_mut(P0).unwrap().life = 3;
    assert!(can_pay(&g, &tc).unwrap());
    g.player_mut(P0).unwrap().life = 2;
    assert!(!can_pay(&g, &tc).unwrap());
}
