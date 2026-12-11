//! Additional costs (CR 118.8, 601.2b): kicker, multikicker, buyback, "pay any amount",
//! mandatory sacrifices and discards.

use crate::helpers::*;
use mtg_costs_ref::*;
use mtg_data::{cr, ruling};

fn kicked(times: Vec<u64>) -> Announcement {
    Announcement {
        additional: times,
        ..ann()
    }
}

#[test]
fn kavu_titan_kicker_once() {
    oracle("Kavu Titan", "Kicker {2}{G}");
    ruling!(
        "Kavu Titan",
        "The kicker ability doesn't let you pay a kicker cost more than once."
    );
    ruling!(
        "Kavu Titan",
        "add any cost increases (such as kicker), then apply any cost reductions"
    );
    cr!("702.33a", "702.33d", "118.8a", "118.8b", "118.8d", "601.2b", "601.2f");
    let mut g = Game::two_player();
    let mut kavu = card(1, "Kavu Titan", "{1}{G}", &[CardType::Creature]);
    kavu.additional_costs
        .push(AddCostDef::kicker(CostSpec::mana(mc("{2}{G}"))));
    assert_eq!(mana_str(&g, &kavu, Zone::Hand, &ann()), "{1}{G}");
    let out = total(&g, &kavu, Zone::Hand, &kicked(vec![1]));
    assert_eq!(out.total.mana.to_string(), "{3}{G}{G}");
    assert_eq!(out.mana_value, 2);
    assert_eq!(
        try_total(&g, &kavu, Zone::Hand, &kicked(vec![2])).unwrap_err(),
        CostError::AdditionalTimes { index: 0, times: 2 }
    );
    assert_eq!(
        try_total(&g, &kavu, Zone::Hand, &kicked(vec![1, 1])).unwrap_err(),
        CostError::TooManyAdditional
    );
    // The kicker is added before reductions: Heartless Summoning's {2} takes the {1} of the
    // mana cost and one of the kicker's {2} ({1}{G}{G}); reducing first would leave
    // {2}{G}{G}.
    oracle(
        "Heartless Summoning",
        "Creature spells you cast cost {2} less to cast.",
    );
    ruling!(
        "Heartless Summoning",
        "can only reduce the generic mana portion of a creature spell's cost"
    );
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
    assert_eq!(
        mana_str(&g, &kavu, Zone::Hand, &kicked(vec![1])),
        "{1}{G}{G}"
    );
    assert_eq!(mana_str(&g, &kavu, Zone::Hand, &ann()), "{G}");
}

#[test]
fn archangel_of_wrath_two_kicker_costs() {
    oracle("Archangel of Wrath", "Kicker {B} and/or {R}");
    ruling!("Archangel of Wrath", "You can kick it twice by paying {B}{R}, but you can't kick it twice by paying {B}{B} or {R}{R}.");
    cr!("702.33b", "702.33d");
    let g = Game::two_player();
    let mut a = card(1, "Archangel of Wrath", "{2}{W}{W}", &[CardType::Creature]);
    a.additional_costs
        .push(AddCostDef::kicker(CostSpec::mana(mc("{B}"))));
    a.additional_costs
        .push(AddCostDef::kicker(CostSpec::mana(mc("{R}"))));
    assert_eq!(
        mana_str(&g, &a, Zone::Hand, &kicked(vec![1, 1])),
        "{2}{W}{W}{B}{R}"
    );
    assert_eq!(
        mana_str(&g, &a, Zone::Hand, &kicked(vec![0, 1])),
        "{2}{W}{W}{R}"
    );
    assert!(try_total(&g, &a, Zone::Hand, &kicked(vec![2, 0])).is_err());
}

#[test]
fn everflowing_chalice_multikicker() {
    oracle("Everflowing Chalice", "Multikicker {2}");
    ruling!(
        "Everflowing Chalice",
        "You can cast Everflowing Chalice without kicking it at all if you wish."
    );
    ruling!(
        "Everflowing Chalice",
        "The spell's mana value remains unchanged, no matter what the total cost to cast it was."
    );
    cr!("702.33c", "702.33d", "118.5", "118.5a");
    let mut g = Game::two_player();
    let mut chalice = card(1, "Everflowing Chalice", "{0}", &[CardType::Artifact]);
    chalice
        .additional_costs
        .push(AddCostDef::multikicker(CostSpec::mana(mc("{2}"))));
    let out = total(&g, &chalice, Zone::Hand, &kicked(vec![3]));
    assert_eq!(out.total.mana.to_string(), "{6}");
    assert_eq!(out.mana_value, 0);
    // Unkicked it costs {0}: castable with no resources at all (118.5).
    put_in_hand(&mut g, chalice.clone());
    let free = cast(&g, P0, ObjId(1), &ann(), &mut Policy::First).unwrap();
    assert_eq!(free.total.mana.to_string(), "{0}");
    assert_eq!(free.payment.shape, PaymentShape::default());
    // A reduction reduces the kicker's generic mana too.
    g.add_permanent(static_perm(
        60,
        P1,
        "Helm of Awakening",
        &[CardType::Artifact],
        CostEffect::spells(SpellScope::default(), less(1)),
    ));
    assert_eq!(mana_str(&g, &chalice, Zone::Hand, &kicked(vec![3])), "{5}");
}

