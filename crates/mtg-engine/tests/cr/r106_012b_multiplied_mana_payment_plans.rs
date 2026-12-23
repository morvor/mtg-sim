//! CR 106.12b: a replacement effect that multiplies the mana a permanent is tapped for
//! ("it produces twice as much of that mana instead", Mana Reflection; three times, Nyxbloom
//! Ancient) makes more of the types chosen for the ability's own mana. The payment planner
//! counts all of it, as it will be made: Relic of Sauron's "two mana in any combination of
//! {U}, {B}, and/or {R}" doubled is {U}{U}{B}{B} or {U}{U}{U}{U}, never {U}{U}{U}{B}, and
//! the ability's own choices follow the plan. Before item engine-fixes-dec23 the first was
//! planned and then not made (the Relic's choice took {U}{U}), and sources with more ways to
//! choose than the planner listed (Gilded Lotus, Sage of the Maze) were planned as if
//! nothing multiplied their mana.

use mtg_engine::card::card;
use mtg_engine::mana::{ManaCost, ManaType, SpendContext, XSpend};
use mtg_engine::mana_abilities::{pay_mana, plan_payment};
use mtg_engine::testing::*;
use mtg_engine::types::{Color, ColorSet};
use mtg_engine::*;
use std::time::{Duration, Instant};

fn board(cards: &[(PlayerId, &str)]) -> TestGame {
    let mut t = TestGame::new(2);
    for (p, name) in cards {
        let c = card(name);
        assert!(
            c.is_fully_supported(),
            "{name}: unsupported {:?}",
            c.unsupported_text()
        );
        t.battlefield(*p, name);
    }
    t.settle();
    t
}

/// Whether P0 can pay `cost` (a planned payment), and whether the payment is then made, on
/// a copy of the game: both must agree.
fn payable(t: &TestGame, cost: &str) -> bool {
    let cost = ManaCost::parse(cost).unwrap();
    let spend = SpendContext::default();
    let planned = plan_payment(&t.g, P0, &cost, &spend, None).is_some();
    let mut g = t.g.clone();
    let paid = pay_mana(&mut g, P0, &cost, &spend, None).is_some();
    assert_eq!(planned, paid, "{cost:?}: planned {planned}, paid {paid}");
    planned
}

fn check(t: &TestGame, yes: &[&str], no: &[&str]) {
    for c in yes {
        assert!(payable(t, c), "{c} should be payable");
    }
    for c in no {
        assert!(!payable(t, c), "{c} shouldn't be payable");
    }
}

/// The types of the mana in P0's pool, in order.
fn pool(t: &TestGame) -> Vec<ManaType> {
    let mut v: Vec<ManaType> = t.g.player(P0).mana_pool.mana.iter().map(|m| m.ty).collect();
    v.sort();
    v
}

#[test]
fn two_mana_in_any_combination_is_doubled_type_by_type() {
    cr!("106.12b", "601.2g", "605.3a");
    ruling!(
        "Mana Reflection",
        "Mana Reflection doesn't produce any mana itself. Rather, it causes permanents you tap for mana to produce more mana."
    );
    // Relic of Sauron: "{T}: Add two mana in any combination of {U}, {B}, and/or {R}."
    let mut t = board(&[(P0, "Mana Reflection"), (P0, "Relic of Sauron")]);
    check(
        &t,
        &[
            "{U}{U}{B}{B}",
            "{U}{B}",
            "{B}{R}{2}",
            "{R}{R}{R}{R}",
            "{4}",
            "{U}{U}{R}",
        ],
        &[
            "{U}{U}{U}{B}",
            "{U}{B}{R}",
            "{U}{U}{U}{1}{B}",
            "{5}",
            "{W}",
            "{G}{1}",
        ],
    );
    // The Relic is tapped for {U}{B}, which becomes {U}{U}{B}{B}.
    let cost = ManaCost::parse("{U}{B}").unwrap();
    assert!(pay_mana(&mut t.g, P0, &cost, &SpendContext::default(), None).is_some());
    assert_eq!(pool(&t), vec![ManaType::U, ManaType::B]);
}

