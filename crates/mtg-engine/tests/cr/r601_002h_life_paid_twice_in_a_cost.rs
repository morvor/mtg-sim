//! CR 119.4, 601.2h: which life payments of one total cost are one payment. The Phyrexian symbols
//! of a mana cost are paid together (register `phyrexian-symbols-of-a-cost-one-life-payment`); an
//! additional cost of life is a payment of its own, made before or after them as the player
//! chooses (register `life-payments-of-a-cost-in-the-order-chosen`). Ashiok, Wicked Manipulator
//! tells them apart: "If you would pay life while your library has at least that many cards in it,
//! exile that many cards from the top of your library instead." With K'rrik, Son of Yawgmoth, {B}
//! is paid with life after the total cost is determined.

use crate::r300_common::{can_cast, mana_for};
use crate::r603_audit_common::supported;
use mtg_engine::decision::Decision;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::*;
use std::collections::BTreeSet;

const ASHIOK: &str = "Ashiok, Wicked Manipulator";
const KRRIK: &str = "K'rrik, Son of Yawgmoth";
/// How a Phyrexian symbol is announced to be paid (0 leaves it to the automatic payment).
const EITHER: usize = 0;
const MANA: usize = 1;
const LIFE: usize = 2;

/// P0's main phase with `mine` there and that many cards in P0's library.
fn main_phase(mine: &[&str], library: u32) -> TestGame {
    let mut t = TestGame::new(2);
    t.set_step(P0, Step::PrecombatMain);
    for name in mine {
        t.battlefield(P0, name);
    }
    let n = t.library_size(P0) as u32;
    t.g.mill(P0, n);
    for _ in 0..library {
        t.library_top(P0, "Island");
    }
    t
}

fn announce(t: &mut TestGame, ways: &[usize]) {
    for way in ways {
        t.answer(P0, DecisionKind::Option, Answer::Index(*way));
    }
}

/// P0's life and library.
fn left(t: &TestGame) -> (i32, usize) {
    (t.life(P0), t.library_size(P0))
}

#[test]
fn two_phyrexian_symbols_of_a_mana_cost_are_one_payment_of_life() {
    cr!("107.4f", "119.4", "601.2h", "614.1a");
    interp!("phyrexian-symbols-of-a-cost-one-life-payment");
    ruling!(
        "Ashiok, Wicked Manipulator",
        "you can't split the payment between life and cards"
    );
    supported("Dismember");
    // Dismember: "{1}{B/P}{B/P}". Three cards aren't enough for 4 life; as two payments of 2,
    // the first would exile two cards.
    for ways in [
        [LIFE, LIFE],
        [EITHER, EITHER],
        [LIFE, EITHER],
        [EITHER, LIFE],
    ] {
        for (library, expected) in [(3, (16, 3)), (4, (20, 0)), (5, (20, 1))] {
            let mut t = main_phase(&[ASHIOK, "Wastes"], library);
            let bears = t.battlefield(P1, "Grizzly Bears");
            let dismember = t.hand(P0, "Dismember");
            announce(&mut t, &ways);
            t.cast(P0, dismember).target(bears).go();
            assert_eq!(left(&t), expected, "{library} cards, announced {ways:?}");
        }
    }
}

#[test]
fn both_symbols_cant_be_paid_with_life_at_3_life() {
    cr!("119.4", "601.2h");
    interp!("phyrexian-symbols-of-a-cost-one-life-payment");
    // Also where Ashiok would exile two cards and two more, no life being lost at all.
    for mine in [&["Wastes"][..], &["Wastes", ASHIOK]] {
        for (life, ok) in [(3, false), (4, true)] {
            let mut t = main_phase(mine, 10);
            let bears = t.battlefield(P1, "Grizzly Bears");
            t.g.players[0].life = life;
            let dismember = t.hand(P0, "Dismember");
            assert_eq!(can_cast(&mut t, P0, dismember), ok, "{mine:?}, {life} life");
            // Nor if one is announced so and the other left to the automatic payment.
            announce(&mut t, &[LIFE, EITHER]);
            let cast = t.cast(P0, dismember).target(bears).try_go();
            assert_eq!(cast.is_ok(), ok, "{mine:?}, {life} life");
        }
    }
}