#[test]
fn comet_storm_x_and_multikicker() {
    oracle("Comet Storm", "Multikicker {1}");
    ruling!("Comet Storm", "You'll pay a mana cost of {4}{R}{R}, plus a kicker cost of {1}, plus another kicker cost of {1}, for a total of {6}{R}{R}.");
    ruling!("Comet Storm", "First you declare how many times you're going to kick the spell (at the same time you declare the value of X)");
    cr!("702.33c", "107.3a", "601.2b");
    let g = Game::two_player();
    let mut storm = card(1, "Comet Storm", "{X}{R}{R}", &[CardType::Instant]);
    storm
        .additional_costs
        .push(AddCostDef::multikicker(CostSpec::mana(mc("{1}"))));
    let a = Announcement {
        x: 4,
        additional: vec![2],
        ..ann()
    };
    let out = total(&g, &storm, Zone::Hand, &a);
    assert_eq!(out.total.mana.to_string(), "{6}{R}{R}");
    assert_eq!(out.mana_value, 6);
}

#[test]
fn buyback() {
    oracle("Capsize", "Buyback {3}");
    cr!("702.27a", "118.8");
    let g = Game::two_player();
    let mut capsize = card(1, "Capsize", "{1}{U}{U}", &[CardType::Instant]);
    capsize
        .additional_costs
        .push(AddCostDef::buyback(CostSpec::mana(mc("{3}"))));
    assert_eq!(
        mana_str(&g, &capsize, Zone::Hand, &kicked(vec![1])),
        "{4}{U}{U}"
    );
    assert_eq!(mana_str(&g, &capsize, Zone::Hand, &ann()), "{1}{U}{U}");
}

fn chorus(id: u32) -> Permanent {
    oracle(
        "Chorus of the Conclave",
        "As an additional cost to cast creature spells, you may pay any amount of mana.",
    );
    let scope = SpellScope {
        spell: Filter::types(&[CardType::Creature]).yours(),
        ..SpellScope::default()
    };
    static_perm(
        id,
        P0,
        "Chorus of the Conclave",
        &[CardType::Creature],
        CostEffect::spells(
            scope,
            EffectKind::GrantAdditional(AddCostDef::any_amount_of_mana()),
        ),
    )
}

#[test]
fn chorus_of_the_conclave_any_amount() {
    ruling!("Chorus of the Conclave", "Chorus of the Conclave's ability works only while it's on the battlefield, so you can't use it to put +1/+1 counters on itself.");
    ruling!("Chorus of the Conclave", "effectively letting you tap creatures to put +1/+1 counters on the creature with convoke that you're casting");
    cr!("118.8", "118.8a", "601.2b", "702.51a", "702.51b");
    let mut g = Game::two_player();
    // In hand, Chorus grants nothing: casting it offers no "any amount" cost.
    let chorus_card = card(
        1,
        "Chorus of the Conclave",
        "{4}{G}{G}{W}{W}",
        &[CardType::Creature],
    );
    assert!(offered_additional(&SpellCast {
        game: &g,
        caster: P0,
        card: &chorus_card,
        zone: Zone::Hand
    })
    .is_empty());
    g.add_permanent(chorus(60));
    let mut creature_card = card(
        2,
        "Conclave Tribunal Creature",
        "{2}{W}",
        &[CardType::Creature],
    );
    creature_card.convoke = true;
    let offered = offered_additional(&SpellCast {
        game: &g,
        caster: P0,
        card: &creature_card,
        zone: Zone::Hand,
    });
    assert_eq!(offered.len(), 1);
    let out = total(&g, &creature_card, Zone::Hand, &kicked(vec![5]));
    assert_eq!(out.total.mana.to_string(), "{7}{W}");
    assert_eq!(out.mana_value, 3);
    // Noncreature spells don't get it.
    let sorcery = card(3, "Sorcery", "{1}", &[CardType::Sorcery]);
    assert!(try_total(&g, &sorcery, Zone::Hand, &kicked(vec![5])).is_err());
    // Convoke pays the extra mana: eight creatures (one white) and nothing else.
    g.permanent_mut(ObjId(60)).unwrap().colors = vec![Color::G, Color::W];
    for i in 0..7 {
        g.add_permanent(creature(20 + i, P0, "Saproling", &[Color::G], 1));
    }
    put_in_hand(&mut g, creature_card);
    let done = cast(&g, P0, ObjId(2), &kicked(vec![5]), &mut Policy::First).unwrap();
    assert_eq!(done.payment.shape.convoked.len(), 8);
    assert!(done
        .payment
        .shape
        .convoked
        .contains(&(ObjId(60), ConvokePays::Color(Color::W))));
}

