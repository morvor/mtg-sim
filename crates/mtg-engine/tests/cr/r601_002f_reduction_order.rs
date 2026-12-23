//! CR 601.2f: "If multiple cost reductions apply, the player may apply them in any order."
//! A reduction that "reduces only the amount of colored mana you pay" (Morophon) and one
//! whose colored symbols spill into generic mana (Aang, Master of Elements; Khalni Hydra's
//! "{G} less for each green creature you control") don't commute: the player can make the
//! spell cost the least by applying Morophon's first (the costs reference's reading 1, work
//! item nversion-costs-2 and its review).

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
        Ok(s) => {
            t.obj(s).stack.as_ref().and_then(|si| si.x) == Some(6)
                && t.g.player(P0).mana_pool.total() == 0
        }
        Err(_) => false,
    }
}

#[test]
fn colored_only_reduction_first_whatever_the_order_on_the_battlefield() {
    cr!("601.2f", "118.7b", "118.7c");
    interp!("cost-reduction-order-asked-when-totals-differ");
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
    interp!("cost-reduction-order-asked-when-totals-differ");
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

/// Khalni Hydra ({G}{G}{G}{G}{G}{G}{G}{G}, "This spell costs {G} less to cast for each green
/// creature you control") with eight green creatures, the opponent's Sphere of Resistance
/// ("Spells cost {1} more to cast.") and Morophon naming Hydra. Whether P0 casts it with
/// `mana` colorless mana, spending all of it.
fn khalni_for(mana: u32) -> bool {
    let mut t = TestGame::new(2);
    t.set_step(P0, Step::PrecombatMain);
    t.battlefield(P1, "Sphere of Resistance");
    for _ in 0..8 {
        t.battlefield(P0, "Grizzly Bears");
    }
    choose_creature_type(&mut t, P0, "Hydra");
    t.enter(P0, "Morophon, the Boundless");
    let k = t.hand(P0, "Khalni Hydra");
    t.g.players[P0.idx()].mana_pool.add_type(ManaType::C, mana);
    t.cast(P0, k).try_go().is_ok() && t.g.player(P0).mana_pool.total() == 0
}

#[test]
fn a_reduction_by_one_color_for_each_spills_after_a_colored_only_one() {
    cr!("601.2f", "118.7c");
    interp!("cost-reduction-order-asked-when-totals-differ");
    ruling!(
        "Khalni Hydra",
        "the Hydra's ability will reduce it too. It'll reduce the amount of green mana you need to spend first, though."
    );
    ruling!(
        "Sphere of Resistance",
        "It affects all players, including you."
    );
    // {1}{G}x8: Morophon takes a {G} ({1}{G}x7), then Khalni's eight {G} take the seven
    // and the eighth reduces the Sphere's {1}: {0}. Khalni's own reduction first (it's
    // found first, as the spell's own) would take the eight {G} and leave {1}, Morophon,
    // colored mana only, then reducing nothing.
    assert!(khalni_for(0), "Khalni Hydra should cost {{0}}");
    assert!(!khalni_for(1), "nothing left to spend the mana on");
}

/// The totals P0 was offered for the order of the cost reductions, per question.
fn orders_asked(t: &TestGame) -> Vec<Vec<String>> {
    t.asked()
        .into_iter()
        .filter_map(|(p, d)| match d {
            mtg_engine::decision::Decision::ChooseOption {
                prompt, options, ..
            } if p == P0 && prompt.contains("order") => Some(options),
            _ => None,
        })
        .collect()
}

#[test]
fn the_player_chooses_the_order_when_the_totals_differ() {
    cr!("601.2f", "118.7c");
    interp!("cost-reduction-order-asked-when-totals-differ");
    // Khalni Hydra as above, with Vexing Bauble: "Whenever a player casts a spell, if no
    // mana was spent to cast it, counter that spell." Cast for {0} it's countered; with its
    // own reduction applied first it costs {1}, and it resolves.
    for (order, total, resolves) in [(0, 0, false), (1, 1, true)] {
        let mut t = TestGame::new(2);
        t.set_step(P0, Step::PrecombatMain);
        t.battlefield(P1, "Sphere of Resistance");
        t.battlefield(P1, "Vexing Bauble");
        for _ in 0..8 {
            t.battlefield(P0, "Grizzly Bears");
        }
        choose_creature_type(&mut t, P0, "Hydra");
        t.enter(P0, "Morophon, the Boundless");
        let k = t.hand(P0, "Khalni Hydra");
        t.g.players[P0.idx()].mana_pool.add_type(ManaType::C, 1);
        t.answer(P0, DecisionKind::Option, Answer::Index(order));
        t.cast(P0, k).go();
        assert_eq!(orders_asked(&t), vec![vec!["{0}", "{1}"]]);
        assert_eq!(t.g.player(P0).mana_pool.total(), 1 - total);
        t.resolve_all();
        let there = t.named_on_battlefield("Khalni Hydra").len() == 1;
        assert_eq!(there, resolves, "order {order}");
    }
}

#[test]
fn no_order_is_asked_when_every_order_gives_the_same_total() {
    cr!("601.2f");
    interp!("cost-reduction-order-asked-when-totals-differ");
    interp!("questions-only-for-a-choice");
    // Goblin Warchief and Ruby Medallion: each takes {1} off a red Goblin spell's
    // generic mana, in any order ({1}{R}{R}: the second finds nothing to reduce).
    let mut t = TestGame::new(2);
    t.set_step(P0, Step::PrecombatMain);
    t.battlefield(P0, "Goblin Warchief");
    t.battlefield(P0, "Ruby Medallion");
    let g = t.hand(P0, "Goblin Chieftain");
    t.g.players[P0.idx()].mana_pool.add_type(ManaType::R, 2);
    t.cast(P0, g).go();
    assert!(orders_asked(&t).is_empty());
}

#[test]
fn no_order_is_asked_when_a_minimum_total_cost_makes_the_totals_equal() {
    cr!("601.2f");
    interp!("cost-reduction-order-asked-when-totals-differ");
    ruling!("Trinisphere", "Finally, apply Trinisphere's effect");
    // As above with Trinisphere ("As long as this artifact is untapped, each spell that would
    // cost less than three mana to cast costs three mana to cast."): {0} or {1}, it's {3}.
    let mut t = TestGame::new(2);
    t.set_step(P0, Step::PrecombatMain);
    t.battlefield(P1, "Sphere of Resistance");
    t.battlefield(P1, "Trinisphere");
    for _ in 0..8 {
        t.battlefield(P0, "Grizzly Bears");
    }
    choose_creature_type(&mut t, P0, "Hydra");
    t.enter(P0, "Morophon, the Boundless");
    let k = t.hand(P0, "Khalni Hydra");
    t.g.players[P0.idx()].mana_pool.add_type(ManaType::C, 3);
    t.cast(P0, k).go();
    assert!(orders_asked(&t).is_empty());
    assert_eq!(t.g.player(P0).mana_pool.total(), 0);
}

#[test]
fn a_generic_reduction_doesnt_take_a_two_color_symbol_a_colored_one_could() {
    cr!("601.2f", "107.4e");
    interp!("cost-reduction-order-asked-when-totals-differ");
    // Reaper King ({2/W}{2/U}{2/B}{2/R}{2/G}) is free with Morophon naming Scarecrow ("...
    // cost {W}{U}{B}{R}{G} less to cast"). Etherium Sculptor ("Artifact spells you cast cost
    // {1} less to cast.") can take {1} of a {2/color} symbol first, which would leave {1};
    // applied after Morophon, it leaves {0}: that's the total used, and with no mana to pay
    // another one, nothing is asked.
    for sculptor in [false, true] {
        let mut t = TestGame::new(2);
        t.set_step(P0, Step::PrecombatMain);
        choose_creature_type(&mut t, P0, "Scarecrow");
        t.enter(P0, "Morophon, the Boundless");
        if sculptor {
            t.battlefield(P0, "Etherium Sculptor");
        }
        let k = t.hand(P0, "Reaper King");
        let r = t.cast(P0, k).try_go();
        assert!(r.is_ok(), "Etherium Sculptor {sculptor}: {r:?}");
        assert!(orders_asked(&t).is_empty());
    }
}

#[test]
fn only_totals_that_can_be_paid_are_offered() {
    cr!("601.2f", "601.2h");
    interp!("cost-reduction-order-asked-when-totals-differ");
    // Khalni Hydra for {0} or {1}, as above: with no mana, {1} can't be paid, and nothing is
    // asked; with a Forest, both are offered.
    for forest in [false, true] {
        let mut t = TestGame::new(2);
        t.set_step(P0, Step::PrecombatMain);
        t.battlefield(P1, "Sphere of Resistance");
        for _ in 0..8 {
            t.battlefield(P0, "Grizzly Bears");
        }
        choose_creature_type(&mut t, P0, "Hydra");
        t.enter(P0, "Morophon, the Boundless");
        if forest {
            t.lands(P0, "Forest", 1);
        }
        let k = t.hand(P0, "Khalni Hydra");
        t.cast(P0, k).go();
        let offered: Vec<Vec<String>> = if forest {
            vec![vec!["{0}".into(), "{1}".into()]]
        } else {
            vec![]
        };
        assert_eq!(orders_asked(&t), offered);
    }
}