#[test]
fn whenever_you_lose_life_triggers_once_for_both_symbols() {
    cr!("119.4", "603.2c");
    interp!("phyrexian-symbols-of-a-cost-one-life-payment");
    // Vilis, Broker of Blood: "Whenever you lose life, draw that many cards."
    for ways in [
        [LIFE, LIFE],
        [EITHER, EITHER],
        [LIFE, EITHER],
        [EITHER, LIFE],
    ] {
        let mut t = main_phase(&["Vilis, Broker of Blood", "Wastes"], 10);
        let bears = t.battlefield(P1, "Grizzly Bears");
        let dismember = t.hand(P0, "Dismember");
        announce(&mut t, &ways);
        t.cast(P0, dismember).target(bears).go();
        t.settle();
        assert_eq!(t.stack_len(), 2, "Dismember and one trigger, {ways:?}");
        let hand = t.hand_size(P0);
        t.resolve_top();
        assert_eq!(t.hand_size(P0), hand + 4);
        assert_eq!(t.stack_len(), 1);
    }
}

/// Drivnod, Carnage Dominus: "{B/P}{B/P}, Exile three creature cards from your graveyard: ..."
#[test]
fn two_phyrexian_symbols_of_an_activation_cost_are_one_payment_of_life() {
    const DRIVNOD: &str = "Drivnod, Carnage Dominus";
    cr!("107.4f", "119.4", "602.2b");
    interp!("phyrexian-symbols-of-a-cost-one-life-payment");
    supported(DRIVNOD);
    for ways in [
        [LIFE, LIFE],
        [EITHER, EITHER],
        [LIFE, EITHER],
        [EITHER, LIFE],
    ] {
        // (Life, cards in the library, what's left; not at all with 3 life.)
        for (life, library, expected) in [
            (20, 3, Some((16, 3))),
            (20, 4, Some((20, 0))),
            (3, 10, None),
        ] {
            let mut t = main_phase(&[ASHIOK], library);
            t.g.players[0].life = life;
            for _ in 0..3 {
                t.graveyard(P0, "Grizzly Bears");
            }
            let drivnod = t.battlefield(P0, DRIVNOD);
            announce(&mut t, &ways);
            let done = t.activate(P0, drivnod, 0, &[]).is_ok();
            let left = done.then(|| left(&t));
            assert_eq!(left, expected, "{life} life, {library} cards, {ways:?}");
        }
    }
}

/// K'rrik, Son of Yawgmoth: "For each {B} in a cost, you may pay 2 life rather than pay that
/// mana." That life is part of the same payment.
#[test]
fn life_paid_for_black_mana_is_one_payment_with_that_for_other_symbols() {
    cr!("119.4", "601.2h", "614.1a");
    interp!("phyrexian-symbols-of-a-cost-one-life-payment");
    supported(KRRIK);
    supported("Black Knight");
    for (spell, ways) in [
        ("Black Knight", &[LIFE, LIFE][..]),
        ("Black Knight", &[LIFE, EITHER]),
        ("Black Knight", &[EITHER, EITHER]),
        // One {B/P} with life, the other with {B}, and that with life.
        ("Dismember", &[LIFE, MANA, LIFE]),
        ("Dismember", &[LIFE, MANA, EITHER]),
    ] {
        // Three cards aren't enough for 4 life.
        for (library, expected) in [(3, (16, 3)), (4, (20, 0))] {
            let mut t = main_phase(&[ASHIOK, KRRIK, "Wastes"], library);
            let spell_card = t.hand(P0, spell);
            announce(&mut t, ways);
            t.cast(P0, spell_card).go();
            assert_eq!(left(&t), expected, "{spell}, {library} cards, {ways:?}");
        }
    }
}

/// The orders P0 was asked to choose between.
fn orders(t: &TestGame) -> Vec<Vec<String>> {
    let order = |(_, d)| match d {
        Decision::ChooseOption {
            prompt, options, ..
        } if prompt.contains("first") => Some(options),
        _ => None,
    };
    t.asked().into_iter().filter_map(order).collect()
}

