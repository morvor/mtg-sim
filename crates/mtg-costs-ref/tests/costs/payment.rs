//! Paying the total cost (CR 601.2g–h, 118.3, 118.5, 605.3a): mana abilities, the pool and its
//! restrictions, convoke, delve, improvise, affinity, snow, payment shapes and policies.

use crate::helpers::*;
use mtg_costs_ref::*;
use mtg_data::{cr, cr_example, ruling};

fn cost_of(g: &Game, c: &Card, a: &Announcement) -> TotalCost {
    total(g, c, Zone::Hand, a).total
}

#[test]
fn payment_shapes_of_one_w_with_two_plains_and_an_island() {
    cr!("601.2g", "601.2h", "118.3a", "107.4a", "107.4b");
    let mut g = Game::two_player();
    lands(&mut g, P0, 10, &[ManaType::W, ManaType::W, ManaType::U]);
    let c = card(1, "Thing", "{1}{W}", &[CardType::Sorcery]);
    let tc = cost_of(&g, &c, &ann());
    let sh = shapes(&g, &tc);
    let used: Vec<Vec<ObjId>> = sh
        .iter()
        .map(|s| {
            let mut v: Vec<ObjId> = s.mana_abilities.iter().map(|a| a.source).collect();
            v.sort();
            v
        })
        .collect();
    assert_eq!(sh.len(), 3, "{used:?}");
    for want in [
        vec![ObjId(10), ObjId(11)],
        vec![ObjId(10), ObjId(12)],
        vec![ObjId(11), ObjId(12)],
    ] {
        assert!(used.contains(&want), "{want:?} in {used:?}");
    }
    // With all shapes (not only minimal ones), tapping all three lands is legal too: the
    // excess mana stays in the pool (118.3a).
    let all = payment_shapes(
        &g,
        &tc,
        ShapeOptions {
            minimal: false,
            ..ShapeOptions::default()
        },
    )
    .unwrap();
    assert!(all
        .iter()
        .any(|s| s.mana_abilities.len() == 3 && s.mana_left.len() == 1));
}

#[test]
fn policy_first_and_scripted() {
    cr!("601.2g", "601.2h");
    let mut g = Game::two_player();
    lands(&mut g, P0, 10, &[ManaType::W, ManaType::U]);
    pool(&mut g, P0, &[ManaType::W]);
    let c = card(1, "Thing", "{1}{W}", &[CardType::Sorcery]);
    let tc = cost_of(&g, &c, &ann());
    // First: skip what can be skipped, so one land is tapped with the floating {W}.
    let p = pay(&g, &tc, &mut Policy::First).unwrap();
    assert_eq!(p.shape.mana_abilities.len(), 1);
    assert!(p.trace.iter().any(|t| !t.forced));
    // Scripted: activate the Island, skipping the Plains.
    let mut s = Policy::scripted([
        Choice::SkipManaAbility,
        Choice::ActivateManaAbility {
            source: ObjId(11),
            ability: 0,
            output: vec![ManaType::U],
        },
    ]);
    let p = pay(&g, &tc, &mut s).unwrap();
    assert_eq!(p.shape.mana_abilities[0].source, ObjId(11));
    assert_eq!(p.shape.spent_types(), vec![ManaType::W, ManaType::U]);
    // A scripted choice that isn't among the options of the decision asked is refused:
    // the Plains is forced (the only {W}), the first decision asked is the first Island's.
    let mut g2 = Game::two_player();
    lands(&mut g2, P0, 10, &[ManaType::W, ManaType::U, ManaType::U]);
    let tc2 = cost_of(&g2, &c, &ann());
    let other_island = Choice::ActivateManaAbility {
        source: ObjId(12),
        ability: 0,
        output: vec![ManaType::U],
    };
    let mut bad = Policy::scripted([other_island.clone()]);
    match pay(&g2, &tc2, &mut bad) {
        Err(PayError::Illegal(e)) => {
            assert_eq!(e.choice, other_island);
            assert_eq!(
                e.decision.kind,
                DecisionKind::ManaAbility {
                    source: ObjId(11),
                    ability: 0
                }
            );
        }
        other => panic!("{other:?}"),
    }
}

#[test]
fn tapped_permanents_and_insufficient_resources() {
    cr!("118.3", "107.5");
    let mut g = Game::two_player();
    lands(&mut g, P0, 10, &[ManaType::R, ManaType::R]);
    g.permanent_mut(ObjId(11)).unwrap().tapped = true;
    let c = card(1, "Thing", "{1}{R}", &[CardType::Sorcery]);
    let tc = cost_of(&g, &c, &ann());
    assert!(!can_pay(&g, &tc).unwrap());
    assert!(shapes(&g, &tc).is_empty());
    assert_eq!(
        pay(&g, &tc, &mut Policy::First).unwrap_err(),
        PayError::Unpayable
    );
}

#[test]
fn colorless_symbol_needs_colorless_mana() {
    cr!("107.4c", "202.1a");
    let mut g = Game::two_player();
    lands(&mut g, P0, 10, &[ManaType::R, ManaType::R]);
    let c = card(1, "Eldrazi", "{1}{C}", &[CardType::Creature]);
    let tc = cost_of(&g, &c, &ann());
    assert!(!can_pay(&g, &tc).unwrap());
    lands(&mut g, P0, 20, &[ManaType::C]);
    assert!(can_pay(&g, &tc).unwrap());
}

fn stoke() -> Card {
    oracle("Stoke the Flames", "Convoke");
    let mut c = card(1, "Stoke the Flames", "{2}{R}{R}", &[CardType::Instant]);
    c.convoke = true;
    c
}

