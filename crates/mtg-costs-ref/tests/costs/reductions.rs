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

fn treasonous_ogre(id: u32) -> Permanent {
    oracle("Treasonous Ogre", "Pay 3 life: Add {R}.");
    let mut ogre = creature(id, P0, "Treasonous Ogre", &[Color::R], 2);
    ogre.summoning_sick = true;
    ogre.mana_abilities.push(ManaAbility {
        cost: ManaAbilityCost {
            life: 3,
            ..Default::default()
        },
        outputs: vec![vec![ManaType::R]],
        restriction: None,
    });
    ogre
}

/// Reading 8: a mana ability whose cost neither taps nor sacrifices its source can be
/// activated again while paying (CR 605.3c only forbids activating it during its own
/// activation); its life cost limits how often. Summoning sickness doesn't matter without
/// {T} (602.5a).
#[test]
fn a_mana_ability_without_tap_can_be_activated_again() {
    cr!("601.2g", "605.3a", "605.3c", "118.3b", "119.4", "602.5a");
    let mut g = Game::two_player();
    g.add_permanent(treasonous_ogre(10));
    let three = card(1, "Three", "{1}{R}{R}", &[CardType::Sorcery]);
    let tc = total(&g, &three, Zone::Hand, &ann()).total;
    let p = pay(&g, &tc, &mut Policy::First).unwrap();
    assert_eq!(p.shape.mana_abilities.len(), 3);
    assert!(p.shape.mana_abilities.iter().all(|a| a.source == ObjId(10)));
    assert_eq!(p.game.player(P0).unwrap().life, 11);
    // Each activation is a decision (skip or activate), asked again after each one; here
    // every activation is forced.
    assert_eq!(p.trace.len(), 3 + 3);
    assert!(p.trace.iter().all(|t| t.forced));
    // At 8 life only two activations can be paid.
    g.player_mut(P0).unwrap().life = 8;
    assert!(!can_pay(&g, &tc).unwrap());
    let two = card(2, "Two", "{R}{R}", &[CardType::Sorcery]);
    let tc2 = total(&g, &two, Zone::Hand, &ann()).total;
    assert!(can_pay(&g, &tc2).unwrap());
    // With a Mountain too, {R}{R} is paid by the Ogre twice or by the Ogre and the Mountain;
    // minimal shapes never activate it more often than the mana they spend.
    g.player_mut(P0).unwrap().life = 20;
    lands(&mut g, P0, 20, &[ManaType::R]);
    let sh = shapes(&g, &tc2);
    let ogre_uses: Vec<usize> = sh
        .iter()
        .map(|s| {
            s.mana_abilities
                .iter()
                .filter(|a| a.source == ObjId(10))
                .count()
        })
        .collect();
    assert_eq!(sh.len(), 2, "{sh:?}");
    assert!(sh.iter().all(|s| s.mana_abilities.len() == 2));
    assert!(
        ogre_uses.contains(&2) && ogre_uses.contains(&1),
        "{ogre_uses:?}"
    );
    // A {T} mana ability is still activated once: a Mountain can't pay {R}{R}.
    let mut g2 = Game::two_player();
    lands(&mut g2, P0, 20, &[ManaType::R]);
    assert!(!can_pay(&g2, &tc2).unwrap());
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

/// Readings 3 and 4: "Spend only black mana on X" limits mana spent, not creatures tapped for
/// convoke, artifacts tapped for improvise or cards exiled for delve; they pay the X before the
/// rest of the generic mana. A colorless creature convokes generic mana.
#[test]
fn convoke_improvise_and_delve_pay_a_color_restricted_x() {
    cr!("702.51a", "702.66a", "702.126a", "107.3a", "107.4b");
    let x_spell = |convoke: bool, improvise: bool, delve: bool| {
        let mut c = card(1, "Black X", "{X}{1}{B}", &[CardType::Sorcery]);
        c.x_colors = Some(vec![Color::B]);
        c.convoke = convoke;
        c.improvise = improvise;
        c.delve = delve;
        c
    };
    // Convoke: a red creature and a colorless artifact creature pay X = 2; a Mountain pays
    // the {1}, floating {B} the {B}.
    let mut g = Game::two_player();
    g.add_permanent(creature(20, P0, "Goblin", &[Color::R], 1));
    let mut golem = creature(21, P0, "Golem", &[], 1);
    golem.types.push(CardType::Artifact);
    g.add_permanent(golem);
    lands(&mut g, P0, 10, &[ManaType::R]);
    pool(&mut g, P0, &[ManaType::B]);
    let tc = total(&g, &x_spell(true, false, false), Zone::Hand, &ann_x(2)).total;
    let p = pay(&g, &tc, &mut Policy::First).unwrap();
    assert_eq!(p.shape.convoked.len(), 2);
    assert!(p
        .shape
        .mana_spent
        .iter()
        .all(|(b, _)| *b != Bucket::RestrictedGeneric));
    // The Mountain's red mana pays the {1}.
    assert!(p
        .shape
        .mana_spent
        .iter()
        .any(|(b, u)| *b == Bucket::Generic && u.ty == ManaType::R));
    // Without convoke, the red mana can't pay X.
    let tc = total(&g, &x_spell(false, false, false), Zone::Hand, &ann_x(2)).total;
    assert!(!can_pay(&g, &tc).unwrap());
    // Improvise: two artifacts pay X = 2.
    let mut g = Game::two_player();
    g.add_permanent(artifact(30, P0, "Rock"));
    g.add_permanent(artifact(31, P0, "Rock"));
    lands(&mut g, P0, 10, &[ManaType::R]);
    pool(&mut g, P0, &[ManaType::B]);
    let tc = total(&g, &x_spell(false, true, false), Zone::Hand, &ann_x(2)).total;
    assert_eq!(
        pay(&g, &tc, &mut Policy::First)
            .unwrap()
            .shape
            .improvised
            .len(),
        2
    );
    // Delve: two graveyard cards pay X = 2.
    let mut g = Game::two_player();
    for i in 0..2 {
        put_in_graveyard(&mut g, card(100 + i, "Card", "{1}", &[CardType::Artifact]));
    }
    lands(&mut g, P0, 10, &[ManaType::R]);
    pool(&mut g, P0, &[ManaType::B]);
    let tc = total(&g, &x_spell(false, false, true), Zone::Hand, &ann_x(2)).total;
    assert_eq!(
        pay(&g, &tc, &mut Policy::First).unwrap().shape.delved.len(),
        2
    );
}