/// Gut Shot ({R/P}) cast by P0 at P1's Terror of the Peaks ("Spells your opponents cast that
/// target this creature cost an additional 3 life to cast."), paying 2 life for {R/P}, and the
/// 3 life first if `three_first`.
fn gut_shot(library: u32, life: i32, three_first: Option<bool>) -> TestGame {
    let mut t = main_phase(&[ASHIOK], library);
    let terror = t.battlefield(P1, "Terror of the Peaks");
    t.g.players[0].life = life;
    let shot = t.hand(P0, "Gut Shot");
    announce(&mut t, &[LIFE]);
    if let Some(three) = three_first {
        announce(&mut t, &[usize::from(!three)]);
    }
    t.cast(P0, shot).target(terror).go();
    t
}

#[test]
fn a_phyrexian_symbol_and_an_additional_cost_of_life_are_paid_in_the_order_chosen() {
    cr!("119.4", "601.2f", "601.2h", "614.1a");
    interp!("life-payments-of-a-cost-in-the-order-chosen");
    supported("Terror of the Peaks");
    supported("Gut Shot");
    // Four cards: the payment made first exiles cards, and too few are left for the other. (One
    // payment of 5 life would lose 5 and exile nothing.)
    let t = gut_shot(4, 20, Some(true));
    assert_eq!(orders(&t), [["Pay 3 life first", "Pay 2 life first"]]);
    assert_eq!(left(&t), (18, 1));
    let t = gut_shot(4, 20, Some(false));
    assert_eq!(left(&t), (17, 2));
    // By default the one that leaves more life.
    assert_eq!(left(&gut_shot(4, 20, None)), (18, 1));
    // Five cards are enough for both, and one card for neither: there's no order to choose.
    for (library, expected) in [(5, (20, 0)), (1, (15, 1))] {
        let t = gut_shot(library, 20, None);
        assert_eq!(orders(&t).len(), 0, "{library} cards");
        assert_eq!(left(&t), expected, "{library} cards");
    }
}

#[test]
fn an_order_in_which_the_life_cant_be_paid_isnt_offered() {
    cr!("119.4", "601.2h");
    interp!("life-payments-of-a-cost-in-the-order-chosen");
    // 3 life and two cards: the 2 life first (two cards exiled), then the 3 life. The other way
    // round the 3 life are gone, and 2 life can't be paid.
    let t = gut_shot(2, 3, None);
    assert_eq!(orders(&t).len(), 0);
    assert_eq!(left(&t), (0, 0));
    // With 2 life the additional 3 can't be paid at all.
    let mut t = main_phase(&[ASHIOK], 4);
    let terror = t.battlefield(P1, "Terror of the Peaks");
    t.g.players[0].life = 2;
    let shot = t.hand(P0, "Gut Shot");
    announce(&mut t, &[LIFE]);
    t.cast(P0, shot).go();
    assert!(!could_target(&t, terror));
}

#[test]
fn whenever_you_lose_life_triggers_for_the_symbol_and_for_the_additional_cost() {
    cr!("119.4", "601.2h", "603.2c");
    interp!("life-payments-of-a-cost-in-the-order-chosen");
    let mut t = main_phase(&["Vilis, Broker of Blood"], 10);
    let terror = t.battlefield(P1, "Terror of the Peaks");
    let shot = t.hand(P0, "Gut Shot");
    announce(&mut t, &[LIFE]);
    t.cast(P0, shot).target(terror).go();
    t.settle();
    assert_eq!(t.life(P0), 15);
    assert_eq!(t.stack_len(), 3, "Gut Shot and two triggers");
    assert_eq!(
        orders(&t).len(),
        0,
        "without Ashiok the order shows nowhere"
    );
}

/// Whether P0 could target `id` with the spell just cast.
fn could_target(t: &TestGame, id: ObjectId) -> bool {
    let targets = t.asked().into_iter().find_map(|(_, d)| match d {
        Decision::ChooseTargets { candidates, .. } => Some(candidates),
        _ => None,
    });
    targets.is_some_and(|c| c.contains(&Entity::Object(id)))
}

