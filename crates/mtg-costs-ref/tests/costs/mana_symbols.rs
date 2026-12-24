//! Mana symbols, colors and mana value (CR 107.4, 202.2, 202.3), hybrid and Phyrexian
//! announcements (601.2b, 118.13a).

use crate::helpers::*;
use mtg_costs_ref::*;
use mtg_data::{cr, cr_example, ruling};

#[test]
fn parse_and_display_round_trip() {
    cr!("107.4");
    for s in [
        "{3}{U}{U}",
        "{X}{R}",
        "{2/W}{2/W}{2/W}",
        "{G/W/P}",
        "{C/U}",
        "{S}{S}",
        "{W/P}",
        "{C}",
        "{0}",
    ] {
        assert_eq!(mc(s).to_string(), s);
    }
    assert!(ManaCost::parse("{Q/P}").is_err());
    assert!(ManaCost::parse("{2/C}").is_err());
    assert!(ManaCost::parse("{3").is_err());
}

#[test]
fn mana_value_examples_of_202_3() {
    cr_example!("202.3", "{3}{U}{U} translates to a mana value of 5");
    cr_example!("202.3f", "mana cost {1}{W/U}{W/U} is 3");
    cr_example!("202.3f", "mana cost {2/B}{2/B}{2/B} is 6");
    cr_example!("202.3g", "mana cost {1}{W/P}{W/P} is 3");
    assert_eq!(mc("{3}{U}{U}").mana_value(0), 5);
    assert_eq!(mc("{1}{W/U}{W/U}").mana_value(0), 3);
    assert_eq!(mc("{2/B}{2/B}{2/B}").mana_value(0), 6);
    assert_eq!(mc("{1}{W/P}{W/P}").mana_value(0), 3);
    // {C/W} contributes 1, {S} contributes 1.
    assert_eq!(mc("{C/W}{C/U}{C/B}{C/R}{C/G}").mana_value(0), 5);
    assert_eq!(mc("{S}{S}").mana_value(0), 2);
}

#[test]
fn mana_value_of_objects_202_3a_to_d() {
    cr!("202.3a", "202.3b", "202.3c", "202.3d");
    cr_example!(
        "202.3b",
        "Huntmaster of the Fells is a nonmodal double-faced card"
    );
    cr_example!(
        "202.3b",
        "A Clone enters the battlefield as a copy of Ravager of the Fells"
    );
    cr_example!("202.3b", "Insectile Aberration is the back face");
    let huntmaster = mc("{2}{R}{G}");
    assert_eq!(
        mana_value(&ManaValueOf::Object {
            cost: Some(&huntmaster),
            x_on_stack: None
        }),
        4
    );
    // Transformed to Ravager of the Fells: still 4.
    assert_eq!(
        mana_value(&ManaValueOf::NonmodalBackFace {
            front: Some(&huntmaster)
        }),
        4
    );
    // A Clone (or Insectile Aberration) copying Ravager: 0.
    assert_eq!(mana_value(&ManaValueOf::CopyOfNonmodalBackFace), 0);
    // No mana cost: 0.
    assert_eq!(
        mana_value(&ManaValueOf::Object {
            cost: None,
            x_on_stack: None
        }),
        0
    );
    // A melded permanent: the sum of its fronts; a copy of it: 0.
    let (a, b) = (mc("{2}{W}{W}"), mc("{3}{W}"));
    assert_eq!(
        mana_value(&ManaValueOf::Melded {
            fronts: vec![Some(&a), Some(&b)]
        }),
        8
    );
    assert_eq!(mana_value(&ManaValueOf::CopyOfMelded), 0);
    // A split card: combined off the stack (and fused), one half on the stack.
    let (fire, ice) = (mc("{1}{R}"), mc("{1}{U}"));
    assert_eq!(
        mana_value(&ManaValueOf::SplitCombined {
            halves: vec![&fire, &ice]
        }),
        4
    );
    assert_eq!(
        mana_value(&ManaValueOf::SplitHalfOnStack { half: &ice, x: 0 }),
        2
    );
}

