//! CR 730: subgames (and restarting a subgame, CR 728.6).

use crate::r107_planechase::{add_planar_deck, planechase_game};
use mtg_engine::decision::Decision;
use mtg_engine::designations::become_monarch;
use mtg_engine::game::{GameConfig, Variant};
use mtg_engine::object::Zone;
use mtg_engine::planechase;
use mtg_engine::subgame::{self, Subgame};
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::types::*;
use mtg_engine::*;
use rand::SeedableRng;
use rand_chacha::ChaCha8Rng;

/// Leaves `p` owning only `n` cards in their library (the rest cease to exist).
fn shrink_library(t: &mut TestGame, p: PlayerId, n: usize) {
    let lib = t.g.players[p.idx()].library.clone();
    for id in &lib[n..] {
        t.g.objects[id.0 as usize].zone = Zone::Nowhere;
    }
    t.g.players[p.idx()].library.truncate(n);
}

fn names(t: &Game, ids: &[ObjectId]) -> Vec<String> {
    let mut v: Vec<String> = ids
        .iter()
        .map(|i| t.obj(*i).chars.name.to_string())
        .collect();
    v.sort();
    v
}

/// Casts Shahrazad for P0 and lets it resolve.
fn cast_shahrazad(t: &mut TestGame) {
    t.lands(P0, "Plains", 2);
    let s = t.hand(P0, "Shahrazad");
    t.cast(P0, s).go();
    t.resolve_all();
}

/// Starts a subgame from `t` and wraps it in a test harness sharing `t`'s script.
fn start_subgame(t: &mut TestGame) -> (TestGame, Vec<(ObjectId, ObjectId)>) {
    let Subgame { mut game, outside } = subgame::begin(&mut t.g);
    game.logging = true;
    game.start();
    (
        TestGame {
            g: game,
            script: t.script.clone(),
        },
        outside,
    )
}

fn end_subgame(t: &mut TestGame, s: TestGame, outside: Vec<(ObjectId, ObjectId)>) {
    subgame::finish(
        &mut t.g,
        Subgame {
            game: s.g.clone(),
            outside,
        },
    );
}

#[test]
fn shahrazad_plays_a_subgame_and_the_main_game_resumes() {
    cr!("730.1", "730.1a", "730.3", "730.5");
    ruling!(
        "Shahrazad",
        "At the start of the sub-game both players draw their initial hand (usually 7 cards). If one player has fewer cards than required, that player loses."
    );
    ruling!(
        "Shahrazad",
        "At the end of a subgame, each player puts all cards they own that are in the subgame into their library in the main game, then shuffles them."
    );
    let mut t = TestGame::with_config(
        2,
        GameConfig {
            skip_mulligans: true,
            ..Default::default()
        },
    );
    // P1 has five cards in their library: they lose the subgame as it begins.
    shrink_library(&mut t, P1, 5);
    let bear = t.hand(P0, "Grizzly Bears");
    let lib0 = t.library_size(P0);
    cast_shahrazad(&mut t);
    let sub = t.g.subgames.last.as_ref().expect("a subgame was played");
    assert_eq!(sub.result, Some(GameResult::Win(vec![P0])));
    // The subgame ended in its first turn: P1 lost when state-based actions were first
    // checked, during the first upkeep.
    assert_eq!(sub.turn.number, 1);
    assert_eq!(sub.turn.step, Step::Upkeep);
    // The main game resumed where it left off: Shahrazad finished resolving, and the
    // player who didn't win lost half their life, rounded up.
    assert_eq!(t.g.turn.number, 1);
    assert_eq!(t.g.turn.step, Step::PrecombatMain);
    assert!(t.in_graveyard(P0, "Shahrazad"));
    assert_eq!((t.life(P0), t.life(P1)), (20, 10));
    // Every card went back into its owner's library; the main-game hand is untouched.
    assert_eq!(t.library_size(P0), lib0);
    assert_eq!(t.library_size(P1), 5);
    assert_eq!(t.zone(bear), Zone::Hand(P0));
    assert!(t.g.result.is_none());
}

