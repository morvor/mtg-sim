//! CR 107.4f, 601.2g–h: how a symbol that life can pay for is paid if it's left to the automatic
//! payment ("either way"), where that's settled before any of the cost is paid, as its life is one
//! payment with the life announced for another symbol (register
//! `phyrexian-symbols-of-a-cost-one-life-payment`) or one of several whose order matters (register
//! `life-payments-of-a-cost-in-the-order-chosen`): as every payment of mana is, life before a
//! creature sacrificed for mana and after a Treasure, and the player is asked where each costs
//! more than permanents tapped for mana (register `automatic-mana-payment`).

use crate::r603_audit_common::supported;
use crate::r700_common::run;
use mtg_engine::ability::*;
use mtg_engine::decision::Decision;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::*;

const ASHIOK: &str = "Ashiok, Wicked Manipulator";
const KRRIK: &str = "K'rrik, Son of Yawgmoth";
/// How a symbol is announced to be paid (0 leaves it to the automatic payment).
const EITHER: usize = 0;
const MANA: usize = 1;
const LIFE: usize = 2;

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

/// The payments P0 was offered, each time.
fn offered(t: &TestGame) -> Vec<Vec<String>> {
    let of = |(_, d): (PlayerId, Decision)| match d {
        Decision::ChoosePayment { options, .. } => {
            Some(options.into_iter().map(|o| o.text).collect())
        }
        _ => None,
    };
    t.asked().into_iter().filter_map(of).collect()
}

/// Dismember ({1}{B/P}{B/P}) cast by P0 at a creature, paying for its symbols as announced; of the
/// payments offered, the `nth`, or the default one.
fn dismember(t: &mut TestGame, ways: &[usize], nth: Option<usize>) {
    let bears = t.battlefield(P1, "Grizzly Bears");
    let spell = t.hand(P0, "Dismember");
    announce(t, ways);
    if let Some(nth) = nth {
        t.answer(P0, DecisionKind::Payment, Answer::Index(nth));
    }
    t.cast(P0, spell).target(bears).go();
}

const PET: &str = "pay 2 life and sacrifice Blood Pet";
const TREASURE: &str = "pay 2 life and sacrifice Treasure Token";

fn treasure(t: &mut TestGame) -> ObjectId {
    let effect = Effect::CreateToken {
        spec: mtg_engine::tokens::predefined("Treasure").expect("Treasure"),
        count: Value::c(1),
        controller: PlayerRef::You,
        tapped: false,
        attacking: false,
    };
    run(t, P0, None, effect);
    t.named_on_battlefield("Treasure Token")[0]
}

/// 2 life is announced for one {B/P}; the other is left to the payment, which has a Wastes for
/// {1} and something to sacrifice for {B}. The same is offered as with both left to it.
#[test]
fn a_symbol_beside_one_announced_as_life_is_paid_as_any_payment() {
    cr!("107.4f", "601.2g", "601.2h");
    interp!(
        "automatic-mana-payment",
        "phyrexian-symbols-of-a-cost-one-life-payment"
    );
    for ways in [[LIFE, EITHER], [EITHER, LIFE], [EITHER, EITHER]] {
        // Blood Pet: "Sacrifice this creature: Add {B}." 2 more life first, unless that's all.
        for (life, options, taken) in [
            (20, ["pay 4 life", PET], [false, true]),
            (4, [PET, "pay 4 life"], [true, false]),
        ] {
            for nth in [None, Some(0), Some(1)] {
                let mut t = main_phase(&["Wastes"], 5);
                let pet = t.battlefield(P0, "Blood Pet");
                t.g.players[0].life = life;
                dismember(&mut t, &ways, nth);
                let what = format!("{ways:?}, {life} life, {nth:?}");
                assert_eq!(offered(&t), [options], "{what}");
                let taken = taken[nth.unwrap_or(0)];
                assert_eq!(t.on_battlefield(pet), !taken, "{what}");
                assert_eq!(t.life(P0), life - if taken { 2 } else { 4 }, "{what}");
            }
        }
        // A Treasure goes before the life.
        for nth in [None, Some(1)] {
            let mut t = main_phase(&["Wastes"], 5);
            let token = treasure(&mut t);
            dismember(&mut t, &ways, nth);
            assert_eq!(offered(&t), [[TREASURE, "pay 4 life"]], "{ways:?}");
            assert_eq!(t.on_battlefield(token), nth.is_some());
            assert_eq!(t.life(P0), if nth.is_some() { 16 } else { 18 });
        }
        // Beside the life announced, a Swamp pays by itself.
        let mut t = main_phase(&["Wastes", "Swamp", "Blood Pet"], 5);
        dismember(&mut t, &ways, None);
        let asked = usize::from(!ways.contains(&LIFE));
        assert_eq!(offered(&t).len(), asked, "{ways:?}");
        assert_eq!(t.life(P0), 18, "{ways:?}");
    }
}

