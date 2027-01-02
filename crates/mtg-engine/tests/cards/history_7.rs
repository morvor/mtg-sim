//! cards7-history: this game's, this turn's and the trigger event's history
//! (`oracle/patterns/history_7.rs`), each card played.

use super::libraries_7::{casts, find_all, rich};
use super::structure_seed_common::{declare, supported};
use mtg_engine::decision::{Answer, Decision};
use mtg_engine::object::{CastMethod, Zone};
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::*;

pub const P1P1: &str = "+1/+1";

/// Casts `name` with plenty of mana and resolves everything.
pub fn play(t: &mut TestGame, p: PlayerId, name: &str, target: Option<Entity>) -> ObjectId {
    let s = casts(t, p, name, target);
    t.resolve_all();
    t.clear_answers();
    s
}

pub fn put(t: &mut TestGame, id: ObjectId, kind: &str, n: u32) {
    t.g.add_counters(id.into(), kind, n, None);
    t.settle();
}

// --- Guinan, Ancient Advisor ------------------------------------------------------------

/// The cards drawn by Guinan's ability with `with` on the battlefield and `n` Grizzly Bears
/// that entered this turn, one more having been there before.
fn guinan(with: &[&str], n: usize) -> (usize, Vec<u32>) {
    let mut t = TestGame::new(2);
    let g = t.battlefield(P0, "Guinan, Ancient Advisor");
    let old = t.battlefield(P0, "Grizzly Bears");
    for w in with {
        t.battlefield(P0, w);
    }
    t.advance_to(P1, Step::Upkeep);
    t.advance_to(P0, Step::PrecombatMain);
    let hand = t.hand_size(P0);
    let new: Vec<_> = (0..n).map(|_| t.enter(P0, "Grizzly Bears")).collect();
    // An opponent's creature that entered this turn isn't yours.
    let theirs = t.enter(P1, "Grizzly Bears");
    t.lands(P0, "Forest", 1);
    t.activate(P0, g, 0, &[]).unwrap();
    t.resolve_all();
    assert_eq!(t.counters(old, P1P1) + t.counters(theirs, P1P1), 0);
    let each = new.iter().map(|c| t.counters(*c, P1P1)).collect();
    (t.hand_size(P0) - hand, each)
}

#[test]
fn guinan_counts_the_counters_put_not_the_creatures() {
    cr!("608.2c", "614.1a", "122.6");
    supported("Guinan, Ancient Advisor");
    assert_eq!(guinan(&[], 0), (0, vec![]));
    assert_eq!(guinan(&[], 1), (0, vec![1]), "one counter");
    assert_eq!(guinan(&[], 2), (1, vec![1, 1]), "two counters: one card");
    assert_eq!(guinan(&[], 3), (1, vec![1, 1, 1]));
    // Two counters put on one creature are two counters.
    assert_eq!(guinan(&["Doubling Season"], 1), (1, vec![2]));
    assert_eq!(guinan(&["Hardened Scales"], 1), (1, vec![2]));
    // None can be put.
    assert_eq!(guinan(&["Solemnity"], 2), (0, vec![0, 0]));
}

// --- La Forge, Thoughtful as Ever -------------------------------------------------------

fn la_forge(t: &mut TestGame, l: ObjectId) -> usize {
    let before = faeries(t);
    t.g.objects[l.0 as usize].tapped = false;
    t.activate(P0, l, 0, &[]).unwrap();
    t.resolve_all();
    faeries(t) - before
}

fn faeries(t: &TestGame) -> usize {
    t.g.permanents()
        .filter(|o| o.is_token() && o.controller == P0 && o.chars.power == Some(1))
        .count()
}

#[test]
fn la_forge_counts_permanents_you_put_counters_on() {
    cr!("122.6", "122.6a", "400.7");
    supported("La Forge, Thoughtful as Ever");
    let mut t = TestGame::new(2);
    let l = t.battlefield(P0, "La Forge, Thoughtful as Ever");
    let bears = t.battlefield(P0, "Grizzly Bears");
    let theirs = t.battlefield(P1, "Grizzly Bears");
    assert_eq!(la_forge(&mut t, l), 0);
    play(&mut t, P0, "Battlegrowth", Some(bears.into()));
    assert_eq!(la_forge(&mut t, l), 1);
    // Twice on the same permanent is one permanent; an opponent's permanent isn't yours.
    play(&mut t, P0, "Battlegrowth", Some(bears.into()));
    play(&mut t, P0, "Battlegrowth", Some(theirs.into()));
    assert_eq!(la_forge(&mut t, l), 1);
    // One an opponent put a counter on isn't one you did.
    let other = t.battlefield(P0, "Hill Giant");
    play(&mut t, P1, "Battlegrowth", Some(other.into()));
    assert_eq!(la_forge(&mut t, l), 1);
    // Counters your permanent enters with are put by you (CR 122.6a), as are the loyalty
    // counters of a cost.
    t.enter(P0, "Servant of the Scale");
    assert_eq!(la_forge(&mut t, l), 2);
    let ajani = t.battlefield(P0, "Ajani, Mentor of Heroes");
    t.activate(P0, ajani, 1, &[]).unwrap();
    t.resolve_all();
    assert_eq!(la_forge(&mut t, l), 3);
    // A permanent that left and came back is another object.
    t.g.move_object(bears, Zone::Exile, events::MoveCause::Effect, None);
    let now = t.g.current(bears);
    t.g.move_object(now, Zone::Battlefield, events::MoveCause::Effect, None);
    t.settle();
    assert_eq!(la_forge(&mut t, l), 2);
    // Next turn, none.
    t.advance_to(P1, Step::PrecombatMain);
    assert_eq!(la_forge(&mut t, l), 0);
}

