//! Engine benchmarks (docs/BENCHMARKS.md): a whole game between random agents,
//! characteristic computation on a large board, the mana payment solver, and combat
//! damage on a large board. Every card is a verified one (`docs/verified-cards.tsv`).
//!
//! ```sh
//! cargo bench -p mtg-engine --bench engine                 # all of them
//! cargo bench -p mtg-engine --bench engine -- recompute    # one group
//! ```

use criterion::{criterion_group, criterion_main, BatchSize, Criterion};
use mtg_engine::ability::Cost;
use mtg_engine::agents::RandomAgent;
use mtg_engine::decision::Agent;
use mtg_engine::eval::Ctx;
use mtg_engine::mana::ManaCost;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::*;
use std::hint::black_box;
use std::sync::Arc;

fn deck(cards: &[(&str, usize)]) -> Vec<Arc<CardDef>> {
    let db = CardDb::global();
    cards
        .iter()
        .flat_map(|(name, n)| {
            let c = db.get(name).unwrap_or_else(|| panic!("no card {name}"));
            std::iter::repeat_n(c, *n)
        })
        .collect()
}

/// Two fixed 40-card decks: red burn and creatures, green creatures and pump.
fn decks() -> Vec<Vec<Arc<CardDef>>> {
    vec![
        deck(&[
            ("Mountain", 17),
            ("Lightning Bolt", 4),
            ("Shock", 4),
            ("Volcanic Hammer", 3),
            ("Raging Goblin", 4),
            ("Hill Giant", 4),
            ("Dragon Hatchling", 2),
            ("Shivan Dragon", 2),
        ]),
        deck(&[
            ("Forest", 17),
            ("Llanowar Elves", 4),
            ("Grizzly Bears", 4),
            ("Giant Growth", 4),
            ("Rampant Growth", 3),
            ("Craw Wurm", 3),
            ("Colossal Dreadmaw", 3),
            ("Overrun", 2),
        ]),
    ]
}

/// A whole two-player game between random agents, fixed seed.
fn full_game(c: &mut Criterion) {
    let decks = decks();
    let mut g = c.benchmark_group("game");
    g.sample_size(20);
    g.bench_function("random_game_seed_7", |b| {
        b.iter(|| {
            let agents: Vec<Box<dyn Agent>> =
                vec![Box::new(RandomAgent::new(1)), Box::new(RandomAgent::new(2))];
            let mut game = Game::new(
                GameConfig {
                    seed: 7,
                    max_turns: 40,
                    ..Default::default()
                },
                decks.clone(),
                agents,
            );
            black_box(game.run())
        })
    });
    g.finish();
}

/// 43 permanents under layered static effects: anthems (layer 7c), ability grants
/// (layer 6), type and color changes (layers 4 and 5: Mycosynth Lattice, Blood Moon,
/// Conspiracy, Painter's Servant), a power-setting effect with dependencies (Humility,
/// layers 6 and 7b), lords and counters.
fn big_board() -> TestGame {
    let mut t = TestGame::new(2);
    for (p, cards) in [
        (
            P0,
            &[
                "Glorious Anthem",
                "Honor of the Pure",
                "Crusade",
                "Akroma's Memorial",
                "Goblin King",
                "Elvish Archdruid",
                "Archetype of Courage",
                "Mycosynth Lattice",
                "Painter's Servant",
                "Conspiracy",
                "Rancor",
            ][..],
        ),
        (
            P1,
            &[
                "Bad Moon",
                "Blood Moon",
                "Humility",
                "Concordant Crossroads",
                "Darksteel Forge",
                "Kormus Bell",
            ][..],
        ),
    ] {
        for name in cards {
            t.battlefield(p, name);
        }
    }
    for p in [P0, P1] {
        for name in [
            "Grizzly Bears",
            "Llanowar Elves",
            "Savannah Lions",
            "Serra Angel",
            "Raging Goblin",
            "Tarmogoyf",
            "Signal Pest",
            "Steel Leaf Champion",
        ] {
            t.battlefield(p, name);
        }
        t.lands(p, "Forest", 3);
        t.lands(p, "Savannah", 2);
    }
    t.g.recompute();
    t
}

fn recompute(c: &mut Criterion) {
    let mut t = big_board();
    let n = t.g.battlefield.len();
    let mut g = c.benchmark_group("recompute");
    g.bench_function(format!("layered_board_{n}_permanents"), |b| {
        b.iter(|| {
            t.g.dirty = true;
            t.g.recompute();
            black_box(t.g.battlefield.len())
        })
    });
    let mut t = airships(64);
    g.bench_function("64_phoenix_fleet_airships", |b| {
        b.iter(|| {
            t.g.dirty = true;
            t.g.recompute();
            black_box(t.g.battlefield.len())
        })
    });
    g.finish();
}

