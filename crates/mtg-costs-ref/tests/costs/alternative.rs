//! Alternative costs (CR 118.9, 601.2b, 107.3b): Force of Will, Jodah, Fist of Suns,
//! Omniscience, flashback, Snapcaster Mage, emerge, Catalyst Stone.

use crate::helpers::*;
use crate::total_cost::jodah;
use mtg_costs_ref::*;
use mtg_data::{cr, ruling};

fn force_of_will(id: u32) -> Card {
    oracle("Force of Will", "You may pay 1 life and exile a blue card from your hand rather than pay this spell's mana cost.");
    let mut c = card(id, "Force of Will", "{3}{U}{U}", &[CardType::Instant]);
    c.alt_costs.push(AltCostDef::new(
        "Force of Will",
        AltBase::Cost(CostSpec::nothing().with_life(Amount::Fixed(1)).with(
            NonManaCost::ExileFromHand {
                filter: Filter::colors(&[Color::U]),
                count: 1,
            },
        )),
    ));
    c
}

fn alt_index(g: &Game, c: &Card, zone: Zone, name: &str) -> usize {
    offered_alternatives(&SpellCast {
        game: g,
        caster: c.owner,
        card: c,
        zone,
    })
    .iter()
    .position(|a| a.name == name)
    .unwrap_or_else(|| panic!("{name} not offered"))
}

fn alt(i: usize) -> Announcement {
    Announcement {
        alternative: Some(i),
        ..ann()
    }
}

#[test]
fn force_of_will_alternative_cost() {
    ruling!(
        "Force of Will",
        "Force of Will's mana value is always 5, no matter what you paid to cast it."
    );
    cr!("118.9", "118.9c", "118.9d", "601.2a", "601.2b", "601.2h");
    let mut g = Game::two_player();
    put_in_hand(&mut g, force_of_will(1));
    let i = alt_index(&g, &force_of_will(1), Zone::Hand, "Force of Will");
    // With no other blue card in hand it can't be paid: Force of Will itself is on the stack.
    assert_eq!(
        cast(&g, P0, ObjId(1), &alt(i), &mut Policy::First).unwrap_err(),
        CastError::Pay(PayError::Unpayable)
    );
    put_in_hand(&mut g, card(2, "Brainstorm", "{U}", &[CardType::Instant]));
    put_in_hand(&mut g, card(3, "Bolt", "{R}", &[CardType::Instant]));
    let out = cast(&g, P0, ObjId(1), &alt(i), &mut Policy::First).unwrap();
    assert_eq!(out.mana_value, 5);
    assert_eq!(out.total.mana.to_string(), "{0}");
    assert_eq!(out.payment.shape.exiled_from_hand, vec![ObjId(2)]);
    assert_eq!(out.game.player(P0).unwrap().life, 19);
    // With Thalia the alternative cost costs {1} more.
    let scope = SpellScope {
        spell: Filter::not_types(&[CardType::Creature]),
        ..SpellScope::default()
    };
    g.add_permanent(static_perm(
        60,
        P1,
        "Thalia, Guardian of Thraben",
        &[CardType::Creature],
        CostEffect::spells(scope, more(1)),
    ));
    let tc = total(&g, &force_of_will(1), Zone::Hand, &alt(i)).total;
    assert_eq!((tc.mana.to_string(), tc.life), ("{1}".to_string(), 1));
}

#[test]
fn trinisphere_and_force_of_will() {
    // "each spell that would cost less than three mana to cast costs three mana": the
    // alternative cost's mana component ({0}) becomes {3} (reading 9).
    oracle(
        "Trinisphere",
        "each spell that would cost less than three mana to cast costs three mana to cast",
    );
    cr!("601.2f", "118.9d");
    let mut g = Game::two_player();
    g.add_permanent(static_perm(
        60,
        P1,
        "Trinisphere",
        &[CardType::Artifact],
        CostEffect::spells(SpellScope::default(), EffectKind::MinimumTotalMana(3)),
    ));
    let fow = force_of_will(1);
    let i = alt_index(&g, &fow, Zone::Hand, "Force of Will");
    let tc = total(&g, &fow, Zone::Hand, &alt(i)).total;
    assert_eq!(tc.mana.to_string(), "{3}");
    assert_eq!(tc.life, 1);
}

