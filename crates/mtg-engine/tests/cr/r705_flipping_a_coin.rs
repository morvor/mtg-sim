//! CR 705: flipping a coin.

use crate::r703_common::*;
use mtg_engine::ability::*;
use mtg_engine::decision::Decision;
use mtg_engine::dice::CoinFlip;
use mtg_engine::events::Event;
use mtg_engine::object::Zone;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::types::*;
use mtg_engine::*;

/// The coin flips of this turn: (player, heads, won, lost).
fn flips(t: &TestGame) -> Vec<(PlayerId, bool, bool, bool)> {
    t.turn_events
        .iter()
        .filter_map(|e| match e {
            Event::CoinFlipped {
                player,
                won,
                lost,
                heads,
            } => Some((*player, *heads, *won, *lost)),
            _ => None,
        })
        .collect()
}

fn load(t: &mut TestGame, heads: &[bool]) {
    t.g.dice.loaded_coins.extend(heads.iter().copied());
}

fn calls_asked(t: &TestGame) -> Vec<PlayerId> {
    t.asked()
        .into_iter()
        .filter(|(_, d)| {
            matches!(d, Decision::ChooseOption { prompt, .. } if prompt == "Call the coin flip")
        })
        .map(|(p, _)| p)
        .collect()
}

/// "Flip a coin. If the coin comes up heads, you gain 3 life. If it comes up tails, you
/// lose 1 life."
fn heads_or_tails() -> CardDef {
    oracle_card(
        "Toss",
        "Instant",
        "{0}",
        None,
        "Flip a coin. If the coin comes up heads, you gain 3 life. If it comes up tails, you lose 1 life.",
    )
}

#[test]
fn a_coin_has_two_equally_likely_sides_heads_and_tails() {
    cr!("705.1");
    let mut t = TestGame::new(2);
    let mut spec = CoinFlip::new();
    spec.call = false;
    spec.count = Value::c(400);
    run_effect(&mut t, P0, None, Effect::FlipCoins(Box::new(spec)), &[]);
    let f = flips(&t);
    assert_eq!(f.len(), 400);
    let heads = f.iter().filter(|x| x.1).count();
    // Both outcomes, in roughly equal numbers (400 fair flips: 200 ± 60 is > 4 sigma).
    assert!((140..=260).contains(&heads), "{heads} heads");
}

#[test]
fn the_flipper_calls_the_flip_and_only_they_win_or_lose() {
    cr!("705.2");
    rulesguru!(1022);
    ruling!(
        "Chance Encounter",
        "You can only win a coin flip if you are the player flipping the coin. Your opponent losing a flip does not count as you winning one."
    );
    ruling!(
        "Zndrsplt, Eye of Wisdom",
        "only the player who flipped the coin wins or loses the flip. If that player loses the flip, nobody wins the flip."
    );
    supported("Stitch in Time");
    supported("Chance Encounter");
    let mut t = TestGame::new(2);
    let mine = t.battlefield(P0, "Chance Encounter");
    let theirs = t.battlefield(P1, "Chance Encounter");
    t.lands(P0, "Island", 2);
    t.lands(P0, "Mountain", 2);
    // P0 calls heads and the coin comes up heads: P0 wins the flip.
    t.answer(P0, DecisionKind::Option, Answer::Index(0));
    load(&mut t, &[true]);
    let stitch = t.hand(P0, "Stitch in Time");
    t.cast(P0, stitch).go();
    t.resolve_all();
    assert_eq!(calls_asked(&t), vec![P0]);
    assert_eq!(flips(&t), vec![(P0, true, true, false)]);
    assert_eq!(t.g.extra_turns, vec![P0]);
    assert_eq!(t.counters(mine, "luck"), 1);
    // P0 calls tails and the coin comes up heads: P0 loses; nobody wins.
    t.answer(P0, DecisionKind::Option, Answer::Index(1));
    load(&mut t, &[true]);
    t.lands(P0, "Island", 2);
    t.lands(P0, "Mountain", 1);
    let stitch = t.hand(P0, "Stitch in Time");
    t.cast(P0, stitch).go();
    t.resolve_all();
    assert_eq!(flips(&t)[1], (P0, true, false, true));
    assert_eq!(t.g.extra_turns, vec![P0]);
    assert_eq!(t.counters(mine, "luck"), 1);
    assert_eq!(t.counters(theirs, "luck"), 0);
}

