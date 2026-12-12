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