fn fist_of_suns(id: u32) -> Permanent {
    oracle(
        "Fist of Suns",
        "You may pay {W}{U}{B}{R}{G} rather than pay the mana cost for spells you cast.",
    );
    let scope = SpellScope {
        spell: Filter::any().yours(),
        ..SpellScope::default()
    };
    let alt = AltCostDef::new(
        "Fist of Suns",
        AltBase::Cost(CostSpec::mana(mc("{W}{U}{B}{R}{G}"))),
    );
    static_perm(
        id,
        P0,
        "Fist of Suns",
        &[CardType::Artifact],
        CostEffect::spells(scope, EffectKind::GrantAlternative(alt)),
    )
}

#[test]
fn jodah_and_fist_of_suns_x_is_zero() {
    ruling!(
        "Jodah, Archmage Eternal",
        "If you apply Jodah's alternative cost to a spell with {X} in its mana cost, X is 0."
    );
    ruling!("Fist of Suns", "If you pay {W}{U}{B}{R}{G} rather than pay the mana cost of a spell with {X} in its mana cost, the only legal choice for X is 0.");
    ruling!("Fist of Suns", "If you apply Fist of Suns's alternative cost to a spell with {X} in its mana cost, X is 0.");
    cr!("107.3b", "118.9", "601.2b");
    let mut g = Game::two_player();
    g.add_permanent(jodah(60));
    g.add_permanent(fist_of_suns(61));
    let fb = card(1, "Fireball", "{X}{R}", &[CardType::Sorcery]);
    for name in ["Jodah", "Fist of Suns"] {
        let i = alt_index(&g, &fb, Zone::Hand, name);
        let x0 = Announcement {
            alternative: Some(i),
            x: 0,
            ..ann()
        };
        let out = total(&g, &fb, Zone::Hand, &x0);
        assert_eq!(out.total.mana.to_string(), "{W}{U}{B}{R}{G}");
        assert_eq!(out.mana_value, 1);
        let x3 = Announcement { x: 3, ..x0 };
        assert_eq!(
            try_total(&g, &fb, Zone::Hand, &x3).unwrap_err(),
            CostError::XMustBeZero
        );
    }
}

#[test]
fn jodah_with_kicker_not_with_flashback() {
    ruling!("Jodah, Archmage Eternal", "You can't combine this with other alternative costs, such as flashback. You can pay additional costs, such as kicker, in addition to this alternative cost.");
    ruling!("Fist of Suns", "You can't combine this with other alternative costs, such as flashback. You can pay additional costs, such as kicker, in addition to this alternative cost.");
    cr!("118.9a", "118.9d", "601.2b");
    let mut g = Game::two_player();
    g.add_permanent(jodah(60));
    let mut kavu = card(1, "Kavu Titan", "{1}{G}", &[CardType::Creature]);
    kavu.additional_costs
        .push(AddCostDef::kicker(CostSpec::mana(mc("{2}{G}"))));
    let i = alt_index(&g, &kavu, Zone::Hand, "Jodah");
    let a = Announcement {
        alternative: Some(i),
        additional: vec![1],
        ..ann()
    };
    assert_eq!(mana_str(&g, &kavu, Zone::Hand, &a), "{2}{W}{U}{B}{R}{G}{G}");
    // From the graveyard with flashback, only one alternative cost is announced at a time:
    // the offer lists both, and an announcement names one.
    let mut charge = card(2, "Reckless Charge", "{R}", &[CardType::Sorcery]);
    charge
        .alt_costs
        .push(AltCostDef::flashback(CostSpec::mana(mc("{2}{R}"))));
    let offered = offered_alternatives(&SpellCast {
        game: &g,
        caster: P0,
        card: &charge,
        zone: Zone::Graveyard,
    });
    assert_eq!(
        offered.iter().map(|a| a.name.as_str()).collect::<Vec<_>>(),
        vec!["flashback", "Jodah"]
    );
    let fb = Announcement {
        alternative: Some(0),
        ..ann()
    };
    assert_eq!(mana_str(&g, &charge, Zone::Graveyard, &fb), "{2}{R}");
}