#[test]
fn x_counts_on_the_stack_only() {
    cr!("202.3e", "107.3a", "107.3g");
    ruling!(
        "Void Winnower",
        "use the value chosen for X to determine if the spell's mana value is even"
    );
    ruling!(
        "Void Winnower",
        "For creatures on the battlefield with {X} in their mana costs, the value for X is 0"
    );
    // Endless One ({X}) cast with X = 5 has mana value 5 on the stack; off the stack, 0.
    let mut g = Game::two_player();
    let endless = card(1, "Endless One", "{X}", &[CardType::Creature]);
    let out = total(&g, &endless, Zone::Hand, &ann_x(5));
    assert_eq!(out.mana_value, 5);
    assert_eq!(out.total.mana.to_string(), "{5}");
    assert_eq!(mc("{X}").mana_value(0), 0);
    // Mistcutter Hydra ({X}{G}) on the battlefield: mana value 1.
    let mut hydra = creature(2, P0, "Mistcutter Hydra", &[Color::G], 0);
    hydra.mana_value = mana_value(&ManaValueOf::Object {
        cost: Some(&mc("{X}{G}")),
        x_on_stack: None,
    });
    assert_eq!(hydra.mana_value, 1);
    g.add_permanent(hydra);
}

#[test]
fn colors_of_mana_costs_202_2() {
    cr_example!("202.2a", "an object with a mana cost of {2}{W} is white");
    cr!("202.2b", "202.2c", "202.2d");
    assert_eq!(mc("{2}{W}").colors(), vec![Color::W]);
    assert!(mc("{2}").colors().is_empty());
    assert_eq!(mc("{2}{W}{B}").colors(), vec![Color::W, Color::B]);
    assert_eq!(mc("{G/W/P}").colors(), vec![Color::W, Color::G]);
    assert_eq!(mc("{2/W}").colors(), vec![Color::W]);
    assert_eq!(mc("{U/P}").colors(), vec![Color::U]);
}

/// {G/W}{G/W} can be paid with {G}{G}, {G}{W} or {W}{W}: the nonhybrid equivalent is
/// announced (CR 601.2b) and only that can then be paid.
#[test]
fn hybrid_example_of_107_4e() {
    cr_example!(
        "107.4e",
        "{G/W}{G/W} can be paid by spending {G}{G}, {G}{W}, or {W}{W}"
    );
    cr!("601.2b", "118.13a");
    let g = Game::two_player();
    let c = card(1, "Hybrid", "{G/W}{G/W}", &[CardType::Sorcery]);
    let gw = |a: Color, b: Color| Announcement {
        hybrid: vec![HybridHalf::Color(a), HybridHalf::Color(b)],
        ..ann()
    };
    assert_eq!(
        mana_str(&g, &c, Zone::Hand, &gw(Color::G, Color::G)),
        "{G}{G}"
    );
    assert_eq!(
        mana_str(&g, &c, Zone::Hand, &gw(Color::G, Color::W)),
        "{W}{G}"
    );
    assert_eq!(
        mana_str(&g, &c, Zone::Hand, &gw(Color::W, Color::W)),
        "{W}{W}"
    );
    // A half that isn't on the symbol, or a missing announcement, is refused.
    assert!(matches!(
        try_total(&g, &c, Zone::Hand, &gw(Color::U, Color::W)),
        Err(CostError::BadHybridChoice(..))
    ));
    assert!(matches!(
        try_total(&g, &c, Zone::Hand, &ann()),
        Err(CostError::HybridChoices {
            expected: 2,
            got: 0
        })
    ));
    // Announced {G}{G}: a pool of {G}{W} can't pay it; announced {G}{W}: it can.
    let mut g2 = g.clone();
    pool(&mut g2, P0, &[ManaType::G, ManaType::W]);
    let gg = total(&g2, &c, Zone::Hand, &gw(Color::G, Color::G)).total;
    assert!(!can_pay(&g2, &gg).unwrap());
    let gwc = total(&g2, &c, Zone::Hand, &gw(Color::G, Color::W)).total;
    assert!(can_pay(&g2, &gwc).unwrap());
}

