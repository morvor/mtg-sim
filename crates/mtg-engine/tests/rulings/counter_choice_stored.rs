//! What a choice of an object to put counters on offers (register
//! `counter-choice-excludes-what-cant-have-them`), with Melira's Keepers ("This creature
//! can't have counters put on it.") among the options. A choice that comes before the
//! counters are put is of any matching object (decided by the user, Dec 23): Eye of Doom's
//! "each player chooses a nonland permanent and puts a doom counter on it" and bolster's own
//! choice (CR 701.39a). "Each player puts a vow counter on a creature they control and
//! sacrifices the rest" (Promise of Loyalty) offers only what can have the counter.

use crate::r_residue_counters_common::*;
use mtg_engine::decision::Decision;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::types::*;
use mtg_engine::*;

/// Whether `p` was offered `what` in a choice of objects since decision `from`, and whether
/// they were asked to choose among objects at all.
fn offered(t: &TestGame, p: PlayerId, from: usize, what: ObjectId) -> (bool, bool) {
    let choices: Vec<Vec<Entity>> = asked_since(t, from)
        .into_iter()
        .filter(|(q, _)| *q == p)
        .filter_map(|(_, d)| match d {
            Decision::ChooseEntities { candidates, .. } => Some(candidates),
            _ => None,
        })
        .collect();
    (
        choices.iter().any(|c| c.contains(&obj(what))),
        !choices.is_empty(),
    )
}

#[test]
fn eye_of_doom_can_choose_a_permanent_that_cant_have_counters() {
    cr!("608.2c", "609.3", "122.1");
    interp!("counter-choice-excludes-what-cant-have-them");
    ruling!(
        "Eye of Doom",
        "The active player chooses a permanent first, followed by each other player in turn order."
    );
    ruling!(
        "Melira's Keepers",
        "Melira's Keepers can't have any kind of counters placed on it, not just -1/-1 counters."
    );
    supported("Eye of Doom");
    supported("Melira's Keepers");
    supported("Mikey & Mona, Mutant Sitters");
    // Eye of Doom enters under P0's control: each player chooses a nonland permanent and
    // puts a doom counter on it. P1 chooses Melira's Keepers, which gets none, and so no
    // permanent has P1's counter.
    let mut t = TestGame::new(2);
    t.set_step(P0, Step::PrecombatMain);
    let keepers = t.battlefield(P1, "Melira's Keepers");
    let bears = t.battlefield(P1, "Grizzly Bears");
    t.answer_choose(P0, &[obj(bears)]);
    t.answer_choose(P1, &[obj(keepers)]);
    let from = t.asked().len();
    let eye = enter_together(&mut t, &[(P0, "Eye of Doom")])[0];
    t.settle();
    t.resolve_all();
    for p in [P0, P1] {
        let (keepers_offered, asked) = offered(&t, p, from, keepers);
        assert!(asked, "{p:?} chose a permanent\n{}", t.dump_log());
        assert!(keepers_offered, "{p:?} was offered Melira's Keepers");
    }
    // The active player chose first, then the other player.
    let choosers: Vec<PlayerId> = asked_since(&t, from)
        .into_iter()
        .filter(|(_, d)| matches!(d, Decision::ChooseEntities { .. }))
        .map(|(p, _)| p)
        .collect();
    assert_eq!(choosers, vec![P0, P1], "{}", t.dump_log());
    let doom = |o| t.counters(o, "doom");
    assert_eq!((doom(keepers), doom(bears), doom(eye)), (0, 1, 0));

    // Mikey & Mona: "Target player chooses a creature they control and puts two +1/+1
    // counters on it."
    let mut t = TestGame::new(2);
    t.set_step(P0, Step::PrecombatMain);
    let keepers = t.battlefield(P1, "Melira's Keepers");
    let bears = t.battlefield(P1, "Grizzly Bears");
    t.answer(P0, DecisionKind::Modes, Answer::Indices(vec![0]));
    t.answer_targets(P0, &[Entity::Player(P1)]);
    t.answer_choose(P1, &[obj(keepers)]);
    let from = t.asked().len();
    t.enter(P0, "Mikey & Mona, Mutant Sitters");
    t.settle();
    t.resolve_all();
    assert_eq!(
        offered(&t, P1, from, keepers),
        (true, true),
        "{}",
        t.dump_log()
    );
    assert_eq!(t.counters(keepers, counters::PLUS1), 0);
    assert_eq!(t.counters(bears, counters::PLUS1), 0);
}

