//! CR 601.2b, 601.2f: the halves of a cost's hybrid symbols are announced before the cost
//! reductions apply (`hybrid_halves.rs`; the user's decision of Dec 23).

use mtg_engine::decision::{Answer, Decision};
use mtg_engine::mana::ManaType;
use mtg_engine::object::CastMethod;
use mtg_engine::testing::*;
use mtg_engine::types::CardType;
use mtg_engine::*;

fn can_cast(t: &mut TestGame, card: ObjectId) -> bool {
    let card = t.g.current(card);
    t.g.legal_actions(P0).iter().any(|a| {
        matches!(a, mtg_engine::decision::Action::Cast { card: c, method, .. }
            if *c == card && *method == CastMethod::Normal)
    })
}

/// The mana spent to cast `spell`, as letters in WUBRGC order.
fn spent(t: &TestGame, spell: ObjectId) -> String {
    let si = t.g.obj(spell).stack.as_deref().expect("on the stack");
    let mut v: Vec<char> = si.cast.mana_spent.iter().map(|m| letter(*m)).collect();
    v.sort_by_key(|c| "WUBRGC".find(*c));
    v.into_iter().collect()
}

fn letter(m: ManaType) -> char {
    match m {
        ManaType::W => 'W',
        ManaType::U => 'U',
        ManaType::B => 'B',
        ManaType::R => 'R',
        ManaType::G => 'G',
        ManaType::C => 'C',
    }
}

/// The questions "How will you pay {s}?" asked, in order, with their place among the
/// decisions asked.
fn payment_questions(t: &TestGame) -> Vec<(usize, String)> {
    t.asked()
        .iter()
        .enumerate()
        .filter_map(|(i, (_, d))| match d {
            Decision::ChooseOption { prompt, .. } if prompt.starts_with("How will you pay") => {
                Some((i, prompt.to_string()))
            }
            _ => None,
        })
        .collect()
}

/// P0 with these lands, `reducers` on the battlefield and a creature of P1 to target.
fn setup(lands: &str, reducers: &[&str]) -> (TestGame, ObjectId) {
    let mut t = TestGame::new(2);
    for r in reducers {
        t.battlefield(P0, r);
    }
    for l in lands.chars() {
        let name = match l {
            'W' => "Plains",
            'U' => "Island",
            'B' => "Swamp",
            'R' => "Mountain",
            'G' => "Forest",
            _ => "Wastes",
        };
        t.lands(P0, name, 1);
    }
    let bear = t.battlefield(P1, "Grizzly Bears");
    (t, bear)
}

#[test]
fn a_generic_reduction_applies_to_whichever_symbol_is_announced_as_generic() {
    cr!("601.2b", "601.2f", "118.7a", "107.4e");
    interp!("hybrid-half-for-a-reduction");
    // Riverwheel Sweep {2/U}{2/R}{2/W}, Stormcatch Mentor: "Instant and sorcery spells you
    // cast cost {1} less to cast." With two of the colors, the third symbol is announced as
    // {2} and reduced to {1}: three mana, whichever color is missing.
    for lands in ["UUR", "URR", "UUW", "UWW", "RRW", "RWW"] {
        let (mut t, bear) = setup(lands, &["Stormcatch Mentor"]);
        let sweep = t.hand(P0, "Riverwheel Sweep");
        assert!(can_cast(&mut t, sweep), "{lands}");
        let spell = t.cast(P0, sweep).target(bear).go();
        assert_eq!(spent(&t, spell).len(), 3, "{lands}");
        // Without the reduction it costs four.
        let (mut t, bear) = setup(lands, &[]);
        let sweep = t.hand(P0, "Riverwheel Sweep");
        assert!(!can_cast(&mut t, sweep), "{lands}");
        assert!(t.cast(P0, sweep).target(bear).try_go().is_err(), "{lands}");
    }
    // With one color, {U}{2}{2} - {1}: four mana. With none, {6} - {1}: five.
    for (few, enough) in [("UUU", "UUUU"), ("CCCC", "CCCCC")] {
        let (mut t, _) = setup(few, &["Stormcatch Mentor"]);
        let sweep = t.hand(P0, "Riverwheel Sweep");
        assert!(!can_cast(&mut t, sweep), "{few}");
        let (mut t, bear) = setup(enough, &["Stormcatch Mentor"]);
        let sweep = t.hand(P0, "Riverwheel Sweep");
        assert!(can_cast(&mut t, sweep), "{enough}");
        let spell = t.cast(P0, sweep).target(bear).go();
        assert_eq!(spent(&t, spell), enough);
    }
}