#[test]
fn nothing_of_the_main_game_has_meaning_in_the_subgame() {
    cr!("730.1b", "730.4b");
    ruling!(
        "Shahrazad",
        "Events in a Shahrazad sub-game do not normally trigger abilities in the main game. And continuous effects in the main game do not carry over into the sub-game."
    );
    let mut t = TestGame::with_config(
        2,
        GameConfig {
            skip_mulligans: true,
            ..Default::default()
        },
    );
    shrink_library(&mut t, P1, 5);
    // "Whenever an opponent draws a card, Underworld Dreams deals 1 damage to that player."
    t.battlefield(P1, "Underworld Dreams");
    // "Players can't gain life."
    t.battlefield(P1, "Erebos, God of the Dead");
    become_monarch(&mut t.g, P0);
    t.g.set_day(true);
    t.g.players[0].life = 12;
    t.g.add_counters(Entity::Player(P0), counters::POISON, 3, None);
    cast_shahrazad(&mut t);
    let sub = t.g.subgames.last.as_ref().unwrap();
    // No monarch, no day or night, starting life totals and no counters in the subgame.
    assert_eq!(sub.monarch, None);
    assert_eq!(sub.day, None);
    assert_eq!(sub.player(P0).life, 20);
    assert_eq!(sub.player(P0).poison(), 0);
    assert_eq!(sub.player(P0).hand.len(), 7);
    // P0 drew seven cards in the subgame without Underworld Dreams triggering.
    assert_eq!(t.life(P0), 12);
    assert!(t.g.stack.is_empty() && t.g.pending_triggers.is_empty());
    // The main-game counters are still there.
    assert_eq!(t.g.player(P0).poison(), 3);
    assert_eq!(t.g.monarch, Some(P0));

    // Counters a player gets in a subgame cease to exist when it ends; effects in it
    // don't affect the main game.
    let mut t = TestGame::with_config(
        2,
        GameConfig {
            skip_mulligans: true,
            ..Default::default()
        },
    );
    let (mut s, outside) = start_subgame(&mut t);
    s.g.add_counters(Entity::Player(P0), counters::POISON, 4, None);
    become_monarch(&mut s.g, P1);
    s.g.players[0].life = 3;
    end_subgame(&mut t, s, outside);
    assert_eq!(t.g.player(P0).poison(), 0);
    assert_eq!(t.g.monarch, None);
    assert_eq!(t.life(P0), 20);
}

#[test]
fn a_subgame_has_its_own_zones_made_from_the_main_game_libraries() {
    cr!("730.2", "730.4");
    let mut t = TestGame::with_config(
        2,
        GameConfig {
            skip_mulligans: true,
            ..Default::default()
        },
    );
    let in_hand = t.hand(P0, "Grizzly Bears");
    t.battlefield(P0, "Hill Giant");
    t.graveyard(P0, "Lava Spike");
    t.g.add_to_sideboard(P0, vec![card("Shock")]);
    let main_lib: Vec<String> = names(&t.g, &t.g.player(P0).library.clone());
    let (s, outside) = start_subgame(&mut t);
    // The main game's libraries are now the subgame's (shuffled, seven cards drawn).
    assert!(t.g.player(P0).library.is_empty());
    let mut sub_cards: Vec<ObjectId> = s.g.player(P0).library.clone();
    sub_cards.extend(s.g.player(P0).hand.clone());
    assert_eq!(names(&s.g, &sub_cards), main_lib);
    // No other main-game card moved: they're outside the subgame, with the cards
    // outside the main game.
    assert_eq!(t.zone(in_hand), Zone::Hand(P0));
    assert!(s.g.battlefield.is_empty());
    let out = names(&s.g, &s.g.player(P0).sideboard.clone());
    for n in ["Grizzly Bears", "Hill Giant", "Lava Spike", "Shock"] {
        assert!(out.contains(&n.to_string()), "{n} is outside the subgame");
    }
    assert_eq!(s.g.turn.number, 1);
    end_subgame(&mut t, s, outside);
    assert_eq!(names(&t.g, &t.g.player(P0).library.clone()), main_lib);
}

/// How a subgame started: the players asked who takes its first turn (with the players
/// offered to each), the player it records as choosing, its starting player and team, and
/// its archenemy.
struct FirstTurn {
    questions: Vec<(PlayerId, Vec<Entity>)>,
    chooser: Option<PlayerId>,
    first: PlayerId,
    starting_team: Option<u8>,
    archenemy: Option<PlayerId>,
}

/// The "who takes the first turn" questions asked since the `from`th decision of `t`, with
/// the players offered.
fn first_turn_questions(t: &TestGame, from: usize) -> Vec<(PlayerId, Vec<Entity>)> {
    t.asked()[from..]
        .iter()
        .filter_map(|(p, d)| match d {
            Decision::ChooseEntities {
                prompt, candidates, ..
            } if prompt.contains("first turn") => Some((*p, candidates.clone())),
            _ => None,
        })
        .collect()
}

/// Starts and ends a subgame of `t`, and returns how it started.
fn who_goes_first(t: &mut TestGame) -> FirstTurn {
    let asked = t.asked().len();
    let (s, outside) = start_subgame(t);
    let result = FirstTurn {
        questions: first_turn_questions(t, asked),
        chooser: s.g.start.chooser,
        first: s.g.turn.starting_player,
        starting_team: s.g.start.starting_team,
        archenemy: s.g.archenemy(),
    };
    end_subgame(t, s, outside);
    result
}