#[test]
fn la_forge_counts_what_you_control_now_whatever_became_of_the_counters() {
    cr!("608.2h", "122.6");
    let mut t = TestGame::new(2);
    let l = t.battlefield(P0, "La Forge, Thoughtful as Ever");
    let theirs = t.battlefield(P1, "Grizzly Bears");
    play(&mut t, P0, "Battlegrowth", Some(theirs.into()));
    t.g.remove_counters(theirs.into(), P1P1, 1);
    assert_eq!(la_forge(&mut t, l), 0, "an opponent controls it");
    play(&mut t, P0, "Act of Treason", Some(theirs.into()));
    assert_eq!(la_forge(&mut t, l), 1, "you put a counter on it this turn");
}

// --- First Contact ----------------------------------------------------------------------

#[test]
fn first_contact_gains_life_only_as_your_first_spell() {
    cr!("601.2i", "608.2c", "701.17a");
    supported("First Contact");
    let mut t = TestGame::new(2);
    // An opponent's spells don't matter.
    play(&mut t, P1, "Shock", Some(P1.into()));
    let bears = t.library_top(P0, "Grizzly Bears");
    let fc = casts(&mut t, P0, "First Contact", None);
    t.answer_choose_moved(P0, &[bears.into()]);
    t.resolve_all();
    assert_eq!(t.life(P0), 22);
    assert!(t.in_hand(P0, "Grizzly Bears"));
    assert_eq!(t.graveyard_size(P0), 4, "three milled cards and the spell");
    assert!(t.zone(fc) != Zone::Stack);
    // The second isn't, this turn or another.
    play(&mut t, P0, "First Contact", None);
    assert_eq!(t.life(P0), 22);
    t.advance_to(P0, Step::Upkeep);
    play(&mut t, P0, "First Contact", None);
    assert_eq!(t.life(P0), 22);
}

#[test]
fn first_contact_after_a_countered_spell_and_copies() {
    cr!("701.6a", "707.10", "601.2i");
    // A countered spell was cast.
    let mut t = TestGame::new(2);
    let bolt = casts(&mut t, P0, "Lightning Bolt", Some(P1.into()));
    play(&mut t, P1, "Counterspell", Some(bolt.into()));
    play(&mut t, P0, "First Contact", None);
    assert_eq!(t.life(P0), 20);
    // One cast in an earlier turn too.
    let mut t = TestGame::new(2);
    play(&mut t, P0, "Lightning Bolt", Some(P1.into()));
    t.advance_to(P1, Step::PrecombatMain);
    play(&mut t, P0, "First Contact", None);
    assert_eq!(t.life(P0), 20);
    // A copy isn't cast, so it isn't a spell its controller has cast; the spell itself is,
    // with another cast after it.
    let mut t = TestGame::new(2);
    let fc = casts(&mut t, P0, "First Contact", None);
    casts(&mut t, P0, "Twincast", Some(fc.into()));
    t.resolve_all();
    assert_eq!(t.life(P0), 22);
    let mut t = TestGame::new(2);
    let fc = casts(&mut t, P0, "First Contact", None);
    casts(&mut t, P1, "Twincast", Some(fc.into()));
    t.resolve_all();
    assert_eq!((t.life(P0), t.life(P1)), (22, 20));
}

// --- All Good Things... -----------------------------------------------------------------

/// P0's Saga before its last chapter, with the cards named exiled by the ones before (without any,
/// those never happened).
fn saga_with(exile: &[&str]) -> (TestGame, ObjectId) {
    let mut t = TestGame::new(2);
    let saga = if exile.is_empty() {
        t.battlefield(P0, "All Good Things...")
    } else {
        t.enter(P0, "All Good Things...")
    };
    for (i, name) in exile.iter().enumerate() {
        if i > 0 {
            t.advance_to(P1, Step::Upkeep);
            t.advance_to(P0, Step::PrecombatMain);
        }
        exiles(&mut t, name);
    }
    three_lore_counters(&mut t, saga);
    (t, saga)
}

/// A chapter of the Saga on the stack exiles the card named from P0's hand.
fn exiles(t: &mut TestGame, name: &str) {
    let c = t.hand(P0, name);
    t.answer_choose(P0, &[c.into()]);
    t.resolve_all();
    t.clear_answers();
    assert_eq!(t.zone(c), Zone::Exile);
}

