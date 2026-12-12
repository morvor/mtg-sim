//! CR 605.4a, 106.12a: the mana triggered mana abilities add as a permanent is tapped for
//! mana helps pay the cost being paid, so the payment planner counts it, as it will be made:
//! "one mana of any type that land produced" is mana of the type the land actually made
//! (City of Brass tapped for {W} under Heartbeat of Spring makes {W}{W}, never {W}{R}), an
//! intervening "if" clause (CR 603.4) that doesn't hold adds nothing, and "whenever you tap
//! a permanent for {C}" adds its mana when {C} is made. Before item layers-perf-1 the planner
//! planned the first as a unit of any type the land could make (a plan the payment then
//! couldn't make), ignored intervening "if" clauses, and didn't plan the third at all.

use mtg_engine::card::card;
use mtg_engine::mana::{ManaCost, SpendContext};
use mtg_engine::mana_abilities::{pay_mana, plan_payment};
use mtg_engine::testing::*;
use mtg_engine::*;

fn supported(name: &str) {
    let c = card(name);
    assert!(
        c.is_fully_supported(),
        "{name}: unsupported {:?}",
        c.unsupported_text()
    );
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

/// Pays `cost` for P0 in the game itself.
fn pay(t: &mut TestGame, cost: &str) {
    let cost = ManaCost::parse(cost).unwrap();
    assert!(pay_mana(&mut t.g, P0, &cost, &SpendContext::default(), None).is_some());
}

#[test]
fn mana_of_any_type_a_land_produced_is_planned_as_the_type_it_makes() {
    cr!("605.4a", "106.12a");
    supported("Heartbeat of Spring");
    supported("City of Brass");
    let mut t = TestGame::new(2);
    // Heartbeat of Spring: "Whenever a player taps a land for mana, that player adds one
    // mana of any type that land produced." City of Brass: "{T}: Add one mana of any color."
    t.battlefield(P1, "Heartbeat of Spring");
    let city = t.battlefield(P0, "City of Brass");
    t.settle();
    // Tapped for {W}, it makes {W}{W}; for {R}, {R}{R}: never one of each.
    assert!(payable(&t, "{W}{W}"));
    assert!(payable(&t, "{R}{R}"));
    assert!(payable(&t, "{2}"));
    assert!(!payable(&t, "{R}{W}"));
    assert!(!payable(&t, "{3}"));
    pay(&mut t, "{G}{G}");
    assert!(t.obj_now(city).tapped);
    assert!(t.g.player(P0).mana_pool.mana.is_empty());
    // With a Mountain besides, {R}{W}: the City for {W}{W}, the Mountain for {R}{R}.
    let mountain = t.battlefield(P0, "Mountain");
    t.g.objects[city.0 as usize].tapped = false;
    t.settle();
    assert!(payable(&t, "{R}{W}"));
    assert!(payable(&t, "{R}{R}{W}{W}"));
    assert!(!payable(&t, "{R}{R}{R}{W}"));
    pay(&mut t, "{R}{W}{1}");
    assert!(t.obj_now(city).tapped && t.obj_now(mountain).tapped);
    // What's left of the four mana stays in the pool.
    assert_eq!(t.g.player(P0).mana_pool.mana.len(), 1);
}

#[test]
fn mana_flare_and_zhur_taa_ancient_add_the_type_the_land_made_too() {
    cr!("605.4a", "106.12a");
    for name in ["Mana Flare", "Zhur-Taa Ancient"] {
        supported(name);
        let mut t = TestGame::new(2);
        t.battlefield(P0, name);
        t.battlefield(P0, "City of Brass");
        t.settle();
        assert!(payable(&t, "{U}{U}"), "{name}");
        assert!(!payable(&t, "{U}{B}"), "{name}");
    }
}

#[test]
fn a_triggered_mana_ability_whose_intervening_if_doesnt_hold_isnt_planned() {
    cr!("603.4", "605.4a");
    ruling!(
        "Barbflare Gremlin",
        "Barbflare Gremlin's last ability is a mana ability. It doesn't use the stack and can't be responded to."
    );
    supported("Barbflare Gremlin");
    let mut t = TestGame::new(2);
    // Barbflare Gremlin: "Whenever a player taps a land for mana, if this creature is
    // tapped, that player adds one mana of any type that land produced. Then that land deals
    // 1 damage to that player."
    let gremlin = t.battlefield(P1, "Barbflare Gremlin");
    let forest = t.battlefield(P0, "Forest");
    t.settle();
    // Untapped: a Forest makes {G} alone.
    assert!(payable(&t, "{G}"));
    assert!(!payable(&t, "{G}{G}"));
    // Tapped: {G}{G}, and the Forest deals 1 damage to its controller.
    t.g.objects[gremlin.0 as usize].tapped = true;
    t.settle();
    assert!(payable(&t, "{G}{G}"));
    assert!(!payable(&t, "{G}{G}{G}"));
    pay(&mut t, "{G}{G}");
    assert!(t.obj_now(forest).tapped);
    assert!(t.g.player(P0).mana_pool.mana.is_empty());
    assert_eq!(t.life(P0), 19);
}

#[test]
fn mana_added_for_tapping_a_permanent_for_colorless_is_planned() {
    cr!("106.12a", "605.4a");
    ruling!(
        "Forsaken Monument",
        "If you tap a permanent for more than one {C}, you add only one additional {C}."
    );
    supported("Forsaken Monument");
    let mut t = TestGame::new(2);
    // Forsaken Monument: "Whenever you tap a permanent for {C}, add an additional {C}."
    t.battlefield(P0, "Forsaken Monument");
    let wastes = t.battlefield(P0, "Wastes");
    t.settle();
    assert!(payable(&t, "{C}{C}"));
    assert!(payable(&t, "{2}"));
    assert!(!payable(&t, "{3}"));
    pay(&mut t, "{2}");
    assert!(t.obj_now(wastes).tapped);
    assert!(t.g.player(P0).mana_pool.mana.is_empty());
    // Ancient Tomb ("{T}: Add {C}{C}."): one more {C}, not two.
    t.battlefield(P0, "Ancient Tomb");
    t.settle();
    assert!(payable(&t, "{3}"));
    assert!(!payable(&t, "{4}"));
    // A Forest makes {G}, not {C}: nothing more.
    let mut t = TestGame::new(2);
    t.battlefield(P0, "Forsaken Monument");
    t.battlefield(P0, "Forest");
    t.settle();
    assert!(payable(&t, "{1}"));
    assert!(!payable(&t, "{2}"));
    // An opponent's Monument doesn't add mana to P0's pool.
    let mut t = TestGame::new(2);
    t.battlefield(P1, "Forsaken Monument");
    t.battlefield(P0, "Wastes");
    t.settle();
    assert!(!payable(&t, "{2}"));
}

/// A land tapped for more than one mana ("{T}: Add {W}{U}.", Azorius Chancery) under
/// Heartbeat of Spring: the extra mana is of either type it made, as the payment needs
/// (CR 106.12a), and the payment makes the type it planned.
#[test]
fn the_type_a_two_mana_land_made_that_the_payment_needs_is_added() {
    cr!("605.4a", "106.12a");
    ruling!(
        "Heartbeat of Spring",
        "If you tap a land for more than one mana, you choose one type that was produced and add one mana of that type."
    );
    supported("Azorius Chancery");
    let mut t = TestGame::new(2);
    t.battlefield(P1, "Heartbeat of Spring");
    t.battlefield(P0, "Azorius Chancery");
    t.settle();
    assert!(payable(&t, "{W}{U}{U}"));
    assert!(payable(&t, "{W}{W}{U}"));
    assert!(!payable(&t, "{W}{U}{B}"));
    assert!(!payable(&t, "{W}{W}{W}"));
    assert!(!payable(&t, "{4}"));
}

/// "Add three mana of any one color." (Lotus Field) under Heartbeat of Spring: the three
/// mana are of one type, so the fourth is of that type too (CR 106.12a). (Item
/// layers-perf-1's review: the three units' 125 ways of choosing types were too many to
/// list one by one, and the extra mana was planned as mana of any color: {R}{R}{R}{G}.)
#[test]
fn mana_of_any_type_a_land_made_three_of_one_type_of_is_that_type() {
    cr!("605.4a", "106.12a");
    supported("Lotus Field");
    let mut t = TestGame::new(2);
    t.battlefield(P1, "Heartbeat of Spring");
    t.battlefield(P0, "Lotus Field");
    t.settle();
    assert!(payable(&t, "{R}{R}{R}{R}"));
    assert!(payable(&t, "{G}{G}{2}"));
    assert!(payable(&t, "{4}"));
    assert!(!payable(&t, "{R}{R}{R}{G}"));
    assert!(!payable(&t, "{R}{G}{2}"));
    assert!(!payable(&t, "{5}"));
}

/// Kinnan, Bonder Prodigy: "Whenever you tap a nonland permanent for mana, add one mana of
/// any type that permanent produced." The extra mana is one of the types the permanent
/// actually made (CR 106.12a), however its mana's types were chosen: two or three of one
/// color (Zaxara, the Exemplary; Gilded Lotus), two in any combination of three colors
/// (Relic of Sauron) or of the five (Sage of the Maze), and three in any combination of
/// the five (Axebane Guardian with two other creatures with defender: more ways of choosing
/// than the planner lists one by one). (Item layers-perf-1's review: the "one color" and
/// "two in any combination of colors" sources were planned with mana of any other color.)
#[test]
fn kinnan_adds_a_type_the_tapped_permanent_made() {
    cr!("605.4a", "106.12a");
    supported("Kinnan, Bonder Prodigy");
    let with_kinnan = |names: &[&str]| {
        let mut t = TestGame::new(2);
        t.battlefield(P0, "Kinnan, Bonder Prodigy");
        for n in names {
            supported(n);
            t.battlefield(P0, n);
        }
        t.settle();
        t
    };
    // Kinnan alone (it has no mana ability).
    let t = with_kinnan(&[]);
    assert!(!payable(&t, "{1}"));
    // "{T}: Add two mana of any one color."
    let t = with_kinnan(&["Zaxara, the Exemplary"]);
    assert!(payable(&t, "{B}{B}{B}"));
    assert!(payable(&t, "{3}"));
    assert!(!payable(&t, "{B}{B}{G}"));
    assert!(!payable(&t, "{B}{G}{1}"));
    assert!(!payable(&t, "{4}"));
    // "{T}: Add three mana of any one color."
    let t = with_kinnan(&["Gilded Lotus"]);
    assert!(payable(&t, "{G}{G}{G}{G}"));
    assert!(!payable(&t, "{G}{G}{G}{U}"));
    assert!(!payable(&t, "{5}"));
    // "{T}: Add two mana in any combination of {U}, {B}, and/or {R}."
    let t = with_kinnan(&["Relic of Sauron"]);
    assert!(payable(&t, "{U}{B}{U}"));
    assert!(payable(&t, "{U}{B}{B}"));
    // The Relic makes {U}{B} (not {U}{U}) and Kinnan {U}: the Relic's choice is made with
    // the types planned for its own mana.
    assert!(payable(&t, "{U}{U}{B}"));
    assert!(payable(&t, "{R}{R}{R}"));
    assert!(!payable(&t, "{U}{B}{R}"));
    assert!(!payable(&t, "{U}{U}{G}"));
    // "{T}: Add two mana in any combination of colors."
    let t = with_kinnan(&["Sage of the Maze"]);
    assert!(payable(&t, "{W}{U}{W}"));
    assert!(payable(&t, "{W}{W}{U}"));
    assert!(payable(&t, "{W}{U}{U}"));
    assert!(payable(&t, "{G}{G}{G}"));
    assert!(!payable(&t, "{W}{U}{B}"));
    assert!(!payable(&t, "{4}"));
    // "{T}: Add X mana in any combination of colors, where X is the number of creatures
    // you control with defender." X = 3.
    let t = with_kinnan(&["Axebane Guardian", "Wall of Wood", "Wall of Stone"]);
    assert!(payable(&t, "{W}{U}{B}{W}"));
    assert!(payable(&t, "{W}{W}{U}{B}"));
    assert!(payable(&t, "{G}{G}{G}{G}"));
    assert!(payable(&t, "{4}"));
    assert!(!payable(&t, "{W}{U}{B}{R}"));
    assert!(!payable(&t, "{5}"));
}

/// A triggered mana ability whose mana doesn't depend on the type made ("Whenever you tap
/// a creature for mana, add an additional {G}.", Leyline of Abundance) adds its mana
/// whichever types are chosen, however many ways there are to choose them.
#[test]
fn mana_added_whatever_type_was_made_is_planned_with_any_choice() {
    cr!("605.4a");
    supported("Leyline of Abundance");
    let mut t = TestGame::new(2);
    t.battlefield(P0, "Leyline of Abundance");
    for n in ["Axebane Guardian", "Wall of Wood", "Wall of Stone"] {
        supported(n);
        t.battlefield(P0, n);
    }
    t.settle();
    assert!(payable(&t, "{W}{U}{B}{G}"));
    assert!(payable(&t, "{W}{U}{G}{G}"));
    assert!(!payable(&t, "{W}{U}{B}{R}"));
    assert!(!payable(&t, "{5}"));
}

/// On boards with triggered mana abilities whose mana depends on the types made, every cost
/// of two to five symbols of the five colors and colorless is planned exactly when the
/// payment then makes it: the plan has only mana the permanents and the abilities can make
/// together (CR 605.4a, 106.12a), and the payment makes the types it planned (the triggered
/// abilities' choices among the types made follow the plan). (Item layers-perf-1's review:
/// many of these were planned and then not paid, e.g. Relic of Sauron with Kinnan for
/// {U}{U}{B}, the Relic's two mana chosen as {U}{U}.)
#[test]
fn every_small_cost_is_planned_exactly_when_it_is_paid() {
    cr!("605.4a", "106.12a");
    let boards: [&[(PlayerId, &str)]; 9] = [
        &[(P0, "Kinnan, Bonder Prodigy"), (P0, "Relic of Sauron")],
        &[(P0, "Kinnan, Bonder Prodigy"), (P0, "Sage of the Maze")],
        &[
            (P0, "Kinnan, Bonder Prodigy"),
            (P0, "Axebane Guardian"),
            (P0, "Wall of Wood"),
            (P0, "Wall of Stone"),
        ],
        &[
            (P0, "Kinnan, Bonder Prodigy"),
            (P0, "Zaxara, the Exemplary"),
            (P0, "Gilded Lotus"),
        ],
        &[(P1, "Heartbeat of Spring"), (P0, "Azorius Chancery")],
        &[
            (P1, "Heartbeat of Spring"),
            (P0, "City of Brass"),
            (P0, "Mountain"),
        ],
        &[
            (P1, "Heartbeat of Spring"),
            (P0, "Mana Flare"),
            (P0, "City of Brass"),
            (P0, "Lotus Field"),
        ],
        &[
            (P0, "Forsaken Monument"),
            (P0, "Wastes"),
            (P0, "Ancient Tomb"),
            (P0, "City of Brass"),
        ],
        &[
            (P0, "Leyline of Abundance"),
            (P0, "Axebane Guardian"),
            (P0, "Wall of Wood"),
            (P0, "Wall of Stone"),
        ],
    ];
    let symbols = ["{W}", "{U}", "{B}", "{R}", "{G}", "{C}"];
    for cards in boards {
        let mut t = TestGame::new(2);
        for (p, name) in cards {
            supported(name);
            t.battlefield(*p, name);
        }
        t.settle();
        let mut payable_costs = 0;
        // Each multiset of two to five symbols, as nondecreasing lists of symbols.
        for len in 2..=5 {
            let mut at = vec![0usize; len];
            loop {
                let cost: String = at.iter().map(|i| symbols[*i]).collect();
                payable_costs += payable(&t, &cost) as u32;
                let Some(k) = (0..len).rev().find(|k| at[*k] + 1 < symbols.len()) else {
                    break;
                };
                let next = at[k] + 1;
                at[k..].iter_mut().for_each(|x| *x = next);
            }
        }
        assert!(payable_costs > 0, "{cards:?}");
    }
}