#[test]
fn stoke_the_flames_convoke() {
    ruling!("Stoke the Flames", "Tapping a multicolored creature using convoke will pay for {1} or one mana of your choice of any of that creature's colors.");
    ruling!("Stoke the Flames", "You can tap any untapped creature you control to convoke a spell, even one you haven't controlled continuously since the beginning of your most recent turn.");
    ruling!("Stoke the Flames", "Convoke applies after the total cost is calculated. Convoke doesn't change a spell's mana cost or mana value.");
    cr!("702.51a", "702.51b", "702.51c");
    let mut g = Game::two_player();
    let mut a = creature(20, P0, "Red-White", &[Color::R, Color::W], 1);
    a.summoning_sick = true;
    g.add_permanent(a);
    g.add_permanent(creature(21, P0, "Red", &[Color::R], 1));
    g.add_permanent(creature(22, P0, "Green", &[Color::G], 1));
    g.add_permanent(creature(23, P0, "Blue", &[Color::U], 1));
    put_in_hand(&mut g, stoke());
    let out = cast(&g, P0, ObjId(1), &ann(), &mut Policy::First).unwrap();
    assert_eq!(out.mana_value, 4);
    let mut conv = out.payment.shape.convoked.clone();
    conv.sort();
    assert_eq!(
        conv,
        vec![
            (ObjId(20), ConvokePays::Color(Color::R)),
            (ObjId(21), ConvokePays::Color(Color::R)),
            (ObjId(22), ConvokePays::Generic),
            (ObjId(23), ConvokePays::Generic),
        ]
    );
    // A creature pays only for {1} or its own colors: four nonred creatures can't pay
    // {R}{R}; with two Mountains paying {R}{R}, two of them convoke the generic {2}.
    let mut nonred = Game::two_player();
    for (i, c) in [Color::W, Color::U, Color::B, Color::G].iter().enumerate() {
        nonred.add_permanent(creature(30 + i as u32, P0, "Nonred", &[*c], 1));
    }
    let tc = total(&nonred, &stoke(), Zone::Hand, &ann()).total;
    assert!(!can_pay(&nonred, &tc).unwrap());
    lands(&mut nonred, P0, 10, &[ManaType::R, ManaType::R]);
    let sh = shapes(&nonred, &tc);
    assert!(!sh.is_empty());
    for s in &sh {
        assert!(s
            .convoked
            .iter()
            .all(|(_, pays)| *pays == ConvokePays::Generic));
        assert_eq!(s.convoked.len(), 2);
    }
    // An opponent's creature can't convoke; with three creatures and a Mountain it works.
    let mut g2 = g.clone();
    g2.permanent_mut(ObjId(23)).unwrap().controller = P1;
    assert!(cast(&g2, P0, ObjId(1), &ann(), &mut Policy::First).is_err());
    lands(&mut g2, P0, 10, &[ManaType::R]);
    assert!(cast(&g2, P0, ObjId(1), &ann(), &mut Policy::First).is_ok());
}

/// CR 702.51b's example: with Heartless Summoning, Siege Wurm's total cost is {3}{G}{G};
/// up to two green creatures and three other creatures can be tapped to pay it, and the
/// rest is paid with mana.
#[test]
fn convoke_after_the_total_cost_example_of_702_51b() {
    cr_example!(
        "702.51b",
        "You may tap up to two green creatures and up to three other creatures to pay that cost"
    );
    cr!("702.51a", "702.51b", "601.2f", "601.2h");
    oracle("Siege Wurm", "Convoke");
    oracle(
        "Heartless Summoning",
        "Creature spells you cast cost {2} less to cast.",
    );
    let mut g = Game::two_player();
    g.add_permanent(static_perm(
        60,
        P0,
        "Heartless Summoning",
        &[CardType::Enchantment],
        CostEffect::spells(
            SpellScope {
                spell: Filter::types(&[CardType::Creature]).yours(),
                ..SpellScope::default()
            },
            less(2),
        ),
    ));
    for i in 0..3 {
        g.add_permanent(creature(20 + i, P0, "Elf", &[Color::G], 1));
        g.add_permanent(creature(30 + i, P0, "Goblin", &[Color::R], 1));
    }
    lands(&mut g, P0, 10, &[ManaType::G]);
    let mut wurm = card(1, "Siege Wurm", "{5}{G}{G}", &[CardType::Creature]);
    wurm.convoke = true;
    let tc = total(&g, &wurm, Zone::Hand, &ann()).total;
    assert_eq!(tc.mana.to_string(), "{3}{G}{G}");
    let sh = shapes(&g, &tc);
    assert!(!sh.is_empty());
    for s in &sh {
        // Five creatures at most (the total cost is five mana), at most two of them for
        // {G}{G}; whatever they don't pay is paid with the Forest's mana.
        let for_green = s
            .convoked
            .iter()
            .filter(|(_, p)| *p == ConvokePays::Color(Color::G))
            .count();
        assert!(for_green <= 2);
        assert!(s.convoked.len() <= 5);
        assert_eq!(s.convoked.len() + s.mana_spent.len(), 5);
    }
    // Two green creatures and three others pay all of it, with no mana.
    assert!(sh
        .iter()
        .any(|s| s.convoked.len() == 5 && s.mana_spent.is_empty()));
    // Without the green creatures, the Forest pays one {G} and nothing pays the other.
    let mut g2 = g.clone();
    g2.battlefield.retain(|p| p.name != "Elf");
    assert!(!can_pay(&g2, &tc).unwrap());
}

#[test]
fn convoke_creature_tapped_or_sacrificed_for_mana_cant_convoke() {
    ruling!(
        "Stoke the Flames",
        "You won't be able to tap it again for convoke."
    );
    ruling!(
        "Wild Cantor",
        "Wild Cantor won't be on the battlefield when you pay that spell's costs"
    );
    cr!("601.2g", "702.51a");
    let mut g = Game::two_player();
    let mut elf = creature(20, P0, "Elf", &[Color::G], 1);
    elf.mana_abilities
        .push(ManaAbility::tap_for(&[ManaType::R]));
    g.add_permanent(elf);
    let mut cantor = creature(21, P0, "Wild Cantor", &[Color::R, Color::G], 1);
    cantor.mana_abilities.push(ManaAbility {
        cost: ManaAbilityCost {
            sacrifice_self: true,
            ..Default::default()
        },
        outputs: ManaAbility::tap_any_color().outputs,
        restriction: None,
    });
    g.add_permanent(cantor);
    g.add_permanent(creature(22, P0, "Red", &[Color::R], 1));
    lands(&mut g, P0, 10, &[ManaType::R]);
    let tc = cost_of(&g, &stoke(), &ann());
    for s in shapes(&g, &tc) {
        let tapped_for_mana: Vec<ObjId> = s.mana_abilities.iter().map(|a| a.source).collect();
        for (c, _) in &s.convoked {
            assert!(
                !tapped_for_mana.contains(c),
                "{c:?} both produced mana and convoked: {s:?}"
            );
        }
        assert_eq!(s.convoked.len() + s.mana_spent.len(), 4);
    }
    // Four resources exactly cover {2}{R}{R}: Elf (mana or convoke), Cantor (mana or
    // convoke), Red, Mountain.
    assert!(can_pay(&g, &tc).unwrap());
}