/// Skips the chapters before the last that haven't been.
fn three_lore_counters(t: &mut TestGame, saga: ObjectId) {
    let counters = &mut t.g.objects[saga.0 as usize].counters;
    counters.insert("lore".into(), 3);
    t.g.dirty = true;
}

/// What P0 gains by the last chapter, at their next turn, after `in_response`.
fn last_chapter(t: &mut TestGame, in_response: impl FnOnce(&mut TestGame)) -> i32 {
    let before = t.life(P0);
    t.advance_to(P1, Step::Upkeep);
    t.advance_to(P0, Step::PrecombatMain);
    t.settle();
    in_response(t);
    t.resolve_all();
    t.life(P0) - before
}

#[test]
fn all_good_things_gains_life_if_the_exiled_cards_share_a_card_type() {
    cr!("607.2a", "715.2b", "205.2a", "608.2c");
    ruling!(
        "All Good Things...",
        "check whatever cards are exiled with this Saga"
    );
    ruling!("All Good Things...", "The card types in Magic include");
    supported("All Good Things...");
    let gains = |exile: &[&str], life| {
        let (mut t, saga) = saga_with(exile);
        assert_eq!(last_chapter(&mut t, |_| ()), life, "{exile:?}");
        assert!(!t.on_battlefield(saga), "sacrificed after its last chapter");
    };
    // Creature: an artifact creature, a creature, and a land creature.
    gains(&["Ornithopter", "Grizzly Bears", "Dryad Arbor"], 10);
    gains(&["Ornithopter", "Grizzly Bears", "Sol Ring"], 0);
    // Each two share one, but not all three: creature, enchantment, artifact.
    gains(&["Memnite", "Nyxborn Wolf", "Bow of Nylea"], 0);
    // Battle, planeswalker, kindred, instant.
    gains(&["Invasion of Zendikar", "Invasion of Segovia"], 10);
    gains(&["Karn Liberated", "Chandra, Torch of Defiance"], 10);
    gains(&["Tarfire", "Bitterblossom"], 10);
    gains(&["Shock", "Lightning Bolt"], 10);
    // A supertype or a subtype isn't a card type: legendary, snow, Goblin, Vulcan, Faerie.
    gains(&["Isamaru, Hound of Konda", "Karakas"], 0);
    gains(&["Ohran Viper", "Snow-Covered Forest"], 0);
    gains(&["Tarfire", "Goblin Piker"], 0);
    gains(&["Xenobotanist", "Vulcan"], 0);
    gains(&["Bitterblossom", "Faerie Seer"], 0);
    // One card, or none.
    gains(&["Shock"], 10);
    gains(&[], 10);
}

#[test]
fn all_good_things_only_the_cards_still_exiled_with_that_saga() {
    cr!("607.2a", "608.2h", "400.7");
    ruling!(
        "All Good Things...",
        "perhaps because one or more exiled cards left exile"
    );
    // Taken out of exile in response, or before.
    let without = |gone: &[&str], in_response: bool| {
        let (mut t, _) = saga_with(&["Grizzly Bears", "Shock", "Forest"]);
        let leave = |t: &mut TestGame| {
            for name in gone {
                let of_that_name = |c: &&ObjectId| t.g.obj(**c).chars.name.as_str() == *name;
                let c = *t.g.exile.iter().find(of_that_name).unwrap();
                casts(t, P0, "Pull from Eternity", Some(c.into()));
                t.g.resolve_top();
            }
        };
        if in_response {
            last_chapter(&mut t, leave)
        } else {
            leave(&mut t);
            last_chapter(&mut t, |_| ())
        }
    };
    for in_response in [true, false] {
        assert_eq!(without(&["Shock"], in_response), 0);
        assert_eq!(without(&["Shock", "Forest"], in_response), 10);
        assert_eq!(
            without(&["Shock", "Forest", "Grizzly Bears"], in_response),
            10
        );
    }
    // Two of them, one with a creature card and one with a land card, and an instant card that
    // something else exiled.
    let (mut t, a) = saga_with(&["Grizzly Bears"]);
    t.exile(P0, "Shock");
    let b = t.enter(P0, "All Good Things...");
    exiles(&mut t, "Forest");
    three_lore_counters(&mut t, b);
    assert_eq!(last_chapter(&mut t, |_| ()), 20);
    assert!(!t.on_battlefield(a) && !t.on_battlefield(b));
}

// --- The Weaver King --------------------------------------------------------------------