fn seeded_with(players: usize, seed: u64, config: GameConfig) -> TestGame {
    let mut t = TestGame::with_config(
        players,
        GameConfig {
            skip_mulligans: true,
            ..config
        },
    );
    t.g.rng = ChaCha8Rng::seed_from_u64(seed);
    t
}

fn seeded(players: usize, seed: u64) -> TestGame {
    seeded_with(players, seed, GameConfig::default())
}

#[test]
fn a_randomly_selected_player_chooses_who_goes_first_in_the_subgame() {
    cr!("730.2", "103.1");
    interp!("subgame-random-player-chooses-first");
    let mut choosers = std::collections::BTreeSet::new();
    for seed in 0..12u64 {
        // Whoever is asked lets the other player go first.
        let mut t = seeded(2, seed);
        t.answer_choose(P0, &[Entity::Player(P1)]);
        t.answer_choose(P1, &[Entity::Player(P0)]);
        let f = who_goes_first(&mut t);
        // Exactly one player is asked, and the subgame records them as the chooser.
        assert_eq!(f.questions.len(), 1, "seed {seed}");
        let (asked, offered) = &f.questions[0];
        assert_eq!(f.chooser, Some(*asked));
        // Both players are offered, the chooser first (the default).
        let other = if *asked == P0 { P1 } else { P0 };
        assert_eq!(
            offered,
            &vec![Entity::Player(*asked), Entity::Player(other)]
        );
        // Their answer is honored.
        assert_eq!(f.first, other, "seed {seed}");
        choosers.insert(*asked);

        // And a chooser who goes first themselves does.
        let mut t = seeded(2, seed);
        t.answer_choose(P0, &[Entity::Player(P0)]);
        t.answer_choose(P1, &[Entity::Player(P1)]);
        let f = who_goes_first(&mut t);
        assert_eq!(f.first, f.questions[0].0, "seed {seed}");
    }
    // The chooser is selected at random.
    assert_eq!(choosers.len(), 2);
}

#[test]
fn an_invalid_or_default_answer_lets_the_subgame_chooser_go_first() {
    cr!("730.2", "103.1");
    interp!("subgame-random-player-chooses-first");
    let invalid = [
        Answer::Default,
        Answer::Entities(vec![]),
        Answer::Entities(vec![Entity::Player(P0), Entity::Player(P1)]),
        Answer::Entities(vec![Entity::Player(PlayerId(5))]),
        Answer::Bool(false),
    ];
    let mut choosers = std::collections::BTreeSet::new();
    for seed in 0..4u64 {
        for a in &invalid {
            let mut t = seeded(2, seed);
            t.answer(P0, DecisionKind::Entities, a.clone());
            t.answer(P1, DecisionKind::Entities, a.clone());
            let f = who_goes_first(&mut t);
            assert_eq!(f.questions.len(), 1);
            assert_eq!(f.chooser, Some(f.questions[0].0));
            assert_eq!(f.first, f.questions[0].0, "seed {seed}, answer {a:?}");
            choosers.insert(f.questions[0].0);
        }
    }
    // A chooser in the second seat too: the default isn't the first seat.
    assert_eq!(choosers.len(), 2);
}

#[test]
fn only_players_in_the_subgame_choose_or_are_offered_the_first_turn() {
    cr!("730.2", "730.4", "103.1");
    interp!("subgame-random-player-chooses-first");
    for seed in 0..8u64 {
        let mut t = seeded(3, seed);
        // P1 left the main game: they aren't in the subgame.
        t.g.players[1].left_game = true;
        t.g.players[1].has_lost = true;
        let f = who_goes_first(&mut t);
        assert_eq!(f.questions.len(), 1);
        let (asked, offered) = &f.questions[0];
        assert_ne!(*asked, P1);
        // The chooser is offered first, then the other player in the subgame.
        let other = if *asked == P0 { P2 } else { P0 };
        assert_eq!(
            offered,
            &vec![Entity::Player(*asked), Entity::Player(other)]
        );
        // Nobody answered: the chooser goes first.
        assert_eq!(f.first, *asked);
    }
}