#[test]
fn convoke_with_an_alternative_cost() {
    ruling!("Stoke the Flames", "Because convoke isn't an alternative cost, it can be used in conjunction with alternative costs.");
    cr!("702.51b", "118.9");
    let mut g = Game::two_player();
    g.add_permanent(crate::total_cost::jodah(60));
    for (i, c) in [Color::W, Color::U, Color::B, Color::R, Color::G]
        .iter()
        .enumerate()
    {
        g.add_permanent(creature(20 + i as u32, P0, "C", &[*c], 1));
    }
    let s = stoke();
    let offered = offered_alternatives(&SpellCast {
        game: &g,
        caster: P0,
        card: &s,
        zone: Zone::Hand,
    });
    let a = Announcement {
        alternative: Some(offered.iter().position(|a| a.name == "Jodah").unwrap()),
        ..ann()
    };
    let tc = cost_of(&g, &s, &a);
    assert_eq!(tc.mana.to_string(), "{W}{U}{B}{R}{G}");
    let sh = shapes(&g, &tc);
    assert_eq!(sh.len(), 1);
    assert_eq!(sh[0].convoked.len(), 5);
}

#[test]
fn convoke_cant_overpay() {
    ruling!("Lethal Scheme", "You can't tap more creatures to convoke Lethal Scheme than it takes to pay for its total cost.");
    cr!("702.51a");
    let mut g = Game::two_player();
    for i in 0..6 {
        g.add_permanent(creature(20 + i, P0, "B", &[Color::B], 1));
    }
    let mut scheme = card(1, "Lethal Scheme", "{2}{B}{B}", &[CardType::Instant]);
    scheme.convoke = true;
    let tc = cost_of(&g, &scheme, &ann());
    let sh = shapes(&g, &tc);
    assert!(!sh.is_empty());
    assert!(sh.iter().all(|s| s.convoked.len() == 4));
}

fn treasure_cruise() -> Card {
    oracle("Treasure Cruise", "Delve");
    let mut c = card(1, "Treasure Cruise", "{7}{U}", &[CardType::Sorcery]);
    c.delve = true;
    c
}

#[test]
fn treasure_cruise_delve() {
    ruling!("Treasure Cruise", "you can't exile more than seven cards from your graveyard to cast Treasure Cruise unless an effect has increased its cost");
    ruling!(
        "Treasure Cruise",
        "Treasure Cruise's mana value is 8 even if you exiled three cards to cast it"
    );
    ruling!(
        "Treasure Cruise",
        "It can also be used to pay for additional costs that include generic mana."
    );
    cr!("702.66a", "702.66b");
    let mut g = Game::two_player();
    for i in 0..9 {
        put_in_graveyard(&mut g, card(100 + i, "Card", "{1}", &[CardType::Artifact]));
    }
    lands(&mut g, P0, 10, &[ManaType::U, ManaType::U]);
    put_in_hand(&mut g, treasure_cruise());
    let out = cast(&g, P0, ObjId(1), &ann(), &mut Policy::First).unwrap();
    assert_eq!(out.mana_value, 8);
    assert_eq!(out.payment.shape.delved.len(), 7);
    assert_eq!(out.game.player(P0).unwrap().graveyard.len(), 2);
    // Delve can't pay {U}.
    let mut g2 = g.clone();
    g2.battlefield.clear();
    assert!(cast(&g2, P0, ObjId(1), &ann(), &mut Policy::First).is_err());
    // With Sphere of Resistance it can exile eight.
    g.add_permanent(static_perm(
        60,
        P1,
        "Sphere of Resistance",
        &[CardType::Artifact],
        CostEffect::spells(SpellScope::default(), more(1)),
    ));
    let out = cast(&g, P0, ObjId(1), &ann(), &mut Policy::First).unwrap();
    assert_eq!(out.total.mana.to_string(), "{8}{U}");
    assert_eq!(out.payment.shape.delved.len(), 8);
}

#[test]
fn delve_can_exile_a_card_discarded_for_the_same_spell() {
    // Costs are paid in any order (601.2h): a card discarded for an additional cost can then
    // be exiled with delve (reading 6).
    cr!("601.2h", "702.66a");
    let mut g = Game::two_player();
    let mut c = treasure_cruise();
    c.additional_costs
        .push(AddCostDef::mandatory(CostSpec::nothing().with(
            NonManaCost::Discard {
                filter: Filter::any(),
                count: 1,
            },
        )));
    for i in 0..6 {
        put_in_graveyard(&mut g, card(100 + i, "Card", "{1}", &[CardType::Artifact]));
    }
    put_in_hand(&mut g, card(200, "Discarded", "{1}", &[CardType::Artifact]));
    lands(&mut g, P0, 10, &[ManaType::U]);
    put_in_hand(&mut g, c);
    let out = cast(&g, P0, ObjId(1), &ann(), &mut Policy::First).unwrap();
    assert_eq!(out.payment.shape.discarded, vec![ObjId(200)]);
    assert!(out.payment.shape.delved.contains(&ObjId(200)));
    // A creature sacrificed for the same spell can be delved too, but a token can't: it isn't
    // a card (it doesn't reach the graveyard in the model).
    let mut c = treasure_cruise();
    c.additional_costs
        .push(AddCostDef::mandatory(CostSpec::nothing().with(
            NonManaCost::Sacrifice {
                filter: Filter::types(&[CardType::Creature]),
                count: 1,
            },
        )));
    let mut g = Game::two_player();
    for i in 0..6 {
        put_in_graveyard(&mut g, card(100 + i, "Card", "{1}", &[CardType::Artifact]));
    }
    lands(&mut g, P0, 10, &[ManaType::U]);
    let mut token = creature(30, P0, "Token", &[Color::G], 1);
    token.token = true;
    g.add_permanent(token);
    put_in_hand(&mut g, c);
    assert_eq!(
        cast(&g, P0, ObjId(1), &ann(), &mut Policy::First).unwrap_err(),
        CastError::Pay(PayError::Unpayable)
    );
    g.permanent_mut(ObjId(30)).unwrap().token = false;
    let out = cast(&g, P0, ObjId(1), &ann(), &mut Policy::First).unwrap();
    assert_eq!(out.payment.shape.sacrificed, vec![ObjId(30)]);
    assert!(out.payment.shape.delved.contains(&ObjId(30)));
}