#[test]
fn the_weaver_king_takes_a_creature_milled_this_turn_from_each_opponent() {
    cr!("701.17a", "400.7", "608.2c", "806.1");
    supported("The Weaver King");
    let mut t = TestGame::new(3);
    let king = t.battlefield(P0, "The Weaver King");
    // In a graveyard from elsewhere, or since an earlier turn.
    let old = t.graveyard(P1, "Serra Angel");
    let died = t.battlefield(P2, "Air Elemental");
    t.g.move_object(died, Zone::Graveyard(P2), events::MoveCause::Effect, None);
    // Milled earlier this turn, by another player's spell.
    let hill = t.library_top(P2, "Hill Giant");
    play(&mut t, P2, "Thought Scour", Some(P2.into()));
    let bears = t.library_top(P1, "Grizzly Bears");
    let bolt = t.library_top(P1, "Lightning Bolt");
    t.advance_to(P0, Step::BeginningOfCombat);
    declare(&mut t, &[(king, P1.into())]);
    t.advance_to(P0, Step::CombatDamage);
    t.resolve_all();
    assert_eq!(t.life(P1), 17);
    for c in [bears, hill] {
        assert!(t.on_battlefield(c));
        assert_eq!(t.obj_now(c).controller, P0);
    }
    assert!(!t.on_battlefield(old) && !t.on_battlefield(died));
    assert_eq!(t.zone(bolt), Zone::Graveyard(P1));
}

#[test]
fn the_weaver_king_you_choose_and_a_card_that_left_and_returned_isnt_there_from_the_library() {
    cr!("400.7", "608.2d");
    let mut t = TestGame::new(2);
    let king = t.battlefield(P0, "The Weaver King");
    let a = t.library_top(P1, "Grizzly Bears");
    let b = t.library_top(P1, "Serra Angel");
    let c = t.library_top(P1, "Hill Giant");
    t.advance_to(P0, Step::BeginningOfCombat);
    declare(&mut t, &[(king, P1.into())]);
    t.answer_choose_moved(P0, &[b.into()]);
    t.advance_to(P0, Step::CombatDamage);
    t.resolve_all();
    assert!(t.on_battlefield(b));
    let left = |t: &TestGame, c| t.zone(c) == Zone::Graveyard(P1);
    assert!(left(&t, a) && left(&t, c));
    // A creature card that was milled, then exiled and put back: a new object.
    let mut t = TestGame::new(2);
    let king = t.battlefield(P0, "The Weaver King");
    let a = t.library_top(P1, "Grizzly Bears");
    play(&mut t, P0, "Tome Scour", Some(P1.into()));
    let now = t.g.current(a);
    t.g.move_object(now, Zone::Exile, events::MoveCause::Effect, None);
    let now = t.g.current(a);
    t.g.move_object(now, Zone::Graveyard(P1), events::MoveCause::Effect, None);
    t.attack(&[(king, P1.into())], &[]);
    t.resolve_all();
    assert!(!t.on_battlefield(a));
}

// --- H.M.S. Bounty, Unlikely Timeship ----------------------------------------------------

/// Attacks P1 with the Bounty in P0's current turn.
fn bounty_attacks(t: &mut TestGame, b: ObjectId) {
    t.advance_to(P0, Step::BeginningOfCombat);
    declare(t, &[(b, P1.into())]);
    let hand = t.hand_size(P0);
    t.advance_to(P0, Step::CombatDamage);
    t.resolve_all();
    assert_eq!(t.hand_size(P0), hand + 1, "a card each time");
}

fn bounty(whale: bool) -> (TestGame, ObjectId) {
    let mut t = TestGame::new(2);
    let b = t.battlefield(P0, "H.M.S. Bounty, Unlikely Timeship");
    put(&mut t, b, "charge", 8);
    if whale {
        t.battlefield(P0, "Narwhal");
    }
    (t, b)
}

/// Whether the turn after the current one is P0's.
fn next_turn_is_p0s(t: &mut TestGame) -> bool {
    let n = t.g.turn.number;
    assert!(t.g.run_until(10_000, |g| g.turn.number > n));
    t.g.turn.active == P0
}

#[test]
fn hms_bounty_takes_an_extra_turn_until_you_have_begun_one() {
    cr!("500.7", "608.2c");
    supported("H.M.S. Bounty, Unlikely Timeship");
    let (mut t, b) = bounty(false);
    bounty_attacks(&mut t, b);
    assert!(!next_turn_is_p0s(&mut t), "no Whale");
    let (mut t, b) = bounty(true);
    // Another player's extra turn isn't yours.
    play(&mut t, P0, "Time Warp", Some(P1.into()));
    bounty_attacks(&mut t, b);
    assert!(
        next_turn_is_p0s(&mut t),
        "the most recently created is first"
    );
    bounty_attacks(&mut t, b);
    assert!(!next_turn_is_p0s(&mut t), "you've begun one");
    t.advance_to(P0, Step::Upkeep);
    bounty_attacks(&mut t, b);
    assert!(!next_turn_is_p0s(&mut t));
}

