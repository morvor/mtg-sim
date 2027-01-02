//! Cards made up for a scenario, the mana a player could have and mana paid by hand.

use super::*;

fn made(text: &str) -> Vec<Op> {
    let card = Custom {
        name: "test card".into(),
        types: String::new(),
        cost: String::new(),
        text: text.into(),
        size: None,
    };
    vec![
        Op::Define(card),
        Op::Place(Placement {
            seat: A,
            zone: Battlefield,
            card: "test card".into(),
            tapped: false,
            label: None,
        }),
    ]
}

/// A card made up with an ability is a card with that ability.
#[test]
fn a_card_made_up() {
    let ops = |n: i32| {
        let mut ops = made("{0}: This permanent deals 2 damage to any target.");
        let ability = "{0}: This permanent deals 2 damage to any target.".into();
        ops.push(main_phase(
            A,
            Act::Activate {
                source: None,
                ability,
                mana: false,
                targets: vec![Target::Player(B)],
                when: None,
            },
        ));
        ops.extend([end_of_main(), life(B, n)]);
        ops
    };
    clean(&played(true, &[], ops(18)));
    fails(&played(true, &[], ops(20)), "18");
}

/// What our engine can't read on a made-up card stops the scenario.
#[test]
fn a_card_made_up_with_words_nobody_reads() {
    let mut ops = made("{0}: Do something no card has ever done.");
    ops.extend([end_of_main(), life(B, 20)]);
    let s = Scenario {
        name: "test".into(),
        seats: ["Ann", "Bob"]
            .map(|n| SeatSetup {
                name: n.into(),
                life: 20,
                library: vec![],
            })
            .into(),
        library: Filler {
            card: "Mountain".into(),
            count: 20,
        },
        shuffle: false,
        strict: true,
        table: Table::default(),
        ops,
    };
    assert!(play(&s, Default::default()).is_err());
}

fn to_have(options: &[&str], size: Option<u32>) -> Op {
    Op::Check(Check::ManaToHave {
        seat: A,
        options: options.iter().map(|o| o.to_string()).collect(),
        size,
    })
}

/// Each way to have as much mana as possible, in any order.
#[test]
fn mana_to_have() {
    let lands = &[
        (A, Battlefield, "Mountain", 1),
        (A, Battlefield, "Karplusan Forest", 1),
    ];
    let of =
        |options: &[&str], size| played(true, lands, vec![end_of_main(), to_have(options, size)]);
    clean(&of(&["{R}{R}", "{G}{R}", "{C}{R}"], Some(3)));
    clean(&of(&["{R}{G}"], None));
    // (One that isn't there, and one not listed.)
    assert!(!of(&["{G}{G}"], None).failures.is_empty());
    assert!(!of(&["{R}{R}", "{R}{G}"], Some(2)).failures.is_empty());
}

/// What a mana ability costs is paid with mana of other ones, each way there is.
#[test]
fn mana_to_have_for_mana() {
    // {1}, {T}: Add {G}{W}.
    let lands = &[
        (A, Battlefield, "Sungrass Prairie", 1),
        (A, Battlefield, "Mountain", 1),
        (A, Battlefield, "Island", 1),
    ];
    let of =
        |options: &[&str], size| played(true, lands, vec![end_of_main(), to_have(options, size)]);
    clean(&of(&["{R}{G}{W}", "{U}{G}{W}", "{R}{U}"], Some(3)));
    assert!(!of(&["{R}{U}{G}{W}"], None).failures.is_empty());
}

/// Mana named as it is paid is mana of the pool, and of that type.
#[test]
fn mana_paid_by_hand() {
    let cards = &[
        (A, Battlefield, "Mountain", 1),
        (A, Battlefield, "Island", 2),
        (A, Hand, "Goblin Piker", 1),
    ];
    let ops = |second: &str, blue: u32| {
        let mut ops = vec![Op::ByHand { seat: A }];
        ops.push(tap_for_mana("{T}: Add {R}"));
        ops.extend((0..2).map(|_| tap_for_mana("{T}: Add {U}")));
        ops.extend([
            cast(A, "Goblin Piker", vec![]),
            choice(pick("Red")),
            choice(pick(second)),
            wait(),
            mana(A, 'U', blue),
            end_of_main(),
            permanents(A, "Goblin Piker", 1),
        ]);
        ops
    };
    clean(&played(true, cards, ops("Blue", 1)));
    fails(&played(true, cards, ops("Blue", 2)), "1");
    let o = played(true, cards, ops("Green", 1));
    assert!(!o.failures.is_empty() || !o.loose.is_empty());
}