/// Tormenting Voice, {1}{R}, "As an additional cost to cast this spell, discard a card."
fn tormenting_voice() -> Card {
    oracle("Tormenting Voice", "{1}{R}");
    oracle(
        "Tormenting Voice",
        "As an additional cost to cast this spell, discard a card.",
    );
    let mut c = card(1, "Tormenting Voice", "{1}{R}", &[CardType::Sorcery]);
    c.additional_costs
        .push(AddCostDef::mandatory(CostSpec::nothing().with(
            NonManaCost::Discard {
                filter: Filter::any(),
                count: 1,
            },
        )));
    c
}

/// Fiery Temper: a card with madness, exiled as it's discarded (702.35a).
fn fiery_temper(id: u32) -> Card {
    oracle("Fiery Temper", "Madness {R}");
    let mut c = card(id, "Fiery Temper", "{1}{R}{R}", &[CardType::Instant]);
    c.discard_misses_graveyard = true;
    c
}

fn plain_card(id: u32) -> Card {
    card(id, "Card", "{1}", &[CardType::Artifact])
}

/// Tormenting Voice in the graveyard with `others` other cards there, Underworld Breach (its
/// escape cost: {1}{R} and exiling three other cards from the graveyard) and two Mountains.
fn breach_game(others: u32) -> (Game, Announcement) {
    oracle("Underworld Breach", "The escape cost is equal to the card's mana cost plus exile three other cards from your graveyard.");
    let mut escape = AltCostDef::new(
        "escape",
        AltBase::Cost(
            CostSpec::mana(mc("{1}{R}")).with(NonManaCost::ExileFromGraveyard {
                filter: Filter::any(),
                count: 3,
            }),
        ),
    );
    escape.zone = Some(Zone::Graveyard);
    let mut g = Game::two_player();
    g.add_permanent(static_perm(
        60,
        P0,
        "Underworld Breach",
        &[CardType::Enchantment],
        CostEffect::spells(yours(), EffectKind::GrantAlternative(escape)),
    ));
    lands(&mut g, P0, 10, &[ManaType::R, ManaType::R]);
    put_in_graveyard(&mut g, tormenting_voice());
    for i in 0..others {
        put_in_graveyard(&mut g, plain_card(100 + i));
    }
    let a = Announcement {
        alternative: Some(0),
        ..ann()
    };
    (g, a)
}

/// Escaping Tormenting Voice discards one card and exiles three from the graveyard. With two
/// other cards there, the discarded card has to be the third.
#[test]
fn discarded_card_exiled_from_the_graveyard_for_the_same_escape_cost() {
    ruling!("Underworld Breach", "If a spell you're casting with escape has an additional cost of discarding cards or sacrificing permanents, you may exile cards discarded or sacrificed this way to pay that part of its escape cost.");
    ruling!("Fiery Temper", "A card with madness that's discarded counts as having been discarded even though it's put into exile rather than a graveyard. If it was discarded to pay a cost, that cost is still paid.");
    cr!("601.2h", "614.6", "701.9a", "702.35a", "702.138a", "118.3");
    // An ordinary card reaches the graveyard and is exiled from there.
    let (mut g, a) = breach_game(2);
    put_in_hand(&mut g, plain_card(200));
    let out = cast(&g, P0, ObjId(1), &a, &mut Policy::First).unwrap();
    assert_eq!(out.payment.shape.discarded, vec![ObjId(200)]);
    assert_eq!(
        out.payment.shape.exiled_from_graveyard,
        vec![ObjId(100), ObjId(101), ObjId(200)]
    );
    // Fiery Temper is exiled instead: only two cards are there to exile.
    let (mut g, a) = breach_game(2);
    put_in_hand(&mut g, fiery_temper(200));
    assert_eq!(
        cast(&g, P0, ObjId(1), &a, &mut Policy::First).unwrap_err(),
        CastError::Pay(PayError::Unpayable)
    );
    // With both in hand, the ordinary card is the only one that can be discarded: no choice.
    put_in_hand(&mut g, plain_card(201));
    let out = cast(
        &g,
        P0,
        ObjId(1),
        &a,
        &mut Policy::Callback(Box::new(|d| panic!("asked {d:?}"))),
    );
    // (The two Mountains are both needed and alike, so nothing else is asked either.)
    assert_eq!(out.unwrap().payment.shape.discarded, vec![ObjId(201)]);
    // With three other cards in the graveyard, discarding Fiery Temper pays the discard, and
    // it is in neither the hand nor the graveyard afterwards.
    let (mut g, a) = breach_game(3);
    put_in_hand(&mut g, fiery_temper(200));
    let out = cast(&g, P0, ObjId(1), &a, &mut Policy::First).unwrap();
    assert_eq!(out.payment.shape.discarded, vec![ObjId(200)]);
    assert_eq!(
        out.payment.shape.exiled_from_graveyard,
        vec![ObjId(100), ObjId(101), ObjId(102)]
    );
    let p = out.game.player(P0).unwrap();
    assert!(p.hand.is_empty() && p.graveyard.is_empty());
    // Already in the graveyard, a card with the flag is exiled like any other.
    let (mut g, a) = breach_game(2);
    put_in_graveyard(&mut g, fiery_temper(102));
    put_in_hand(&mut g, fiery_temper(200));
    let out = cast(&g, P0, ObjId(1), &a, &mut Policy::First).unwrap();
    assert_eq!(
        out.payment.shape.exiled_from_graveyard,
        vec![ObjId(100), ObjId(101), ObjId(102)]
    );
}