/// What can come of making `payments` one after another in every order with Ashiok, for a player
/// with that much life and that many cards in the library: the life and the cards left.
fn every_order(library: usize, life: i32, payments: &[u32]) -> BTreeSet<(i32, usize)> {
    let mut out = BTreeSet::new();
    if payments.is_empty() {
        out.insert((life, library));
    }
    for (i, n) in payments.iter().enumerate() {
        // CR 119.4, whatever replaces the payment.
        if life < *n as i32 {
            continue;
        }
        let others = [&payments[..i], &payments[i + 1..]].concat();
        let exiled = library >= *n as usize;
        out.extend(match exiled {
            true => every_order(library - *n as usize, life, &others),
            false => every_order(library, life - *n as i32, &others),
        });
    }
    out
}

#[test]
fn every_order_in_which_the_life_can_be_paid_is_offered_and_no_other() {
    cr!("119.4", "601.2h", "614.1a");
    interp!("life-payments-of-a-cost-in-the-order-chosen");
    for library in 0..=6 {
        for life in 1..=7 {
            let ways = every_order(library, life, &[2, 3]);
            let mut done = BTreeSet::new();
            for three_first in [true, false] {
                let mut t = main_phase(&[ASHIOK], library as u32);
                let terror = t.battlefield(P1, "Terror of the Peaks");
                t.g.players[0].life = life;
                let shot = t.hand(P0, "Gut Shot");
                announce(&mut t, &[LIFE, usize::from(!three_first)]);
                t.answer_targets(P0, &[Entity::Object(terror)]);
                let cast = t.cast(P0, shot).try_go().is_ok() && could_target(&t, terror);
                let what = format!("{library} cards, {life} life");
                assert_eq!(cast, !ways.is_empty(), "{what}");
                if cast {
                    // Asked once, if it makes a difference.
                    assert_eq!(orders(&t).len(), usize::from(ways.len() > 1), "{what}");
                    done.insert(left(&t));
                }
            }
            assert_eq!(done, ways, "{library} cards, {life} life");
        }
    }
}

/// How many of the symbols left to the automatic payment are paid with life is settled before
/// any of the cost is paid (here as few as the Swamps leave), and that life is one of the
/// payments ordered.
#[test]
fn symbols_left_to_the_automatic_payment_are_paid_in_the_order_chosen_too() {
    cr!("107.4f", "119.4", "601.2h");
    interp!("life-payments-of-a-cost-in-the-order-chosen");
    // Dismember ({1}{B/P}{B/P}) at Terror of the Peaks, with a Wastes for {1}, by the default
    // order: with no Swamp 4 life for the symbols and the additional 3 life.
    for (swamps, library, life, asked, expected) in [
        // The 3 life first (three cards), then the 4: the other way round no life is left.
        (0, 3, 4, 0, (0, 0)),
        // Four cards and 3 life, or three cards and 4 life.
        (0, 4, 5, 1, (2, 0)),
        (0, 5, 6, 1, (3, 1)),
        // Three cards aren't enough for the 4 life in either order, seven are for both.
        (0, 3, 7, 0, (3, 0)),
        (0, 7, 4, 0, (4, 0)),
        // One symbol with {B}: 2 life and 3 life.
        (1, 4, 5, 1, (3, 1)),
        (1, 10, 5, 0, (5, 5)),
        // Both with {B}: only the 3 life.
        (2, 4, 3, 0, (3, 1)),
    ] {
        let mut t = main_phase(&[ASHIOK, "Wastes"], library);
        t.lands(P0, "Swamp", swamps);
        let terror = t.battlefield(P1, "Terror of the Peaks");
        t.g.players[0].life = life;
        let dismember = t.hand(P0, "Dismember");
        assert!(can_cast(&mut t, P0, dismember));
        t.cast(P0, dismember).target(terror).go();
        let what = format!("{swamps} Swamps, {library} cards, {life} life");
        assert_eq!(orders(&t).len(), asked, "{what}");
        assert_eq!(left(&t), expected, "{what}");
    }
}