#[test]
fn the_subgame_chooser_is_offered_every_player_in_turn_order_from_them() {
    cr!("730.2", "103.1");
    interp!("subgame-random-player-chooses-first");
    let mut choosers = std::collections::BTreeSet::new();
    for seed in 0..12u64 {
        let mut t = seeded(4, seed);
        // Whoever is asked lets the player two seats to their left go first.
        for p in 0..4u8 {
            t.answer_choose(PlayerId(p), &[Entity::Player(PlayerId((p + 2) % 4))]);
        }
        let f = who_goes_first(&mut t);
        assert_eq!(f.questions.len(), 1, "seed {seed}");
        let (asked, offered) = &f.questions[0];
        // The chooser, then the others in turn order from them (not in seat order), so
        // the question doesn't depend on where the players sit.
        let in_turn_order: Vec<Entity> = (0..4u8)
            .map(|k| Entity::Player(PlayerId((asked.0 + k) % 4)))
            .collect();
        assert_eq!(offered, &in_turn_order, "seed {seed}");
        assert_eq!(f.first, PlayerId((asked.0 + 2) % 4), "seed {seed}");
        choosers.insert(*asked);
    }
    // Choosers in several seats, not only the first.
    assert!(choosers.len() >= 3, "{choosers:?}");
}

#[test]
fn with_shared_team_turns_the_subgame_chooser_chooses_the_starting_team() {
    cr!("730.2", "103.1", "103.1a");
    interp!("subgame-random-player-chooses-first");
    let mut choosers = std::collections::BTreeSet::new();
    for seed in 0..12u64 {
        let mut t = seeded_with(
            4,
            seed,
            GameConfig {
                variant: Variant::TwoHeadedGiant,
                teams: Some(vec![0, 0, 1, 1]),
                ..Default::default()
            },
        );
        // Whoever is asked lets the other team go first. P0 and P2 are the teams' primary
        // players (CR 805.2).
        for p in [P0, P1] {
            t.answer_choose(p, &[Entity::Player(P2)]);
        }
        for p in [P2, P3] {
            t.answer_choose(p, &[Entity::Player(P0)]);
        }
        let f = who_goes_first(&mut t);
        assert_eq!(f.questions.len(), 1, "seed {seed}");
        let (asked, offered) = &f.questions[0];
        // One player of each team is offered, the chooser's team first.
        let (own, other, other_team) = if *asked == P0 || *asked == P1 {
            (P0, P2, 1)
        } else {
            (P2, P0, 0)
        };
        assert_eq!(offered, &vec![Entity::Player(own), Entity::Player(other)]);
        assert_eq!(f.chooser, Some(*asked));
        assert_eq!(f.first, other, "seed {seed}");
        assert_eq!(f.starting_team, Some(other_team), "seed {seed}");
        choosers.insert(*asked);
    }
    // Some chooser isn't their team's primary player.
    assert!(
        choosers.contains(&P1) || choosers.contains(&P3),
        "{choosers:?}"
    );
}

#[test]
fn an_archenemy_subgame_starts_with_the_player_the_chooser_chose() {
    cr!("730.2", "103.1");
    interp!("subgame-random-player-chooses-first");
    interp!("subgame-variants-dont-decide-who-goes-first");
    let mut choosers = std::collections::BTreeSet::new();
    for seed in 0..12u64 {
        let mut t = seeded_with(
            3,
            seed,
            GameConfig {
                variant: Variant::Archenemy,
                teams: Some(vec![0, 0, 1]),
                ..Default::default()
            },
        );
        // Whoever is asked lets P0, not the archenemy, go first.
        for p in [P0, P1, P2] {
            t.answer_choose(p, &[Entity::Player(P0)]);
        }
        let f = who_goes_first(&mut t);
        // The subgame is an Archenemy game, but the archenemy doesn't take its first turn
        // instead (CR 103.1b): the randomly selected player chooses who does.
        assert_eq!(f.archenemy, Some(P2));
        assert_eq!(f.questions.len(), 1, "seed {seed}");
        assert_eq!(f.chooser, Some(f.questions[0].0));
        assert_eq!(f.first, P0, "seed {seed}");
        choosers.insert(f.questions[0].0);
    }
    assert!(choosers.len() >= 2, "{choosers:?}");
}

#[test]
fn a_team_vs_team_subgame_starts_with_the_player_the_chooser_chose() {
    cr!("730.2", "103.1");
    interp!("subgame-random-player-chooses-first");
    interp!("subgame-variants-dont-decide-who-goes-first");
    for seed in 0..8u64 {
        let mut t = seeded_with(
            4,
            seed,
            GameConfig {
                variant: Variant::TeamVsTeam,
                teams: Some(vec![0, 0, 1, 1]),
                ..Default::default()
            },
        );
        // Whoever is asked lets P0 go first, whom the variant's own method (a random team,
        // the player to the left of its midpoint, CR 808.4) wouldn't pick.
        for p in [P0, P1, P2, P3] {
            t.answer_choose(p, &[Entity::Player(P0)]);
        }
        let f = who_goes_first(&mut t);
        assert_eq!(f.questions.len(), 1, "seed {seed}");
        assert_eq!(f.questions[0].1.len(), 4);
        assert_eq!(f.first, P0, "seed {seed}");
    }
}