#[test]
fn promise_of_loyalty_vow_counter_goes_on_a_creature_that_can_have_it() {
    cr!("608.2d", "122.1", "701.21a");
    interp!("counter-choice-excludes-what-cant-have-them");
    ruling!(
        "Promise of Loyalty",
        "Each player, including you, must put a vow counter on a creature they control if able. They can't choose to opt out and sacrifice all of their creatures."
    );
    ruling!(
        "Melira's Keepers",
        "Melira's Keepers can't have any kind of counters placed on it, not just -1/-1 counters."
    );
    supported("Promise of Loyalty");
    supported("Melira's Keepers");
    // P1 controls Melira's Keepers and Grizzly Bears and tries to keep the Keepers: only the
    // Bears can have the vow counter, so P1 must put it on the Bears and sacrifices the
    // Keepers.
    let mut t = TestGame::new(2);
    t.set_step(P0, Step::PrecombatMain);
    let keepers = t.battlefield(P1, "Melira's Keepers");
    let bears = t.battlefield(P1, "Grizzly Bears");
    let wall = t.battlefield(P0, "Wall of Wood");
    t.answer_choose(P1, &[obj(keepers)]);
    let from = t.asked().len();
    cast_new(&mut t, P0, "Promise of Loyalty", &[]);
    t.resolve_all();
    let (keepers_offered, _) = offered(&t, P1, from, keepers);
    assert!(!keepers_offered, "{}", t.dump_log());
    assert!(t.on_battlefield(bears));
    assert_eq!(t.counters(bears, "vow"), 1);
    assert!(!t.on_battlefield(keepers), "the rest are sacrificed");
    assert!(t.on_battlefield(wall));
    assert_eq!(t.counters(wall, "vow"), 1);
}

#[test]
fn promise_of_loyalty_with_only_a_creature_that_cant_have_counters_sacrifices_it() {
    cr!("608.2d", "609.3", "701.21a");
    interp!("counter-choice-excludes-what-cant-have-them");
    interp!("kept-for-counters-none-able-all-sacrificed");
    ruling!(
        "Promise of Loyalty",
        "Each player, including you, must put a vow counter on a creature they control if able. They can't choose to opt out and sacrifice all of their creatures."
    );
    ruling!(
        "Melira's Keepers",
        "Melira's Keepers can't have any kind of counters placed on it, not just -1/-1 counters."
    );
    supported("Promise of Loyalty");
    supported("Melira's Keepers");
    // Melira's Keepers is P1's only creature: no vow counter can be put on it, so P1 puts
    // none, keeps no creature "this way" and sacrifices the rest, the Keepers.
    let mut t = TestGame::new(2);
    t.set_step(P0, Step::PrecombatMain);
    let keepers = t.battlefield(P1, "Melira's Keepers");
    t.answer_choose(P1, &[obj(keepers)]);
    let from = t.asked().len();
    cast_new(&mut t, P0, "Promise of Loyalty", &[]);
    t.resolve_all();
    let (keepers_offered, _) = offered(&t, P1, from, keepers);
    assert!(!keepers_offered, "{}", t.dump_log());
    assert!(!t.on_battlefield(keepers), "{}", t.dump_log());
    assert!(t.in_graveyard(P1, "Melira's Keepers"));
}