/// {W/P}{W/P} can be paid with {W}{W}, {W} and 2 life, or 4 life.
#[test]
fn phyrexian_example_of_107_4f() {
    cr_example!("107.4f", "{W/P}{W/P} can be paid by spending {W}{W}");
    cr!("601.2b", "118.3b");
    let mut g = Game::two_player();
    pool(&mut g, P0, &[ManaType::W, ManaType::W]);
    let c = card(1, "Phyrexian", "{W/P}{W/P}", &[CardType::Sorcery]);
    let with = |a: PhyPay, b: PhyPay| Announcement {
        phyrexian: vec![a, b],
        ..ann()
    };
    let w = PhyPay::Mana(Color::W);
    let cases = [
        (with(w, w), "{W}{W}", 0),
        (with(w, PhyPay::Life), "{W}", 2),
        (with(PhyPay::Life, PhyPay::Life), "{0}", 4),
    ];
    for (a, mana, life) in cases {
        let out = total(&g, &c, Zone::Hand, &a);
        assert_eq!(out.total.mana.to_string(), mana);
        assert_eq!(out.total.life, life);
        let p = pay(&g, &out.total, &mut Policy::First).unwrap();
        assert_eq!(p.shape.life_paid, life);
        assert_eq!(p.game.player(P0).unwrap().life, 20 - life as i64);
    }
    // A Phyrexian symbol of another color can't be paid with that color.
    assert!(matches!(
        try_total(&g, &c, Zone::Hand, &with(PhyPay::Mana(Color::U), w)),
        Err(CostError::BadPhyrexianChoice(..))
    ));
}

#[test]
fn gitaxian_probe() {
    oracle("Gitaxian Probe", "{U/P}");
    ruling!("Gitaxian Probe", "count each Phyrexian mana symbol as 1");
    ruling!(
        "Gitaxian Probe",
        "If you're at 1 life or less, you can't pay 2 life."
    );
    ruling!("Gitaxian Probe", "you choose how to pay for each Phyrexian mana symbol at the same time you would choose modes or choose a value for X");
    ruling!("Gitaxian Probe", "is each color that appears in that mana cost, regardless of how that cost may have been paid");
    cr!("118.3", "119.4", "202.3g", "202.2d");
    let mut g = Game::two_player();
    let probe = card(1, "Gitaxian Probe", "{U/P}", &[CardType::Sorcery]);
    let life = Announcement {
        phyrexian: vec![PhyPay::Life],
        ..ann()
    };
    let out = total(&g, &probe, Zone::Hand, &life);
    assert_eq!(out.mana_value, 1);
    assert_eq!(out.total.life, 2);
    assert_eq!(out.total.mana.to_string(), "{0}");
    match &out.total.paid_for {
        PaidFor::Spell(c) => assert_eq!(c.colors, vec![Color::U]),
        other => panic!("{other:?}"),
    }
    for (l, ok) in [(3, true), (2, true), (1, false), (0, false), (-4, false)] {
        g.player_mut(P0).unwrap().life = l;
        assert_eq!(can_pay(&g, &out.total).unwrap(), ok, "life {l}");
    }
}

#[test]
fn kitchen_finks_hybrid() {
    oracle("Kitchen Finks", "{1}{G/W}{G/W}");
    cr!("202.3f", "107.4e", "601.2b");
    let mut g = Game::two_player();
    lands(&mut g, P0, 10, &[ManaType::W, ManaType::W, ManaType::B]);
    let finks = card(1, "Kitchen Finks", "{1}{G/W}{G/W}", &[CardType::Creature]);
    assert_eq!(finks.mana_cost.as_ref().unwrap().mana_value(0), 3);
    let ann_ww = Announcement {
        hybrid: vec![HybridHalf::Color(Color::W), HybridHalf::Color(Color::W)],
        ..ann()
    };
    let ann_gw = Announcement {
        hybrid: vec![HybridHalf::Color(Color::G), HybridHalf::Color(Color::W)],
        ..ann()
    };
    let ww = total(&g, &finks, Zone::Hand, &ann_ww).total;
    assert!(can_pay(&g, &ww).unwrap());
    let gw = total(&g, &finks, Zone::Hand, &ann_gw).total;
    assert!(!can_pay(&g, &gw).unwrap());
    assert_eq!(total(&g, &finks, Zone::Hand, &ann_gw).mana_value, 3);
}

