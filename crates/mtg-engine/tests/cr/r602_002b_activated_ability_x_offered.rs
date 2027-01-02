//! CR 602.2b, 107.3a, 601.2h: the values of X offered for an activated ability whose cost
//! uses X in a part other than mana ("Reveal X green cards from your hand"): up to the
//! greatest at which the cost could be paid (`default-numbers`), as for a spell's X. A
//! greater value couldn't be paid ("Unpayable costs can't be paid", CR 601.2h), and the
//! activation would be reversed (CR 734.1). Before work item register-sweep-6 (the casting.rs
//! mutation sample's "not fixed") the bound was the number of objects that could pay parts
//! of costs (Martyr of Spores with one green card in hand was offered X up to 6). That bound
//! didn't count what a part pays with other than objects and the counters on permanents, so
//! "Pay X {E}" was bounded below the player's energy (found by the review of work item
//! register-sweep-6: Chthonian Nightmare couldn't be activated for a creature card whose mana
//! value was more than the objects counted).

use mtg_engine::decision::{Answer, Decision};
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::types::counters;
use mtg_engine::*;

/// The greatest X P0 was last offered.
fn offered_x_max(t: &TestGame) -> Option<i64> {
    t.asked().iter().rev().find_map(|(q, d)| match d {
        Decision::ChooseX { max, .. } if *q == P0 => Some(*max),
        _ => None,
    })
}

/// Martyr of Spores: "{1}, Reveal X green cards from your hand, Sacrifice this creature:
/// Target creature gets +X/+X until end of turn." With one or two green cards among the cards
/// in P0's hand, X is offered up to their number, and that X is paid and resolves.
#[test]
fn martyr_of_spores_is_offered_x_up_to_the_green_cards_it_could_reveal() {
    cr!("602.2b", "107.3a", "601.2h");
    interp!("default-numbers");
    for greens in [1i64, 2] {
        let mut t = TestGame::new(2);
        t.set_step(P0, Step::PrecombatMain);
        let martyr = t.battlefield(P0, "Martyr of Spores");
        let bears = t.battlefield(P0, "Grizzly Bears");
        t.lands(P0, "Forest", 1);
        let elves = t.hand(P0, "Llanowar Elves");
        let growth = (greens == 2).then(|| t.hand(P0, "Giant Growth"));
        t.hand(P0, "Shock");
        t.hand(P0, "Island");
        t.answer(P0, DecisionKind::X, Answer::Number(greens));
        t.activate(P0, martyr, 0, &[Entity::Object(bears)])
            .expect("activate Martyr of Spores");
        assert_eq!(
            offered_x_max(&t),
            Some(greens),
            "{greens} green card(s) in hand"
        );
        assert!(mtg_engine::reveal::is_revealed(&t.g, elves));
        if let Some(g) = growth {
            assert!(mtg_engine::reveal::is_revealed(&t.g, g));
        }
        t.resolve_all();
        assert_eq!(t.pt(bears), (2 + greens as i32, 2 + greens as i32));
    }
}

/// Chthonian Nightmare: "Pay X {E}, Sacrifice a creature, Return this enchantment to its
/// owner's hand: Return target creature card with mana value X from your graveyard to the
/// battlefield. Activate only as a sorcery." With ten energy, Grizzly Bears to sacrifice and
/// Ulamog's Crusher (mana value 8) in the graveyard, and nothing else, X is offered up to the
/// ten energy P0 could pay, and X = 8 returns the Crusher. (Before the review of work item
/// register-sweep-6, X was bounded by the three objects counted, so no value offered made
/// the Crusher a target and the ability couldn't be activated at all.)
#[test]
fn chthonian_nightmare_is_offered_x_up_to_the_energy_it_could_pay() {
    cr!("602.2b", "107.3a", "601.2h");
    ruling!(
        "Chthonian Nightmare",
        "Energy counters are a kind of counter that a player may have. They're not associated with any specific permanents."
    );
    ruling!(
        "Chthonian Nightmare",
        "You can't pay more energy counters than you have."
    );
    interp!("default-numbers");
    let mut t = TestGame::new(2);
    t.set_step(P0, Step::PrecombatMain);
    let nightmare = t.battlefield(P0, "Chthonian Nightmare");
    let bears = t.battlefield(P0, "Grizzly Bears");
    let crusher = t.graveyard(P0, "Ulamog's Crusher");
    t.g.players[0].counters.insert(counters::ENERGY.into(), 10);
    t.answer(P0, DecisionKind::X, Answer::Number(8));
    t.activate(P0, nightmare, 0, &[Entity::Object(crusher)])
        .expect("X = 8: the Crusher is a target and the energy pays for it");
    assert_eq!(offered_x_max(&t), Some(10), "up to the ten energy");
    assert_eq!(t.g.player(P0).counter(counters::ENERGY), 2);
    t.resolve_all();
    assert!(t.on_battlefield(crusher), "the Crusher returned");
    assert!(!t.on_battlefield(bears), "the Bears were sacrificed");
    assert_eq!(t.zone(nightmare), mtg_engine::object::Zone::Hand(P0));
}