/// Two cards in the library: 4 life for Dismember's symbols and the additional 3 are lost in
/// either order, 7 life. (As three payments of 2, 2 and 3 life, the first would exile the cards,
/// and 6 life would do.)
#[test]
fn a_target_is_offered_if_there_is_life_for_the_symbols_in_one_payment_and_for_it() {
    cr!("107.4f", "119.4", "601.2c", "601.2h");
    interp!("phyrexian-symbols-of-a-cost-one-life-payment");
    interp!("unaffordable-choices-arent-offered");
    for ways in [
        [LIFE, LIFE],
        [EITHER, EITHER],
        [LIFE, EITHER],
        [EITHER, LIFE],
    ] {
        for (life, ok) in [(5, false), (6, false), (7, true)] {
            let mut t = main_phase(&[ASHIOK, "Wastes"], 2);
            t.battlefield(P1, "Grizzly Bears");
            let terror = t.battlefield(P1, "Terror of the Peaks");
            t.g.players[0].life = life;
            let dismember = t.hand(P0, "Dismember");
            announce(&mut t, &ways);
            t.answer_targets(P0, &[Entity::Object(terror)]);
            let cast = t.cast(P0, dismember).try_go().is_ok();
            assert_eq!(
                (could_target(&t, terror), cast),
                (ok, ok),
                "{ways:?}, {life} life"
            );
        }
    }
}

/// Without Ashiok too, where an effect replaces losing the life paid.
#[test]
fn the_order_matters_where_an_effect_replaces_losing_life() {
    cr!("119.4", "601.2h", "614.1a");
    interp!("life-payments-of-a-cost-in-the-order-chosen");
    supported("Enduring Angel");
    supported("Bloodletter of Aclazotz");
    // Enduring Angel: "If your life total would be reduced to 0 or less, instead transform this
    // creature and your life total becomes 3. ..."
    // Bloodletter of Aclazotz: "If an opponent would lose life during your turn, they lose twice
    // that much life instead."
    let angel = (&["Enduring Angel"][..], &[][..], P0);
    let bloodletter = (&[][..], &["Bloodletter of Aclazotz"][..], P1);
    for ((mine, theirs, turn), life, asked, expected) in [
        // 2 life first: 3 life left, 0 after the other 3.
        (angel, 2, 0, Some(0)),
        // 3 life first: 3 life left, 1 after the other 2.
        (angel, 3, 0, Some(1)),
        (angel, 4, 0, None),
        // 3 life lost and then 1 gained, or 2 lost and then none.
        (angel, 5, 1, Some(3)),
        (angel, 6, 0, Some(1)),
        (bloodletter, 6, 0, None),
        // 2 life first: 3 life left, just enough for the other 3.
        (bloodletter, 7, 0, Some(-3)),
        (bloodletter, 8, 0, Some(-2)),
    ] {
        let mut t = main_phase(mine, 5);
        for name in theirs {
            t.battlefield(P1, name);
        }
        t.set_step(turn, Step::PrecombatMain);
        let terror = t.battlefield(P1, "Terror of the Peaks");
        t.g.players[0].life = life;
        let shot = t.hand(P0, "Gut Shot");
        announce(&mut t, &[LIFE]);
        t.answer_targets(P0, &[Entity::Object(terror)]);
        let _ = t.cast(P0, shot).try_go();
        let what = format!("{mine:?} {theirs:?}, {life} life");
        assert_eq!(could_target(&t, terror), expected.is_some(), "{what}");
        assert_eq!(orders(&t).len(), asked, "{what}");
        if let Some(after) = expected {
            assert_eq!(t.life(P0), after, "{what}");
        }
    }
}

// --- K'rrik, Son of Yawgmoth --------------------------------------------------------------