#[test]
fn shahrazads_subgame_starts_with_the_chosen_player() {
    cr!("730.2", "103.1");
    ruling!(
        "Shahrazad",
        "You randomly chose which player chooses to go first or draw first."
    );
    interp!("subgame-random-player-chooses-first");
    let mut choosers = std::collections::BTreeSet::new();
    for seed in 0..4u64 {
        let mut t = seeded(2, seed);
        shrink_library(&mut t, P1, 5);
        let asked = t.asked().len();
        t.lands(P0, "Plains", 2);
        let s = t.hand(P0, "Shahrazad");
        t.cast(P0, s).go();
        // Whoever is asked in the subgame lets the other player go first.
        t.answer_choose(P0, &[Entity::Player(P1)]);
        t.answer_choose(P1, &[Entity::Player(P0)]);
        t.resolve_all();
        let questions = first_turn_questions(&t, asked);
        assert_eq!(questions.len(), 1, "seed {seed}");
        let chooser = questions[0].0;
        let sub = t.g.subgames.last.as_ref().expect("a subgame was played");
        assert_eq!(sub.start.chooser, Some(chooser));
        let other = if chooser == P0 { P1 } else { P0 };
        assert_eq!(
            questions[0].1,
            vec![Entity::Player(chooser), Entity::Player(other)]
        );
        assert_eq!(sub.turn.starting_player, other, "seed {seed}");
        choosers.insert(chooser);
    }
    // The player who chooses is selected at random.
    assert_eq!(choosers.len(), 2);
}

#[test]
fn cards_brought_in_from_the_main_game_trigger_main_game_abilities_later() {
    cr!("730.4", "730.4a");
    let mut t = TestGame::with_config(
        2,
        GameConfig {
            skip_mulligans: true,
            ..Default::default()
        },
    );
    // "Whenever one or more creature cards leave your graveyard, create a 1/1 black Bat
    // creature token with flying."
    t.battlefield(P0, "Desecrated Tomb");
    let bears = t.graveyard(P0, "Grizzly Bears");
    let (mut s, outside) = start_subgame(&mut t);
    s.set_step(P0, Step::PrecombatMain);
    // In the subgame, P0 casts Living Wish ("Choose a creature or land card you own from
    // outside the game, reveal it, and put it into your hand.") and gets the main-game
    // Grizzly Bears.
    let wish = s.hand(P0, "Living Wish");
    s.lands(P0, "Forest", 2);
    let proxy = outside.iter().find(|(_, m)| *m == bears).unwrap().0;
    s.answer_choose(P0, &[Entity::Object(proxy)]);
    s.cast(P0, wish).go();
    s.resolve_all();
    assert!(s.in_hand(P0, "Grizzly Bears"));
    end_subgame(&mut t, s, outside);
    // The Bears left the main-game graveyard (into the library with the other cards);
    // the Tomb's ability waits to be put onto the stack until the main game continues.
    assert!(!t.in_graveyard(P0, "Grizzly Bears"));
    assert!(!t
        .g
        .find_in_zone(Zone::Library(P0), "Grizzly Bears")
        .is_empty());
    assert!(t.g.stack.is_empty());
    t.settle();
    assert_eq!(t.g.stack.len(), 1);
    t.resolve_all();
    assert_eq!(t.named_on_battlefield("Bat Token").len(), 1);
}

#[test]
fn every_traditional_card_in_the_subgame_goes_to_the_main_game_library() {
    cr!("730.5");
    ruling!(
        "Shahrazad",
        "This includes cards in the subgame’s Exile zone."
    );
    let mut t = TestGame::with_config(
        2,
        GameConfig {
            skip_mulligans: true,
            ..Default::default()
        },
    );
    let lib0 = t.library_size(P0);
    let (mut s, outside) = start_subgame(&mut t);
    s.set_step(P0, Step::PrecombatMain);
    // A card in exile, a phased-out permanent and a token.
    let exiled = s.g.player(P0).hand[0];
    s.g.exile_object(exiled, None);
    let phased = s.g.player(P0).hand[0];
    s.g.move_object(
        phased,
        Zone::Battlefield,
        mtg_engine::events::MoveCause::Effect,
        Some(P0),
    );
    let now = s.g.current(phased);
    s.g.objects[now.0 as usize].phased_out = true;
    let before = t.g.objects.len();
    end_subgame(&mut t, s, outside);
    assert_eq!(t.library_size(P0), lib0);
    // Nothing else from the subgame exists in the main game.
    assert!(t.g.battlefield.iter().all(|x| x.0 < before as u32));
    assert!(t.g.exile.is_empty());
}

