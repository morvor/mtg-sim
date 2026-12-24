//! Seat symmetry: games that seat the same decks differently are identical up to
//! renaming players and objects (see `mtg_engine::properties::seat_symmetry`).

use super::common::*;
use mtg_engine::properties::*;
use mtg_engine::*;

/// Every rotation of the seats of game `i` of the fixed set, but one for four players (to
/// stay fast).
fn check(i: usize) {
    let s = &fixed_set()[i];
    let n = s.players();
    let rotations: Vec<usize> = if n == 4 { vec![2] } else { (1..n).collect() };
    for r in rotations {
        seat_symmetry(s, r).unwrap_or_else(|e| panic!("seed {}: {e}", s.seed));
    }
}

#[test]
fn swapping_the_seats_of_two_players_changes_nothing() {
    // Simultaneous choices and actions in APNAP order (CR 101.4), simultaneous timestamps
    // in APNAP order (CR 613.7m), turn order from the starting player (CR 103.1).
    cr!("101.4", "613.7m", "103.1");
    check(0);
    check(1);
}

#[test]
fn rotating_the_seats_of_three_players_changes_nothing() {
    cr!("101.4", "613.7m", "103.1");
    check(2);
}

#[test]
fn rotating_the_seats_of_four_players_changes_nothing() {
    cr!("101.4", "613.7m", "103.1");
    check(3);
}

#[test]
fn per_player_randomness_follows_the_deck_not_the_seat() {
    // A harness option, not a rule: with per-player streams, each deck is shuffled alike wherever it sits.
    let s = setup(vec![red_green(), white_blue()], 9);
    let mut a = build(&s, 0, Default::default());
    let mut b = build(&s, 1, Default::default());
    a.step();
    b.step();
    let names = |g: &Game, p: PlayerId| -> Vec<String> {
        g.player(p)
            .library
            .iter()
            .chain(&g.player(p).hand)
            .map(|o| g.obj(*o).chars.name.to_string())
            .collect()
    };
    assert_eq!(names(&a.game, PlayerId(0)), names(&b.game, PlayerId(1)));
    assert_eq!(names(&a.game, PlayerId(1)), names(&b.game, PlayerId(0)));
}

#[test]
fn the_comparison_notices_different_games() {
    // Not a vacuous check: the same decks with another seed are a different game.
    let s = setup(vec![red_green(), white_blue()], 5);
    let mut other = s.clone();
    other.seed = 6;
    let mut a = build(
        &s,
        0,
        Recording {
            states: true,
            ..Default::default()
        },
    );
    let mut b = build(
        &other,
        1,
        Recording {
            states: true,
            ..Default::default()
        },
    );
    a.finish();
    b.finish();
    assert!(compare("different seeds", &a.lines(), &b.lines()).is_err());
}

#[test]
fn a_subgame_is_seat_symmetric() {
    // CR 730.2: who goes first in a subgame is determined at random (a randomly selected
    // player chooses); found by this property, the engine drew among the players in seat
    // order.
    cr!("730.2", "101.4");
    let shahrazad = || deck("16 Plains, 4 Shahrazad, 10 Savannah Lions, 10 Serra Angel");
    let mut s = setup(vec![shahrazad(), shahrazad(), shahrazad()], 21);
    s.max_actions = 3000;
    let rec = Recording {
        states: true,
        ..Default::default()
    };
    // Subgames nest: play on a thread with room for them.
    let subgames = std::thread::Builder::new()
        .stack_size(256 << 20)
        .spawn(move || {
            let mut subgames = 0;
            for r in [2] {
                let mut a = build(&s, 0, rec);
                a.finish();
                let mut b = build(&s, r, rec);
                b.finish();
                subgames += a.game.subgames.played;
                compare("subgames", &a.lines(), &b.lines()).unwrap();
            }
            subgames
        })
        .unwrap()
        .join()
        .unwrap();
    assert!(subgames > 0, "a subgame was played");
}

#[test]
fn triggers_of_several_players_go_on_the_stack_in_apnap_order_whatever_the_seats() {
    // "Whenever another creature enters, you gain 1 life": a creature entering triggers
    // the Soul Wardens of every player at once, and the stack holds them in APNAP order
    // (CR 603.3b), not in seat order.
    cr!("603.3b", "101.4");
    let warden = || deck("17 Plains, 8 Soul Warden, 8 Savannah Lions, 7 Serra Angel");
    let s = setup(vec![warden(), warden(), warden()], 7);
    for r in [1, 2] {
        seat_symmetry(&s, r).unwrap_or_else(|e| panic!("seed {}: {e}", s.seed));
    }
}