#[test]
fn hms_bounty_a_skipped_extra_turn_isnt_begun() {
    cr!("614.10", "500.7");
    ruling!(
        "H.M.S. Bounty, Unlikely Timeship",
        "you didn't begin that extra turn"
    );
    let (mut t, b) = bounty(true);
    let s = t.battlefield(P1, "Stranglehold");
    bounty_attacks(&mut t, b);
    assert!(!next_turn_is_p0s(&mut t), "skipped");
    t.g.move_object(s, Zone::Exile, events::MoveCause::Effect, None);
    bounty_attacks(&mut t, b);
    assert!(next_turn_is_p0s(&mut t), "none begun so far");
    bounty_attacks(&mut t, b);
    assert!(!next_turn_is_p0s(&mut t), "begun by now");
    // One begun because of another card.
    let (mut t, b) = bounty(true);
    play(&mut t, P0, "Time Walk", None);
    assert!(next_turn_is_p0s(&mut t));
    bounty_attacks(&mut t, b);
    assert!(!next_turn_is_p0s(&mut t));
}

#[test]
fn hms_bounty_remembers_through_copies_of_the_game_and_forgets_in_a_new_one() {
    cr!("728.1", "730.1");
    let (mut t, b) = bounty(true);
    play(&mut t, P0, "Time Walk", None);
    assert!(next_turn_is_p0s(&mut t));
    assert_eq!(t.g.player(P0).extra_turns_begun, 1);
    let copy = t.g.clone();
    assert_eq!(copy.player(P0).extra_turns_begun, 1);
    bounty_attacks(&mut t, b);
    // A subgame, and a game restarted, have no history.
    assert_eq!(
        subgame::begin(&mut t.g.clone())
            .game
            .player(P0)
            .extra_turns_begun,
        0
    );
    let k = t.battlefield(P0, "Karn Liberated");
    t.g.objects[k.0 as usize]
        .counters
        .insert("loyalty".into(), 14);
    t.advance_to(P0, Step::PostcombatMain);
    t.activate(P0, k, 2, &[]).unwrap();
    t.g.resolve_top();
    assert_eq!(t.g.player(P0).extra_turns_begun, 0);
}

// --- Sahir, Visitor in Darkness ----------------------------------------------------------

/// A game with P0's Sahir.
fn sahir() -> (TestGame, ObjectId) {
    let mut t = TestGame::new(2);
    let s = t.battlefield(P0, "Sahir, Visitor in Darkness");
    (t, s)
}

fn tap(t: &mut TestGame, p: PlayerId, land: ObjectId) {
    t.activate(p, land, 0, &[]).unwrap();
    t.resolve_all();
    t.clear_answers();
}

#[test]
fn sahir_one_damage_triggers_once_and_the_second_resolution_draws() {
    cr!("120.3a", "603.2", "603.2c", "608.2c");
    release_note!("Sahir, Visitor in Darkness", "d53e9de6");
    let (mut t, s) = sahir();
    let a = t.battlefield(P0, "City of Brass");
    let b = t.battlefield(P0, "City of Brass");
    let c = t.battlefield(P0, "City of Brass");
    tap(&mut t, P0, a);
    assert_eq!(
        (t.life(P0), t.counters(s, P1P1), t.hand_size(P0)),
        (19, 1, 0)
    );
    tap(&mut t, P0, b);
    assert_eq!(
        (t.life(P0), t.counters(s, P1P1), t.hand_size(P0)),
        (18, 2, 1)
    );
    // The third time isn't the second.
    tap(&mut t, P0, c);
    assert_eq!(
        (t.life(P0), t.counters(s, P1P1), t.hand_size(P0)),
        (17, 3, 1)
    );
    // The count starts again each turn.
    t.advance_to(P1, Step::PrecombatMain);
    let hand = t.hand_size(P0);
    t.g.objects[a.0 as usize].tapped = false;
    tap(&mut t, P0, a);
    assert_eq!((t.counters(s, P1P1), t.hand_size(P0)), (4, hand));
}

#[test]
fn sahir_life_lost_to_your_spells_and_abilities() {
    cr!("119.3", "119.4", "603.2");
    let (mut t, s) = sahir();
    // Two life isn't one.
    play(&mut t, P0, "Night's Whisper", None);
    assert_eq!((t.life(P0), t.counters(s, P1P1)), (18, 0));
    // A cost: the ability it activates causes you to pay (and so to lose) the life.
    let delta = t.battlefield(P0, "Polluted Delta");
    t.activate(P0, delta, 0, &[]).unwrap();
    t.settle();
    assert_eq!((t.life(P0), t.stack_len()), (17, 2));
    t.resolve_all();
    assert_eq!(t.counters(s, P1P1), 1);
    // Resolving triggered abilities of yours: one has you lose 1 life, and Sahir's first deals
    // you 1 damage.
    t.battlefield(P0, "Phyrexian Arena");
    t.advance_to(P0, Step::Upkeep);
    t.resolve_all();
    assert_eq!((t.life(P0), t.counters(s, P1P1)), (15, 3));
    // An opponent's ability, and an opponent's source.
    t.battlefield(P1, "Blood Seeker");
    t.enter(P0, "Grizzly Bears");
    t.answer_yes(P1, true);
    t.resolve_all();
    assert_eq!((t.life(P0), t.counters(s, P1P1)), (14, 3));
    play(&mut t, P1, "Gut Shot", Some(P0.into()));
    assert_eq!((t.life(P0), t.counters(s, P1P1)), (13, 3));
    // Your source, dealing 1 to another player.
    play(&mut t, P0, "Gut Shot", Some(P1.into()));
    assert_eq!(t.counters(s, P1P1), 3);
}