#[test]
fn supplementary_decks_move_into_the_subgame_and_back() {
    cr!("730.2a", "730.5a");
    let mut t = planechase_game(2, false);
    add_planar_deck(
        &mut t,
        P0,
        &["Goldmeadow", "The Fourth Sphere", "Panopticon"],
    );
    add_planar_deck(&mut t, P1, &["Tazeem", "Akoum"]);
    planechase::set_starting_plane(&mut t.g);
    let face_up: Vec<ObjectId> = planechase::face_up_planar_cards(&t.g);
    assert_eq!(names(&t.g, &face_up), vec!["Goldmeadow"]);
    let (s, outside) = start_subgame(&mut t);
    // The face-down planar decks moved (and one of them provided the subgame's starting
    // plane); the face-up plane stayed in the main game.
    assert_eq!(names(&t.g, &t.g.command.clone()), vec!["Goldmeadow"]);
    let sub_planes: Vec<ObjectId> = s.g.command.clone();
    assert_eq!(sub_planes.len(), 4);
    assert_eq!(planechase::face_up_planar_cards(&s.g).len(), 1);
    end_subgame(&mut t, s, outside);
    // Back in the main-game command zone: the face-up subgame plane was turned face down
    // and put back into its deck.
    assert_eq!(planechase::planar_deck(&t.g, P0).len(), 2);
    assert_eq!(planechase::planar_deck(&t.g, P1).len(), 2);
    assert_eq!(
        names(&t.g, &planechase::face_up_planar_cards(&t.g)),
        vec!["Goldmeadow"]
    );
}

#[test]
fn a_vanguard_moves_into_the_subgame_and_back() {
    cr!("730.2b", "730.5b");
    let mut t = TestGame::with_config(
        2,
        GameConfig {
            variant: Variant::Vanguard,
            skip_mulligans: true,
            ..Default::default()
        },
    );
    // Titania: life modifier -5.
    t.command(P0, "Titania");
    let (s, outside) = start_subgame(&mut t);
    assert!(t.g.command.is_empty());
    let v = s.g.vanguard_of(P0).expect("P0's vanguard in the subgame");
    assert_eq!(s.g.obj(v).zone, Zone::Command);
    assert_eq!(s.g.player(P0).life, 15);
    end_subgame(&mut t, s, outside);
    let v =
        t.g.vanguard_of(P0)
            .expect("P0's vanguard back in the main game");
    assert_eq!(t.g.obj(v).zone, Zone::Command);
    assert!(!t.g.obj(v).face_down);
}

#[test]
fn a_commander_in_the_command_zone_moves_into_the_subgame_and_back() {
    cr!("730.2c", "730.5c");
    ruling!(
        "Tug of War",
        "If a commander was in the command zone of the subgame, it automatically moves to the command zone of the main game."
    );
    let mut t = TestGame::with_config(
        2,
        GameConfig {
            variant: Variant::Commander,
            skip_mulligans: true,
            ..Default::default()
        },
    );
    let cmdr = t.command(P0, "Isamaru, Hound of Konda");
    t.g.objects[cmdr.0 as usize].is_commander = true;
    t.g.players[0]
        .commander_names
        .push("Isamaru, Hound of Konda".into());
    // P1's commander is on the battlefield: it stays in the main game.
    let theirs = t.battlefield(P1, "Savannah Lions");
    t.g.objects[theirs.0 as usize].is_commander = true;
    let (s, outside) = start_subgame(&mut t);
    assert!(t.g.command.is_empty());
    let sub_cmdr = s.g.find_in_zone(Zone::Command, "Isamaru, Hound of Konda");
    assert_eq!(sub_cmdr.len(), 1);
    assert!(s.g.obj(sub_cmdr[0]).is_commander);
    assert!(t.on_battlefield(theirs));
    end_subgame(&mut t, s, outside);
    let back = t.g.find_in_zone(Zone::Command, "Isamaru, Hound of Konda");
    assert_eq!(back.len(), 1);
    assert!(t.g.obj(back[0]).is_commander);
}