/// `n` copies of a permanent whose type depends on how many of them there are (Phoenix Fleet
/// Airship: "As long as you control eight or more permanents named Phoenix Fleet Airship, this
/// Vehicle is an artifact creature."): as many effects in layer 4, none of which depends on
/// another (CR 613.8a).
fn airships(n: usize) -> TestGame {
    let mut t = TestGame::new(2);
    for _ in 0..n {
        t.battlefield(P0, "Phoenix Fleet Airship");
    }
    t.g.recompute();
    t
}

/// 24 mana sources of every kind (basics, duals, painlands, five-color lands, mana
/// creatures, a land that taps for more than one) paying a cost with hybrid, generic
/// and colored parts.
fn mana_board() -> TestGame {
    let mut t = TestGame::new(2);
    for (name, n) in [
        ("Plains", 2),
        ("Island", 2),
        ("Forest", 2),
        ("Mountain", 2),
        ("Tundra", 2),
        ("Savannah", 2),
        ("Taiga", 2),
        ("Llanowar Wastes", 2),
        ("City of Brass", 2),
        ("Ancient Tomb", 1),
    ] {
        t.lands(P0, name, n);
    }
    for name in [
        "Llanowar Elves",
        "Elvish Mystic",
        "Fyndhorn Elves",
        "Birds of Paradise",
        "Elvish Archdruid",
    ] {
        t.battlefield(P0, name);
    }
    t.g.recompute();
    t
}

fn mana(c: &mut Criterion) {
    let t = mana_board();
    let cost = Cost::mana(ManaCost::parse("{4}{W/U}{W/U}{R/G}{G}{G}{W}").expect("cost"));
    let ctx = Ctx::new(None, P0);
    let mut g = c.benchmark_group("mana");
    g.bench_function("can_pay_hybrid_cost_24_sources", |b| {
        b.iter(|| black_box(t.g.can_pay_cost(P0, &cost, None, &ctx)))
    });
    let unpayable = Cost::mana(ManaCost::parse("{10}{U}{U}{U}{B}{B}").expect("cost"));
    g.bench_function("can_pay_unpayable_cost_24_sources", |b| {
        b.iter(|| black_box(t.g.can_pay_cost(P0, &unpayable, None, &ctx)))
    });
    g.bench_function("pay_hybrid_cost_24_sources", |b| {
        b.iter_batched(
            || t.g.clone(),
            |mut game| {
                let paid = game.pay_cost(P0, &cost, None, &ctx);
                assert!(paid);
                game
            },
            BatchSize::LargeInput,
        )
    });
    g.finish();
}

/// 10 attackers against 16 blockers: first strike (Archetype of Courage gives it to
/// every attacker), trample (Colossal Dreadmaw), deathtouch (Typhoid Rats on both
/// sides), three unblocked flyers, and seven attackers blocked by two or three creatures
/// each (so each assigns its damage among its blockers). The game is cloned in the
/// declare blockers step and each iteration runs both combat damage steps with their
/// state-based actions and triggers.
fn combat_board() -> TestGame {
    let mut t = TestGame::new(2);
    let attackers: Vec<ObjectId> = [
        "Craw Wurm",
        "Colossal Dreadmaw",
        "Hill Giant",
        "Typhoid Rats",
        "Savannah Lions",
        "Watchwolf",
        "Grizzly Bears",
        "Serra Angel",
        "Shivan Dragon",
        "Tempest Djinn",
    ]
    .iter()
    .map(|n| t.battlefield(P0, n))
    .collect();
    t.battlefield(P0, "Archetype of Courage");
    let blockers: Vec<ObjectId> = (0..16)
        .map(|i| {
            t.battlefield(
                P1,
                [
                    "Grizzly Bears",
                    "Typhoid Rats",
                    "Hill Giant",
                    "Llanowar Elves",
                ][i % 4],
            )
        })
        .collect();
    // The ground attackers 0..=6 get three, three, two, two, two, two and two blockers.
    let target = [0, 0, 0, 1, 1, 1, 2, 2, 3, 3, 4, 4, 5, 5, 6, 6];
    let blocks: Vec<(ObjectId, ObjectId)> = blockers
        .iter()
        .zip(target)
        .map(|(b, a)| (*b, attackers[a]))
        .collect();
    let attacks: Vec<(ObjectId, Entity)> =
        attackers.iter().map(|a| (*a, Entity::Player(P1))).collect();
    t.answer(P0, DecisionKind::Attackers, Answer::Attackers(attacks));
    t.answer(P1, DecisionKind::Blockers, Answer::Blockers(blocks));
    t.advance_to(P0, Step::DeclareBlockers);
    t
}