#[test]
fn mana_paid_with_life_through_krrik_still_counts_for_a_minimum_of_one_mana() {
    cr!("107.4f", "601.2b", "601.2f", "602.2b", "119.4");
    interp!("one-mana-minimum-counts-the-mana-announced");
    ruling!(
        "K'rrik, Son of Yawgmoth",
        "K'rrik's ability doesn't modify or reduce costs you pay. It changes only how you may pay those costs."
    );
    ruling!(
        "K'rrik, Son of Yawgmoth",
        "If you choose to pay {B} this way, K'rrik's ability allows you to pay life rather than pay that mana."
    );
    supported("Hex Parasite");
    supported(KRRIK);
    // Hex Parasite: "{X}{B/P}: Remove up to X counters from target permanent. ..." Training
    // Grounds: "Activated abilities of creatures you control cost {2} less to activate. This
    // effect can't reduce the mana in that cost to less than one mana." With X = 2 and {B/P}
    // announced as {B} the total cost is {B}, one mana, which K'rrik ("For each {B} in a cost, you
    // may pay 2 life rather than pay that mana.") lets 2 life pay. Announced as 2 life, it's {1}
    // and 2 life.
    let grounds = "Training Grounds";
    for (mine, x, way, paid) in [
        (&[grounds, KRRIK][..], 2, MANA, Some(2)),
        (&[grounds, KRRIK], 2, EITHER, Some(2)),
        (&[grounds, KRRIK], 2, LIFE, None),
        (&[grounds, KRRIK, "Wastes"], 2, LIFE, Some(2)),
        // Without K'rrik {B} takes mana; without Training Grounds, or for one X more, {2} or
        // {1} is left to pay.
        (&[grounds], 2, MANA, None),
        (&[grounds, "Swamp"], 2, MANA, Some(0)),
        (&[KRRIK], 2, MANA, None),
        (&[grounds, KRRIK], 3, MANA, None),
        (&[grounds, KRRIK, "Wastes"], 3, MANA, Some(2)),
        (&[KRRIK], 0, MANA, Some(2)),
    ] {
        let mut t = main_phase(mine, 5);
        let hex = t.battlefield(P0, "Hex Parasite");
        t.answer(P0, DecisionKind::X, Answer::Number(x));
        announce(&mut t, &[way]);
        let done = t.activate(P0, hex, 0, &[Entity::Object(hex)]).is_ok();
        assert_eq!(done, paid.is_some(), "{mine:?}, X = {x}, announced {way}");
        let life = 20 - paid.unwrap_or(0);
        assert_eq!(t.life(P0), life, "{mine:?}, X = {x}, announced {way}");
    }
}

#[test]
fn mana_paid_with_life_through_krrik_still_counts_for_trinisphere() {
    cr!("107.4f", "601.2b", "601.2f", "119.4");
    interp!("minimum-total-cost-counts-symbols-before-the-ways-are-applied");
    ruling!(
        "K'rrik, Son of Yawgmoth",
        "K'rrik's ability doesn't modify or reduce costs you pay. It changes only how you may pay those costs."
    );
    supported("Trinisphere");
    // Trinisphere: "As long as this artifact is untapped, each spell that would cost less than
    // three mana to cast costs three mana to cast." Dismember with both {B/P} announced as {B}
    // costs {1}{B}{B}, three mana, whatever pays them: with K'rrik, {1} and 4 life. Announced as
    // life, it costs {3} and 4 life.
    let sphere = "Trinisphere";
    for (mine, wastes, ways, paid) in [
        (&[sphere, KRRIK][..], 1, [MANA, MANA], Some(4)),
        (&[sphere, KRRIK], 1, [EITHER, EITHER], Some(4)),
        (&[sphere, KRRIK], 1, [LIFE, LIFE], None),
        (&[sphere, KRRIK], 3, [LIFE, LIFE], Some(4)),
        (&[sphere], 3, [LIFE, LIFE], Some(4)),
        (&[sphere], 1, [MANA, MANA], None),
        (&[KRRIK], 1, [MANA, MANA], Some(4)),
        (&[], 1, [LIFE, LIFE], Some(4)),
    ] {
        let mut t = main_phase(mine, 5);
        t.lands(P0, "Wastes", wastes);
        let bears = t.battlefield(P1, "Grizzly Bears");
        let dismember = t.hand(P0, "Dismember");
        announce(&mut t, &ways);
        t.answer_targets(P0, &[Entity::Object(bears)]);
        t.g.turn.priority = Some(P0);
        let how = mtg_engine::object::CastMethod::Normal;
        let done = t.g.cast_spell(P0, dismember, how).is_ok();
        let what = format!("{mine:?}, {wastes} Wastes, announced {ways:?}");
        assert_eq!(done, paid.is_some(), "{what}");
        assert_eq!(t.life(P0), 20 - paid.unwrap_or(0), "{what}");
    }
    // One mana short of the ordinary cost with Swamps.
    let mut t = main_phase(&[sphere], 5);
    t.battlefield(P1, "Grizzly Bears");
    let dismember = t.hand(P0, "Dismember");
    mana_for(&mut t, P0, "{B}{B}");
    assert!(!can_cast(&mut t, P0, dismember));
    mana_for(&mut t, P0, "{B}");
    assert!(can_cast(&mut t, P0, dismember));
}