/// A deck with an Attraction deck (five Attractions) and a scheme deck (two schemes).
fn with_supplementary_decks() -> Vec<std::sync::Arc<CardDef>> {
    deck(
        "16 Plains, 8 Seasoned Buttoneer, 8 Savannah Lions, 8 Serra Angel, \
         1 Balloon Stand, 1 Bumper Cars, 1 Centrifuge, 1 Concession Stand, \
         1 Costume Shop, 1 Nature Demands an Offering, 1 Every Dream a Nightmare",
    )
}

#[test]
fn supplementary_decks_are_shuffled_and_renumbered_whatever_the_seats() {
    // CR 103.3a: "each supplementary deck’s owner shuffles it so the cards are in a random
    // order"; CR 718.2: "Each Attraction deck is shuffled before the game begins"; while
    // the game starts, the players act in APNAP order with the starting player as the
    // active player (CR 101.4, 101.4e). The shuffled cards become new objects
    // (`zones::renumber_shuffled_deck`, register `deck-order-ids-before-shuffle`). Found by
    // this property (game 175 of `--properties --seed 1`, 4 players): the Attraction and
    // scheme decks were shuffled with the game's randomness and renumbered in seat order, so
    // the face-down cards in the command zone had other owners in the rotated game.
    cr!("103.3a", "718.2", "101.4e");
    interp!("seeded-randomness");
    let s = setup(
        vec![
            with_supplementary_decks(),
            with_supplementary_decks(),
            with_supplementary_decks(),
        ],
        5,
    );
    for r in [1, 2] {
        seat_symmetry(&s, r).unwrap_or_else(|e| panic!("seed {}: {e}", s.seed));
    }
}

#[test]
fn a_players_supplementary_decks_are_shuffled_with_their_own_randomness() {
    // A harness option, not a rule, as for libraries (above): with per-player streams, a
    // player's Attraction and scheme decks are shuffled with that player's randomness, so
    // their order doesn't depend on the other players' decks. (Shuffled with the game's
    // randomness in APNAP order, the decks would still be seat symmetric, but the second
    // player's order would depend on whether the first player had decks to shuffle.)
    interp!("seeded-randomness");
    let plain = || deck("16 Plains, 8 Savannah Lions, 8 Serra Angel, 8 Seasoned Buttoneer");
    let order = |first: Vec<std::sync::Arc<CardDef>>| -> Vec<String> {
        let s = setup(vec![first, with_supplementary_decks()], 5);
        let mut run = build(&s, 0, Default::default());
        run.game.pregame();
        let g = &run.game;
        g.command
            .iter()
            .filter(|o| g.obj(**o).owner == PlayerId(1))
            .map(|o| g.obj(*o).card.as_ref().unwrap().name.to_string())
            .collect()
    };
    let alone = order(plain());
    assert_eq!(alone.len(), 7);
    assert_eq!(order(with_supplementary_decks()), alone);
    // Not vacuous: the decks were shuffled.
    assert_ne!(
        alone,
        [
            "Balloon Stand",
            "Bumper Cars",
            "Centrifuge",
            "Concession Stand",
            "Costume Shop",
            "Nature Demands an Offering",
            "Every Dream a Nightmare",
        ]
    );
}

#[test]
fn a_random_order_on_the_bottom_of_a_library_uses_that_players_own_randomness() {
    // A harness option, not a rule, as for the shuffles above: with per-player streams, the
    // order doesn't depend on the game's randomness (which the other players use too).
    interp!("seeded-randomness");
    use mtg_engine::testing::*;
    // Cards that leave the cards in the library as they're looked at or revealed
    // (`dig_steps::rearrange`, `library::place_rest`, Niv-Mizzet Reborn's own procedure) and that
    // exile them first (discover, cascade), so that they're put into the library (`zones.rs`).
    let bottom = |spell: &str, lands: &[(&str, usize)], seed: u64, key: u64| -> Vec<String> {
        let mut t = TestGame::with_config(
            2,
            game::GameConfig {
                seed,
                player_rng_keys: Some(vec![key, 12]),
                ..Default::default()
            },
        );
        for (land, n) in lands {
            t.lands(P0, land, *n);
        }
        t.library_top(P0, "Grizzly Bears");
        for c in ["Forest", "Island", "Swamp", "Plains", "Mountain", "Wastes"] {
            t.library_top(P0, c);
        }
        let s = t.hand(P0, spell);
        t.cast(P0, s).go();
        t.resolve_all();
        let lib = &t.g.player(P0).library;
        lib.iter()
            .take(5)
            .map(|c| t.g.obj(*c).chars.name.to_string())
            .collect()
    };
    let each = ["Plains", "Island", "Swamp", "Mountain", "Forest"].map(|l| (l, 1));
    for (spell, lands) in [
        ("Once Upon a Time", &[("Forest", 2)][..]),
        ("Commune with Spirits", &[("Forest", 1)]),
        ("Yuna's Whistle", &[("Forest", 3)]),
        ("Niv-Mizzet Reborn", &each),
        ("Bloodbraid Elf", &[("Taiga", 4)]),
        ("Geological Appraiser", &[("Mountain", 4)]),
    ] {
        let first = bottom(spell, lands, 1, 11);
        for seed in 2..5 {
            assert_eq!(bottom(spell, lands, seed, 11), first, "{spell}");
        }
        // The order is random.
        let orders = (20..26).map(|key| bottom(spell, lands, 1, key));
        let orders: std::collections::BTreeSet<_> = orders.collect();
        assert!(orders.len() > 1, "{spell}: {orders:?}");
    }
}