#[test]
fn a_flip_that_cares_only_about_heads_or_tails_has_no_call_winner_or_loser() {
    cr!("705.2");
    ruling!(
        "Zndrsplt, Eye of Wisdom",
        "If an effect has a player flip a coin but refers to whether the flip came up heads or tails, that flip has no winner or loser."
    );
    let mut t = TestGame::new(2);
    let mine = t.battlefield(P0, "Chance Encounter");
    load(&mut t, &[true, false]);
    cast_and_resolve(&mut t, P0, heads_or_tails(), &[]);
    assert_eq!(t.life(P0), 23);
    cast_and_resolve(&mut t, P0, heads_or_tails(), &[]);
    assert_eq!(t.life(P0), 22);
    assert!(calls_asked(&t).is_empty());
    assert_eq!(
        flips(&t),
        vec![(P0, true, false, false), (P0, false, false, false)]
    );
    assert_eq!(t.counters(mine, "luck"), 0);
}

#[test]
fn an_effect_can_fix_the_result_and_winner_of_a_flip() {
    cr!("705.3");
    ruling!(
        "Edgar, King of Figaro",
        "Ignore the actual results of the coin or coins flipped when applying Edgar's last ability."
    );
    ruling!(
        "Edgar, King of Figaro",
        "Edgar's last ability can cause you to win coin flips that would ordinarily have no winner."
    );
    supported("Edgar, King of Figaro");
    let mut t = TestGame::new(2);
    t.battlefield(P0, "Edgar, King of Figaro");
    let luck = t.battlefield(P0, "Chance Encounter");
    // The first flip this turn: the coin comes up tails, but it's treated as heads, and
    // P0 wins a flip that couldn't otherwise be won.
    load(&mut t, &[false, false]);
    cast_and_resolve(&mut t, P0, heads_or_tails(), &[]);
    assert_eq!(t.life(P0), 23);
    assert_eq!(flips(&t), vec![(P0, true, true, false)]);
    assert_eq!(t.counters(luck, "luck"), 1);
    // Only the first time each turn.
    cast_and_resolve(&mut t, P0, heads_or_tails(), &[]);
    assert_eq!(t.life(P0), 22);
    assert_eq!(flips(&t)[1], (P0, false, false, false));
}

/// A coin flipped for each of several players, creatures or age counters: all of them at once, so
/// Edgar has them all come up heads. (Matt Tabak of Wizards, on Fighting Chance, Mutalith Vortex
/// Beast and Karplusan Minotaur: `docs/wizards-answers/index.tsv`, 3n4sgjf7xxk2y, 3mowdnvozdc2t,
/// 3mowdjupbgs2t.)
#[test]
fn coins_flipped_for_each_of_several_things_are_flipped_the_first_time() {
    cr!("705.3", "608.2f", "702.24a");
    interp!("cost-for-each-age-counter-is-one-event");
    ruling!(
        "Edgar, King of Figaro",
        "If an effect tells you to flip multiple coins at once"
    );
    let won = |n: usize| vec![(P0, true, true, false); n];
    let lost = |n: usize| vec![(P0, false, false, true); n];
    // "Flip a coin for each opponent you have."
    supported("Mutalith Vortex Beast");
    let mut t = TestGame::new(4);
    t.battlefield(P0, "Edgar, King of Figaro");
    for _ in 0..3 {
        t.library_top(P0, "Island");
    }
    load(&mut t, &[false; 6]);
    t.enter(P0, "Mutalith Vortex Beast");
    t.resolve_all();
    assert_eq!((flips(&t), t.hand_size(P0)), (won(3), 3));
    assert_eq!([P1, P2, P3].map(|p| t.life(p)), [20; 3]);
    // Only the first time.
    t.enter(P0, "Mutalith Vortex Beast");
    t.resolve_all();
    assert_eq!((flips(&t)[3..].to_vec(), t.hand_size(P0)), (lost(3), 3));
    assert_eq!([P1, P2, P3].map(|p| t.life(p)), [17; 3]);
    // "Flip a coin for each creature that isn't a Demon, Devil, or Imp. Destroy each creature
    // whose coin comes up tails."
    supported("Rakdos, the Showstopper");
    for edgar in [true, false] {
        let mut t = TestGame::new(2);
        if edgar {
            t.battlefield(P0, "Edgar, King of Figaro");
        }
        let bears = [P0, P1, P1].map(|p| t.battlefield(p, "Grizzly Bears"));
        load(&mut t, &[false; 4]);
        t.enter(P0, "Rakdos, the Showstopper");
        t.resolve_all();
        let heads = flips(&t).iter().map(|f| f.1).collect::<Vec<_>>();
        assert_eq!(heads, vec![edgar; 3 + usize::from(edgar)]);
        assert_eq!(bears.map(|b| t.on_battlefield(b)), [edgar; 3]);
    }
    // "Cumulative upkeep—Flip a coin.", with three age counters, unless a coin was flipped before.
    supported("Karplusan Minotaur");
    for before in [false, true] {
        let mut t = TestGame::new(2);
        t.battlefield(P0, "Edgar, King of Figaro");
        let minotaur = t.battlefield(P0, "Karplusan Minotaur");
        t.g.add_counters(minotaur.into(), "age", 2, None);
        t.advance_to(P1, Step::Upkeep);
        t.advance_to(P0, Step::Upkeep);
        t.settle();
        load(&mut t, &[false; 4]);
        let mut expected = won(1);
        if before {
            let toss = t.custom(P0, heads_or_tails(), Zone::Hand(P0));
            t.cast(P0, toss).go();
            t.resolve();
            assert_eq!(flips(&t), expected);
            expected.extend(lost(3));
        } else {
            expected = won(3);
        }
        t.answer_yes(P0, true);
        for _ in 0..3 {
            t.answer_targets(if before { P1 } else { P0 }, &[P1.into()]);
        }
        t.resolve_all();
        assert_eq!(flips(&t), expected);
        assert!(t.on_battlefield(minotaur));
    }
}