/// Where the order of the payments of life matters too: first how the symbols are paid, and then
/// which payment of life comes first. Ashiok, Wicked Manipulator: "If you would pay life while your
/// library has at least that many cards in it, exile that many cards from the top of your library
/// instead." Terror of the Peaks: "Spells your opponents cast that target this creature cost an
/// additional 3 life to cast."
#[test]
fn how_symbols_are_paid_is_chosen_before_the_order_of_the_life() {
    cr!("107.4f", "119.4", "601.2g", "601.2h");
    interp!(
        "automatic-mana-payment",
        "life-payments-of-a-cost-in-the-order-chosen"
    );
    // (The payment chosen, which life first, what's left: life, cards, the Pet.)
    for (nth, first, expected) in [
        // 4 life and 3 life from six cards: the one paid first exiles cards.
        (0, 0, (16, 3, true)),
        (0, 1, (17, 2, true)),
        // 2 life and 3 life: six cards are enough for both.
        (1, 0, (20, 1, false)),
    ] {
        let mut t = main_phase(&[ASHIOK, "Wastes"], 6);
        let pet = t.battlefield(P0, "Blood Pet");
        let terror = t.battlefield(P1, "Terror of the Peaks");
        let spell = t.hand(P0, "Dismember");
        announce(&mut t, &[EITHER, EITHER]);
        t.answer(P0, DecisionKind::Payment, Answer::Index(nth));
        announce(&mut t, &[first]);
        t.cast(P0, spell).target(terror).go();
        assert_eq!(offered(&t).len(), 1);
        let left = (t.life(P0), t.library_size(P0), t.on_battlefield(pet));
        assert_eq!(left, expected, "{nth}, {first}: {:?}", offered(&t));
    }
}

/// K'rrik, Son of Yawgmoth: "For each {B} in a cost, you may pay 2 life rather than pay that
/// mana." Mana abilities are activated before the cost is paid, so where life pays for a {B} he
/// can't have been sacrificed for the cost's other mana. Phyrexian Altar: "Sacrifice a creature:
/// Add one mana of any color."
#[test]
fn what_lets_life_pay_for_one_symbol_isnt_sacrificed_for_the_mana_of_another() {
    cr!("601.2g", "601.2h", "605.3a");
    interp!("automatic-mana-payment");
    ruling!(
        "K'rrik, Son of Yawgmoth",
        "It changes only how you may pay those costs."
    );
    supported(KRRIK);
    supported("Phyrexian Altar");
    // Tidehollow Sculler ({W}{B}), with a Swamp: the life paid, and whether K'rrik stays.
    for (others, way, expected) in [
        // K'rrik for {W}, and the Swamp's {B}.
        (&["Swamp"][..], EITHER, Some((0, false))),
        (&["Swamp"], MANA, Some((0, false))),
        (&["Swamp"], LIFE, None),
        // Memnite for {W}.
        (&["Swamp", "Memnite"], LIFE, Some((2, true))),
    ] {
        let mut t = main_phase(&["Phyrexian Altar"], 5);
        let krrik = t.battlefield(P0, KRRIK);
        for name in others {
            t.battlefield(P0, name);
        }
        let sculler = t.hand(P0, "Tidehollow Sculler");
        announce(&mut t, &[way]);
        let cast = t.cast(P0, sculler).try_go().is_ok();
        let what = format!("{others:?}, {way}");
        assert_eq!(cast, expected.is_some(), "{what}");
        let (life, stays) = expected.unwrap_or((0, true));
        assert_eq!(t.on_battlefield(krrik), stays, "{what}");
        assert_eq!(t.life(P0), 20 - life, "{what}");
    }
    // Black Knight ({B}{B}): he can't be sacrificed for one {B} if life pays for the other.
    for ways in [[LIFE, EITHER], [EITHER, EITHER]] {
        let mut t = main_phase(&["Phyrexian Altar"], 5);
        let krrik = t.battlefield(P0, KRRIK);
        let knight = t.hand(P0, "Black Knight");
        announce(&mut t, &ways);
        t.cast(P0, knight).go();
        assert!(t.on_battlefield(krrik), "{ways:?}");
        assert_eq!(t.life(P0), 16, "{ways:?}");
        assert_eq!(offered(&t).len(), 0, "{ways:?}");
    }
}