/// Training Grounds ("Activated abilities of creatures you control cost {2} less to
/// activate. This effect can't reduce the mana in that cost to less than one mana.") and
/// Crimson Hellkite's "{X}, {T}: This creature deals X damage to target creature. Spend only
/// red mana on X.": with three Mountains, X = 5 costs {3}. The values offered reach it, as a
/// spell's X counts its cost reductions (`default-numbers`); before the review of work item
/// nversion-costs-2 they stopped at the mana available, 3 (found by the costs reference's
/// check of X + 1).
#[test]
fn an_abilitys_x_offered_counts_its_cost_reductions() {
    cr!("602.2b", "107.3a", "601.2f");
    interp!("default-numbers");
    ruling!(
        "Training Grounds",
        "If you control Training Grounds and you activate the ability with X equal to 5, you'll have to pay only {3}{B}{B}. This is true even if the ability states that {X} must be paid with a certain color of mana, as Crimson Hellkite's ability does."
    );
    let mut t = TestGame::new(2);
    t.set_step(P0, Step::PrecombatMain);
    t.battlefield(P0, "Training Grounds");
    let kite = t.battlefield(P0, "Crimson Hellkite");
    let dreadmaw = t.battlefield(P1, "Colossal Dreadmaw");
    t.lands(P0, "Mountain", 3);
    t.answer(P0, DecisionKind::X, Answer::Number(5));
    t.activate(P0, kite, 0, &[Entity::Object(dreadmaw)])
        .expect("activate Crimson Hellkite");
    assert_eq!(offered_x_max(&t), Some(5));
    t.resolve_all();
    assert_eq!(t.obj(dreadmaw).damage, 5);
}

/// Life may pay for a Phyrexian symbol, and for {B} with K'rrik, Son of Yawgmoth, so the mana
/// available needn't cover it: with Training Grounds and one Swamp, Hex Parasite's "{X}{B/P}"
/// is {1}{B/P} for X = 3, which the Swamp and 2 life pay; with K'rrik and two Swamps, Drana,
/// Kalastria Bloodchief's "{X}{B}{B}" is {2}{B}{B} for X = 4, which the Swamps and 4 life pay.
/// X is offered up to the greatest value that can be paid, and one more can't be. (Before the
/// review of work item property-tests-3 those symbols counted as mana, and X was offered up to
/// 2 for both: found by the costs reference's check of X + 1.)
#[test]
fn an_abilitys_x_offered_counts_the_symbols_life_may_pay() {
    cr!("602.2b", "107.3a", "107.4f", "601.2f", "601.2h", "119.4");
    interp!("default-numbers");
    ruling!(
        "K'rrik, Son of Yawgmoth",
        "K'rrik's ability doesn't modify or reduce costs you pay. It changes only how you may pay those costs."
    );
    let drana = "Drana, Kalastria Bloodchief";
    // The source, whether K'rrik is there, the Swamps, the life, the greatest X and the life
    // left once it's paid.
    let cases = [
        ("Hex Parasite", false, 1, 20, 3, 18),
        // 1 life can't pay for {B/P}: the Swamp pays it for X = 2.
        ("Hex Parasite", false, 1, 1, 2, 1),
        ("Hex Parasite", false, 2, 1, 3, 1),
        (drana, true, 2, 20, 4, 16),
        // 3 life pays for one {B}: a Swamp pays the other, and one the {1} of X = 3.
        (drana, true, 2, 3, 3, 1),
        (drana, false, 2, 20, 2, 20),
    ];
    for (creature, krrik, swamps, life, greatest, left) in cases {
        let what = format!("{creature}, K'rrik: {krrik}, {swamps} Swamps, {life} life");
        let activated = |x: i64| {
            let mut t = TestGame::new(2);
            t.set_step(P0, Step::PrecombatMain);
            t.battlefield(P0, "Training Grounds");
            if krrik {
                t.battlefield(P0, "K'rrik, Son of Yawgmoth");
            }
            let source = t.battlefield(P0, creature);
            let bears = t.battlefield(P1, "Grizzly Bears");
            t.lands(P0, "Swamp", swamps);
            t.g.players[0].life = life;
            t.answer(P0, DecisionKind::X, Answer::Number(x));
            let paid = t.activate(P0, source, 0, &[Entity::Object(bears)]).is_ok();
            assert_eq!(offered_x_max(&t), Some(greatest), "{what}");
            (paid, t.life(P0))
        };
        assert_eq!(activated(greatest), (true, left), "{what}");
        assert_eq!(activated(greatest + 1), (false, life), "{what}");
    }
}