/// Life paid for an alternative cost. (Jess Dunks of Wizards on this and on a fetch land, Aug 11,
/// 2026: docs/wizards-answers/index.tsv, 3mst4m652l22f.)
#[test]
fn sahir_life_paid_for_an_alternative_cost() {
    cr!("119.4", "118.9", "603.2");
    interp!("modified-event-caused-only-by-a-resolving-spell-or-ability");
    let (mut t, s) = sahir();
    let shock = casts(&mut t, P1, "Shock", Some(P1.into()));
    let force = t.hand(P0, "Force of Will");
    t.hand(P0, "Opt");
    let ways = t.cast_options(P0, force).into_iter().map(|o| o.method);
    let alternative = |m: &CastMethod| matches!(m, CastMethod::Alternative(_));
    let way = ways
        .into_iter()
        .find(alternative)
        .expect("1 life and a blue card");
    t.cast(P0, force).method(way).target(shock).go();
    t.settle();
    assert_eq!((t.life(P0), t.stack_len()), (19, 3));
    t.resolve_all();
    assert_eq!(t.counters(s, P1P1), 1);
    assert_eq!((t.life(P0), t.life(P1)), (19, 20));
}

#[test]
fn sahir_the_amounts_are_those_dealt_and_lost() {
    cr!("120.4b", "120.4c", "614.6");
    // Two damage from a doubled 1: neither.
    let (mut t, s) = sahir();
    t.battlefield(P0, "Furnace of Rath");
    let city = t.battlefield(P0, "City of Brass");
    tap(&mut t, P0, city);
    assert_eq!((t.life(P0), t.counters(s, P1P1)), (18, 0));
    // One damage, two life lost: the damage is still 1.
    let (mut t, s) = sahir();
    t.battlefield(P1, "Bloodletter of Aclazotz");
    let city = t.battlefield(P0, "City of Brass");
    t.advance_to(P1, Step::PrecombatMain);
    tap(&mut t, P0, city);
    assert_eq!((t.life(P0), t.counters(s, P1P1)), (18, 1));
    // One life lost for one paid, doubled: not 1.
    let delta = t.battlefield(P0, "Polluted Delta");
    t.activate(P0, delta, 0, &[]).unwrap();
    t.resolve_all();
    assert_eq!((t.life(P0), t.counters(s, P1P1)), (16, 1));
}

// --- Matoc, Lavamancer -------------------------------------------------------------------

/// A game with P0's Matoc, five known cards on top of P0's library.
fn matoc() -> TestGame {
    let mut t = TestGame::new(2);
    t.battlefield(P0, "Matoc, Lavamancer");
    for _ in 0..5 {
        t.library_top(P0, "Plains");
    }
    t
}

fn exiled(t: &TestGame) -> usize {
    find_all(t, "Plains", Zone::Exile).len()
}

#[test]
fn matoc_one_trigger_for_each_source_that_deals_exactly_two() {
    cr!("603.2c", "603.4", "120.3e", "608.2f");
    release_note!("Matoc, Lavamancer", "d27f6e85");
    supported("Matoc, Lavamancer");
    let mut t = matoc();
    for p in [P0, P1] {
        t.battlefield(p, "Hill Giant");
        t.battlefield(p, "Hill Giant");
    }
    play(&mut t, P0, "Volcanic Fallout", None);
    assert_eq!(exiled(&t), 1, "2 to everything at once");
    // 3, 1 and 1, or 2 by an opponent's source.
    let mut t = matoc();
    let giant = t.battlefield(P1, "Hill Giant");
    play(&mut t, P0, "Lightning Bolt", Some(P1.into()));
    let split = [Entity::from(P1), giant.into()];
    let c = t.hand(P0, "Electrolyze");
    rich(&mut t, P0);
    t.answer(P0, DecisionKind::Divide, Answer::Numbers(vec![1, 1]));
    t.cast(P0, c).targets(&split).go();
    t.resolve_all();
    play(&mut t, P1, "Shock", Some(P1.into()));
    assert_eq!((t.life(P1), exiled(&t)), (14, 0));
    // The whole 2 to one of them.
    play(&mut t, P0, "Electrolyze", Some(P1.into()));
    assert_eq!(exiled(&t), 1);
}

#[test]
fn matoc_combat_damage_by_several_creatures() {
    cr!("510.2", "603.2c", "702.19b");
    // Two 2/2s: two sources. The Hill Giant deals 3.
    let mut t = matoc();
    let a = t.battlefield(P0, "Grizzly Bears");
    let b = t.battlefield(P0, "Grizzly Bears");
    let c = t.battlefield(P0, "Hill Giant");
    t.attack(&[(a, P1.into()), (b, P1.into()), (c, P1.into())], &[]);
    t.resolve_all();
    assert_eq!((t.life(P1), exiled(&t)), (13, 2));
    // A 6/4 with trample: 2 to the blocker and 4 to the player.
    let mut t = matoc();
    let giant = t.battlefield(P0, "Craw Giant");
    let bear = t.battlefield(P1, "Grizzly Bears");
    t.answer(P0, DecisionKind::Damage, Answer::Numbers(vec![2, 4]));
    t.attack(&[(giant, P1.into())], &[(bear, giant)]);
    t.resolve_all();
    assert_eq!((t.life(P1), exiled(&t)), (16, 1));
}