#[test]
fn a_source_with_many_ways_of_choosing_its_types_is_multiplied_too() {
    cr!("106.12b", "601.2g");
    ruling!(
        "Nyxbloom Ancient",
        "Nyxbloom Ancient doesn't produce any mana itself. Rather, it causes permanents you tap for mana to produce more mana."
    );
    ruling!(
        "Nyxbloom Ancient",
        "The effects of multiple Nyxbloom Ancients are cumulative."
    );
    // Gilded Lotus: "{T}: Add three mana of any one color."
    let t = board(&[(P0, "Mana Reflection"), (P0, "Gilded Lotus")]);
    check(
        &t,
        &["{G}{G}{G}{G}{G}{G}", "{6}", "{W}{W}{4}"],
        &["{G}{G}{G}{G}{G}{W}", "{7}", "{W}{U}"],
    );
    // Sage of the Maze: "{T}: Add two mana in any combination of colors."
    let t = board(&[(P0, "Mana Reflection"), (P0, "Sage of the Maze")]);
    check(
        &t,
        &[
            "{W}{W}{U}{U}",
            "{W}{U}",
            "{G}{G}{G}{G}",
            "{4}",
            "{W/U}{W/U}{B}{1}",
        ],
        &["{W}{U}{B}", "{W}{W}{W}{U}", "{5}"],
    );
    let t = board(&[(P0, "Nyxbloom Ancient"), (P0, "Sage of the Maze")]);
    check(
        &t,
        &["{W}{W}{W}{U}{U}{U}", "{R}{R}{R}{R}{1}{1}", "{6}"],
        &["{W}{W}{W}{W}{U}{U}{U}", "{W}{U}{B}", "{7}"],
    );
    // Axebane Guardian: "{T}: Add X mana in any combination of colors, where X is the number
    // of creatures you control with defender." X = 3.
    let t = board(&[
        (P0, "Mana Reflection"),
        (P0, "Axebane Guardian"),
        (P0, "Wall of Wood"),
        (P0, "Wall of Stone"),
    ]);
    check(
        &t,
        &["{W}{W}{U}{U}{B}{B}", "{W}{U}{B}{3}", "{W}{W}{W}{U}", "{6}"],
        &["{W}{U}{B}{R}", "{W}{W}{W}{U}{U}{U}", "{7}"],
    );
    // Two Ancients: nine times as much.
    let t = board(&[
        (P0, "Nyxbloom Ancient"),
        (P0, "Nyxbloom Ancient"),
        (P0, "Gilded Lotus"),
    ]);
    check(&t, &["{27}", "{G}{G}{25}"], &["{28}", "{G}{W}"]);
}

/// The player isn't asked what mana to add for a type the plan needs, and is asked for one
/// it doesn't need.
#[test]
fn a_choice_the_payment_doesnt_need_is_the_players() {
    cr!("106.12b", "605.3b");
    let mut t = board(&[(P0, "Mana Reflection"), (P0, "Sage of the Maze")]);
    // Sage of the Maze for {W}: {W}{W} and two mana of a type P0 chooses, {R}.
    // (W, U, B, R, G.)
    t.answer(P0, DecisionKind::Option, Answer::Index(3));
    let cost = ManaCost::parse("{W}").unwrap();
    assert!(pay_mana(&mut t.g, P0, &cost, &SpendContext::default(), None).is_some());
    assert_eq!(pool(&t), vec![ManaType::W, ManaType::R, ManaType::R]);
}

/// "Add {W}{W}, {W}{U}, or {U}{U}." (Mystic Gate) and "Add {B}{B} or {G}{G}."-like choices:
/// the option chosen is the one that makes the mana planned once it's doubled.
#[test]
fn an_option_is_chosen_for_the_mana_it_makes_once_doubled() {
    cr!("106.12b", "605.3a", "601.2g");
    // Mystic Gate: "{T}: Add {C}. / {W/U}, {T}: Add {W}{W}, {W}{U}, or {U}{U}."
    let t = board(&[(P0, "Mana Reflection"), (P0, "Mystic Gate"), (P0, "Plains")]);
    check(
        &t,
        &["{W}{W}{U}{U}", "{U}{U}{U}{U}", "{W}{W}{W}{W}", "{U}{U}{2}"],
        &["{U}{U}{U}{W}{W}", "{6}", "{U}{U}{U}{U}{U}", "{W}{U}{B}"],
    );
}