fn combat(c: &mut Criterion) {
    let t = combat_board();
    let combat = t.g.combat.as_ref().expect("in combat");
    assert_eq!(combat.attackers.len(), 10, "the attack was declared");
    assert_eq!(combat.blockers.len(), 16, "the blocks were declared");
    let mut g = c.benchmark_group("combat");
    g.bench_function("damage_10_attackers_16_blockers", |b| {
        b.iter_batched(
            || t.g.clone(),
            |mut game| {
                let ok = game.run_until(1000, |g| g.turn.step == Step::EndOfCombat);
                assert!(ok);
                game
            },
            BatchSize::LargeInput,
        )
    });
    g.finish();
}

/// A main phase with six lands, six creatures a side and a hand of eight cards, five of which
/// can't be cast (three for want of mana, two for want of a target); with `reading`, four
/// permanents whose abilities look at hands and graveyards besides, so that a card that seems
/// impossible to cast is looked at again with the card gone from the hand (CR 601.2a, 601.2c).
fn main_phase(reading: bool) -> TestGame {
    let mut t = TestGame::new(2);
    t.lands(P0, "Forest", 3);
    t.lands(P0, "Swamp", 3);
    t.lands(P1, "Plains", 6);
    for name in [
        "Grizzly Bears",
        "Llanowar Elves",
        "Craw Wurm",
        "Typhoid Rats",
        "Glorious Anthem",
        "Rancor",
    ] {
        t.battlefield(P0, name);
    }
    for name in [
        "Savannah Lions",
        "Serra Angel",
        "Watchwolf",
        "Honor of the Pure",
        "Raging Goblin",
        "Signal Pest",
    ] {
        t.battlefield(P1, name);
    }
    if reading {
        for name in ["Tarmogoyf", "Maro", "Nighthowler", "Wight of Precinct Six"] {
            t.battlefield(P0, name);
        }
    }
    for name in [
        "Colossal Dreadmaw",
        "Giant Growth",
        "Grizzly Bears",
        "Shivan Dragon",
        "Serra Angel",
        "Lightning Bolt",
        "Naturalize",
        "Raise Dead",
    ] {
        t.hand(P0, name);
    }
    for name in ["Forest", "Lightning Bolt", "Rancor"] {
        t.graveyard(P0, name);
    }
    t.graveyard(P1, "Grizzly Bears");
    t.advance_to(P0, Step::PrecombatMain);
    t.g.recompute();
    t
}

/// What a player can do in their main phase, worked out at every priority.
fn legal_actions(c: &mut Criterion) {
    let mut g = c.benchmark_group("legal_actions");
    for (name, reading) in [("main_phase", false), ("main_phase_zones_read", true)] {
        let mut t = main_phase(reading);
        g.bench_function(name, |b| b.iter(|| black_box(t.g.legal_actions(P0)).len()));
    }
    g.finish();
}

/// The board as a Treasure is about to be created ("Strike It Rich") among `makers` Academy
/// Manufactors, each making three tokens of one: 3^makers tokens at once.
fn treasure_about_to_be_made(makers: usize) -> TestGame {
    let mut t = TestGame::new(2);
    for _ in 0..makers {
        t.battlefield(P0, "Academy Manufactor");
    }
    t.lands(P0, "Mountain", 1);
    let s = t.hand(P0, "Strike It Rich");
    t.cast(P0, s).go();
    t
}

/// Many tokens created by one effect.
fn tokens(c: &mut Criterion) {
    let mut g = c.benchmark_group("tokens");
    g.sample_size(10);
    for makers in [4, 5, 6, 7] {
        let t = treasure_about_to_be_made(makers);
        g.bench_function(format!("{}_at_once", 3u32.pow(makers as u32)), |b| {
            b.iter_batched(
                || t.g.clone(),
                |mut game| {
                    game.resolve_top();
                    game.settle();
                    game
                },
                BatchSize::LargeInput,
            )
        });
    }
    g.finish();
}

criterion_group!(
    benches,
    full_game,
    recompute,
    mana,
    combat,
    legal_actions,
    tokens
);
criterion_main!(benches);