#[test]
fn each_announcement_has_its_own_total_cost() {
    cr!("601.2b", "601.2f", "118.7a", "118.13a");
    interp!("hybrid-half-for-a-reduction");
    ruling!(
        "Spectral Procession",
        "it applies to a monocolored hybrid spell only if you've chosen a method of paying for it that includes generic mana"
    );
    // Dragonclaw Strike {2/G}{2/U}{2/R} with "{1} less" twice: the eight ways to pay for it
    // (Cranial Insertion, Apr 21, 2025). 1: the colored half, 2: {2}.
    let ways = [
        ([1, 1, 1], "URG"), // nothing to reduce
        ([2, 1, 1], "UR"),
        ([1, 2, 1], "RG"),
        ([1, 1, 2], "UG"),
        ([2, 2, 1], "RCC"),
        ([2, 1, 2], "UCC"),
        ([1, 2, 2], "GCC"),
        ([2, 2, 2], "CCCC"),
    ];
    for (answers, mana) in ways {
        let (mut t, bear) = setup(mana, &["Goblin Electromancer", "Stormcatch Mentor"]);
        let own = t.battlefield(P0, "Hill Giant");
        let strike = t.hand(P0, "Dragonclaw Strike");
        for a in answers {
            t.answer(P0, DecisionKind::Option, Answer::Index(a));
        }
        let targets = [Entity::Object(own), Entity::Object(bear)];
        let spell = t.cast(P0, strike).targets(&targets).go();
        assert_eq!(spent(&t, spell), mana, "{answers:?}");
        // Each symbol is asked about once.
        assert_eq!(payment_questions(&t).len(), 3, "{answers:?}");
    }
}

#[test]
fn an_announced_half_is_binding() {
    cr!("601.2b", "601.2f", "601.2h", "734.1");
    interp!("hybrid-half-for-a-reduction");
    // {U}{R}{W} announced: nothing to reduce, and an Island, a Mountain and a Wastes don't
    // pay it, though {U}{R}{1} would do: the casting is reversed.
    let (mut t, bear) = setup("URC", &["Stormcatch Mentor"]);
    let sweep = t.hand(P0, "Riverwheel Sweep");
    for _ in 0..3 {
        t.answer(P0, DecisionKind::Option, Answer::Index(1));
    }
    assert!(t.cast(P0, sweep).target(bear).try_go().is_err());
    // Left to the automatic payment, {U}{R}{1} is found.
    let (mut t, bear) = setup("URC", &["Stormcatch Mentor"]);
    let sweep = t.hand(P0, "Riverwheel Sweep");
    let spell = t.cast(P0, sweep).target(bear).go();
    assert_eq!(spent(&t, spell), "URC");
    assert_eq!(payment_questions(&t).len(), 3);
}

#[test]
fn halves_are_announced_before_targets_are_chosen() {
    cr!("601.2b", "601.2c", "118.13a");
    // Also when the reduction depends on the targets (Killian, Ink Duelist: "Spells you cast
    // that target a creature cost {2} less to cast.").
    for (reducer, lands, mana) in [
        ("Stormcatch Mentor", "URC", "URC"),
        ("Killian, Ink Duelist", "UR", "UR"),
    ] {
        let (mut t, bear) = setup(lands, &[reducer]);
        t.battlefield(P1, "Hill Giant");
        let sweep = t.hand(P0, "Riverwheel Sweep");
        let from = t.asked().len();
        let spell = t.cast(P0, sweep).target(bear).go();
        assert_eq!(spent(&t, spell), mana, "{reducer}");
        let target = t.asked()[from..]
            .iter()
            .position(|(_, d)| matches!(d, Decision::ChooseTargets { .. }))
            .expect("asked for a target")
            + from;
        let asked = payment_questions(&t);
        assert_eq!(asked.len(), 3, "{reducer}");
        assert!(asked.iter().all(|(i, _)| *i < target), "{reducer}");
    }
}