/// Reading 11: the announced amount N is {N} generic in the total cost, which reductions
/// reduce like any generic mana (the creature's counters are N, not what was paid).
#[test]
fn chorus_amount_is_reducible_generic_mana() {
    cr!("601.2b", "601.2f", "118.7a");
    let mut g = Game::two_player();
    g.add_permanent(chorus(60));
    g.add_permanent(static_perm(
        61,
        P1,
        "Helm of Awakening",
        &[CardType::Artifact],
        CostEffect::spells(SpellScope::default(), less(1)),
    ));
    // {G}{G} has no generic mana of its own: Helm's {1} comes off the announced 4.
    let c = card(2, "Two-Drop", "{G}{G}", &[CardType::Creature]);
    let out = total(&g, &c, Zone::Hand, &kicked(vec![4]));
    assert_eq!(out.total.mana.to_string(), "{3}{G}{G}");
    assert_eq!(out.mana_value, 2);
    // An amount announced with no mana to pay it is still announced (not clamped): it can't
    // be paid here, and convoke pays it in `chorus_of_the_conclave_any_amount`.
    let mut g2 = g.clone();
    lands(&mut g2, P0, 10, &[ManaType::G, ManaType::G]);
    let big = total(&g2, &c, Zone::Hand, &kicked(vec![9])).total;
    assert_eq!(big.mana.to_string(), "{8}{G}{G}");
    assert!(!can_pay(&g2, &big).unwrap());
}

#[test]
fn mandatory_additional_costs_altars_reap_and_tormenting_voice() {
    ruling!("Altar's Reap", "you cannot cast it without sacrificing a creature, and you cannot sacrifice additional creatures");
    ruling!(
        "Tormenting Voice",
        "You must discard exactly one card to cast Tormenting Voice"
    );
    cr!("118.8", "601.2h", "118.3");
    let mut g = Game::two_player();
    lands(&mut g, P0, 10, &[ManaType::R, ManaType::R]);
    let mut voice = card(1, "Tormenting Voice", "{1}{R}", &[CardType::Sorcery]);
    voice
        .additional_costs
        .push(AddCostDef::mandatory(CostSpec::nothing().with(
            NonManaCost::Discard {
                filter: Filter::any(),
                count: 1,
            },
        )));
    put_in_hand(&mut g, voice);
    assert_eq!(
        cast(&g, P0, ObjId(1), &ann(), &mut Policy::First).unwrap_err(),
        CastError::Pay(PayError::Unpayable)
    );
    put_in_hand(&mut g, card(2, "A", "{1}", &[CardType::Artifact]));
    put_in_hand(&mut g, card(3, "B", "{1}", &[CardType::Artifact]));
    let tc = {
        let mut g2 = g.clone();
        let c = g2.player_mut(P0).unwrap().hand.remove(0);
        let s = SpellCast {
            game: &g2,
            caster: P0,
            card: &c,
            zone: Zone::Hand,
        };
        let tc = spell_total_cost(&s, &ann(), &mut Policy::First)
            .unwrap()
            .total;
        (g2, tc)
    };
    // Exactly one discard: two shapes (A or B), each with one card discarded.
    let sh = shapes(&tc.0, &tc.1);
    assert_eq!(sh.len(), 2);
    assert!(sh.iter().all(|s| s.discarded.len() == 1));
    // Scripted: discard B.
    let mut p = Policy::scripted([Choice::Object(ObjId(3))]);
    let out = cast(&g, P0, ObjId(1), &ann(), &mut p).unwrap();
    assert_eq!(out.payment.shape.discarded, vec![ObjId(3)]);
}
