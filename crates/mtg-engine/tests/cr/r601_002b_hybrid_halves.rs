//! CR 601.2b, 601.2f: the halves of a cost's hybrid symbols are announced before the cost
//! reductions apply (`hybrid_halves.rs`; the user's decision of Dec 23).

use mtg_engine::decision::{Action, Answer, Decision};
use mtg_engine::keywords::KeywordKind;
use mtg_engine::mana::ManaType;
use mtg_engine::object::CastMethod;
use mtg_engine::testing::*;
use mtg_engine::types::{counters, subtype_lists, CardType};
use mtg_engine::*;

fn can_cast(t: &mut TestGame, card: ObjectId) -> bool {
    can_cast_by(t, card, &CastMethod::Normal)
}

fn can_cast_by(t: &mut TestGame, card: ObjectId, by: &CastMethod) -> bool {
    let card = t.g.current(card);
    t.g.legal_actions(P0)
        .iter()
        .any(|a| matches!(a, Action::Cast { card: c, method, .. } if *c == card && method == by))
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

/// Morophon, the Boundless ("Spells of the chosen type you cast cost {W}{U}{B}{R}{G} less to
/// cast. This effect reduces only the amount of colored mana you pay.") enters for P0, who
/// names `ty`.
fn morophon(t: &mut TestGame, ty: &str) {
    let i = subtype_lists()
        .creature
        .iter()
        .position(|c| c == ty)
        .expect("a creature type");
    t.answer(P0, DecisionKind::Option, Answer::Index(i));
    t.enter(P0, "Morophon, the Boundless");
}

/// Whether P0 has tapped the permanent `id`.
fn tapped(t: &TestGame, id: ObjectId) -> bool {
    t.obj_now(id).tapped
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
    interp!("hybrid-half-for-a-reduction");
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
        let untapped =
            t.g.permanents_controlled_by(P0)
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
    interp!("hybrid-half-for-a-reduction");
    // No symbol the reduction can take:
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

#[test]
fn every_cost_of_two_color_monocolored_hybrid_symbols_is_reduced_as_announced() {
    cr!("601.2b", "601.2f", "118.7a", "107.4e");
    interp!("hybrid-half-for-a-reduction");
    // Helm of Awakening: "Spells cost {1} less to cast." With all but one of the colors, the
    // missing one's symbol is announced as {2} and reduced to {1}: one land for each symbol.
    // (Reaper King: `reaper_kings_five_symbols_are_reduced_for_any_missing_color`.)
    for (card, lands) in [
        ("Karn, Gilded Guardian", "WUBRC"),
        ("Kin-Tree Severance", "WBC"),
        ("Monastery Messenger", "URC"),
        ("The Reaper, King No More", "BRC"),
        ("Defibrillating Current", "WRC"),
        ("Reputable Merchant", "WBC"),
        ("Dragonclaw Strike", "UGC"),
        ("Temur Tawnyback", "UGC"),
        ("Riverwheel Sweep", "URC"),
        ("Reigning Victor", "WRC"),
        ("Rakshasa's Bargain", "BGC"),
        ("Gurmag Nightwatch", "BGC"),
    ] {
        for (reducers, ok) in [(&["Helm of Awakening"][..], true), (&[][..], false)] {
            let (mut t, _) = setup(lands, reducers);
            // Creatures to target.
            t.battlefield(P0, "Hill Giant");
            t.battlefield(P1, "Hill Giant");
            let spell = t.hand(P0, card);
            assert_eq!(can_cast(&mut t, spell), ok, "{card}");
            if ok {
                let spell = t.cast(P0, spell).go();
                assert_eq!(spent(&t, spell), lands, "{card}");
            }
        }
    }
}

#[test]
fn each_of_several_symbols_of_one_color_is_announced() {
    cr!("601.2b", "601.2f", "118.7a", "107.4e");
    interp!("hybrid-half-for-a-reduction");
    ruling!(
        "Flame Javelin",
        "it applies to a monocolored hybrid spell only if you've chosen a method of paying for it that includes generic mana."
    );
    ruling!(
        "Tower Above",
        "it applies to a monocolored hybrid spell only if you've chosen a method of paying for it that includes generic mana."
    );
    ruling!(
        "Advice from the Fae",
        "it applies to a monocolored hybrid spell only if you've chosen a method of paying for it that includes generic mana."
    );
    ruling!(
        "Beseech the Queen",
        "it applies to a monocolored hybrid spell only if you’ve chosen a method of paying for it that includes generic mana."
    );
    // {2/c}{2/c}{2/c} with "{1} less": {c}{c}{c}, {c}{c}{1}, {c}{3} or {5}.
    for (card, c) in [
        ("Spectral Procession", "W"),
        ("Advice from the Fae", "U"),
        ("Beseech the Queen", "B"),
        ("Flame Javelin", "R"),
        ("Tower Above", "G"),
        ("Magmablood Archaic", "R"),
    ] {
        for (colored, others, ok) in [
            (3, 0, true),
            (2, 1, true),
            (1, 3, true),
            (0, 5, true),
            (2, 0, false),
            (1, 2, false),
            (0, 4, false),
        ] {
            let lands = c.repeat(colored) + &"C".repeat(others);
            let (mut t, _) = setup(&lands, &["Helm of Awakening"]);
            let spell = t.hand(P0, card);
            assert_eq!(can_cast(&mut t, spell), ok, "{card}: {lands}");
            if ok {
                let spell = t.cast(P0, spell).go();
                assert_eq!(spent(&t, spell), lands, "{card}");
            }
        }
    }
}

#[test]
fn a_spells_halves_are_settled_with_mana_that_may_be_spent_on_it() {
    cr!("106.6", "601.2b", "601.2g", "601.2h");
    interp!("hybrid-half-for-a-reduction");
    // Ancient Ziggurat: "{T}: Add one mana of any color. Spend this mana only to cast a
    // creature spell." It can't pay the {R} of {U}{R}{1}, so Riverwheel Sweep (Stormcatch
    // Mentor: "{1} less") is cast for {U}{1}{W}.
    let (mut t, bear) = setup("WUC", &["Stormcatch Mentor", "Ancient Ziggurat"]);
    let sweep = t.hand(P0, "Riverwheel Sweep");
    assert!(can_cast(&mut t, sweep));
    let spell = t.cast(P0, sweep).target(bear).go();
    assert_eq!(spent(&t, spell), "WUC");
    // A creature spell takes it: Monastery Messenger {2/U}{2/R}{2/W}.
    let (mut t, _) = setup("UC", &["Helm of Awakening", "Ancient Ziggurat"]);
    let messenger = t.hand(P0, "Monastery Messenger");
    assert!(can_cast(&mut t, messenger));
    let spell = t.cast(P0, messenger).go();
    assert_eq!(spent(&t, spell).len(), 3);
}

#[test]
fn an_abilitys_halves_are_settled_with_mana_that_may_be_spent_on_it() {
    cr!("106.6", "602.2b", "601.2b", "601.2g", "601.2h");
    interp!("hybrid-half-for-a-reduction");
    // Tazri's {2/U}{2/B}{2/R}{2/G} with Training Grounds ("{2} less"): the Ziggurat's mana
    // can't pay the {R} of {U}{B}{R}, so it's activated for {U}{B}{2}.
    let (mut t, _) = setup("UBCC", &["Training Grounds"]);
    let ziggurat = t.battlefield(P0, "Ancient Ziggurat");
    let tazri = t.battlefield(P0, "Tazri, Beacon of Unity");
    t.activate(P0, tazri, 0, &[]).expect("{U}{B}{2}");
    assert!(!tapped(&t, ziggurat));
}

#[test]
fn a_symbol_the_reductions_take_whichever_its_half_is_not_asked_about() {
    cr!("601.2b", "601.2f", "118.7c", "118.7e", "702.193b");
    interp!("hybrid-half-for-a-reduction");
    ruling!(
        "Edgewalker",
        "If you choose to pay such a cost with {W} or {B}, Edgewalker can reduce that part of the cost."
    );
    // Blessed Ghoul {W/B}, Edgewalker: "Cleric spells you cast cost {W}{B} less to cast. This
    // effect reduces only the amount of colored mana you pay." {0} with either half.
    let (mut t, _) = setup("", &["Edgewalker"]);
    let ghoul = t.hand(P0, "Blessed Ghoul");
    assert!(can_cast(&mut t, ghoul));
    let spell = t.cast(P0, ghoul).go();
    assert_eq!(spent(&t, spell), "");
    assert!(payment_questions(&t).is_empty());
    // Brawn, Amadeus Cho {1}{G/U}: "Power-up — {4}{G/U}", reduced by his mana cost the turn he
    // entered: {3} with either half.
    let (mut t, _) = setup("CCC", &[]);
    let brawn = t.enter(P0, "Brawn, Amadeus Cho");
    t.resolve_all();
    t.activate(P0, brawn, 0, &[]).expect("{3}");
    assert!(payment_questions(&t).is_empty());
    // Any other turn it costs {4}{G/U}, and how the {G/U} is paid is chosen then.
    let (mut t, _) = setup("GCCCC", &[]);
    let brawn = t.battlefield(P0, "Brawn, Amadeus Cho");
    t.g.turn.number = 3;
    t.g.objects[brawn.0 as usize].entered_turn = 1;
    t.activate(P0, brawn, 0, &[]).expect("{4}{G/U}");
    assert_eq!(payment_questions(&t).len(), 1);
}

#[test]
fn a_reduction_by_every_color_can_take_every_symbol() {
    cr!("601.2b", "601.2f", "118.7c", "107.4e");
    interp!("hybrid-half-for-a-reduction");
    ruling!(
        "Morophon, the Boundless",
        "If a spell has hybrid mana symbols in its mana cost, you choose which half you will be paying before determining the total cost."
    );
    // Each symbol announced as its color: {0}.
    for (card, ty) in [
        ("Ulalek, Fused Atrocity", "Eldrazi"),
        ("Reaper King", "Scarecrow"),
        ("Karn, Gilded Guardian", "Golem"),
    ] {
        let (mut t, _) = setup("", &[]);
        morophon(&mut t, ty);
        let c = t.hand(P0, card);
        assert!(can_cast(&mut t, c), "{card}");
        let spell = t.cast(P0, c).go();
        assert_eq!(spent(&t, spell), "", "{card}");
        // Trinisphere raises it to {3}.
        for (lands, ok) in [("CC", false), ("CCC", true)] {
            let (mut t, _) = setup(lands, &[]);
            t.battlefield(P1, "Trinisphere");
            morophon(&mut t, ty);
            let c = t.hand(P0, card);
            assert_eq!(can_cast(&mut t, c), ok, "{card}");
            assert_eq!(t.cast(P0, c).try_go().is_ok(), ok, "{card}");
        }
    }
    // Ulalek {C/W}{C/U}{C/B}{C/R}{C/G} with the first two announced as {C}: {C}{C}.
    for (lands, ok) in [("CC", true), ("CW", false)] {
        let (mut t, _) = setup(lands, &[]);
        morophon(&mut t, "Eldrazi");
        let ulalek = t.hand(P0, "Ulalek, Fused Atrocity");
        for a in [1, 1, 2, 2, 2] {
            t.answer(P0, DecisionKind::Option, Answer::Index(a));
        }
        let r = t.cast(P0, ulalek).try_go();
        assert_eq!(r.is_ok(), ok, "{lands}");
        assert_eq!(payment_questions(&t).len(), 5);
        if let Ok(spell) = r {
            assert_eq!(spent(&t, spell), "CC");
        }
    }
}

#[test]
fn an_alternative_costs_symbols_are_announced_before_the_reductions() {
    cr!("118.9d", "601.2b", "601.2f", "702.74a");
    interp!("hybrid-half-for-a-reduction");
    ruling!(
        "Vibrance",
        "start with the mana cost or alternative cost you're paying (such as an evoke cost), add any cost increases, then apply any cost reductions."
    );
    // Vibrance {3}{R/G}{R/G}, evoke {R/G}{R/G}, with Morophon naming Elemental: announced as
    // {R}{G}, the evoke cost is {0}; as {R}{R}, {R}.
    let evoke = CastMethod::Keyword(KeywordKind::Evoke);
    let (mut t, _) = setup("", &[]);
    morophon(&mut t, "Elemental");
    let vibrance = t.hand(P0, "Vibrance");
    assert!(can_cast_by(&mut t, vibrance, &evoke));
    assert!(!can_cast(&mut t, vibrance));
    let spell = t.cast(P0, vibrance).method(evoke.clone()).go();
    assert_eq!(spent(&t, spell), "");
    let (mut t, _) = setup("R", &[]);
    morophon(&mut t, "Elemental");
    let vibrance = t.hand(P0, "Vibrance");
    for _ in 0..2 {
        t.answer(P0, DecisionKind::Option, Answer::Index(1));
    }
    let spell = t.cast(P0, vibrance).method(evoke).go();
    assert_eq!(spent(&t, spell), "R");
}

#[test]
fn convoke_and_improvise_pay_the_reduced_cost() {
    cr!("601.2b", "601.2f", "702.51a", "702.51b", "702.126a");
    interp!("hybrid-half-for-a-reduction");
    // Inspiring Statuary: "Nonartifact spells you cast have improvise." Dragonclaw Strike
    // {2/G}{2/U}{2/R} with Stormcatch Mentor ("{1} less"): {G}{U}{1}, the {1} by tapping it.
    let (mut t, bear) = setup("UG", &["Stormcatch Mentor"]);
    let statuary = t.battlefield(P0, "Inspiring Statuary");
    let own = t.battlefield(P0, "Hill Giant");
    let strike = t.hand(P0, "Dragonclaw Strike");
    assert!(can_cast(&mut t, strike));
    let targets = [Entity::Object(own), Entity::Object(bear)];
    let spell = t.cast(P0, strike).targets(&targets).go();
    assert_eq!(spent(&t, spell), "UG");
    assert!(tapped(&t, statuary));
    // Chief Engineer: "Artifact spells you cast have convoke." Karn, Gilded Guardian with Helm
    // of Awakening: {W}{U}{B}{R}{1}, the blue Chief Engineer and Memnite paying {U} and {1}.
    for (helper, ok) in [("Memnite", true), ("Mox Amber", false)] {
        let (mut t, _) = setup("WBR", &["Helm of Awakening", helper]);
        let engineer = t.battlefield(P0, "Chief Engineer");
        let karn = t.hand(P0, "Karn, Gilded Guardian");
        assert_eq!(can_cast(&mut t, karn), ok, "{helper}");
        if ok {
            let spell = t.cast(P0, karn).go();
            assert_eq!(spent(&t, spell), "WBR");
            let memnite = t.named_on_battlefield("Memnite")[0];
            assert!(tapped(&t, engineer) && tapped(&t, memnite));
        }
    }
}

#[test]
fn an_announced_x_is_reduced_before_the_hybrid_symbols_are_paid() {
    cr!("107.3a", "601.2b", "601.2f", "602.2b", "118.7a");
    interp!("hybrid-half-for-a-reduction");
    ruling!(
        "Training Grounds",
        "Training Grounds can reduce the amount you pay for a creature's activated ability cost that includes {X}."
    );
    // Immortal Servitude {X}{W/B}{W/B}{W/B} with Goblin Electromancer ("{1} less") and X = 2:
    // {1}{W/B}{W/B}{W/B}, any mix of white and black.
    for (lands, ok) in [("WWBB", true), ("WBB", false)] {
        let (mut t, _) = setup(lands, &["Goblin Electromancer"]);
        let servitude = t.hand(P0, "Immortal Servitude");
        let r = t.cast(P0, servitude).x(2).try_go();
        assert_eq!(r.is_ok(), ok, "{lands}");
        if let Ok(spell) = r {
            assert_eq!(spent(&t, spell), lands);
        }
    }
    // Fiend Artisan's "{X}{B/G}, {T}, Sacrifice another creature: ..." with Training Grounds
    // ("{2} less") and X = 3: {1}{B/G}.
    for (x, ok) in [(3, true), (4, false)] {
        let (mut t, _) = setup("BC", &["Training Grounds", "Memnite"]);
        let artisan = t.battlefield(P0, "Fiend Artisan");
        t.answer(P0, DecisionKind::X, Answer::Number(x));
        assert_eq!(t.activate(P0, artisan, 0, &[]).is_ok(), ok, "X = {x}");
    }
}

#[test]
fn a_half_announced_as_black_can_be_paid_with_life() {
    cr!("601.2b", "601.2f", "118.13a");
    interp!("hybrid-half-for-a-reduction");
    ruling!(
        "K'rrik, Son of Yawgmoth",
        "you choose how you'll pay it before you do so. If you choose to pay {B} this way, K'rrik's ability allows you to pay life rather than pay that mana."
    );
    ruling!(
        "K'rrik, Son of Yawgmoth",
        "You can't pay 2 life to pay for generic mana in costs you pay"
    );
    // K'rrik: "For each {B} in a cost, you may pay 2 life rather than pay that mana." Beseech
    // the Queen {2/B}{2/B}{2/B} with Helm of Awakening ("{1} less"): with no mana, {B}{B}{B};
    // with a Wastes, {B}{B}{1}.
    for (lands, life) in [("", 14), ("C", 16)] {
        let (mut t, _) = setup(lands, &["K'rrik, Son of Yawgmoth", "Helm of Awakening"]);
        let queen = t.hand(P0, "Beseech the Queen");
        assert!(can_cast(&mut t, queen), "{lands}");
        let spell = t.cast(P0, queen).go();
        assert_eq!(spent(&t, spell), lands);
        assert_eq!(t.life(P0), life, "{lands}");
    }
}

#[test]
fn converge_counts_the_colors_spent_on_the_reduced_cost() {
    cr!("601.2b", "601.2f", "601.2h", "118.7a");
    interp!("hybrid-half-for-a-reduction");
    ruling!(
        "Wildgrowth Archaic",
        "if a spell or ability reduces the amount of mana it costs you to cast a spell with converge, you can't ignore that cost reduction in order to spend more colors of mana."
    );
    ruling!(
        "Wildgrowth Archaic",
        "If you choose to pay {2}, you can still use green mana to pay for one or both of the generic mana in that cost."
    );
    // Wildgrowth Archaic {2/G}{2/G}, "Converge — This creature enters with a +1/+1 counter on
    // it for each color of mana spent to cast it.", with Helm of Awakening ("{1} less"):
    // announced as {2}{2}, {3}; as {G}{2}, {G}{1}; as {G}{G}, {G}{G}.
    for (answers, pool, mana, colors) in [
        ([2, 2], "WUB", 3, 3),
        ([2, 2], "GGG", 3, 1),
        ([1, 2], "WG", 2, 2),
        ([1, 1], "GG", 2, 1),
        // {3}, not {4}: two of the five colors are left over.
        ([2, 2], "WUBRG", 3, 3),
    ] {
        let (mut t, _) = setup("", &["Helm of Awakening"]);
        for c in pool.chars() {
            let m = [
                ManaType::W,
                ManaType::U,
                ManaType::B,
                ManaType::R,
                ManaType::G,
            ]
            .into_iter()
            .find(|m| letter(*m) == c)
            .expect("a color");
            t.g.players[P0.idx()].mana_pool.add_type(m, 1);
        }
        let archaic = t.hand(P0, "Wildgrowth Archaic");
        for a in answers {
            t.answer(P0, DecisionKind::Option, Answer::Index(a));
        }
        let spell = t.cast(P0, archaic).go();
        assert_eq!(spent(&t, spell).len(), mana, "{answers:?} with {pool}");
        t.resolve_all();
        let archaic = t.named_on_battlefield("Wildgrowth Archaic")[0];
        assert_eq!(
            t.counters(archaic, counters::PLUS1),
            colors,
            "{answers:?} with {pool}"
        );
    }
}

#[test]
fn an_invalid_answer_leaves_a_half_to_the_automatic_payment() {
    cr!("601.2b", "601.2h");
    interp!("hybrid-half-for-a-reduction");
    interp!("default-first-listed-choice");
    for bad in [
        Answer::Index(99),
        Answer::Number(1),
        Answer::Bool(true),
        Answer::Default,
    ] {
        let (mut t, bear) = setup("URC", &["Stormcatch Mentor"]);
        let sweep = t.hand(P0, "Riverwheel Sweep");
        for _ in 0..3 {
            t.answer(P0, DecisionKind::Option, bad.clone());
        }
        let spell = t.cast(P0, sweep).target(bear).go();
        assert_eq!(spent(&t, spell), "URC", "{bad:?}");
        assert_eq!(payment_questions(&t).len(), 3, "{bad:?}");
    }
}