#[test]
fn spectral_procession_monocolored_hybrid() {
    oracle("Spectral Procession", "{2/W}{2/W}{2/W}");
    ruling!(
        "Spectral Procession",
        "Spectral Procession is white even if you spend six blue mana to cast it"
    );
    ruling!(
        "Spectral Procession",
        "Spectral Procession has a mana value of 6, even if you spend {W}{W}{W} to cast it"
    );
    ruling!(
        "Spectral Procession",
        "you can pay for Spectral Procession by spending {W}{W}{W}, {2}{W}{W}, {4}{W}, or {6}"
    );
    ruling!("Spectral Procession", "it applies to a monocolored hybrid spell only if you've chosen a method of paying for it that includes generic mana");
    cr!("107.4e", "118.7a", "202.2d", "202.3f", "601.2b");
    let mut g = Game::two_player();
    let sp = card(
        1,
        "Spectral Procession",
        "{2/W}{2/W}{2/W}",
        &[CardType::Sorcery],
    );
    let (w, two) = (HybridHalf::Color(Color::W), HybridHalf::Generic(2));
    let halves = |h: [HybridHalf; 3]| Announcement {
        hybrid: h.to_vec(),
        ..ann()
    };
    let expect = [
        ([w, w, w], "{W}{W}{W}"),
        ([two, w, w], "{2}{W}{W}"),
        ([two, two, w], "{4}{W}"),
        ([two, two, two], "{6}"),
    ];
    for (h, s) in expect {
        let out = total(&g, &sp, Zone::Hand, &halves(h));
        assert_eq!(out.total.mana.to_string(), s);
        assert_eq!(out.mana_value, 6);
        match &out.total.paid_for {
            PaidFor::Spell(c) => assert_eq!(c.colors, vec![Color::W]),
            other => panic!("{other:?}"),
        }
    }
    // Six blue mana pays the {6} announcement.
    pool(&mut g, P0, &[ManaType::U; 6]);
    let six = total(&g, &sp, Zone::Hand, &halves([two, two, two])).total;
    assert!(can_pay(&g, &six).unwrap());
    // A generic reduction (Helm of Awakening) applies only if a generic half was chosen.
    g.add_permanent(static_perm(
        50,
        P1,
        "Helm of Awakening",
        &[CardType::Artifact],
        CostEffect::spells(SpellScope::default(), less(1)),
    ));
    assert_eq!(
        mana_str(&g, &sp, Zone::Hand, &halves([w, w, w])),
        "{W}{W}{W}"
    );
    assert_eq!(
        mana_str(&g, &sp, Zone::Hand, &halves([two, w, w])),
        "{1}{W}{W}"
    );
}

const HU: HybridHalf = HybridHalf::Color(Color::U);
const HR: HybridHalf = HybridHalf::Color(Color::R);
const HW: HybridHalf = HybridHalf::Color(Color::W);
const H2: HybridHalf = HybridHalf::Generic(2);

/// Riverwheel Sweep, {2/U}{2/R}{2/W}.
fn riverwheel_sweep() -> Card {
    oracle("Riverwheel Sweep", "{2/U}{2/R}{2/W}");
    card(
        1,
        "Riverwheel Sweep",
        "{2/U}{2/R}{2/W}",
        &[CardType::Sorcery],
    )
}

fn stormcatch_mentor(id: u32) -> Permanent {
    oracle(
        "Stormcatch Mentor",
        "Instant and sorcery spells you cast cost {1} less to cast.",
    );
    let scope = SpellScope {
        spell: Filter::types(&[CardType::Instant, CardType::Sorcery]).yours(),
        ..SpellScope::default()
    };
    static_perm(
        id,
        P0,
        "Stormcatch Mentor",
        &[CardType::Creature],
        CostEffect::spells(scope, less(1)),
    )
}

/// Every total reachable over every announcement of Riverwheel Sweep's three hybrid symbols
/// and every order of reductions: one per announcement, in the order {2/U}, {2/R}, {2/W}.
fn sweep_totals(g: &Game) -> Vec<([HybridHalf; 3], Vec<String>)> {
    let sweep = riverwheel_sweep();
    let s = SpellCast {
        game: g,
        caster: P0,
        card: &sweep,
        zone: Zone::Hand,
    };
    let mut out = Vec::new();
    for u in [HU, H2] {
        for r in [HR, H2] {
            for w in [HW, H2] {
                let a = Announcement {
                    hybrid: vec![u, r, w],
                    ..ann()
                };
                let totals = all_spell_total_costs(&s, &a).unwrap();
                out.push((
                    [u, r, w],
                    totals.iter().map(|t| t.mana.to_string()).collect(),
                ));
            }
        }
    }
    out
}

fn assert_sweep_totals(g: &Game, expected: [([HybridHalf; 3], &str); 8]) {
    let expected: Vec<_> = expected
        .iter()
        .map(|(h, s)| (*h, vec![s.to_string()]))
        .collect();
    assert_eq!(sweep_totals(g), expected);
}