#[test]
fn any_type_of_mana_with_an_alternative_cost() {
    ruling!("Jodah, Archmage Eternal", "you may cast it for Jodah's alternative cost and still spend mana as though it were mana of any color");
    ruling!("Fist of Suns", "you may cast it for Fist of Suns's alternative cost and still spend any color of mana to cover that cost");
    cr!("118.14");
    let mut g = Game::two_player();
    g.add_permanent(jodah(60));
    lands(&mut g, P0, 10, &[ManaType::R; 5]);
    let mut c = card(1, "Stolen Spell", "{6}{U}", &[CardType::Sorcery]);
    c.any_type = true;
    let i = alt_index(&g, &c, Zone::Hand, "Jodah");
    let tc = total(&g, &c, Zone::Hand, &alt(i)).total;
    assert!(can_pay(&g, &tc).unwrap());
    c.any_type = false;
    let tc = total(&g, &c, Zone::Hand, &alt(i)).total;
    assert!(!can_pay(&g, &tc).unwrap());
}

fn omniscience(id: u32) -> Permanent {
    oracle(
        "Omniscience",
        "You may cast spells from your hand without paying their mana costs.",
    );
    let scope = SpellScope {
        spell: Filter::any().yours(),
        from_zone: Some(Zone::Hand),
        ..SpellScope::default()
    };
    let mut alt = AltCostDef::new("Omniscience", AltBase::WithoutPayingManaCost);
    alt.zone = Some(Zone::Hand);
    static_perm(
        id,
        P0,
        "Omniscience",
        &[CardType::Enchantment],
        CostEffect::spells(scope, EffectKind::GrantAlternative(alt)),
    )
}

#[test]
fn omniscience_without_paying_mana_cost() {
    ruling!("Omniscience", "If a spell has {X} in its mana cost, you must choose 0 as the value of X when casting it without paying its mana cost.");
    ruling!("Omniscience", "If the card has any mandatory additional costs, such as that of Tormenting Voice, those must be paid to cast the spell.");
    ruling!(
        "Omniscience",
        "You can, however, pay additional costs, such as kicker costs."
    );
    ruling!("Tormenting Voice", "You must discard exactly one card to cast Tormenting Voice; you can't cast it without discarding a card, and you can't discard additional cards.");
    oracle(
        "Tormenting Voice",
        "As an additional cost to cast this spell, discard a card.",
    );
    cr!("107.3b", "118.9", "118.8", "601.2b", "601.2h");
    let mut g = Game::two_player();
    g.add_permanent(omniscience(60));
    let fb = card(1, "Fireball", "{X}{R}", &[CardType::Sorcery]);
    let i = alt_index(&g, &fb, Zone::Hand, "Omniscience");
    let out = total(&g, &fb, Zone::Hand, &alt(i));
    assert_eq!(out.total.mana.to_string(), "{0}");
    assert_eq!(out.mana_value, 1);
    let x2 = Announcement { x: 2, ..alt(i) };
    assert_eq!(
        try_total(&g, &fb, Zone::Hand, &x2).unwrap_err(),
        CostError::XMustBeZero
    );
    // Not from the graveyard.
    let s = SpellCast {
        game: &g,
        caster: P0,
        card: &fb,
        zone: Zone::Graveyard,
    };
    assert!(offered_alternatives(&s).is_empty());
    // Tormenting Voice: the discard is still required.
    let mut voice = card(2, "Tormenting Voice", "{1}{R}", &[CardType::Sorcery]);
    voice
        .additional_costs
        .push(AddCostDef::mandatory(CostSpec::nothing().with(
            NonManaCost::Discard {
                filter: Filter::any(),
                count: 1,
            },
        )));
    put_in_hand(&mut g, voice.clone());
    assert_eq!(
        cast(&g, P0, ObjId(2), &alt(i), &mut Policy::First).unwrap_err(),
        CastError::Pay(PayError::Unpayable)
    );
    put_in_hand(&mut g, card(3, "Card", "{1}", &[CardType::Artifact]));
    let out = cast(&g, P0, ObjId(2), &alt(i), &mut Policy::First).unwrap();
    assert_eq!(out.payment.shape.discarded, vec![ObjId(3)]);
    assert_eq!(out.total.mana.to_string(), "{0}");
    // Kicker can still be paid.
    let mut kavu = card(4, "Kavu Titan", "{1}{G}", &[CardType::Creature]);
    kavu.additional_costs
        .push(AddCostDef::kicker(CostSpec::mana(mc("{2}{G}"))));
    let k = Announcement {
        additional: vec![1],
        ..alt(i)
    };
    assert_eq!(mana_str(&g, &kavu, Zone::Hand, &k), "{2}{G}");
}