#[test]
fn a_colored_reduction_reduces_only_the_half_announced() {
    cr!("601.2b", "601.2f", "118.7c", "107.4e");
    interp!("hybrid-half-for-a-reduction");
    ruling!(
        "Ragemonger",
        "If you choose to pay such a cost with {B} or {R}, Ragemonger can reduce that part of the cost."
    );
    // Boros Reckoner {R/W}{R/W}{R/W}, Ragemonger: "Minotaur spells you cast cost {B}{R} less
    // to cast. This effect reduces only the amount of colored mana you pay." Announced as
    // {W}{W}{W}, nothing is reduced.
    for (answers, mana) in [
        ([2, 2, 2], "WWW"),
        ([1, 2, 2], "WW"),
        ([1, 1, 2], "WR"),
        ([1, 1, 1], "RR"),
    ] {
        let (mut t, _) = setup(mana, &["Ragemonger"]);
        let reckoner = t.hand(P0, "Boros Reckoner");
        for a in answers {
            t.answer(P0, DecisionKind::Option, Answer::Index(a));
        }
        let spell = t.cast(P0, reckoner).go();
        assert_eq!(spent(&t, spell), mana, "{answers:?}");
    }
    // Two Plains: one symbol is announced as {R} and reduced to nothing.
    let (mut t, _) = setup("WW", &["Ragemonger"]);
    let reckoner = t.hand(P0, "Boros Reckoner");
    assert!(can_cast(&mut t, reckoner));
    t.cast(P0, reckoner).go();
}

#[test]
fn a_colored_reduction_can_take_any_hybrid_symbol_of_its_color() {
    cr!("601.2b", "601.2f", "118.7c");
    interp!("hybrid-half-for-a-reduction");
    // Leyline of the Guildpact {G/W}{G/U}{B/G}{R/G}, Defiler of Vigor: "As an additional cost
    // to cast green permanent spells, you may pay 2 life. Those spells cost {G} less to cast
    // if you paid life this way." With W, B and R, the {G/U} is the one paid with {G}.
    for lands in ["WBR", "WUB", "UBR", "WUR"] {
        let (mut t, _) = setup(lands, &["Defiler of Vigor"]);
        let leyline = t.hand(P0, "Leyline of the Guildpact");
        assert!(can_cast(&mut t, leyline), "{lands}");
        t.answer(P0, DecisionKind::OptionalCost, Answer::Bool(true));
        let spell = t.cast(P0, leyline).go();
        assert_eq!(spent(&t, spell), lands);
        assert_eq!(t.life(P0), 18);
    }
    let (mut t, _) = setup("WB", &["Defiler of Vigor"]);
    let leyline = t.hand(P0, "Leyline of the Guildpact");
    assert!(!can_cast(&mut t, leyline));
}

#[test]
fn an_abilitys_hybrid_symbols_are_announced_before_the_reductions_too() {
    cr!("602.2b", "601.2b", "601.2f", "118.13a");
    interp!("hybrid-half-for-a-reduction");
    ruling!(
        "Tazri, Beacon of Unity",
        "you choose which cost you'll pay for each of the four mana symbols (either {2} or one mana of the appropriate color), add up the total cost, apply any additional costs, then apply any cost reductions."
    );
    // {2/U}{2/B}{2/R}{2/G} with Training Grounds ("Activated abilities of creatures you
    // control cost {2} less to activate. This effect can't reduce the mana in that cost to
    // less than one mana.").
    for (lands, ok) in [
        ("CCCCCC", true), // {8} - {2}
        ("CCCCC", false),
        ("UBCC", true), // {U}{B}{4} - {2}
        ("RGC", false),
        ("URG", true), // {U}{R}{G}{2} - {2}
        ("BRG", true),
    ] {
        let (mut t, _) = setup(lands, &["Training Grounds"]);
        let tazri = t.battlefield(P0, "Tazri, Beacon of Unity");
        assert_eq!(t.activate(P0, tazri, 0, &[]).is_ok(), ok, "{lands}");
        let untapped = t
            .g
            .permanents_controlled_by(P0)
            .into_iter()
            .filter(|l| t.g.obj(*l).chars.is(CardType::Land) && !t.g.obj(*l).tapped)
            .count();
        assert_eq!(untapped, if ok { 0 } else { lands.len() }, "{lands}");
    }
    // Every symbol announced as its colored half: nothing to reduce, four mana.
    let (mut t, _) = setup("UBRG", &["Training Grounds"]);
    let tazri = t.battlefield(P0, "Tazri, Beacon of Unity");
    for _ in 0..4 {
        t.answer(P0, DecisionKind::Option, Answer::Index(1));
    }
    t.activate(P0, tazri, 0, &[]).expect("{U}{B}{R}{G}");
    assert_eq!(payment_questions(&t).len(), 4);
    assert!(t.g.permanents_controlled_by(P0).into_iter().all(|l| {
        let o = t.g.obj(l);
        !o.chars.is(CardType::Land) || o.tapped
    }));
}

