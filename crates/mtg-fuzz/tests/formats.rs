//! The game target's two input formats: the first (every committed seed before item
//! coverage-fuzz-2) reads as it always did; the second ([`mtg_fuzz::game::V2`]) picks the
//! variant, rare-mechanics decks and starting boards from its header.

use mtg_engine::game::Variant;
use mtg_fuzz::decks;
use mtg_fuzz::game::{parse, Property, BOARD_SIZES, V2};

fn seed(name: &str) -> Vec<u8> {
    std::fs::read(format!("{}/seeds/game/{name}", env!("CARGO_MANIFEST_DIR"))).unwrap()
}

#[test]
fn first_format_inputs_read_as_before() {
    for name in [
        "start-0",
        "start-1",
        "start-2",
        "start-3",
        "crash-x-overflow",
    ] {
        let data = seed(name);
        assert_ne!(data[0], V2, "{name}");
        let g = parse(&data);
        let players = if data[0] % 8 == 7 { 3 } else { 2 };
        assert_eq!(g.setup.players(), players, "{name}");
        assert_eq!(g.setup.config.variant, Variant::Standard, "{name}");
        assert!(g.setup.commanders.is_empty() && g.setup.boards.is_empty());
        // 12 basics and three copies of each card picked.
        for d in &g.setup.decks {
            assert!(d.len() >= 12 && (d.len() - 12) % 3 == 0, "{name}");
        }
    }
}

#[test]
fn second_format_headers_pick_variant_players_decks_and_boards() {
    let rare: std::collections::HashSet<&str> =
        decks::rare_pool().iter().map(|(n, _)| n.as_str()).collect();
    assert!(rare.len() > 100, "{} rare cards", rare.len());
    // (header, variant byte, players, variant, brawl, rare, board max, property)
    let cases: &[(u8, u8, usize, Variant, bool, bool, usize, Property)] = &[
        (
            0xA3,
            0x00,
            2,
            Variant::Standard,
            false,
            true,
            6,
            Property::Rollback,
        ),
        (
            0x40,
            0x05,
            4,
            Variant::FreeForAll,
            false,
            false,
            3,
            Property::Determinism,
        ),
        (
            0x01,
            0x01,
            3,
            Variant::FreeForAll,
            false,
            false,
            0,
            Property::Snapshot(0),
        ),
        (
            0xE2,
            0x06,
            3,
            Variant::Commander,
            false,
            true,
            10,
            Property::SeatSymmetry,
        ),
        (
            0x4D,
            0x0B,
            4,
            Variant::Commander,
            true,
            false,
            3,
            Property::Snapshot(24),
        ),
    ];
    for (k, &(h, v, players, ref variant, brawl, is_rare, board_max, property)) in
        cases.iter().enumerate()
    {
        let mut data = vec![V2, h, v];
        data.extend((0..400u32).map(|i| (i.wrapping_mul(97) + k as u32 * 31) as u8));
        let g = parse(&data);
        let s = &g.setup;
        assert_eq!(g.property, property, "case {k}");
        assert_eq!(BOARD_SIZES[(h >> 6) as usize], board_max);
        assert_eq!(s.players(), players, "case {k}");
        assert_eq!(&s.config.variant, variant, "case {k}");
        assert_eq!(s.config.brawl, brawl, "case {k}");
        assert_eq!(s.boards.len(), players);
        for b in &s.boards {
            assert!(b.len() <= board_max, "case {k}");
        }
        let commander = *variant == Variant::Commander;
        for (i, d) in s.decks.iter().enumerate() {
            let names: Vec<&str> = d.iter().map(|c| c.name.as_str()).collect();
            if commander {
                let c = &s.commanders[i];
                assert_eq!(c.len(), 1, "case {k}");
                assert!(
                    names.contains(&c[0].as_str()),
                    "case {k}: {c:?} not in the deck"
                );
                assert!(decks::commander_pool(brawl).iter().any(|(n, _)| *n == c[0]));
            } else {
                assert!(s.commanders.iter().all(|c| c.is_empty()));
            }
            if is_rare {
                // Every card after the basic lands (and the commander) is a rare one.
                let skip = 12 + usize::from(commander);
                assert!(
                    names[skip..].iter().all(|n| rare.contains(n)),
                    "case {k}: {names:?}"
                );
            }
        }
    }
    assert!(cases.iter().any(|c| c.6 > 0));
}

/// A board's cards are permanents within its deck's colors, and they are on the
/// battlefield, untapped and under their owner's control, when the game is built.
#[test]
fn starting_boards_are_on_the_battlefield_before_the_first_turn() {
    use mtg_engine::properties::{build, Recording};
    let data = seed("v2-commander3-rare-board");
    let g = parse(&data);
    let total: usize = g.setup.boards.iter().map(|b| b.len()).sum();
    assert!(total > 0, "the seed has a starting board");
    for def in g.setup.boards.iter().flatten() {
        use mtg_engine::types::CardType::*;
        let t = &def.front().chars.card_types;
        assert!(
            [Artifact, Battle, Creature, Enchantment, Land, Planeswalker]
                .iter()
                .any(|c| t.contains(*c)),
            "{} is no permanent card",
            def.name
        );
    }
    let run = build(&g.setup, 0, Recording::default());
    assert_eq!(run.game.battlefield.len(), total);
    for (i, b) in g.setup.boards.iter().enumerate() {
        let mut want: Vec<&str> = b.iter().map(|c| c.name.as_str()).collect();
        let mut have: Vec<&str> = run
            .game
            .battlefield
            .iter()
            .map(|id| run.game.obj(*id))
            .filter(|o| o.owner.0 as usize == i && o.controller.0 as usize == i)
            .map(|o| o.card.as_ref().map_or("", |c| c.name.as_str()))
            .collect();
        want.sort();
        have.sort();
        assert_eq!(want, have, "player {i}");
    }
    // Commanders designated in each deck.
    for (i, c) in g.setup.commanders.iter().enumerate() {
        assert_eq!(
            run.game.players[i]
                .commander_names
                .iter()
                .map(|n| n.as_str())
                .collect::<Vec<_>>(),
            c.iter().map(|n| n.as_str()).collect::<Vec<_>>()
        );
    }
}