#[test]
fn toxic_deluge_x_is_still_chosen() {
    oracle(
        "Toxic Deluge",
        "As an additional cost to cast this spell, pay X life.",
    );
    ruling!("Toxic Deluge", "If you cast Toxic Deluge without paying its mana cost, you'll still choose a value for X and pay X life.");
    cr!("107.3a", "107.3b", "118.8");
    let mut g = Game::two_player();
    g.add_permanent(omniscience(60));
    let mut deluge = card(1, "Toxic Deluge", "{2}{B}", &[CardType::Sorcery]);
    deluge.additional_costs.push(AddCostDef::mandatory(
        CostSpec::nothing().with_life(Amount::X),
    ));
    let i = alt_index(&g, &deluge, Zone::Hand, "Omniscience");
    let a = Announcement { x: 6, ..alt(i) };
    let out = total(&g, &deluge, Zone::Hand, &a);
    assert_eq!(
        (out.total.mana.to_string(), out.total.life),
        ("{0}".to_string(), 6)
    );
    assert_eq!(out.mana_value, 3);
    let normal = total(&g, &deluge, Zone::Hand, &ann_x(4)).total;
    assert_eq!(
        (normal.mana.to_string(), normal.life),
        ("{2}{B}".to_string(), 4)
    );
}

#[test]
fn strive_without_paying_mana_cost() {
    ruling!("Blinding Flare", "If a spell or ability allows you to cast a strive spell without paying its mana cost, you must pay the additional costs for any targets beyond the first.");
    cr!("118.9d", "601.2f");
    let mut g = Game::two_player();
    g.add_permanent(omniscience(60));
    let mut flare = card(1, "Blinding Flare", "{R}", &[CardType::Sorcery]);
    flare
        .self_effects
        .push(CostEffect::this_spell(EffectKind::Increase {
            cost: CostSpec::mana(mc("{R}")),
            per: Count::TargetsBeyondFirst,
        }));
    let i = alt_index(&g, &flare, Zone::Hand, "Omniscience");
    // Three different target creatures.
    let a = Announcement {
        targets: (0..3)
            .map(|i| Target::Object(creature(20 + i, P1, "Bear", &[Color::G], 2).chars()))
            .collect(),
        ..alt(i)
    };
    assert_eq!(mana_str(&g, &flare, Zone::Hand, &a), "{R}{R}");
}

fn reckless_charge(id: u32) -> Card {
    oracle("Reckless Charge", "Flashback {2}{R}");
    let mut c = card(id, "Reckless Charge", "{R}", &[CardType::Sorcery]);
    c.alt_costs
        .push(AltCostDef::flashback(CostSpec::mana(mc("{2}{R}"))));
    c
}

#[test]
fn flashback_reckless_charge() {
    ruling!("Reckless Charge", "start with the mana cost or alternative cost (such as a flashback cost) you’re paying, add any cost increases, then apply any cost reductions");
    ruling!(
        "Reckless Charge",
        "The mana value of the spell is determined only by its mana cost"
    );
    cr!("702.34a", "118.9", "601.2f");
    let mut g = Game::two_player();
    let rc = reckless_charge(1);
    // From the hand flashback isn't offered.
    assert!(offered_alternatives(&SpellCast {
        game: &g,
        caster: P0,
        card: &rc,
        zone: Zone::Hand
    })
    .is_empty());
    let out = total(&g, &rc, Zone::Graveyard, &alt(0));
    assert_eq!(out.total.mana.to_string(), "{2}{R}");
    assert_eq!(out.mana_value, 1);
    g.add_permanent(static_perm(
        60,
        P1,
        "Sphere of Resistance",
        &[CardType::Artifact],
        CostEffect::spells(SpellScope::default(), more(1)),
    ));
    assert_eq!(mana_str(&g, &rc, Zone::Graveyard, &alt(0)), "{3}{R}");
    // A flashback reduction applies to the flashback cost.
    oracle(
        "Sapphire Medallion",
        "Blue spells you cast cost {1} less to cast.",
    );
    ruling!(
        "Sapphire Medallion",
        "The cost reduction can apply to alternative costs such as flashback costs."
    );
    let mut deep = card(2, "Deep Analysis", "{3}{U}", &[CardType::Sorcery]);
    deep.alt_costs.push(AltCostDef::flashback(
        CostSpec::mana(mc("{1}{U}")).with_life(Amount::Fixed(3)),
    ));
    let scope = SpellScope {
        spell: Filter::colors(&[Color::U]).yours(),
        ..SpellScope::default()
    };
    g.add_permanent(static_perm(
        61,
        P0,
        "Sapphire Medallion",
        &[CardType::Artifact],
        CostEffect::spells(scope, less(1)),
    ));
    let tc = total(&g, &deep, Zone::Graveyard, &alt(0)).total;
    assert_eq!((tc.mana.to_string(), tc.life), ("{1}{U}".to_string(), 3));
}