#[test]
fn the_minimum_applies_to_the_announced_and_reduced_cost() {
    cr!("601.2b", "601.2f", "107.4e");
    interp!("hybrid-half-for-a-reduction");
    interp!("minimum-total-cost-counts-symbols-before-the-ways-are-applied");
    // Wildgrowth Archaic {2/G}{2/G}, Helm of Awakening ("Spells cost {1} less to cast.") and
    // Trinisphere: {G}{G} raised to {1}{G}{G}; {2}{G} - {1} raised to {2}{G}; {4} - {1}.
    for (lands, answers) in [("GGC", [1, 1]), ("GCC", [1, 2]), ("CCC", [2, 2])] {
        for announce in [true, false] {
            let (mut t, _) = setup(lands, &["Helm of Awakening"]);
            t.battlefield(P1, "Trinisphere");
            let archaic = t.hand(P0, "Wildgrowth Archaic");
            assert!(can_cast(&mut t, archaic), "{lands}");
            if announce {
                for a in answers {
                    t.answer(P0, DecisionKind::Option, Answer::Index(a));
                }
            }
            let spell = t.cast(P0, archaic).go();
            assert_eq!(spent(&t, spell), lands);
        }
    }
}

#[test]
fn a_symbol_whose_half_changes_nothing_is_chosen_as_the_cost_is_paid() {
    cr!("601.2b", "118.13a", "118.7a");
    // Convention: {3} more generic mana than the reduction takes, or nothing to reduce:
    // Kitchen Finks {1}{G/W}{G/W} with Helm of Awakening costs {G/W}{G/W}, one question for
    // each symbol and any mix of the two colors.
    for lands in ["GG", "GW", "WW"] {
        let (mut t, _) = setup(lands, &["Helm of Awakening"]);
        let finks = t.hand(P0, "Kitchen Finks");
        assert!(can_cast(&mut t, finks), "{lands}");
        let spell = t.cast(P0, finks).go();
        assert_eq!(spent(&t, spell).len(), 2, "{lands}");
        assert_eq!(payment_questions(&t).len(), 2, "{lands}");
    }
}

#[test]
fn reaper_kings_five_symbols_are_reduced_for_any_missing_color() {
    cr!("601.2b", "601.2f", "118.7a");
    interp!("hybrid-half-for-a-reduction");
    ruling!(
        "Reaper King",
        "If an effect reduces the cost to cast a spell by an amount of generic mana, it applies to a monocolored hybrid spell only if you've chosen a method of paying for it that includes generic mana."
    );
    // {2/W}{2/U}{2/B}{2/R}{2/G} with Helm of Awakening: with four colors, five mana.
    for lands in ["UBRGC", "WBRGC", "WURGC", "WUBGC", "WUBRC"] {
        let (mut t, _) = setup(lands, &["Helm of Awakening"]);
        let king = t.hand(P0, "Reaper King");
        assert!(can_cast(&mut t, king), "{lands}");
        let spell = t.cast(P0, king).go();
        assert_eq!(spent(&t, spell), lands);
    }
    // With all five colors and nothing else, {W}{U}{B}{R}{G}, or one of them paying the {1}.
    let (mut t, _) = setup("WUBRG", &["Helm of Awakening"]);
    let king = t.hand(P0, "Reaper King");
    let spell = t.cast(P0, king).go();
    assert_eq!(spent(&t, spell), "WUBRG");
}