#[test]
fn bolster_can_choose_a_creature_that_cant_have_counters() {
    cr!("701.39a", "609.3");
    interp!("counter-choice-excludes-what-cant-have-them");
    ruling!(
        "Melira's Keepers",
        "Melira's Keepers can't have any kind of counters placed on it, not just -1/-1 counters."
    );
    supported("Honor's Reward");
    supported("Melira's Keepers");
    // Melira's Keepers (4/4) and Serra Angel (4/4) are tied for the least toughness among
    // P0's creatures: P0 may choose either. The Keepers get no counters, nor does the Angel.
    for keep in [true, false] {
        let mut t = TestGame::new(2);
        t.set_step(P0, Step::PrecombatMain);
        let keepers = t.battlefield(P0, "Melira's Keepers");
        let angel = t.battlefield(P0, "Serra Angel");
        t.answer_choose(P0, &[obj(if keep { keepers } else { angel })]);
        let life = t.life(P0);
        cast_new(&mut t, P0, "Honor's Reward", &[]);
        t.resolve_all();
        assert_eq!(t.life(P0), life + 4);
        let on_angel = if keep { 0 } else { 2 };
        assert_eq!(t.counters(angel, counters::PLUS1), on_angel);
        assert_eq!(t.counters(keepers, counters::PLUS1), 0);
    }
    // A player who gives no answer bolsters the creature that gets the counters.
    let mut t = TestGame::new(2);
    t.set_step(P0, Step::PrecombatMain);
    t.battlefield(P0, "Melira's Keepers");
    let angel = t.battlefield(P0, "Serra Angel");
    cast_new(&mut t, P0, "Honor's Reward", &[]);
    t.resolve_all();
    assert_eq!(t.counters(angel, counters::PLUS1), 2);
}

#[test]
fn optimus_primes_chosen_creature_gains_trample_though_it_cant_have_counters() {
    cr!("701.39a", "608.2c", "609.3");
    interp!("counter-choice-excludes-what-cant-have-them");
    ruling!(
        "Optimus Prime, Hero // Optimus Prime, Autobot Leader",
        "If more than one creature is tied for the least toughness, choose one of them."
    );
    ruling!(
        "Tatterkite",
        "Tatterkite's ability prevents any kind of counter from being placed on it, not just -1/-1 counters."
    );
    // "Whenever you attack, bolster 2. The chosen creature gains trample until end of turn.
    // When that creature deals combat damage to a player this turn, convert Optimus Prime."
    // Tatterkite (2/1) alone has the least toughness: it's the chosen creature, and so is
    // every creature Solemnity keeps counters off.
    const OPTIMUS: &str = "Optimus Prime, Hero // Optimus Prime, Autobot Leader";
    for (attacker, solemnity) in [("Tatterkite", false), ("Savannah Lions", true)] {
        supported(attacker);
        let mut t = TestGame::new(2);
        let optimus = t.battlefield(P0, OPTIMUS);
        mtg_engine::dfc::transform(&mut t.g, optimus);
        let a = t.battlefield(P0, attacker);
        t.battlefield(P0, "Hill Giant");
        if solemnity {
            t.battlefield(P1, "Solemnity");
        }
        t.advance_to(P0, Step::PrecombatMain);
        t.attack(&[(a, Entity::Player(P1))], &[]);
        assert_eq!(t.counters(a, counters::PLUS1), 0, "{attacker}");
        assert!(
            t.obj_now(a)
                .has_keyword(mtg_engine::keywords::KeywordKind::Trample),
            "{attacker}: {}",
            t.dump_log()
        );
        assert_eq!(t.life(P1), 18, "{attacker}");
        assert_eq!(
            t.obj_now(optimus).face,
            mtg_engine::object::FaceState::Front,
            "{attacker}"
        );
    }
}