#[test]
fn flashback_needs_an_instant_or_sorcery() {
    cr!("702.34a");
    let g = Game::two_player();
    let mut c = card(1, "Creature", "{1}{G}", &[CardType::Creature]);
    c.alt_costs.push(AltCostDef::flashback_mana_cost());
    assert!(offered_alternatives(&SpellCast {
        game: &g,
        caster: P0,
        card: &c,
        zone: Zone::Graveyard
    })
    .is_empty());
}

fn snapcaster_flashback(c: &mut Card) {
    oracle(
        "Snapcaster Mage",
        "The flashback cost is equal to its mana cost.",
    );
    c.alt_costs.push(AltCostDef::flashback_mana_cost());
}

#[test]
fn snapcaster_mage_flashback_equal_to_mana_cost() {
    ruling!("Snapcaster Mage", "If you cast an instant or sorcery with {X} in its mana cost this way, you still choose the value of X as part of casting the spell and pay that cost.");
    ruling!("Snapcaster Mage", "If a card with no mana cost gains flashback, it has no flashback cost. It can't be cast this way.");
    ruling!("Snapcaster Mage", "you can't pay any alternative costs such as overload costs. You can pay additional costs such as kicker costs.");
    ruling!("Snapcaster Mage", "If a card has multiple instances of flashback, you may choose any of its flashback costs to pay.");
    ruling!(
        "Ancestral Vision",
        "that cost cannot be paid and the card cannot be cast this way"
    );
    cr!("107.3a", "118.6", "702.34a");
    let mut g = Game::two_player();
    let mut fb = card(1, "Fireball", "{X}{R}", &[CardType::Sorcery]);
    snapcaster_flashback(&mut fb);
    let a = Announcement { x: 3, ..alt(0) };
    let out = total(&g, &fb, Zone::Graveyard, &a);
    assert_eq!(out.total.mana.to_string(), "{3}{R}");
    assert_eq!(out.mana_value, 4);
    // No mana cost: no flashback cost.
    oracle("Ancestral Vision", "Suspend 4");
    let mut vision = Card::new(2, P0, "Ancestral Vision", None, &[CardType::Sorcery]);
    vision.colors_override = Some(vec![Color::U]);
    snapcaster_flashback(&mut vision);
    assert_eq!(
        try_total(&g, &vision, Zone::Graveyard, &alt(0)).unwrap_err(),
        CostError::AlternativeUnavailable
    );
    // Two instances of flashback: either may be chosen.
    let mut rc = reckless_charge(3);
    snapcaster_flashback(&mut rc);
    assert_eq!(mana_str(&g, &rc, Zone::Graveyard, &alt(0)), "{2}{R}");
    assert_eq!(mana_str(&g, &rc, Zone::Graveyard, &alt(1)), "{R}");
    // A kicker can be paid with flashback.
    let mut kicked = card(4, "Burst Lightning", "{R}", &[CardType::Instant]);
    kicked
        .additional_costs
        .push(AddCostDef::kicker(CostSpec::mana(mc("{4}"))));
    snapcaster_flashback(&mut kicked);
    let k = Announcement {
        additional: vec![1],
        ..alt(0)
    };
    assert_eq!(mana_str(&g, &kicked, Zone::Graveyard, &k), "{4}{R}");
    // Cast from the graveyard and paid.
    lands(&mut g, P0, 10, &[ManaType::R, ManaType::R]);
    put_in_graveyard(&mut g, rc);
    let done = cast(&g, P0, ObjId(3), &alt(1), &mut Policy::First).unwrap();
    assert_eq!(done.total.mana.to_string(), "{R}");
    assert!(done.game.player(P0).unwrap().graveyard.is_empty());
}