/// Tormenting Voice with delve (Teval) and one Mountain: {R} is paid with mana, so the {1}
/// needs a card exiled from the graveyard.
#[test]
fn delve_cannot_exile_a_discarded_card_that_misses_the_graveyard() {
    oracle("Teval, Arbiter of Virtue", "Spells you cast have delve.");
    ruling!("Teval, Arbiter of Virtue", "For each generic mana in this spell’s total cost, you may exile a card from your graveyard rather than pay that mana.");
    ruling!(
        "Fiery Temper",
        "If it was discarded to pay a cost, that cost is still paid."
    );
    cr!("601.2h", "614.6", "701.9a", "702.35a", "702.66a");
    let mut g = Game::two_player();
    g.add_permanent(static_perm(
        60,
        P0,
        "Teval, Arbiter of Virtue",
        &[CardType::Creature],
        CostEffect::spells(yours(), EffectKind::GrantKeyword(PayKeyword::Delve)),
    ));
    lands(&mut g, P0, 10, &[ManaType::R]);
    put_in_hand(&mut g, tormenting_voice());
    let with = |discard: Card, in_graveyard: Option<Card>| {
        let mut g = g.clone();
        put_in_hand(&mut g, discard);
        if let Some(c) = in_graveyard {
            put_in_graveyard(&mut g, c);
        }
        cast(&g, P0, ObjId(1), &ann(), &mut Policy::First)
    };
    // An empty graveyard: the ordinary discarded card is delved away.
    let out = with(plain_card(200), None).unwrap();
    assert_eq!(out.total.mana.to_string(), "{1}{R}");
    assert_eq!(out.payment.shape.discarded, vec![ObjId(200)]);
    assert_eq!(out.payment.shape.delved, vec![ObjId(200)]);
    // Fiery Temper never gets there.
    assert_eq!(
        with(fiery_temper(200), None).unwrap_err(),
        CastError::Pay(PayError::Unpayable)
    );
    // Nor does Darksteel Colossus, shuffled into the library.
    oracle("Darksteel Colossus", "If Darksteel Colossus would be put into a graveyard from anywhere, reveal Darksteel Colossus and shuffle it into its owner's library instead.");
    let mut colossus = card(
        200,
        "Darksteel Colossus",
        "{11}",
        &[CardType::Artifact, CardType::Creature],
    );
    colossus.discard_misses_graveyard = true;
    assert_eq!(
        with(colossus, None).unwrap_err(),
        CastError::Pay(PayError::Unpayable)
    );
    // With a card already in the graveyard, it doesn't matter.
    let out = with(fiery_temper(200), Some(plain_card(100))).unwrap();
    assert_eq!(out.payment.shape.discarded, vec![ObjId(200)]);
    assert_eq!(out.payment.shape.delved, vec![ObjId(100)]);
}

/// How a caller says a sacrificed permanent wouldn't reach the payer's graveyard: `owner` is a
/// player who isn't in the game (the README's limits). It is still sacrificed.
#[test]
fn sacrificed_permanent_that_misses_the_graveyard() {
    cr!("601.2h", "614.6", "701.21a", "702.66a");
    let mut c = card(1, "Delve Reap", "{1}{B}", &[CardType::Sorcery]);
    c.delve = true;
    c.additional_costs
        .push(AddCostDef::mandatory(CostSpec::nothing().with(
            NonManaCost::Sacrifice {
                filter: Filter {
                    nontoken: true,
                    ..Filter::types(&[CardType::Creature])
                },
                count: 1,
            },
        )));
    let mut g = Game::two_player();
    lands(&mut g, P0, 10, &[ManaType::B]);
    g.add_permanent(creature(30, P0, "Bear", &[Color::G], 2));
    put_in_hand(&mut g, c);
    let out = cast(&g, P0, ObjId(1), &ann(), &mut Policy::First).unwrap();
    assert_eq!(out.payment.shape.delved, vec![ObjId(30)]);
    g.permanent_mut(ObjId(30)).unwrap().owner = PlayerId(u32::MAX);
    assert_eq!(
        cast(&g, P0, ObjId(1), &ann(), &mut Policy::First).unwrap_err(),
        CastError::Pay(PayError::Unpayable)
    );
    put_in_graveyard(&mut g, plain_card(100));
    let out = cast(&g, P0, ObjId(1), &ann(), &mut Policy::First).unwrap();
    assert_eq!(out.payment.shape.sacrificed, vec![ObjId(30)]);
    assert_eq!(out.payment.shape.delved, vec![ObjId(100)]);
}

fn whir() -> Card {
    oracle("Whir of Invention", "Improvise");
    let mut c = card(1, "Whir of Invention", "{X}{U}{U}{U}", &[CardType::Instant]);
    c.improvise = true;
    c
}

#[test]
fn whir_of_invention_improvise() {
    ruling!("Whir of Invention", "choose X to be 3, the total cost is {3}{U}{U}{U}. If you tap two artifacts, you'll have to pay {1}{U}{U}{U}.");
    ruling!("Whir of Invention", "Improvise can't pay for {W}, {U}, {B}, {R}, {G}, or {C} mana symbols in a spell's total cost.");
    ruling!(
        "Whir of Invention",
        "You won't be able to tap it again for improvise."
    );
    cr!("702.126a", "702.126b");
    let mut g = Game::two_player();
    g.add_permanent(artifact(20, P0, "A"));
    g.add_permanent(artifact(21, P0, "B"));
    lands(
        &mut g,
        P0,
        10,
        &[ManaType::U, ManaType::U, ManaType::U, ManaType::R],
    );
    put_in_hand(&mut g, whir());
    let out = cast(&g, P0, ObjId(1), &ann_x(3), &mut Policy::First).unwrap();
    assert_eq!(out.total.mana.to_string(), "{3}{U}{U}{U}");
    assert_eq!(out.payment.shape.improvised.len(), 2);
    assert_eq!(out.payment.shape.mana_spent.len(), 4);
    // Improvise doesn't pay {U}: with only artifacts it fails.
    let mut g2 = Game::two_player();
    for i in 0..6 {
        g2.add_permanent(artifact(20 + i, P0, "A"));
    }
    let tc = total(&g2, &whir(), Zone::Hand, &ann_x(0)).total;
    assert!(!can_pay(&g2, &tc).unwrap());
    // An artifact tapped for mana can't also improvise.
    let mut g3 = Game::two_player();
    let mut stone = artifact(20, P0, "Mind Stone");
    stone
        .mana_abilities
        .push(ManaAbility::tap_for(&[ManaType::C]));
    g3.add_permanent(stone);
    lands(&mut g3, P0, 10, &[ManaType::U, ManaType::U, ManaType::U]);
    let tc = total(&g3, &whir(), Zone::Hand, &ann_x(2)).total;
    assert!(!can_pay(&g3, &tc).unwrap());
    let tc = total(&g3, &whir(), Zone::Hand, &ann_x(1)).total;
    let sh = shapes(&g3, &tc);
    assert_eq!(
        sh.len(),
        2,
        "Mind Stone pays the {{1}} either as mana or by improvise: {sh:?}"
    );
}