/// A player who has left the game gets no more of the play that waits for the stack.
#[test]
fn who_leaves_has_no_priority() {
    let cards = &[
        (A, Battlefield, "Mountain", 2),
        (A, Hand, "Lightning Bolt", 1),
        (A, Hand, "Shock", 1),
    ];
    let table = Table::default();
    let low = Op::Life { seat: B, life: 3 };
    let ops = vec![
        low,
        bolt(),
        wait(),
        cast(A, "Shock", vec![Target::Player(2)]),
        end_of_main(),
        life(2, 18),
    ];
    clean(&played_at(table, &["Ann", "Bob", "Cid"], true, cards, ops));
}

/// Who pays by hand says first what they pay with mana: the rest is for the creatures to
/// convoke, though there is mana for all of it.
#[test]
fn convoke_paid_by_hand() {
    let cards = &[
        (A, Battlefield, "Swamp", 3),
        (A, Battlefield, "Grizzly Bears", 1),
        (A, Hand, "Markov Baron", 1),
    ];
    let paid = |black: u32, second: &str| {
        let mut ops = vec![Op::ByHand { seat: A }];
        ops.extend((0..3).map(|_| tap_for_mana("{T}: Add {B}")));
        ops.extend([
            cast(A, "Markov Baron", vec![]),
            choice(pick("Black")),
            choice(pick(second)),
            target(pick("Grizzly Bears")),
            wait(),
            mana(A, 'B', black),
            end_of_main(),
            permanents(A, "Markov Baron", 1),
        ]);
        ops
    };
    clean(&played(true, cards, paid(1, "Black")));
    fails(&played(true, cards, paid(0, "Black")), "1");
    // Nothing is paid with the mana of another type they name.
    fails(&played(true, cards, paid(1, "Green")), "P0 never paid with");
}

/// The game doesn't ask which mana of the pool pays for what any of it could: if it's another
/// than they named, that stays open.
#[test]
fn generic_mana_paid_by_hand() {
    let cards = &[
        (A, Battlefield, "Mountain", 1),
        (A, Battlefield, "Forest", 1),
        (A, Hand, "Sol Ring", 1),
    ];
    let paid = |with: &str| {
        let ops = vec![
            Op::ByHand { seat: A },
            tap_for_mana("{T}: Add {R}"),
            tap_for_mana("{T}: Add {G}"),
            cast(A, "Sol Ring", vec![]),
            choice(pick(with)),
            end_of_main(),
            permanents(A, "Sol Ring", 1),
        ];
        played(true, cards, ops)
    };
    let (red, green) = (paid("Red"), paid("Green"));
    for o in [&red, &green] {
        assert_eq!(o.failures, Vec::<String>::new());
    }
    assert_eq!(red.loose.len() + green.loose.len(), 1);
    fails(&paid("Blue"), "P0 never paid with");
}

/// One answer names all the cards to put on the bottom; the next one is another question's.
#[test]
fn cards_put_on_the_bottom_at_once() {
    let cards = &[
        (A, Battlefield, "Island", 1),
        (A, Battlefield, "Mountain", 3),
        (B, Battlefield, "Island", 1),
        (B, Battlefield, "Forest", 1),
        (A, Hand, "Stone Rain", 1),
        (A, Hand, "Preordain", 1),
        (A, Library, "Forest", 2),
    ];
    let ops = |n: u32| {
        vec![
            cast(A, "Preordain", vec![]),
            target(pick("Forest")),
            wait(),
            cast(A, "Stone Rain", vec![]),
            target(pick("Forest")),
            end_of_main(),
            permanents(B, "Forest", n),
        ]
    };
    clean(&played(true, cards, ops(0)));
    fails(&played(true, cards, ops(1)), "0");
}