#[test]
fn snapcaster_flashback_with_delve() {
    ruling!("Treasure Cruise", "Because delve isn't an alternative cost, it can be used in conjunction with alternative costs, such as flashback.");
    cr!("702.66a", "702.66b", "702.34a");
    let mut g = Game::two_player();
    let mut cruise = card(1, "Treasure Cruise", "{7}{U}", &[CardType::Sorcery]);
    cruise.delve = true;
    snapcaster_flashback(&mut cruise);
    put_in_graveyard(&mut g, cruise);
    for i in 0..7 {
        put_in_graveyard(&mut g, card(100 + i, "Card", "{1}", &[CardType::Artifact]));
    }
    lands(&mut g, P0, 10, &[ManaType::U]);
    let out = cast(&g, P0, ObjId(1), &alt(0), &mut Policy::First).unwrap();
    assert_eq!(out.total.mana.to_string(), "{7}{U}");
    assert_eq!(out.payment.shape.delved.len(), 7);
    assert!(
        !out.payment.shape.delved.contains(&ObjId(1)),
        "the spell itself is on the stack"
    );
}

fn elder_deep_fiend() -> Card {
    oracle("Elder Deep-Fiend", "Emerge {5}{U}{U}");
    let mut c = card(1, "Elder Deep-Fiend", "{8}", &[CardType::Creature]);
    c.alt_costs.push(AltCostDef::new(
        "emerge",
        AltBase::Emerge {
            cost: CostSpec::mana(mc("{5}{U}{U}")),
            sacrifice: Filter::types(&[CardType::Creature]),
        },
    ));
    c
}

#[test]
fn emerge_reduces_by_the_sacrificed_creatures_mana_value() {
    ruling!("Elder Deep-Fiend", "You may sacrifice a creature with mana value greater than or equal to the emerge cost. If you do, you'll pay only the colored mana component of the emerge cost.");
    ruling!(
        "Elder Deep-Fiend",
        "Colored mana components of emerge costs can't be reduced with emerge."
    );
    ruling!(
        "Elder Deep-Fiend",
        "You'll just pay the full emerge cost with no reduction."
    );
    ruling!(
        "Elder Deep-Fiend",
        "If you sacrifice a creature with {X} in its mana cost, that X is 0."
    );
    ruling!("Elder Deep-Fiend", "The mana value of a creature spell with emerge isn't affected by whether its emerge cost is paid.");
    cr!("702.119a", "702.119c", "118.9");
    let mut g = Game::two_player();
    let fiend = elder_deep_fiend();
    let mut three = creature(20, P0, "Three", &[Color::G], 3);
    three.mana_value = 3;
    g.add_permanent(three);
    let mut big = creature(21, P0, "Big", &[Color::G], 9);
    big.mana_value = 9;
    g.add_permanent(big);
    let mut token = creature(22, P0, "Token", &[Color::G], 1);
    token.token = true;
    g.add_permanent(token);
    let mut hydra = creature(23, P0, "Hydra", &[Color::G], 4);
    hydra.mana_value = mana_value(&ManaValueOf::Object {
        cost: Some(&mc("{X}{G}")),
        x_on_stack: None,
    });
    g.add_permanent(hydra);
    let em = |id: u32| Announcement {
        alternative: Some(0),
        emerge_sacrifice: Some(ObjId(id)),
        ..ann()
    };
    let out = total(&g, &fiend, Zone::Hand, &em(20));
    assert_eq!(out.total.mana.to_string(), "{2}{U}{U}");
    assert_eq!(
        out.total.other,
        vec![NonManaCost::SacrificeSpecific(ObjId(20))]
    );
    assert_eq!(out.mana_value, 8);
    assert_eq!(mana_str(&g, &fiend, Zone::Hand, &em(21)), "{U}{U}");
    assert_eq!(mana_str(&g, &fiend, Zone::Hand, &em(22)), "{5}{U}{U}");
    assert_eq!(mana_str(&g, &fiend, Zone::Hand, &em(23)), "{4}{U}{U}");
    // Emerge needs a creature to sacrifice; an opponent's won't do.
    assert_eq!(
        try_total(&g, &fiend, Zone::Hand, &alt(0)).unwrap_err(),
        CostError::EmergeSacrificeMissing
    );
    g.add_permanent(creature(24, P1, "Theirs", &[], 1));
    assert_eq!(
        try_total(&g, &fiend, Zone::Hand, &em(24)).unwrap_err(),
        CostError::EmergeSacrificeIllegal
    );
}