#[test]
fn inspiring_statuary_tap_then_sacrifice() {
    oracle(
        "Inspiring Statuary",
        "Nonartifact spells you cast have improvise.",
    );
    ruling!("Inspiring Statuary", "you may tap that permanent (if it's an artifact) for the spell's improvise ability before you sacrifice it to pay that cost");
    cr!("601.2h", "702.126a");
    let mut g = Game::two_player();
    let scope = SpellScope {
        spell: Filter::not_types(&[CardType::Artifact]).yours(),
        ..SpellScope::default()
    };
    g.add_permanent(static_perm(
        60,
        P0,
        "Inspiring Statuary",
        &[CardType::Artifact],
        CostEffect::spells(scope, EffectKind::GrantKeyword(PayKeyword::Improvise)),
    ));
    lands(&mut g, P0, 10, &[ManaType::R]);
    let mut blast = card(1, "Shrapnel Blast", "{1}{R}", &[CardType::Instant]);
    blast
        .additional_costs
        .push(AddCostDef::mandatory(CostSpec::nothing().with(
            NonManaCost::Sacrifice {
                filter: Filter::types(&[CardType::Artifact]),
                count: 1,
            },
        )));
    put_in_hand(&mut g, blast);
    // The only artifact both improvises the {1} and is sacrificed.
    let out = cast(&g, P0, ObjId(1), &ann(), &mut Policy::First).unwrap();
    assert_eq!(out.payment.shape.improvised, vec![ObjId(60)]);
    assert_eq!(out.payment.shape.sacrificed, vec![ObjId(60)]);
}

#[test]
fn thoughtcast_affinity() {
    oracle("Thoughtcast", "Affinity for artifacts");
    cr!("702.41a", "702.41b");
    let mut g = Game::two_player();
    for i in 0..3 {
        g.add_permanent(artifact(20 + i, P0, "A"));
    }
    g.add_permanent(artifact(30, P1, "Theirs"));
    let affinity = || {
        CostEffect::this_spell(EffectKind::ReduceGeneric {
            amount: 1,
            per: Count::Permanents(Filter::types(&[CardType::Artifact]).yours()),
            max: None,
            floor_one: false,
        })
    };
    let mut tc = card(1, "Thoughtcast", "{4}{U}", &[CardType::Sorcery]);
    tc.self_effects.push(affinity());
    let out = total(&g, &tc, Zone::Hand, &ann());
    assert_eq!(out.total.mana.to_string(), "{1}{U}");
    assert_eq!(out.mana_value, 5);
    // Two instances of affinity each apply.
    tc.self_effects.push(affinity());
    assert_eq!(mana_str(&g, &tc, Zone::Hand, &ann()), "{U}");
}

#[test]
fn undaunted_counts_opponents_still_in_the_game() {
    cr!("702.125a", "702.125b", "702.125c");
    let mut g = Game::two_player();
    g.players.push(Player::new(2, 20));
    g.players.push(Player::new(3, 20));
    g.players[3].left_game = true;
    let mut c = card(1, "Undaunted Spell", "{6}{W}", &[CardType::Sorcery]);
    c.self_effects
        .push(CostEffect::this_spell(EffectKind::ReduceGeneric {
            amount: 1,
            per: Count::Opponents,
            max: None,
            floor_one: false,
        }));
    assert_eq!(mana_str(&g, &c, Zone::Hand, &ann()), "{4}{W}");
}

#[test]
fn eldrazi_temple_restricted_mana() {
    oracle("Eldrazi Temple", "Spend this mana only to cast colorless Eldrazi spells or activate abilities of colorless Eldrazi.");
    cr!("106.6", "601.2h", "602.2b");
    let mut g = Game::two_player();
    g.filters.insert(
        "colorless Eldrazi".into(),
        Filter::subtype("Eldrazi").and_colorless(true),
    );
    let mut temple = Permanent::new(20, P0, "Eldrazi Temple", &[CardType::Land]);
    temple
        .mana_abilities
        .push(ManaAbility::tap_for(&[ManaType::C]));
    temple.mana_abilities.push(ManaAbility {
        cost: ManaAbilityCost {
            tap: true,
            ..Default::default()
        },
        outputs: vec![vec![ManaType::C, ManaType::C]],
        restriction: Some(SpendRestriction {
            spells: Some(FilterKey("colorless Eldrazi".into())),
            abilities: Some(FilterKey("colorless Eldrazi".into())),
        }),
    });
    g.add_permanent(temple);
    lands(&mut g, P0, 10, &[ManaType::C, ManaType::C]);
    let mut eldrazi = card(1, "Eldrazi", "{4}", &[CardType::Creature]);
    eldrazi.subtypes.push("Eldrazi".into());
    let tc = cost_of(&g, &eldrazi, &ann());
    assert!(can_pay(&g, &tc).unwrap());
    let rock = card(2, "Rock", "{4}", &[CardType::Artifact]);
    let tc = cost_of(&g, &rock, &ann());
    assert!(!can_pay(&g, &tc).unwrap());
    let three = card(3, "Rock", "{3}", &[CardType::Artifact]);
    let tc = cost_of(&g, &three, &ann());
    assert!(can_pay(&g, &tc).unwrap());
    // Abilities: a colorless Eldrazi's {4} ability can use it, a red Eldrazi's can't.
    // (Abilities of cards not on the battlefield, as in the Temple's ruling, aren't modeled.)
    let mut spawner = Permanent::new(30, P0, "Eldrazi Spawner", &[CardType::Creature]);
    spawner.subtypes.push("Eldrazi".into());
    spawner
        .abilities
        .push(ActivatedAbility::new("a", CostSpec::mana(mc("{4}"))));
    let mut red = spawner.clone();
    red.id = ObjId(31);
    red.colors = vec![Color::R];
    g.add_permanent(spawner);
    g.add_permanent(red);
    let ab = |src: u32| {
        ability_total_cost(&g, P0, ObjId(src), 0, &ann(), &mut Policy::First)
            .unwrap()
            .total
    };
    assert!(can_pay(&g, &ab(30)).unwrap());
    assert!(!can_pay(&g, &ab(31)).unwrap());
}