/// A commander whose card moved into a subgame and back is the same commander (CR 903.3:
/// the designation is the card's): the combat damage it deals afterwards counts with what it
/// dealt before (CR 903.10a, "over the course of the game"). With another player's
/// commander of the same name, damage is counted per card, by the card's first object
/// (`commander_damage_keys`); the object the card came back as used to be unrelated to the
/// ones before it, so its damage was counted afresh (item coverage-fuzz-2's Left). A
/// commander card that comes back into the library is still a commander (CR 903.3).
#[test]
fn a_commander_back_from_a_subgame_deals_damage_as_the_same_commander() {
    cr!("903.10a", "903.3", "730.2c", "730.5c");
    let mut t = TestGame::with_config(
        3,
        GameConfig {
            variant: Variant::Commander,
            skip_mulligans: true,
            ..Default::default()
        },
    );
    let make_commander = |t: &mut TestGame, id: ObjectId| {
        t.g.objects[id.0 as usize].is_commander = true;
        let owner = t.obj(id).owner;
        t.g.players[owner.idx()]
            .commander_names
            .push("Colossal Dreadmaw".into());
    };
    let mine = t.battlefield(P1, "Colossal Dreadmaw");
    make_commander(&mut t, mine);
    let theirs = t.battlefield(P2, "Colossal Dreadmaw");
    make_commander(&mut t, theirs);
    let hit = |t: &mut TestGame, c: ObjectId| {
        t.g.players[0].life = 40;
        t.g.deal_damage(c, Entity::Player(P0), 6, true);
        t.settle();
    };
    let counts = |t: &TestGame| {
        let mut v: Vec<u32> = t.player(P0).commander_damage.values().copied().collect();
        v.sort();
        v
    };
    hit(&mut t, mine);
    hit(&mut t, mine);
    hit(&mut t, theirs);
    assert_eq!(counts(&t), vec![6, 12]);
    // P1's commander goes to the command zone, into a subgame and back (CR 730.2c, 730.5c).
    let in_command =
        t.g.move_object(
            mine,
            Zone::Command,
            mtg_engine::events::MoveCause::Other,
            None,
        )
        .unwrap();
    assert_eq!(t.g.obj(in_command).zone, Zone::Command);
    let (s, outside) = start_subgame(&mut t);
    end_subgame(&mut t, s, outside);
    let back: Vec<ObjectId> =
        t.g.find_in_zone(Zone::Command, "Colossal Dreadmaw")
            .into_iter()
            .filter(|c| t.obj(*c).owner == P1)
            .collect();
    assert_eq!(back.len(), 1);
    assert!(t.obj(back[0]).is_commander);
    assert_eq!(
        mtg_engine::commander_rules::commander_damage_keys(&t.g, back[0]),
        mtg_engine::commander_rules::commander_damage_keys(&t.g, mine)
    );
    // Back on the battlefield, its damage adds to the 12 it dealt: 24, P0 loses.
    let again =
        t.g.move_object(
            back[0],
            Zone::Battlefield,
            mtg_engine::events::MoveCause::Other,
            None,
        )
        .unwrap();
    hit(&mut t, again);
    assert_eq!(counts(&t), vec![6, 18]);
    assert!(!t.has_lost(P0));
    hit(&mut t, again);
    assert_eq!(counts(&t), vec![6, 24]);
    assert!(t.has_lost(P0));

    // A commander card in the library moves into the subgame with it (CR 730.2) and comes
    // back into the library still a commander.
    let mut t = TestGame::with_config(
        2,
        GameConfig {
            variant: Variant::Commander,
            skip_mulligans: true,
            ..Default::default()
        },
    );
    shrink_library(&mut t, P0, 0);
    let card = t.library_top(P0, "Colossal Dreadmaw");
    make_commander(&mut t, card);
    let (s, outside) = start_subgame(&mut t);
    end_subgame(&mut t, s, outside);
    let lib = t.g.players[0].library.clone();
    assert_eq!(names(&t.g, &lib), vec!["Colossal Dreadmaw"]);
    assert!(t.obj(lib[0]).is_commander);
    assert_eq!(t.g.current(card), lib[0]);
}

/// The same with a two-faced commander, designated in the subgame by its card's full name
/// (item coverage-fuzz-2: `designate_commander` matched only the front face's name, so it
/// went into the subgame's library and came back an ordinary card).
#[test]
fn a_two_faced_commander_moves_into_the_subgame_and_back_still_a_commander() {
    cr!("730.2c", "730.5c");
    let mut t = TestGame::with_config(
        2,
        GameConfig {
            variant: Variant::Commander,
            skip_mulligans: true,
            ..Default::default()
        },
    );
    let name = "Kytheon, Hero of Akros";
    let cmdr = t.command(P0, "Kytheon, Hero of Akros // Gideon, Battle-Forged");
    t.g.objects[cmdr.0 as usize].is_commander = true;
    t.g.players[0].commander_names.push(name.into());
    let (s, outside) = start_subgame(&mut t);
    let sub_cmdr = s.g.find_in_zone(Zone::Command, name);
    assert_eq!(sub_cmdr.len(), 1);
    assert!(s.g.obj(sub_cmdr[0]).is_commander);
    end_subgame(&mut t, s, outside);
    let back = t.g.find_in_zone(Zone::Command, name);
    assert_eq!(back.len(), 1);
    assert!(t.g.obj(back[0]).is_commander);
}