#[test]
fn cards_from_a_single_graveyard_are_completed_whatever_the_seats() {
    // Jötun Grunt's cumulative upkeep (CR 702.24a), "Put two cards from a single graveyard
    // on the bottom of their owner's library": the property agent, which doesn't know the
    // relationship, chooses cards from two graveyards. Found by this property (game 1 of
    // `--properties --property seat --seed 10`): the group taken instead was the first
    // among the candidates in seat order; now the player completes the group from what
    // can go with the cards they chose (register `together-choice-completed-by-the-player`).
    cr!("702.24a");
    interp!("together-choice-completed-by-the-player");
    let grunts = || {
        deck(
            "9 Plains, 8 Mountain, 8 Jötun Grunt, 5 Lightning Bolt, 5 Shock, \
             5 Savannah Lions",
        )
    };
    // Seeds 2 to 10 broke the property before (9 of the first 16).
    let s = setup(vec![grunts(), grunts()], 2);
    seat_symmetry(&s, 1).unwrap_or_else(|e| panic!("seed {}: {e}", s.seed));
}

/// A Commander game set up with `GameSetup::config`, `commanders` and `boards` (as the
/// fuzzer's second input format does): the commanders enter the command zone with
/// timestamps in APNAP order (CR 103.2c, 613.7m) and The Prismatic Piper's pregame color
/// choices are made in APNAP order from the starting player (CR 101.4e), so every rotation
/// of the seats is the same game. Each of the two failed it (item coverage-fuzz-2).
#[test]
fn rotating_the_seats_of_a_commander_game_with_starting_boards_changes_nothing() {
    cr!("101.4e", "613.7m", "103.2c");
    let led_by = |commander: &str, rest: Vec<std::sync::Arc<CardDef>>| {
        std::iter::once(card(commander))
            .chain(rest)
            .collect::<Vec<_>>()
    };
    let mut s = setup(
        vec![
            led_by("The Prismatic Piper", red_green()),
            led_by("The Prismatic Piper", white_blue()),
            led_by("Isamaru, Hound of Konda", white_blue()),
        ],
        7,
    );
    s.config = GameConfig::commander_game();
    s.commanders = vec![
        vec!["The Prismatic Piper".into()],
        vec!["The Prismatic Piper".into()],
        vec!["Isamaru, Hound of Konda".into()],
    ];
    s.boards = vec![
        deck("Grizzly Bears, Llanowar Elves"),
        vec![],
        deck("Savannah Lions"),
    ];
    // Not vacuous: the commanders start in the command zone, the Pipers with a color, and
    // the boards on the battlefield.
    let mut run = build(&s, 1, Recording::default());
    run.step();
    let g = &run.game;
    assert_eq!(g.command.len(), 3);
    assert!(g.command.iter().all(|c| g.obj(*c).is_commander));
    let pipers: Vec<ObjectId> = g
        .command
        .iter()
        .copied()
        .filter(|c| g.obj(*c).chars.name == "The Prismatic Piper")
        .collect();
    assert_eq!(pipers.len(), 2);
    assert!(pipers.iter().all(|c| g.obj(*c).choices.color.is_some()));
    assert_eq!(g.battlefield.len(), 3);
    for r in [1, 2] {
        seat_symmetry(&s, r).unwrap_or_else(|e| panic!("rotation {r}: {e}"));
    }
}