/// The types of the mana a triggered mana ability adds follow the multiplied mana, which it
/// doesn't multiply.
#[test]
fn mana_added_by_a_trigger_is_of_a_type_made_and_not_multiplied() {
    cr!("106.12a", "106.12b", "605.4a");
    ruling!(
        "Mana Reflection",
        "If an ability triggers “whenever you tap” something for mana and produces mana, that triggered mana ability won't be affected by Mana Reflection."
    );
    let t = board(&[
        (P0, "Mana Reflection"),
        (P0, "Kinnan, Bonder Prodigy"),
        (P0, "Relic of Sauron"),
    ]);
    check(
        &t,
        &[
            "{U}{U}{B}{B}{B}",
            "{U}{U}{U}{B}{B}",
            "{R}{R}{R}{R}{R}",
            "{5}",
        ],
        &["{U}{U}{B}{B}{R}", "{6}", "{U}{U}{U}{U}{B}"],
    );
    let t = board(&[
        (P1, "Heartbeat of Spring"),
        (P0, "Mana Reflection"),
        (P0, "Lotus Field"),
    ]);
    check(
        &t,
        &["{G}{G}{G}{G}{G}{G}{G}", "{7}"],
        &["{G}{G}{G}{G}{G}{G}{W}", "{8}"],
    );
}

/// Mana changed to "a color of your choice" (Pulse of Llanowar) is of one color, however
/// much of it there is.
#[test]
fn mana_changed_to_a_color_of_your_choice_is_of_one_color() {
    cr!("106.12b", "616.1");
    // Pulse of Llanowar: "If a basic land you control is tapped for mana, it produces mana of
    // a color of your choice instead of any other type."
    let t = board(&[
        (P0, "Pulse of Llanowar"),
        (P0, "Mana Reflection"),
        (P0, "Forest"),
    ]);
    check(&t, &["{W}{W}", "{U}{U}", "{2}"], &["{W}{U}", "{3}"]);
}