#[test]
fn myr_superion_only_creature_mana() {
    oracle(
        "Myr Superion",
        "Spend only mana produced by creatures to cast this spell.",
    );
    ruling!("Myr Superion", "Myr Superion can be cast only with mana produced by the abilities of one or more creatures on the battlefield");
    cr!("106.6");
    let mut g = Game::two_player();
    lands(&mut g, P0, 10, &[ManaType::C, ManaType::C]);
    let mut myr = card(
        1,
        "Myr Superion",
        "{2}",
        &[CardType::Artifact, CardType::Creature],
    );
    myr.mana_from = Some(Filter::types(&[CardType::Creature]));
    let tc = cost_of(&g, &myr, &ann());
    assert!(!can_pay(&g, &tc).unwrap());
    // Floating mana from an undescribed source doesn't count either.
    pool(&mut g, P0, &[ManaType::C, ManaType::C]);
    assert!(!can_pay(&g, &tc).unwrap());
    for i in 0..2 {
        let mut m = creature(20 + i, P0, "Alloy Myr", &[], 2);
        m.types.push(CardType::Artifact);
        m.mana_abilities.push(ManaAbility::tap_any_color());
        g.add_permanent(m);
    }
    assert!(can_pay(&g, &tc).unwrap());
    // A summoning-sick creature can't tap for mana.
    g.permanent_mut(ObjId(21)).unwrap().summoning_sick = true;
    assert!(!can_pay(&g, &tc).unwrap());
}

#[test]
fn consume_spirit_black_mana_on_x() {
    oracle("Consume Spirit", "Spend only black mana on X.");
    cr!("107.3a", "601.2h");
    let mut g = Game::two_player();
    let mut cs = card(1, "Consume Spirit", "{X}{1}{B}", &[CardType::Sorcery]);
    cs.x_colors = Some(vec![Color::B]);
    pool(
        &mut g,
        P0,
        &[ManaType::B, ManaType::B, ManaType::B, ManaType::R],
    );
    let tc = cost_of(&g, &cs, &ann_x(2));
    assert!(can_pay(&g, &tc).unwrap());
    let p = pay(&g, &tc, &mut Policy::First).unwrap();
    assert!(p
        .shape
        .mana_spent
        .contains(&(Bucket::Generic, ManaUnit::plain(ManaType::R))));
    let mut g2 = Game::two_player();
    pool(
        &mut g2,
        P0,
        &[ManaType::B, ManaType::B, ManaType::R, ManaType::R],
    );
    assert!(!can_pay(&g2, &tc).unwrap());
    // Colorless mana isn't black: {B}{B}{B}{C} pays {1}{B} and one X but not the other.
    let mut g3 = Game::two_player();
    pool(
        &mut g3,
        P0,
        &[ManaType::B, ManaType::B, ManaType::C, ManaType::C],
    );
    assert!(!can_pay(&g3, &tc).unwrap());
    pool(&mut g3, P0, &[ManaType::B]);
    assert!(can_pay(&g3, &tc).unwrap());
    let p = pay(&g3, &tc, &mut Policy::First).unwrap();
    let on_x: Vec<ManaType> = p
        .shape
        .mana_spent
        .iter()
        .filter(|(b, _)| *b == Bucket::RestrictedGeneric)
        .map(|(_, u)| u.ty)
        .collect();
    assert_eq!(on_x, vec![ManaType::B, ManaType::B]);
}

#[test]
fn snow_costs() {
    oracle("Icehide Troll", "{S}{S}:");
    ruling!("Icehide Troll", "The {S} symbol is a generic mana symbol. It represents a cost that can be paid by one mana that was produced by a snow source.");
    ruling!("Icehide Troll", "If an effect says such a spell costs {1} less to cast, that reduction doesn't apply to any {S} costs.");
    ruling!("Icehide Troll", "If an effect says you may spend mana as though it were any type, you can't pay for {S} using mana that wasn't produced by a snow source.");
    cr!("107.4h", "118.7g");
    let mut g = Game::two_player();
    g.add_permanent(snow_land(10, P0, ManaType::G));
    g.add_permanent(land(11, P0, ManaType::G));
    let mut c = card(1, "Snow Spell", "{S}{S}", &[CardType::Sorcery]);
    g.add_permanent(static_perm(
        60,
        P1,
        "Helm of Awakening",
        &[CardType::Artifact],
        CostEffect::spells(SpellScope::default(), less(1)),
    ));
    let tc = cost_of(&g, &c, &ann());
    assert_eq!(tc.mana.to_string(), "{S}{S}");
    assert!(!can_pay(&g, &tc).unwrap());
    c.any_type = true;
    let tc2 = cost_of(&g, &c, &ann());
    assert!(!can_pay(&g, &tc2).unwrap());
    g.add_permanent(snow_land(12, P0, ManaType::U));
    assert!(can_pay(&g, &tc).unwrap());
    // A reduction by {S} reduces generic mana (118.7g).
    let mut g2 = Game::two_player();
    g2.add_permanent(static_perm(
        61,
        P1,
        "Snow Reducer",
        &[CardType::Artifact],
        CostEffect::spells(
            SpellScope::default(),
            EffectKind::ReduceMana {
                cost: mc("{S}"),
                per: Count::One,
                colored_only: false,
            },
        ),
    ));
    assert_eq!(
        mana_str(
            &g2,
            &card(2, "Thing", "{2}{S}", &[CardType::Sorcery]),
            Zone::Hand,
            &ann()
        ),
        "{1}{S}"
    );
}

#[test]
fn mana_left_in_the_pool_is_announced() {
    cr!("118.3a", "106.4a");
    let mut g = Game::two_player();
    pool(&mut g, P0, &[ManaType::R, ManaType::G, ManaType::G]);
    let c = card(1, "Thing", "{G}", &[CardType::Sorcery]);
    let tc = cost_of(&g, &c, &ann());
    let p = pay(&g, &tc, &mut Policy::First).unwrap();
    assert_eq!(
        p.shape.mana_left,
        vec![ManaUnit::plain(ManaType::R), ManaUnit::plain(ManaType::G)]
    );
    assert_eq!(p.game.player(P0).unwrap().pool.len(), 2);
}