#[test]
fn emerge_sacrificed_creature_can_first_tap_for_mana() {
    ruling!("Elder Deep-Fiend", "The creature chosen to be sacrificed is still on the battlefield as the cost of the emerge spell is determined and as you activate mana abilities to cast the emerge spell.");
    ruling!("Elder Deep-Fiend", "If you cast a spell for another cost “rather than paying its mana cost,” such as an emerge cost, you can’t choose to cast it for any other alternative costs.");
    cr!("601.2g", "601.2h", "702.119c");
    let mut g = Game::two_player();
    let mut elf = creature(20, P0, "Elf", &[Color::G], 1);
    elf.mana_value = 1;
    elf.mana_abilities
        .push(ManaAbility::tap_for(&[ManaType::U]));
    g.add_permanent(elf);
    lands(
        &mut g,
        P0,
        10,
        &[
            ManaType::U,
            ManaType::C,
            ManaType::C,
            ManaType::C,
            ManaType::C,
        ],
    );
    put_in_hand(&mut g, elder_deep_fiend());
    let a = Announcement {
        alternative: Some(0),
        emerge_sacrifice: Some(ObjId(20)),
        ..ann()
    };
    let out = cast(&g, P0, ObjId(1), &a, &mut Policy::First).unwrap();
    assert_eq!(out.total.mana.to_string(), "{4}{U}{U}");
    assert!(out
        .payment
        .shape
        .mana_abilities
        .iter()
        .any(|m| m.source == ObjId(20)));
    assert_eq!(out.payment.shape.sacrificed, vec![ObjId(20)]);
}

#[test]
fn catalyst_stone_changes_flashback_costs() {
    oracle("Catalyst Stone", "Flashback costs you pay cost {2} less.");
    cr!("601.2f", "702.34a");
    let mut g = Game::two_player();
    let mut stone = Permanent::new(60, P0, "Catalyst Stone", &[CardType::Artifact]);
    stone.cost_effects.push(CostEffect::spells(
        SpellScope {
            spell: Filter::any().yours(),
            alt_name: Some("flashback".into()),
            ..SpellScope::default()
        },
        less(2),
    ));
    stone.cost_effects.push(CostEffect::spells(
        SpellScope {
            spell: Filter::any().opponents(),
            alt_name: Some("flashback".into()),
            ..SpellScope::default()
        },
        more(2),
    ));
    g.add_permanent(stone);
    let rc = reckless_charge(1);
    assert_eq!(mana_str(&g, &rc, Zone::Graveyard, &alt(0)), "{R}");
    let mut theirs = reckless_charge(2);
    theirs.owner = P1;
    assert_eq!(mana_str(&g, &theirs, Zone::Graveyard, &alt(0)), "{4}{R}");
    // Cast from the hand normally: no change.
    assert_eq!(mana_str(&g, &rc, Zone::Hand, &ann()), "{R}");
}

#[test]
fn no_mana_cost_is_unpayable_unless_an_alternative_cost_is_used() {
    ruling!("Ancestral Vision", "A card with no mana cost can't be cast normally; you'll need a way to cast it for an alternative cost or without paying its mana cost");
    cr!("118.6", "118.6a", "202.1b");
    let mut g = Game::two_player();
    lands(&mut g, P0, 10, &[ManaType::U; 3]);
    let mut vision = Card::new(1, P0, "Ancestral Vision", None, &[CardType::Sorcery]);
    vision.colors_override = Some(vec![Color::U]);
    let tc = total(&g, &vision, Zone::Hand, &ann()).total;
    assert!(tc.unpayable);
    assert!(!can_pay(&g, &tc).unwrap());
    // An increase leaves it unpayable.
    g.add_permanent(static_perm(
        60,
        P1,
        "Sphere of Resistance",
        &[CardType::Artifact],
        CostEffect::spells(SpellScope::default(), more(1)),
    ));
    assert!(total(&g, &vision, Zone::Hand, &ann()).total.unpayable);
    // An alternative cost can be paid.
    g.add_permanent(omniscience(61));
    let i = alt_index(&g, &vision, Zone::Hand, "Omniscience");
    let tc = total(&g, &vision, Zone::Hand, &alt(i)).total;
    assert!(!tc.unpayable);
    assert_eq!(tc.mana.to_string(), "{1}");
    assert!(can_pay(&g, &tc).unwrap());
}
