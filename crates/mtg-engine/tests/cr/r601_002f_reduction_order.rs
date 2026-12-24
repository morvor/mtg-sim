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
fn two_color_symbols_announced_as_colors_are_left_to_the_colored_reduction() {
    cr!("601.2f", "107.4e");
    interp!("cost-reduction-order-asked-when-totals-differ");
    // Reaper King ({2/W}{2/U}{2/B}{2/R}{2/G}) is free with Morophon naming Scarecrow ("...
    // cost {W}{U}{B}{R}{G} less to cast"). Etherium Sculptor ("Artifact spells you cast cost
    // {1} less to cast.") reduces a {2/color} symbol only if it's announced as {2}: announced
    // as {W}{U}{B}{R}{G}, it costs {0} in any order, so no order is asked.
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

#[test]
fn a_power_up_abilitys_own_reduction_is_ordered_with_the_others() {
    cr!("601.2f", "602.2b", "702.193a", "702.193b");
    interp!("cost-reduction-order-asked-when-totals-differ");
    // Ultron Drone ({3}): "Power-up \u{2014} {6}: ...", {3} less the turn it entered. Two
    // Training Grounds ("Activated abilities of creatures you control cost {2} less to activate.
    // This effect can't reduce the mana in that cost to less than one mana."): both first, {6}
    // costs {2}, then {0}; with only one of them before the Drone's own reduction, {1}.
    for (order, total) in [(0, 0), (1, 1)] {
        let mut t = TestGame::new(2);
        t.set_step(P0, Step::PrecombatMain);
        t.battlefield(P0, "Training Grounds");
        t.battlefield(P0, "Training Grounds");
        let drone = t.enter(P0, "Ultron Drone");
        t.g.players[P0.idx()].mana_pool.add_type(ManaType::C, 1);
        t.answer(P0, DecisionKind::Option, Answer::Index(order));
        t.activate(P0, drone, 0, &[]).expect("activated");
        assert_eq!(orders_asked(&t), vec![vec!["{0}", "{1}"]]);
        assert_eq!(t.g.player(P0).mana_pool.total(), 1 - total);
    }
}

/// North Star: "For one spell this turn, you may spend mana as though it were mana of
/// any type to pay that spell's mana cost." Temur Tawnyback ({2/G}{2/U}{2/R}) with Defiler of
/// Vigor (2 life paid: {G} less) and Herald's Horn naming Beast ({1} less) costs {1}{R} if it's
/// announced as {G}{2}{R}. Two Forests pay that through North Star, as they do through Chromatic
/// Orrery ("You may spend mana as though it were mana of any color."), and not without either.
#[test]
fn announced_halves_are_paid_as_north_star_lets_the_player() {
    cr!("601.2b", "601.2f", "609.4b", "601.2h");
    interp!("hybrid-half-for-a-reduction");
    for (permission, castable) in [
        ("North Star", true),
        ("Chromatic Orrery", true),
        ("", false),
    ] {
        let mut t = TestGame::new(2);
        t.set_step(P0, Step::PrecombatMain);
        t.battlefield(P0, "Defiler of Vigor");
        choose_creature_type(&mut t, P0, "Beast");
        t.enter(P0, "Herald's Horn");
        match permission {
            "North Star" => {
                let star = t.battlefield(P0, permission);
                t.lands(P0, "Mountain", 4);
                t.activate(P0, star, 0, &[]).unwrap();
                t.resolve_all();
            }
            "Chromatic Orrery" => {
                let orrery = t.battlefield(P0, permission);
                t.g.tap(orrery);
            }
            _ => {}
        }
        t.lands(P0, "Forest", 2);
        t.g.recompute();
        let k = t.hand(P0, "Temur Tawnyback");
        t.answer(P0, DecisionKind::OptionalCost, Answer::Bool(true));
        let r = t.cast(P0, k).try_go();
        assert_eq!(r.is_ok(), castable, "{permission}: {r:?}");
        // The halves were left to the automatic payment, and one order gives one total.
        assert!(orders_asked(&t).is_empty());
    }
}

/// North Star's "For one spell this turn, you may spend mana as though it were mana of any type
/// to pay that spell's mana cost" covers the half announced for each of its hybrid symbols:
/// Leyline of the Guildpact ({G/W}{G/U}{B/G}{R/G}) with Defiler of Vigor's {G} less and
/// Defiler of Flesh's {B} less, announced as {W}{G}{G}, costs {W}{G}{R/G}, which three Islands
/// pay. (Announced as {B}, its third symbol would have cost nothing.)
#[test]
fn north_star_pays_every_half_announced() {
    cr!("601.2b", "601.2f", "609.4b", "601.2h");
    interp!("hybrid-half-for-a-reduction");
    for (star, castable) in [(true, true), (false, false)] {
        let mut t = TestGame::new(2);
        t.set_step(P0, Step::PrecombatMain);
        t.battlefield(P0, "Defiler of Vigor");
        t.battlefield(P0, "Defiler of Flesh");
        if star {
            let star = t.battlefield(P0, "North Star");
            t.lands(P0, "Mountain", 4);
            t.activate(P0, star, 0, &[]).unwrap();
            t.resolve_all();
        }
        let islands = t.lands(P0, "Island", 3);
        let k = t.hand(P0, "Leyline of the Guildpact");
        for _ in 0..2 {
            t.answer(P0, DecisionKind::OptionalCost, Answer::Bool(true));
        }
        // {G/W}: {G} or {W}; {G/U}: {G} or {U}; {B/G}: {B} or {G}.
        for half in [2, 1, 2] {
            t.answer(P0, DecisionKind::Option, Answer::Index(half));
        }
        let r = t.cast(P0, k).try_go();
        assert_eq!(r.is_ok(), castable, "North Star {star}: {r:?}");
        let tapped = islands.iter().filter(|l| t.g.obj(**l).tapped).count();
        assert_eq!(tapped, if castable { 3 } else { 0 });
        assert_eq!(t.life(P0), if castable { 16 } else { 20 });
    }
}

/// Aang, Master of Elements: "Spells you cast cost {W}{U}{B}{R}{G} less to cast. (This
/// can reduce generic costs.)" Benevolent River Spirit costs {U}{U} and waterbend {5}: {U} takes
/// one {U}, and the other four symbols one generic mana each (CR 118.7b) of the total cost (601.2f),
/// whose only generic mana is the waterbend cost's: {1}{U}, which two Islands pay. A reduction by
/// generic mana does reduce it, and so does Aang's the same five generic mana from Spheres of
/// Resistance.
#[test]
fn a_colored_reduction_spills_into_a_waterbend_costs_generic_mana() {
    cr!("601.2f", "118.7b", "701.67b");
    let mut t = TestGame::new(2);
    t.set_step(P0, Step::PrecombatMain);
    let aang = t.battlefield(P0, "Avatar Aang // Aang, Master of Elements");
    assert!(mtg_engine::dfc::transform(&mut t.g, aang));
    // (Tapped, so that Aang can't help pay the waterbend cost.)
    t.g.tap(aang);
    t.lands(P0, "Island", 2);
    let k = t.hand(P0, "Benevolent River Spirit");
    let r = t.cast(P0, k).try_go();
    assert!(r.is_ok(), "{r:?}");
}

/// Leyline of the Guildpact ({G/W}{G/U}{B/G}{R/G}) with Defiler of Vigor ("Those spells
/// cost {G} less to cast if you paid life this way.") and Defiler of Faith (the same with {W}):
/// announced as {W}{G}{G}{G}, {W} and one {G} are taken off, so two Forests pay the rest,
/// whichever Defiler entered first (CR 601.2b, 601.2f).
#[test]
fn two_colored_reductions_leave_the_least_whichever_came_first() {
    cr!("601.2b", "601.2f", "118.7c");
    interp!("hybrid-half-for-a-reduction");
    interp!("cost-reduction-order-asked-when-totals-differ");
    for vigor_first in [false, true] {
        let mut t = TestGame::new(2);
        t.set_step(P0, Step::PrecombatMain);
        let mut defilers = ["Defiler of Faith", "Defiler of Vigor"];
        if vigor_first {
            defilers.reverse();
        }
        for d in defilers {
            t.battlefield(P0, d);
        }
        t.lands(P0, "Forest", 2);
        let k = t.hand(P0, "Leyline of the Guildpact");
        for _ in 0..2 {
            t.answer(P0, DecisionKind::OptionalCost, Answer::Bool(true));
        }
        let r = t.cast(P0, k).try_go();
        assert!(r.is_ok(), "Defiler of Vigor first {vigor_first}: {r:?}");
    }
}

/// Boros Reckoner ({R/W}{R/W}{R/W}, a Minotaur) with five Spheres of Resistance, Morophon naming
/// Minotaur ({W}{U}{B}{R}{G} less, colored mana only) and Aang, Master of Elements (the same,
/// spilling into generic mana). Announced as {R}{R}{W}, it costs {1} with Morophon's reduction
/// first and {2} with Aang's; announced as {R}{R}{R}, {1}{R} in either order. So the halves are
/// announced first (CR 601.2b), and the order is chosen for the cost announced (CR 601.2f).
#[test]
fn the_order_is_chosen_for_the_halves_announced() {
    cr!("601.2b", "601.2f", "118.7b", "118.7c");
    interp!("hybrid-half-for-a-reduction");
    interp!("cost-reduction-order-asked-when-totals-differ");
    ruling!(
        "Morophon, the Boundless",
        "you choose which half you will be paying before determining the total cost"
    );
    let both: Vec<Vec<String>> = vec![vec!["{1}".into(), "{2}".into()]];
    // (The halves: 1 is {R}, 2 is {W}, 0 leaves it to the automatic payment.)
    for (halves, order, orders, spent) in [
        ([1, 1, 2], Some(0), both.clone(), 1),
        ([1, 1, 2], Some(1), both.clone(), 2),
        ([1, 1, 1], None, vec![], 2),
        ([0, 0, 0], Some(1), both, 2),
    ] {
        let mut t = TestGame::new(2);
        t.set_step(P0, Step::PrecombatMain);
        for _ in 0..5 {
            t.battlefield(P1, "Sphere of Resistance");
        }
        choose_creature_type(&mut t, P0, "Minotaur");
        t.enter(P0, "Morophon, the Boundless");
        let aang = t.battlefield(P0, "Avatar Aang // Aang, Master of Elements");
        assert!(mtg_engine::dfc::transform(&mut t.g, aang));
        t.lands(P0, "Mountain", 3);
        t.g.recompute();
        let k = t.hand(P0, "Boros Reckoner");
        for h in halves.into_iter().chain(order) {
            t.answer(P0, DecisionKind::Option, Answer::Index(h));
        }
        t.cast(P0, k).go();
        assert_eq!(orders_asked(&t), orders, "{halves:?}");
        let lands = t.named_on_battlefield("Mountain");
        let tapped = lands.iter().filter(|l| t.obj(**l).tapped).count();
        assert_eq!(tapped, spent, "{halves:?}, order {order:?}");
    }
}
