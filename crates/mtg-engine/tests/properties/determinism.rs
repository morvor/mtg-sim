//! Determinism: the same seed and the same decisions give the same game (see
//! `mtg_engine::properties::determinism`; replays through the protocol are tested in
//! `mtg-api/tests/replay.rs`).

use super::common::*;
use mtg_engine::properties::*;

fn check(i: usize) {
    let s = &fixed_set()[i];
    determinism(s).unwrap_or_else(|e| panic!("seed {}: {e}", s.seed));
}

#[test]
fn the_same_two_player_game_twice_is_the_same_game() {
    check(0);
    check(1);
}

#[test]
fn the_same_multiplayer_game_twice_is_the_same_game() {
    check(2);
    check(3);
}

/// The options of a decision are listed in the order of the keyword registry (Plot, then
/// Suspend), which every build has to agree on. It was the order the linker placed the
/// registrations in, so a seed's game changed with the build (`--random-decks --seed 4242`,
/// game 40, whose first turn offers to suspend one card and to plot another).
#[test]
fn keywords_are_registered_in_an_order_every_build_has() {
    let registry = mtg_engine::kw::registry();
    let paths: Vec<&str> = registry.iter().map(|r| r.type_path()).collect();
    assert!(paths.contains(&"mtg_engine::kw::suspend::Suspend"));
    for pair in paths.windows(2) {
        assert!(pair[0] < pair[1], "{pair:?}");
    }
}

/// Ability ids come from a counter shared by the whole process, so an ability created during
/// a game (the Ring's emblem, created as the Ring first tempts a player) has another id each
/// time the game is played. The whole game's text renames them wherever the game keeps them.
#[test]
fn ability_ids_created_during_a_game_are_renamed_in_the_whole_games_text() {
    use mtg_engine::testing::*;
    let text = || {
        let mut t = TestGame::new(2);
        t.battlefield(P0, "Grizzly Bears");
        mtg_engine::kwa::ring::tempt(&mut t.g, P0, None);
        t.g.recompute();
        let emblem = t.g.command.iter().find_map(|o| {
            let abilities = &t.g.obj(*o).chars.abilities;
            abilities.first().map(|a| a.uid)
        });
        (
            emblem.expect("the Ring's emblem has abilities"),
            mtg_engine::properties::agent::full_text(&t.g),
        )
    };
    let ((id_a, a), (id_b, b)) = (text(), text());
    assert_ne!(
        id_a, id_b,
        "the emblem's ability has another id in each game"
    );
    let at = a.bytes().zip(b.bytes()).position(|(x, y)| x != y);
    assert!(
        a == b,
        "the texts differ: …{}",
        at.map_or(String::new(), |i| String::from_utf8_lossy(
            &a.as_bytes()[i.saturating_sub(150)..(i + 50).min(a.len())]
        )
        .into_owned())
    );
}

/// Two runs of one game can number its abilities in another order: an ability created
/// during the first run and cached for every later game keeps its id in the second run,
/// where abilities the game created before it get newer, larger ids (a Jace token's
/// loyalty abilities, `--property determinism --seed 43 --only 82 --players 3`). The maps
/// of how often each ability was activated list them in the order of their ids; the whole
/// game's text lists them in the order of the names the ids get.
#[test]
fn the_whole_games_text_doesnt_depend_on_the_order_of_ability_ids() {
    use mtg_engine::object::Zone;
    use mtg_engine::testing::*;
    const GAIN: &str = "{0}: You gain 1 life.";
    const LOSE: &str = "{0}: You lose 1 life.";
    let text = |gain_compiled_first: bool| {
        let (gain, lose) = if gain_compiled_first {
            let gain = compile_artifact("Rod", GAIN);
            (gain, compile_artifact("Rod", LOSE))
        } else {
            let lose = compile_artifact("Rod", LOSE);
            (compile_artifact("Rod", GAIN), lose)
        };
        assert_eq!(gain[0].uid < lose[0].uid, gain_compiled_first);
        let mut t = TestGame::new(2);
        let rod = t.custom(
            P0,
            artifact_with("Rod", &format!("{GAIN}\n{LOSE}"), [gain, lose].concat()),
            Zone::Battlefield,
        );
        for i in 0..2 {
            t.activate(P0, rod, i, &[]).unwrap();
            t.resolve_all();
        }
        assert_eq!(t.g.obj(rod).activations.len(), 2);
        mtg_engine::properties::agent::full_text(&t.g)
    };
    let (a, b) = (text(true), text(false));
    assert!(
        a == b,
        "the texts differ: {}",
        mtg_engine::properties::agent::first_difference_text(&a, &b)
    );
}

/// Every map keyed by ability ids is renamed with them and listed in the order of the new
/// names: how often each ability was activated (this turn, and since the object came into
/// existence) and how often each triggered (this turn, and ever for one that triggers only
/// once).
#[test]
fn every_map_keyed_by_ability_ids_is_compared_up_to_renaming() {
    use mtg_engine::properties::agent::rename_uids;
    for map in [
        "activations_this_turn",
        "activations",
        "triggers_this_turn",
        "triggers_ever",
    ] {
        let text = |a: u64, b: u64| {
            let m: std::collections::BTreeMap<u64, u32> = [(a, 1), (b, 2)].into();
            rename_uids(&format!(
                "AbilityDef {{ uid: {a} }}, AbilityDef {{ uid: {b} }}, {map}: {m:?}"
            ))
        };
        assert_eq!(text(7, 9), text(30, 12), "{map}");
    }
}

/// A set of (object, ability id) pairs is listed in the order of the new names, whatever
/// the order of the raw ids (the abilities of one object created in another order in
/// another run).
#[test]
fn every_set_of_object_ability_pairs_is_compared_up_to_renaming() {
    use mtg_engine::properties::agent::rename_uids;
    let text = |a: u64, b: u64| {
        let set: std::collections::BTreeSet<(mtg_engine::types::ObjectId, u64)> = [
            (mtg_engine::types::ObjectId(4), a),
            (mtg_engine::types::ObjectId(4), b),
        ]
        .into();
        rename_uids(&format!(
            "AbilityDef {{ uid: {a} }}, AbilityDef {{ uid: {b} }}, activated: {set:?}"
        ))
    };
    assert_eq!(text(7, 9), text(30, 12));
}