#[test]
fn mana_abilities_with_choices_and_life() {
    cr!("601.2g", "605.3a", "118.3b");
    let mut g = Game::two_player();
    // A horizon land: {T}, Pay 1 life: Add {G} or {W}.
    let mut horizon = Permanent::new(10, P0, "Horizon Canopy", &[CardType::Land]);
    horizon.mana_abilities.push(ManaAbility {
        cost: ManaAbilityCost {
            tap: true,
            life: 1,
            ..Default::default()
        },
        outputs: vec![vec![ManaType::G], vec![ManaType::W]],
        restriction: None,
    });
    g.add_permanent(horizon);
    let c = card(1, "Thing", "{W/P}", &[CardType::Sorcery]);
    let a = Announcement {
        phyrexian: vec![PhyPay::Mana(Color::W)],
        ..ann()
    };
    let tc = cost_of(&g, &c, &a);
    let p = pay(&g, &tc, &mut Policy::First).unwrap();
    assert_eq!(p.game.player(P0).unwrap().life, 19);
    assert_eq!(p.shape.mana_abilities[0].produced[0].ty, ManaType::W);
    // At 0 life the land can't be activated.
    g.player_mut(P0).unwrap().life = 0;
    assert!(!can_pay(&g, &tc).unwrap());
}

/// The payment search drops branches that can't finish (a necessary condition per set of
/// required buckets), so boards with many lands or a large graveyard are answered rather
/// than running out of the search budget (`PayError::Budget`).
#[test]
fn search_answers_large_boards() {
    cr!("601.2g", "601.2h", "118.3", "702.66a");
    // Ten blue symbols, nine Islands and thirty Mountains: unpayable.
    let mut g = Game::two_player();
    lands(&mut g, P0, 100, &[ManaType::R; 30]);
    lands(&mut g, P0, 200, &[ManaType::U; 9]);
    let blue = card(
        1,
        "Blue",
        "{U}{U}{U}{U}{U}{U}{U}{U}{U}{U}",
        &[CardType::Sorcery],
    );
    let tc = total(&g, &blue, Zone::Hand, &ann()).total;
    assert_eq!(can_pay(&g, &tc), Ok(false));
    assert_eq!(
        pay(&g, &tc, &mut Policy::First).unwrap_err(),
        PayError::Unpayable
    );
    // {1}{W}{W}{U}{U} with three white-blue duals and fifteen Mountains: unpayable.
    let mut g = Game::two_player();
    lands(&mut g, P0, 100, &[ManaType::R; 15]);
    for i in 0..3 {
        let mut dual = Permanent::new(200 + i, P0, "Azorius Dual", &[CardType::Land]);
        dual.mana_abilities
            .push(ManaAbility::tap_for_one_of(&[ManaType::W, ManaType::U]));
        g.add_permanent(dual);
    }
    let wu = card(1, "WU", "{1}{W}{W}{U}{U}", &[CardType::Sorcery]);
    let tc = total(&g, &wu, Zone::Hand, &ann()).total;
    assert_eq!(can_pay(&g, &tc), Ok(false));
    // A fourth dual makes it payable.
    let mut dual = Permanent::new(203, P0, "Azorius Dual", &[CardType::Land]);
    dual.mana_abilities
        .push(ManaAbility::tap_for_one_of(&[ManaType::W, ManaType::U]));
    g.add_permanent(dual);
    assert_eq!(can_pay(&g, &tc), Ok(true));
    // Delving twenty of forty cards for X = 20.
    let mut g = Game::two_player();
    for i in 0..40 {
        put_in_graveyard(&mut g, card(100 + i, "Card", "{1}", &[CardType::Artifact]));
    }
    pool(&mut g, P0, &[ManaType::U]);
    let mut delver = card(1, "Delve X", "{X}{U}", &[CardType::Sorcery]);
    delver.delve = true;
    let tc = total(&g, &delver, Zone::Hand, &ann_x(20)).total;
    assert_eq!(can_pay(&g, &tc), Ok(true));
    let p = pay(&g, &tc, &mut Policy::First).unwrap();
    assert_eq!(p.shape.delved.len(), 20);
    let tc = total(&g, &delver, Zone::Hand, &ann_x(41)).total;
    assert_eq!(can_pay(&g, &tc), Ok(false));
}

/// Reading 21: a spend restriction looks at the spell on the stack, X included. Ashling,
/// Rimebound's two mana can pay for Fireball with X = 3 (mana value 4), not X = 2.
#[test]
fn spend_restrictions_see_x_on_the_stack() {
    oracle(
        "Ashling, Rimebound",
        "add two mana of any one color. Spend this mana only to cast spells with mana value 4 or greater.",
    );
    ruling!(
        "Ashling, Rimebound",
        "If a spell has {X} in its mana cost, use the value chosen for that X to determine the mana value of that spell."
    );
    cr!("106.6", "202.3e", "107.3a");
    let mut g = Game::two_player();
    g.filters.insert(
        "mana value 4 or greater".into(),
        Filter {
            min_mana_value: Some(4),
            ..Filter::any()
        },
    );
    let restricted = ManaUnit {
        ty: ManaType::R,
        source: None,
        restriction: Some(SpendRestriction {
            spells: Some(FilterKey("mana value 4 or greater".into())),
            abilities: None,
        }),
    };
    g.player_mut(P0).unwrap().pool = vec![restricted.clone(), restricted];
    lands(&mut g, P0, 10, &[ManaType::R, ManaType::R]);
    let fb = card(1, "Fireball", "{X}{R}", &[CardType::Sorcery]);
    // X = 3: {3}{R}, four mana, two of them Ashling's.
    let tc = total(&g, &fb, Zone::Hand, &ann_x(3)).total;
    assert!(can_pay(&g, &tc).unwrap());
    // X = 2: {2}{R}, three mana, but the spell's mana value is 3: only the lands' two.
    let tc = total(&g, &fb, Zone::Hand, &ann_x(2)).total;
    assert!(!can_pay(&g, &tc).unwrap());
    // The restriction never applies to abilities.
    let mut rock = artifact(30, P0, "Rock");
    rock.abilities
        .push(ActivatedAbility::new("a", CostSpec::mana(mc("{4}"))));
    g.add_permanent(rock);
    let ab = ability_total_cost(&g, P0, ObjId(30), 0, &ann(), &mut Policy::First)
        .unwrap()
        .total;
    assert!(!can_pay(&g, &ab).unwrap());
}
