//! CR 601.2f: "If multiple cost reductions apply, the player may apply them in any order."
//! A reduction that "reduces only the amount of colored mana you pay" (Morophon) and one
//! whose colored symbols spill into generic mana (Aang, Master of Elements) don't commute:
//! the player can make the spell cost the least by applying Morophon's first (the costs
//! reference's reading 1, work item nversion-costs-2).

use mtg_engine::mana::ManaType;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::types::subtype_lists;
use mtg_engine::*;

fn choose_creature_type(t: &mut TestGame, p: PlayerId, ty: &str) {
    let i = subtype_lists()
        .creature
        .iter()
        .position(|c| c == ty)
        .expect("a creature type");
    t.answer(p, DecisionKind::Option, Answer::Index(i));
}

/// Morophon naming Hydra and Aang, Master of Elements on P0's battlefield, in the order
/// `morophon_first`, and `mana` colorless mana in P0's pool. Whether P0 casts Hydroid
/// Krasis with X = 6 spending all of it.
fn krasis_for(morophon_first: bool, mana: u32) -> bool {
    let mut t = TestGame::new(2);
    t.set_step(P0, Step::PrecombatMain);
    let aang = |t: &mut TestGame| {
        let a = t.battlefield(P0, "Avatar Aang // Aang, Master of Elements");
        assert!(mtg_engine::dfc::transform(&mut t.g, a));
        t.g.recompute();
    };
    if !morophon_first {
        aang(&mut t);
    }
    choose_creature_type(&mut t, P0, "Hydra");
    t.enter(P0, "Morophon, the Boundless");
    if morophon_first {
        aang(&mut t);
    }
    let k = t.hand(P0, "Hydroid Krasis");
    t.g.players[P0.idx()].mana_pool.add_type(ManaType::C, mana);
    match t.cast(P0, k).x(6).try_go() {
        Ok(s) => t.obj(s).stack.as_ref().and_then(|si| si.x) == Some(6)
            && t.g.player(P0).mana_pool.total() == 0,
        Err(_) => false,
    }
}

#[test]
fn colored_only_reduction_first_whatever_the_order_on_the_battlefield() {
    cr!("601.2f", "118.7b", "118.7c");
    interp!("cost-reductions-in-the-cheapest-order");
    ruling!(
        "Morophon, the Boundless",
        "Morophon's effect reduces the total cost by up to one mana of each color."
    );
    // {6}{G}{U}: Morophon takes {G}{U}, then Aang's five symbols find no colored mana and
    // each reduce generic mana: {1}. (Aang first would take {G}{U} and spill only {W}{B}{R}:
    // {3}, Morophon then reducing nothing.)
    for morophon_first in [true, false] {
        assert!(
            krasis_for(morophon_first, 1),
            "Hydroid Krasis with X = 6 should cost {{1}} (Morophon entered first: {morophon_first})"
        );
        assert!(!krasis_for(morophon_first, 0));
    }
}

/// Tough Cookie's "{2}, {T}, Sacrifice Tough Cookie: You gain 3 life." with Heartstone
/// (creatures' activated abilities cost {1} less, not below one mana) and Sam, Loyal
/// Attendant (Foods' activated abilities cost {1} less), in the order `heartstone_first`.
/// Whether P0, with no mana, activates it.
fn cookie_for_free(heartstone_first: bool) -> bool {
    let mut t = TestGame::new(2);
    t.set_step(P0, Step::PrecombatMain);
    if heartstone_first {
        t.battlefield(P0, "Heartstone");
        t.battlefield(P0, "Sam, Loyal Attendant");
    } else {
        t.battlefield(P0, "Sam, Loyal Attendant");
        t.battlefield(P0, "Heartstone");
    }
    let cookie = t.battlefield(P0, "Tough Cookie");
    // (Its second activated ability; the first is "{2}{G}: ... becomes a 4/4".)
    t.activate(P0, cookie, 1, &[]).is_ok()
}

#[test]
fn a_floor_of_one_mana_applies_first() {
    cr!("601.2f", "602.2b");
    interp!("cost-reductions-in-the-cheapest-order");
    ruling!(
        "Heartstone",
        "It will not add a {1} to abilities with no generic mana in their activation cost."
    );
    // {2}: Heartstone first takes {1} (one mana left), Sam the other: {0}. Sam first leaves
    // {1}, which Heartstone can't reduce.
    for heartstone_first in [true, false] {
        assert!(
            cookie_for_free(heartstone_first),
            "Tough Cookie's ability should cost {{0}} (Heartstone first: {heartstone_first})"
        );
    }
}