#[test]
fn matoc_the_damage_as_it_was_dealt() {
    cr!("120.4b", "614.1a", "615.1");
    let mut t = matoc();
    t.battlefield(P1, "Urza's Armor");
    play(&mut t, P0, "Lightning Bolt", Some(P1.into()));
    assert_eq!((t.life(P1), exiled(&t)), (18, 1), "3 less 1");
    play(&mut t, P0, "Shock", Some(P1.into()));
    assert_eq!((t.life(P1), exiled(&t)), (17, 1), "2 less 1");
    let mut t = matoc();
    t.battlefield(P0, "Furnace of Rath");
    play(&mut t, P0, "Gut Shot", Some(P1.into()));
    assert_eq!((t.life(P1), exiled(&t)), (18, 1), "1 doubled");
    play(&mut t, P0, "Shock", Some(P1.into()));
    assert_eq!((t.life(P1), exiled(&t)), (14, 1), "2 doubled");
    // All of the damage is dealt, though 1 is lethal.
    let mut t = matoc();
    let elf = t.battlefield(P1, "Llanowar Elves");
    play(&mut t, P0, "Shock", Some(elf.into()));
    assert_eq!(exiled(&t), 1);
}

#[test]
fn matoc_plays_the_card_until_the_end_of_your_next_turn() {
    cr!("305.1", "601.3", "611.2a");
    release_note!("Matoc, Lavamancer", "096ef4db");
    let mut t = TestGame::new(2);
    let m = t.battlefield(P0, "Matoc, Lavamancer");
    let forest = t.library_top(P0, "Forest");
    t.graveyard(P0, "Opt");
    t.graveyard(P0, "Opt");
    t.lands(P0, "Mountain", 2);
    // Its own ability deals 2 to another target.
    t.activate(P0, m, 0, &[P1.into()]).unwrap();
    t.settle();
    let from = t.g.current(forest);
    assert_eq!(t.g.obj(from).zone, Zone::Library(P0));
    t.resolve_all();
    let forest = t.g.current(forest);
    assert_eq!(t.g.obj(forest).zone, Zone::Exile);
    // A land only in a main phase with an empty stack.
    let c = t.hand(P0, "Shock");
    t.cast(P0, c).target(P1).go();
    assert!(t.play_land(P0, forest).is_err());
    t.resolve_all();
    t.advance_to(P1, Step::PrecombatMain);
    assert!(t.play_land(P0, forest).is_err());
    t.advance_to(P0, Step::PostcombatMain);
    let now = t.g.clone();
    t.play_land(P0, forest).unwrap();
    assert!(t.on_battlefield(forest));
    // Not after that turn.
    t.g = now;
    t.advance_to(P1, Step::Upkeep);
    t.advance_to(P0, Step::PrecombatMain);
    assert!(t.play_land(P0, forest).is_err());
    // A card that's cast, for its mana cost.
    let mut t = TestGame::new(2);
    t.battlefield(P0, "Matoc, Lavamancer");
    let opt = t.library_top(P0, "Opt");
    let island = t.lands(P0, "Island", 1)[0];
    play_shock(&mut t);
    let opt = t.g.current(opt);
    assert_eq!(t.g.obj(opt).zone, Zone::Exile);
    t.g.objects[island.0 as usize].tapped = true;
    assert!(t.cast(P0, opt).try_go().is_err());
    t.g.objects[island.0 as usize].tapped = false;
    t.cast(P0, opt).go();
    assert!(t.obj_now(island).tapped);
}

/// P0 has Shock deal 2 damage to P1, with a Mountain that is tapped for it.
fn play_shock(t: &mut TestGame) {
    t.lands(P0, "Mountain", 1);
    let c = t.hand(P0, "Shock");
    t.cast(P0, c).target(P1).go();
    t.resolve_all();
}

// --- The Madcap Jester -------------------------------------------------------------------