/// The nonhybrid equivalent is announced (601.2b) before the total cost is determined
/// (601.2f), so {1} less takes one of the two generic mana of a symbol announced as its
/// generic half, and nothing if every symbol was announced as its color.
#[test]
fn riverwheel_sweep_with_one_less() {
    cr!("601.2b", "601.2f", "118.7", "118.7a", "107.4e");
    ruling!(
        "Stormcatch Mentor",
        "The cost reduction applies only to generic mana in the total cost of instant and sorcery spells you cast."
    );
    ruling!(
        "Stormcatch Mentor",
        "The mana value of the spell is determined by only its mana cost"
    );
    let mut g = Game::two_player();
    // Without the Mentor.
    assert_sweep_totals(
        &g,
        [
            ([HU, HR, HW], "{W}{U}{R}"),
            ([HU, HR, H2], "{2}{U}{R}"),
            ([HU, H2, HW], "{2}{W}{U}"),
            ([HU, H2, H2], "{4}{U}"),
            ([H2, HR, HW], "{2}{W}{R}"),
            ([H2, HR, H2], "{4}{R}"),
            ([H2, H2, HW], "{4}{W}"),
            ([H2, H2, H2], "{6}"),
        ],
    );
    g.add_permanent(stormcatch_mentor(60));
    assert_sweep_totals(
        &g,
        [
            ([HU, HR, HW], "{W}{U}{R}"),
            ([HU, HR, H2], "{1}{U}{R}"),
            ([HU, H2, HW], "{1}{W}{U}"),
            ([HU, H2, H2], "{3}{U}"),
            ([H2, HR, HW], "{1}{W}{R}"),
            ([H2, HR, H2], "{3}{R}"),
            ([H2, H2, HW], "{3}{W}"),
            ([H2, H2, H2], "{5}"),
        ],
    );
    // Three mana {U}{R}{G} pay {U}{R}{1}, though not {U}{R}{W} nor the unreduced {2}{U}{R};
    // the mana value stays 6.
    pool(&mut g, P0, &[ManaType::U, ManaType::R, ManaType::G]);
    put_in_hand(&mut g, riverwheel_sweep());
    let with = |h: [HybridHalf; 3]| Announcement {
        hybrid: h.to_vec(),
        ..ann()
    };
    let out = cast(&g, P0, ObjId(1), &with([HU, HR, H2]), &mut Policy::First).unwrap();
    assert_eq!(out.mana_value, 6);
    assert!(cast(&g, P0, ObjId(1), &with([HU, HR, HW]), &mut Policy::First).is_err());
    let mut no_mentor = g.clone();
    no_mentor.battlefield.clear();
    assert!(cast(
        &no_mentor,
        P0,
        ObjId(1),
        &with([HU, HR, H2]),
        &mut Policy::First
    )
    .is_err());
}

/// {2} less, from one effect or from two of {1}: it comes off the generic mana of all the
/// generic halves announced together, never more than there is, and never off a colored half.
#[test]
fn riverwheel_sweep_with_two_less() {
    cr!("601.2b", "601.2f", "118.7", "118.7a");
    let expected = [
        ([HU, HR, HW], "{W}{U}{R}"),
        ([HU, HR, H2], "{U}{R}"),
        ([HU, H2, HW], "{W}{U}"),
        ([HU, H2, H2], "{2}{U}"),
        ([H2, HR, HW], "{W}{R}"),
        ([H2, HR, H2], "{2}{R}"),
        ([H2, H2, HW], "{2}{W}"),
        ([H2, H2, H2], "{4}"),
    ];
    let mut two_mentors = Game::two_player();
    two_mentors.add_permanent(stormcatch_mentor(60));
    two_mentors.add_permanent(stormcatch_mentor(61));
    assert_sweep_totals(&two_mentors, expected);
    let mut one_effect = Game::two_player();
    one_effect.add_permanent(static_perm(
        60,
        P0,
        "Two Less",
        &[CardType::Artifact],
        CostEffect::spells(yours(), less(2)),
    ));
    assert_sweep_totals(&one_effect, expected);
    // A single {2/U} announced as {2} is reduced to nothing, which is {0} (118.7);
    // announced as {U} it still costs {U}.
    let single = card(2, "Single", "{2/U}", &[CardType::Sorcery]);
    let with = |h: HybridHalf| Announcement {
        hybrid: vec![h],
        ..ann()
    };
    assert_eq!(mana_str(&one_effect, &single, Zone::Hand, &with(H2)), "{0}");
    assert_eq!(mana_str(&one_effect, &single, Zone::Hand, &with(HU)), "{U}");
}