/// On boards where mana is multiplied, every cost of one to five symbols of the five colors
/// and colorless is planned exactly when the mana the permanents make can pay it, whatever
/// is chosen, and the payment makes it.
#[test]
fn every_small_cost_is_planned_exactly_when_it_is_paid() {
    cr!("106.12b", "601.2g");
    /// The pools a source makes: `n` choices among the types, each making `k` mana.
    fn pools(types: &[usize], n: usize, k: usize) -> Vec<[usize; 6]> {
        let mut out = vec![[0; 6]];
        for _ in 0..n {
            out = out
                .iter()
                .flat_map(|p| {
                    types.iter().map(move |t| {
                        let mut p = *p;
                        p[*t] += k;
                        p
                    })
                })
                .collect();
            out.sort();
            out.dedup();
        }
        out
    }
    let colors = [0, 1, 2, 3, 4];
    // W, U, B, R, G, C as 0 to 5.
    type Board<'a> = (&'a [(PlayerId, &'a str)], Vec<Vec<[usize; 6]>>);
    let boards: Vec<Board> = vec![
        (
            &[(P0, "Mana Reflection"), (P0, "Relic of Sauron")],
            vec![pools(&[1, 2, 3], 2, 2)],
        ),
        (
            &[(P0, "Nyxbloom Ancient"), (P0, "Sage of the Maze")],
            vec![pools(&colors, 2, 3)],
        ),
        (
            &[
                (P0, "Mana Reflection"),
                (P0, "Axebane Guardian"),
                (P0, "Wall of Wood"),
                (P0, "Wall of Stone"),
            ],
            vec![pools(&colors, 3, 2)],
        ),
        (
            &[
                (P0, "Mana Reflection"),
                (P0, "Zaxara, the Exemplary"),
                (P0, "Relic of Sauron"),
                (P0, "Wastes"),
            ],
            vec![
                pools(&colors, 1, 4),
                pools(&[1, 2, 3], 2, 2),
                pools(&[5], 1, 2),
            ],
        ),
    ];
    let symbols = ["{W}", "{U}", "{B}", "{R}", "{G}", "{C}"];
    for (cards, sources) in boards {
        let t = board(cards);
        // Every pool the sources make together.
        let mut all = vec![[0; 6]];
        for s in &sources {
            all = all
                .iter()
                .flat_map(|p| s.iter().map(move |q| std::array::from_fn(|i| p[i] + q[i])))
                .collect();
        }
        // With X limited to mana of one or two colors, up to five of it.
        for colors in [
            vec![Color::White],
            vec![Color::Black],
            vec![Color::White, Color::Blue],
            vec![Color::Blue, Color::Black],
        ] {
            let xs: Vec<usize> = colors
                .iter()
                .map(|c| Color::ALL.iter().position(|d| d == c).unwrap())
                .collect();
            let spend = |amount| SpendContext {
                x_spend: Some(XSpend {
                    amount,
                    colors: ColorSet::from_iter(colors.iter().copied()),
                    distinct: false,
                }),
                ..Default::default()
            };
            for x in 1..=5usize {
                for a in 0..6 {
                    for b in a..6 {
                        let mut need = [0; 6];
                        need[a] += 1;
                        need[b] += 1;
                        let possible = all.iter().any(|p| {
                            (0..6).all(|t| p[t] >= need[t])
                                && xs.iter().map(|t| p[*t] - need[*t]).sum::<usize>() >= x
                        });
                        let cost = format!("{{{x}}}{}{}", symbols[a], symbols[b]);
                        let plan = plan_payment(
                            &t.g,
                            P0,
                            &ManaCost::parse(&cost).unwrap(),
                            &spend(x as u32),
                            None,
                        );
                        assert_eq!(
                            plan.is_some(),
                            possible,
                            "{cards:?}: {cost}, X of {colors:?}"
                        );
                    }
                }
            }
        }
        for len in 1..=5 {
            let mut at = vec![0usize; len];
            loop {
                let cost: String = at.iter().map(|i| symbols[*i]).collect();
                let need: [usize; 6] =
                    std::array::from_fn(|t| at.iter().filter(|i| **i == t).count());
                let possible = all.iter().any(|p| (0..6).all(|t| p[t] >= need[t]));
                assert_eq!(payable(&t, &cost), possible, "{cards:?}: {cost}");
                let Some(k) = (0..len).rev().find(|k| at[*k] + 1 < symbols.len()) else {
                    break;
                };
                let next = at[k] + 1;
                at[k..].iter_mut().for_each(|x| *x = next);
            }
        }
    }
}

/// Many multiplied choices alike don't make the search long, paid or not, X of one color
/// included.
#[test]
fn many_multiplied_choices_are_planned_fast() {
    cr!("106.12b", "601.2g");
    let mut cards = vec![
        (P0, "Nyxbloom Ancient"),
        (P0, "Axebane Guardian"),
        (P0, "Axebane Guardian"),
    ];
    cards.extend(vec![(P0, "Wall of Wood"); 10]);
    let t = board(&cards);
    // Two Guardians with X = 12: 24 choices of a color, each making three mana.
    let start = Instant::now();
    check(
        &t,
        &[
            "{W}{W}{U}{U}{B}{B}{R}{R}{G}{G}{62}",
            "{72}",
            "{W}{W}{W}{W}{68}",
        ],
        &[
            "{W}{W}{U}{U}{B}{B}{R}{R}{G}{G}{63}",
            "{73}",
            "{W}{U}{B}{R}{G}{C}",
        ],
    );
    let only = |colors| SpendContext {
        x_spend: Some(XSpend {
            amount: 40,
            colors,
            distinct: false,
        }),
        ..Default::default()
    };
    let white = only(ColorSet::single(Color::White));
    for (cost, pays) in [
        ("{40}{R}{R}", true),
        ("{40}{R}{R}{2/B}{2/B}{28}", true),
        ("{40}{R}{R}{2/B}{2/B}{2/B}{30}", false),
        ("{40}{C}", false),
    ] {
        let cost = ManaCost::parse(cost).unwrap();
        assert_eq!(
            plan_payment(&t.g, P0, &cost, &white, None).is_some(),
            pays,
            "{cost:?}"
        );
    }
    // X of white and blue mana: any split of the 40 between the two.
    let azorius = only(ColorSet::from_iter([Color::White, Color::Blue]));
    for (cost, pays) in [
        ("{40}{W}{U}{2/B}{2/B}{26}", true),
        ("{40}{W}{U}{2/B}{2/B}{2/B}{30}", false),
        ("{40}{R}{R}{G}{29}", true),
        ("{40}{C}", false),
    ] {
        let cost = ManaCost::parse(cost).unwrap();
        assert_eq!(
            plan_payment(&t.g, P0, &cost, &azorius, None).is_some(),
            pays,
            "{cost:?}"
        );
    }
    assert!(
        start.elapsed() < Duration::from_secs(5),
        "{:?}",
        start.elapsed()
    );
}