#[test]
fn the_madcap_jester_plays_what_the_opponents_exiled() {
    cr!("603.2c", "601.3", "609.4b", "508.1");
    release_note!("The Madcap Jester", "99212ada");
    supported("The Madcap Jester");
    let mut t = TestGame::new(3);
    let j = t.battlefield(P0, "The Madcap Jester");
    let mine = t.library_top(P0, "Opt");
    let bears = t.library_top(P1, "Grizzly Bears");
    let forest = t.library_top(P2, "Forest");
    t.lands(P0, "Island", 2);
    t.advance_to(P0, Step::BeginningOfCombat);
    declare(&mut t, &[(j, P1.into())]);
    t.advance_to(P0, Step::DeclareAttackers);
    t.resolve();
    assert_eq!(t.stack_len(), 2, "one for each opponent's library");
    t.resolve_all();
    assert_eq!(t.zone(mine), Zone::Library(P0));
    // Its timing and its cost, with mana of any type.
    let bears = t.g.current(bears);
    let forest = t.g.current(forest);
    assert!(t.cast(P0, bears).try_go().is_err(), "in combat");
    t.advance_to(P0, Step::PostcombatMain);
    t.play_land(P0, forest).unwrap();
    let f = t.g.current(forest);
    t.g.objects[f.0 as usize].tapped = true;
    t.cast(P0, bears).go();
    t.resolve_all();
    assert!(t.on_battlefield(bears) && t.on_battlefield(forest));
    assert_eq!(t.obj_now(bears).controller, P0);
    let lands = t.named_on_battlefield("Island");
    assert!(lands.iter().all(|l| t.g.obj(*l).tapped));
}

#[test]
fn the_madcap_jester_whose_spell_whose_library() {
    cr!("614.6", "603.2c", "400.7");
    let mut t = TestGame::new(2);
    t.battlefield(P0, "The Madcap Jester");
    t.battlefield(P0, "Leyline of the Void");
    // Milled cards exiled instead: your spell exiled them from the library; one trigger.
    let bears = t.library_top(P1, "Grizzly Bears");
    let opt = t.library_top(P1, "Opt");
    casts(&mut t, P0, "Tome Scour", Some(P1.into()));
    t.resolve();
    assert_eq!(t.stack_len(), 1);
    // One leaves exile before the ability resolves: it isn't one of "those cards" any more.
    let gone = t.g.current(opt);
    t.g.move_object(gone, Zone::Graveyard(P1), events::MoveCause::Effect, None);
    let gone = t.g.current(opt);
    t.g.move_object(gone, Zone::Exile, events::MoveCause::Effect, None);
    t.resolve_all();
    let (bears, opt) = (t.g.current(bears), t.g.current(opt));
    let can = |t: &mut TestGame, c| {
        let was = t.g.clone();
        let ok = t.cast(P0, c).try_go().is_ok();
        t.g = was;
        ok
    };
    assert!(can(&mut t, bears));
    assert!(!can(&mut t, opt));
    // Until the end of your next turn.
    t.advance_to(P1, Step::PrecombatMain);
    t.advance_to(P0, Step::PrecombatMain);
    assert!(can(&mut t, bears));
    t.advance_to(P1, Step::PrecombatMain);
    t.advance_to(P0, Step::PrecombatMain);
    assert!(!can(&mut t, bears));
    // An opponent's spell, or your own library: nothing.
    casts(&mut t, P1, "Thought Scour", Some(P1.into()));
    t.resolve();
    assert_eq!(t.stack_len(), 0);
    t.battlefield(P0, "Rest in Peace");
    casts(&mut t, P0, "Tome Scour", Some(P0.into()));
    t.resolve();
    assert_eq!(t.stack_len(), 0);
}

// --- Kai Winn, Faithless Leader ----------------------------------------------------------

fn kai(name: &str) -> TestGame {
    let mut t = TestGame::new(2);
    t.answer(P0, DecisionKind::Name, Answer::Text(name.into()));
    t.enter(P0, "Kai Winn, Faithless Leader");
    t.settle();
    t
}

#[test]
fn kai_winn_spells_and_abilities_with_the_chosen_name() {
    cr!("201.4a", "602.2", "605.3a", "601.2i");
    supported("Kai Winn, Faithless Leader");
    let mut t = kai("Shock");
    casts(&mut t, P1, "Shock", Some(P0.into()));
    t.resolve();
    assert_eq!(t.life(P1), 17, "before the spell resolves");
    t.resolve_all();
    play(&mut t, P1, "Lightning Bolt", Some(P0.into()));
    play(&mut t, P0, "Shock", Some(P1.into()));
    assert_eq!(t.life(P1), 15);
    // A mana ability is an activated ability of the source.
    let mut t = kai("Sol Ring");
    let ring = t.battlefield(P1, "Sol Ring");
    t.activate(P1, ring, 0, &[]).unwrap();
    t.resolve_all();
    assert_eq!(t.life(P1), 17);
    // A source anywhere: a card cycled from a hand.
    let mut t = kai("Street Wraith");
    let w = t.hand(P1, "Street Wraith");
    t.activate(P1, w, 0, &[]).unwrap();
    t.resolve_all();
    assert_eq!(t.life(P1), 15, "2 for cycling, 3 for Kai Winn");
    let asked = t.asked();
    assert!(asked
        .iter()
        .any(|(p, d)| *p == P0 && matches!(d, Decision::NameCard { .. })));
    // "Choose a nonland card name": a land card's can't be chosen.
    let mut t = kai("Mishra's Factory");
    let f = t.battlefield(P1, "Mishra's Factory");
    t.activate(P1, f, 0, &[]).unwrap();
    t.resolve_all();
    assert_eq!(t.life(P1), 20);
}