/// Coins flipped at the same time are all called and flipped before one of any two is ignored:
/// those of one instruction and those paid for each of several age counters.
#[test]
fn which_coins_are_ignored_is_chosen_when_all_are_flipped() {
    cr!("705.2", "702.24a");
    interp!("cost-for-each-age-counter-is-one-event");
    let mut t = TestGame::new(2);
    t.battlefield(P0, "Krark's Thumb");
    let minotaur = t.battlefield(P0, "Karplusan Minotaur");
    t.g.add_counters(minotaur.into(), "age", 2, None);
    t.advance_to(P1, Step::Upkeep);
    t.advance_to(P0, Step::Upkeep);
    t.settle();
    load(&mut t, &[true, false, false, false, true, true]);
    let from = t.asked().len();
    t.answer_yes(P0, true);
    t.resolve();
    let asked = t.asked().split_off(from);
    let asked = asked.iter().filter_map(|(_, d)| match d {
        Decision::ChooseOption { prompt, .. } => Some(prompt.starts_with("Call")),
        _ => None,
    });
    assert_eq!(
        asked.collect::<Vec<_>>(),
        [true, true, true, false, false, false]
    );
    assert_eq!(
        flips(&t).iter().map(|f| f.1).collect::<Vec<_>>(),
        [true, false, true]
    );
}

#[test]
fn flipping_two_coins_and_ignoring_one() {
    cr!("705.2");
    supported("Krark's Thumb");
    let mut t = TestGame::new(2);
    t.battlefield(P0, "Krark's Thumb");
    let luck = t.battlefield(P0, "Chance Encounter");
    // P0 calls heads; two coins come up tails then heads; P0 keeps the winning one. The
    // ignored flip never happened.
    load(&mut t, &[false, true]);
    t.lands(P0, "Island", 2);
    t.lands(P0, "Mountain", 2);
    let stitch = t.hand(P0, "Stitch in Time");
    t.cast(P0, stitch).go();
    t.resolve_all();
    assert_eq!(flips(&t), vec![(P0, true, true, false)]);
    assert_eq!(t.g.extra_turns, vec![P0]);
    assert_eq!(t.counters(luck, "luck"), 1);
    let _ = Zone::Battlefield;
}

#[test]
fn a_flip_triggers_abilities_before_the_instructions_for_its_result() {
    cr!("603.2", "608.2c", "705.2");
    // "Flip a coin. If you win the flip, destroy all creatures with power 2 or less. If you
    // lose the flip, destroy all creatures with power 3 or greater."
    for (win, name, foe) in [
        (true, "Zndrsplt, Eye of Wisdom", "Hill Giant"),
        (false, "Karplusan Minotaur", "Grizzly Bears"),
    ] {
        let mut t = TestGame::new(2);
        let c = t.battlefield(P0, name);
        let foe = t.battlefield(P1, foe);
        t.lands(P0, "Mountain", 3);
        let spell = t.hand(P0, "Puppet's Verdict");
        load(&mut t, &[win]);
        t.cast(P0, spell).go();
        t.answer_targets(P1, &[Entity::Player(P0)]);
        t.resolve();
        assert_eq!(
            [c, foe].map(|x| t.zone(t.g.current(x)) == Zone::Battlefield),
            [false, true]
        );
        // "Whenever a player wins a coin flip, draw a card.", "Whenever you lose a coin flip,
        // this creature deals 1 damage to any target of an opponent's choice.": the creature
        // was still on the battlefield as the flip was won or lost.
        assert_eq!(t.g.stack.len(), 1, "{name}");
        let hand = t.hand_size(P0);
        t.resolve_all();
        assert_eq!(t.hand_size(P0), hand + win as usize);
        assert_eq!([t.life(P0), t.life(P1)], [20 - !win as i32, 20]);
    }
}