#[test]
fn promise_of_loyalty_keeps_the_chosen_creature_though_vorinclex_leaves_it_no_counter() {
    cr!("122.6", "608.2c", "614.1a", "701.21a");
    interp!("kept-for-counters-none-able-all-sacrificed");
    ruling!(
        "Promise of Loyalty",
        "Each player, including you, must put a vow counter on a creature they control if able. They can't choose to opt out and sacrifice all of their creatures."
    );
    ruling!(
        "Vorinclex, Monstrous Raider",
        "Unlike many similar effects, Vorinclex cares deeply about who is putting the counters on the permanent or player to determine which of its two last abilities applies."
    );
    supported("Promise of Loyalty");
    supported("Vorinclex, Monstrous Raider");
    // P0's Vorinclex halves (rounded down) the vow counter each of its controller's
    // opponents would put on a creature: P1 can choose a creature for it (nothing says it
    // can't have counters), puts none on it, and sacrifices the rest, not that creature.
    let mut t = TestGame::new(2);
    t.set_step(P0, Step::PrecombatMain);
    let vorinclex = t.battlefield(P0, "Vorinclex, Monstrous Raider");
    let bears = t.battlefield(P1, "Grizzly Bears");
    let giant = t.battlefield(P1, "Hill Giant");
    t.answer_choose(P1, &[obj(giant)]);
    let from = t.asked().len();
    cast_new(&mut t, P0, "Promise of Loyalty", &[]);
    t.resolve_all();
    let (giant_offered, _) = offered(&t, P1, from, giant);
    assert!(giant_offered, "{}", t.dump_log());
    assert!(t.on_battlefield(giant), "{}", t.dump_log());
    assert_eq!(t.counters(giant, "vow"), 0);
    assert!(!t.on_battlefield(bears), "the rest are sacrificed");
    assert!(t.on_battlefield(vorinclex));
    assert_eq!(t.counters(vorinclex, "vow"), 2, "P0's own is doubled");
}

#[test]
fn promise_of_loyalty_counters_are_put_before_the_rest_are_sacrificed() {
    cr!("608.2c", "608.2e", "614.1a", "701.21a");
    interp!("kept-for-counters-none-able-all-sacrificed");
    ruling!(
        "Vorinclex, Monstrous Raider",
        "Unlike many similar effects, Vorinclex cares deeply about who is putting the counters on the permanent or player to determine which of its two last abilities applies."
    );
    // P0 keeps the Bears: Vorinclex is one of "the rest", but still there as the players put
    // the counters. It doubles P0's and halves (rounded down) P1's.
    let mut t = TestGame::new(2);
    t.set_step(P0, Step::PrecombatMain);
    let vorinclex = t.battlefield(P0, "Vorinclex, Monstrous Raider");
    let bears = t.battlefield(P0, "Grizzly Bears");
    let giant = t.battlefield(P1, "Hill Giant");
    t.answer_choose(P0, &[obj(bears)]);
    cast_new(&mut t, P0, "Promise of Loyalty", &[]);
    t.resolve_all();
    assert!(!t.on_battlefield(vorinclex), "{}", t.dump_log());
    assert!(t.on_battlefield(bears) && t.on_battlefield(giant));
    assert_eq!(t.counters(bears, "vow"), 2);
    assert_eq!(t.counters(giant, "vow"), 0);
}

#[test]
fn promise_of_loyalty_counter_is_put_by_the_player_who_keeps_the_creature() {
    cr!("608.2c", "608.2e", "614.1a", "701.21a");
    interp!("kept-for-counters-none-able-all-sacrificed");
    ruling!(
        "Vorinclex, Monstrous Raider",
        "Unlike many similar effects, Vorinclex cares deeply about who is putting the counters on the permanent or player to determine which of its two last abilities applies."
    );
    supported("Sower of Temptation");
    // P1 controls P0's Bears for as long as Sower of Temptation remains on the battlefield,
    // keeps them and sacrifices Sower: P0 has the Bears back, but P1 put their counter (none,
    // with P0's Vorinclex halving it).
    let mut t = TestGame::new(2);
    t.set_step(P0, Step::PrecombatMain);
    let vorinclex = t.battlefield(P0, "Vorinclex, Monstrous Raider");
    let bears = t.battlefield(P0, "Grizzly Bears");
    t.answer_targets(P1, &[obj(bears)]);
    let sower = t.enter(P1, "Sower of Temptation");
    t.settle();
    t.resolve_all();
    assert_eq!(t.obj_now(bears).controller, P1);
    t.answer_choose(P1, &[obj(bears)]);
    cast_new(&mut t, P0, "Promise of Loyalty", &[]);
    t.resolve_all();
    assert!(!t.on_battlefield(sower), "{}", t.dump_log());
    assert!(t.on_battlefield(bears), "P1 kept them\n{}", t.dump_log());
    assert_eq!(t.obj_now(bears).controller, P0);
    assert_eq!(t.counters(bears, "vow"), 0);
    assert_eq!(t.counters(vorinclex, "vow"), 2);
}