#[test]
fn a_subgame_within_a_subgame() {
    cr!("730.6");
    ruling!(
        "Enter the Dungeon",
        "If Enter the Dungeon is cast during a subgame, a sub-subgame begins"
    );
    let mut t = TestGame::with_config(
        2,
        GameConfig {
            skip_mulligans: true,
            ..Default::default()
        },
    );
    let (mut s, outside) = start_subgame(&mut t);
    assert_eq!(s.g.subgames.depth, 1);
    let sub_lib = s.library_size(P1);
    // The subgame is the main game in relation to the sub-subgame.
    let (ss, outside2) = start_subgame(&mut s);
    assert_eq!(ss.g.subgames.depth, 2);
    assert!(s.g.player(P1).library.is_empty());
    assert_eq!(
        ss.g.player(P1).library.len() + ss.g.player(P1).hand.len(),
        sub_lib
    );
    end_subgame(&mut s, ss, outside2);
    assert_eq!(s.library_size(P1), sub_lib);
    assert!(t.g.player(P1).library.is_empty());
    end_subgame(&mut t, s, outside);
    assert_eq!(t.library_size(P1), 30);
}

#[test]
fn restarting_a_subgame_doesnt_affect_the_main_game() {
    cr!("728.6");
    let mut t = TestGame::with_config(
        2,
        GameConfig {
            skip_mulligans: true,
            ..Default::default()
        },
    );
    t.g.players[1].life = 9;
    let (mut s, outside) = start_subgame(&mut t);
    s.set_step(P0, Step::PrecombatMain);
    let k = s.battlefield(P0, "Karn Liberated");
    s.g.objects[k.0 as usize]
        .counters
        .insert("loyalty".into(), 30);
    // "−14: Restart the game, ..."
    s.activate(P0, k, 2, &[]).unwrap();
    s.g.resolve_top();
    // The subgame restarted; the main game is unaffected.
    assert_eq!(s.g.turn.number, 1);
    assert!(s.g.result.is_none());
    assert_eq!(t.life(P1), 9);
    assert!(t.g.player(P0).library.is_empty());
    // The restarted subgame is the subgame: its winner is the subgame's winner.
    s.g.lose_game(P1);
    assert_eq!(s.g.result, Some(GameResult::Win(vec![P0])));
    let result = subgame::finish(
        &mut t.g,
        Subgame {
            game: s.g.clone(),
            outside,
        },
    );
    assert_eq!(subgame::winners(&result), vec![P0]);
    assert_eq!(t.library_size(P0), 30 + 1);
}

#[test]
fn a_restarted_subgame_still_returns_the_right_cards_to_the_main_game() {
    cr!("728.6", "730.4a", "730.5");
    let mut t = TestGame::with_config(
        2,
        GameConfig {
            skip_mulligans: true,
            ..Default::default()
        },
    );
    // A main-game permanent that stays in the main game, and a main-game graveyard card
    // brought into the subgame before the subgame restarts.
    let bears = t.battlefield(P0, "Grizzly Bears");
    let giant = t.graveyard(P0, "Hill Giant");
    let lions = t.hand(P0, "Savannah Lions");
    let (mut s, outside) = start_subgame(&mut t);
    s.set_step(P0, Step::PrecombatMain);
    let wish = s.hand(P0, "Living Wish");
    s.lands(P0, "Forest", 2);
    let proxy = outside.iter().find(|(_, m)| *m == giant).unwrap().0;
    s.answer_choose(P0, &[Entity::Object(proxy)]);
    s.cast(P0, wish).go();
    s.resolve_all();
    assert!(s.in_hand(P0, "Hill Giant"));
    // The subgame restarts: the Giant is now a card of the restarted subgame.
    let k = s.battlefield(P0, "Karn Liberated");
    s.g.objects[k.0 as usize]
        .counters
        .insert("loyalty".into(), 30);
    s.activate(P0, k, 2, &[]).unwrap();
    s.g.resolve_top();
    assert_eq!(s.g.turn.number, 1);
    assert_eq!(s.g.subgames.depth, 1);
    let count = |t: &TestGame, zone: Zone, name: &str| t.g.find_in_zone(zone, name).len();
    assert_eq!(
        count(&s, Zone::Library(P0), "Hill Giant") + count(&s, Zone::Hand(P0), "Hill Giant"),
        1
    );
    end_subgame(&mut t, s, outside);
    // Main-game objects that weren't brought into the subgame stayed where they were.
    assert!(t.on_battlefield(bears));
    assert_eq!(t.zone(lions), Zone::Hand(P0));
    // The Giant left the main-game graveyard and is in the main-game library, once.
    assert!(!t.in_graveyard(P0, "Hill Giant"));
    assert_eq!(count(&t, Zone::Library(P0), "Hill Giant"), 1);
    assert_eq!(count(&t, Zone::Library(P0), "Grizzly Bears"), 0);
    assert_eq!(count(&t, Zone::Library(P0), "Savannah Lions"), 0);
}
