//! cards7-history: X changed on the stack and who looks at it when (Glava), several players paying
//! for a spell (Yume and assist), contracts with several creditors and debtors (Miss Highwater),
//! and mana spent on a bestowed creature (The Unluckiest Planeswalker).

use super::history_7::{play, put, P1P1};
use super::history_7_grants::{contract, glava, highwater, lose, p0_tokens, untapped_lands};
use super::libraries_7::{asked, rich};
use super::structure_seed_common::{count_named, declare};
use mtg_engine::decision::{Action, Answer, Decision};
use mtg_engine::game::GameConfig;
use mtg_engine::keywords::KeywordKind;
use mtg_engine::object::CastMethod;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::types::CardType;
use mtg_engine::*;

// --- Glava, Five-Advents Mage -------------------------------------------------------------------

/// Activates the ability `idx` of `id` with `x`, P0 having plenty of mana.
fn with_x(t: &mut TestGame, id: ObjectId, idx: usize, x: i64, targets: &[Entity]) -> ObjectId {
    rich(t, P0);
    rich(t, P0);
    t.answer(P0, DecisionKind::X, Answer::Number(x));
    if !targets.is_empty() {
        t.answer_targets(P0, targets);
    }
    let a = t.activate(P0, id, idx, &[]).unwrap().unwrap();
    t.clear_answers();
    a
}

/// What `measure` finds with each order of the two abilities that trigger as `act` puts a spell
/// or ability on the stack (Glava's and another), Glava's being used: the lesser first.
fn either_order<T: Ord>(
    act: impl Fn(&mut TestGame) -> ObjectId,
    measure: impl Fn(&TestGame, ObjectId) -> T,
) -> [T; 2] {
    let mut both = [vec![0, 1], vec![1, 0]].map(|order| {
        let mut t = glava();
        for _ in 0..8 {
            t.library_top(P0, "Forest");
        }
        let id = act(&mut t);
        t.answer(P0, DecisionKind::Order, Answer::Indices(order));
        t.settle();
        assert_eq!(t.stack_len(), 3);
        t.answer_yes(P0, true);
        t.resolve_all();
        measure(&t, id)
    });
    both.sort();
    both
}

#[test]
fn glava_the_new_mana_value_counts_at_once() {
    cr!("202.3e", "107.3a");
    release_note!("Glava, Five-Advents Mage", "30a8353c");
    // "Spells you cast with mana value 5 or greater ... can't be countered."
    for five in [true, false] {
        let mut t = glava();
        t.battlefield(P0, "Thryx, the Sudden Storm");
        rich(&mut t, P0);
        let c = t.hand(P0, "Endless One");
        t.answer_yes(P0, five);
        let s = t.cast(P0, c).x(1).go();
        t.settle();
        t.resolve();
        t.lands(P1, "Island", 2);
        let k = t.hand(P1, "Counterspell");
        t.cast(P1, k).target(s).go();
        t.resolve_all();
        assert_eq!(t.on_battlefield(s), five);
    }
}

#[test]
fn glava_first_or_last_among_abilities_that_look_at_x() {
    cr!("107.3e", "603.3b", "608.2h", "702.29c");
    release_note!("Glava, Five-Advents Mage", "84fa5351");
    ruling!(
        "Geometer's Arthropod",
        "as the spell exists on the stack at the time"
    );
    // Another permanent's ability that triggers on a spell with {X} being cast.
    let with = |name: &'static str| {
        move |t: &mut TestGame| {
            let o = t.battlefield(P0, name);
            rich(t, P0);
            let c = t.hand(P0, "Endless One");
            t.cast(P0, c).x(1).go();
            o
        }
    };
    let looked_at = |t: &TestGame, _| {
        let of = |d: &Decision| match d {
            Decision::ChooseEntities { candidates, .. } => Some(candidates.len()),
            _ => None,
        };
        let asked = t.asked();
        asked.iter().filter_map(|(_, d)| of(d)).max().unwrap_or(1)
    };
    let looks = either_order(with("Geometer's Arthropod"), looked_at);
    assert_eq!(looks, [1, 5], "cards from the top of the library");
    let counters = |t: &TestGame, o| t.counters(o, P1P1);
    assert_eq!(
        either_order(with("Nev, the Practical Dean"), counters),
        [1, 5]
    );
    // The ability that triggers when the card itself is cycled: the X of the cycling ability.
    let cycle = |name: &'static str, idx| {
        move |t: &mut TestGame| {
            let c = t.hand(P0, name);
            with_x(t, c, idx, 1, &[]);
            c
        }
    };
    let tokens = |t: &TestGame, _| -> i32 {
        let made = t.g.permanents().filter(|o| o.is_token());
        made.map(|o| o.power()).sum()
    };
    assert_eq!(either_order(cycle("Shark Typhoon", 0), tokens), [1, 5]);
    assert_eq!(either_order(cycle("Valor's Flagship", 1), tokens), [1, 5]);
    // Doubling is done to X as it is.
    let doubled = |t: &mut TestGame| {
        t.battlefield(P0, "Unbound Flourishing");
        rich(t, P0);
        let c = t.hand(P0, "Endless One");
        t.cast(P0, c).x(1).go()
    };
    assert_eq!(either_order(doubled, counters), [5, 10]);
}

#[test]
fn glava_a_target_that_must_have_mana_value_x() {
    cr!("608.2b", "107.3e", "115.4");
    // Gorilla Shaman's target was chosen for X = 1.
    for yes in [true, false] {
        let mut t = glava();
        let shaman = t.battlefield(P0, "Gorilla Shaman");
        let ring = t.battlefield(P1, "Sol Ring");
        with_x(&mut t, shaman, 0, 1, &[ring.into()]);
        t.answer_yes(P0, yes);
        t.resolve_all();
        assert_eq!(t.on_battlefield(ring), yes);
    }
    // Webstrike Elite's was chosen as its ability triggered on the cycling.
    let mut left = [vec![0, 1], vec![1, 0]].map(|order| {
        let mut t = glava();
        rich(&mut t, P0);
        let ring = t.battlefield(P1, "Sol Ring");
        let elite = t.hand(P0, "Webstrike Elite");
        t.answer(P0, DecisionKind::X, Answer::Number(1));
        t.answer(P0, DecisionKind::Order, Answer::Indices(order));
        t.answer_targets(P0, &[ring.into()]);
        t.activate(P0, elite, 0, &[]).unwrap();
        t.answer_yes(P0, true);
        t.resolve_all();
        t.on_battlefield(ring)
    });
    left.sort_unstable();
    assert_eq!(left, [false, true]);
}

#[test]
fn glava_what_the_spell_or_ability_does_with_five() {
    cr!("107.3a", "107.3b", "107.3c", "107.3m", "701.37a");
    release_note!("Glava, Five-Advents Mage", "aa02a6f6");
    // An ability that triggers as the permanent enters.
    let mut t = glava();
    rich(&mut t, P0);
    let c = t.hand(P0, "Gadwick, the Wizened");
    t.cast(P0, c).x(1).go();
    t.answer_yes(P0, true);
    t.resolve_all();
    assert_eq!(t.hand_size(P0), 5);
    // Cast without paying its mana cost: 0 was the only choice.
    let mut t = glava();
    t.battlefield(P0, "Omniscience");
    let c = t.hand(P0, "Hangarback Walker");
    let s = t.cast(P0, c).method(CastMethod::Free).go();
    t.answer_yes(P0, true);
    t.resolve_all();
    assert_eq!(t.counters(s, P1P1), 5);
    // A land's ability, one that makes a land a creature, and one of a card in a hand.
    let mut t = glava();
    let run = t.battlefield(P0, "Kessig Wolf Run");
    let bears = t.battlefield(P0, "Grizzly Bears");
    with_x(&mut t, run, 1, 1, &[bears.into()]);
    t.answer_yes(P0, true);
    t.resolve_all();
    assert_eq!(t.pt(bears), (7, 2));
    let mut t = glava();
    let lair = t.battlefield(P0, "Lair of the Hydra");
    with_x(&mut t, lair, 1, 2, &[]);
    t.answer_yes(P0, true);
    t.resolve_all();
    assert_eq!(t.pt(lair), (5, 5));
    let mut t = glava();
    let swell = t.hand(P0, "Swell of Courage");
    let bears = t.battlefield(P0, "Grizzly Bears");
    with_x(&mut t, swell, 0, 1, &[bears.into()]);
    t.answer_yes(P0, true);
    t.resolve_all();
    assert_eq!(t.counters(bears, P1P1), 5);
    // "When ~ becomes monstrous, it deals X damage divided ...": the X of the ability.
    let mut t = glava();
    let p = t.battlefield(P0, "Polukranos, World Eater");
    let maw = t.battlefield(P1, "Colossal Dreadmaw");
    with_x(&mut t, p, 0, 1, &[]);
    t.answer_yes(P0, true);
    t.answer_targets(P0, &[maw.into()]);
    t.resolve_all();
    assert_eq!((t.counters(p, P1P1), t.g.obj(maw).damage), (5, 5));
    // {X} in the cost, with a value the text gives it; the pin counters are counted all the same.
    let mut t = glava();
    let doll = t.battlefield(P0, "Voodoo Doll");
    put(&mut t, doll, "pin", 2);
    rich(&mut t, P0);
    let had = untapped_lands(&t, P0);
    t.activate(P0, doll, 0, &[P1.into()]).unwrap();
    t.settle();
    assert_eq!((t.stack_len(), had - untapped_lands(&t, P0)), (2, 4));
    t.answer_yes(P0, true);
    t.resolve_all();
    assert_eq!(t.life(P1), 18);
    // An X chosen as another card is cycled isn't in the cycling ability's cost as {X}.
    let mut t = glava();
    rich(&mut t, P0);
    rich(&mut t, P0);
    let decree = t.hand(P0, "Decree of Justice");
    t.answer(P0, DecisionKind::X, Answer::Number(3));
    t.answer(P0, DecisionKind::Number, Answer::Number(3));
    t.answer_yes(P0, true);
    t.activate(P0, decree, 0, &[]).unwrap();
    t.settle();
    assert_eq!(t.stack_len(), 2, "the cycling and the Decree's ability");
}

#[test]
fn glava_once_each_turn_with_several_waiting() {
    cr!("603.2h", "608.2d", "608.2c");
    let two = |answers: [bool; 2]| {
        let mut t = glava();
        for _ in 0..2 {
            let e = t.battlefield(P0, "Cinder Elemental");
            with_x(&mut t, e, 0, 1, &[P1.into()]);
            t.settle();
        }
        assert_eq!(t.stack_len(), 4);
        for yes in answers {
            t.answer_yes(P0, yes);
        }
        t.resolve_all();
        20 - t.life(P1)
    };
    assert_eq!(
        two([true, true]),
        6,
        "the one that resolves later isn't used"
    );
    assert_eq!(two([false, true]), 6);
    assert_eq!(two([false, false]), 2);
    // The ability it triggered on has left the stack: nothing can be chosen, and the next one
    // this turn is still offered.
    let mut t = glava();
    let e = t.battlefield(P0, "Cinder Elemental");
    let a = with_x(&mut t, e, 0, 1, &[P1.into()]);
    t.settle();
    let trickbind = t.hand(P1, "Trickbind");
    rich(&mut t, P1);
    t.cast(P1, trickbind).target(a).go();
    let yes_no = |t: &TestGame| asked(t, P0, |d| matches!(d, Decision::YesNo { .. }));
    let before = yes_no(&t);
    t.resolve_all();
    assert_eq!((yes_no(&t), t.life(P1)), (before, 20));
    let e = t.battlefield(P0, "Cinder Elemental");
    with_x(&mut t, e, 0, 1, &[P1.into()]);
    t.answer_yes(P0, true);
    t.resolve_all();
    assert_eq!(t.life(P1), 15);
}

// --- Yume, Chronicler of Valor ------------------------------------------------------------------

/// A game of `players` with P0's Yume, everyone having nine Forests.
fn yume(players: usize) -> TestGame {
    let mut t = TestGame::new(players);
    t.battlefield(P0, "Yume, Chronicler of Valor");
    for p in t.g.player_ids() {
        t.lands(p, "Forest", 9);
    }
    t
}

/// P0 chooses `p` to help, who pays `n`.
fn helps(t: &mut TestGame, p: PlayerId, n: i64) {
    t.answer_choose(P0, &[p.into()]);
    t.answer(p, DecisionKind::Number, Answer::Number(n));
}

/// Each player's cards in hand and untapped lands.
fn hands_and_lands(t: &TestGame) -> Vec<(usize, usize)> {
    let of = |p| (t.hand_size(p), untapped_lands(t, p));
    t.g.player_ids().into_iter().map(of).collect()
}

#[test]
fn yume_a_spell_with_assist_of_its_own_has_it_twice() {
    cr!("702.132a", "113.2c", "601.2h");
    interp!("assist-twice-two-helpers");
    // Charging Binox, {7}{G}, "Assist": a player chosen for each instance.
    let mut t = yume(3);
    let c = t.hand(P0, "Charging Binox");
    helps(&mut t, P1, 2);
    helps(&mut t, P2, 2);
    t.cast(P0, c).go();
    t.resolve_all();
    assert!(t.on_battlefield(c));
    assert_eq!(hands_and_lands(&t), [(1, 5), (1, 7), (1, 7)]);
    let offered = |(_, d): (PlayerId, Decision)| match d {
        Decision::ChooseEntities {
            prompt, candidates, ..
        } if prompt.contains("assist") => Some(candidates),
        _ => None,
    };
    let offered: Vec<_> = t.offered().into_iter().filter_map(offered).collect();
    let once_each: [Vec<Entity>; 2] = [vec![P1.into(), P2.into()], vec![P2.into()]];
    assert_eq!(offered, once_each);
    // One of the two pays nothing, or nobody is chosen for the second instance.
    let mut t = yume(3);
    let c = t.hand(P0, "Charging Binox");
    helps(&mut t, P1, 2);
    helps(&mut t, P2, 0);
    t.cast(P0, c).go();
    t.resolve_all();
    assert_eq!(hands_and_lands(&t), [(1, 3), (1, 7), (0, 9)]);
    let mut t = yume(3);
    let c = t.hand(P0, "Charging Binox");
    helps(&mut t, P1, 2);
    t.answer_choose(P0, &[]);
    t.cast(P0, c).go();
    t.resolve_all();
    assert_eq!(hands_and_lands(&t), [(1, 3), (1, 7), (0, 9)]);
    // The second spell of the turn has only its own: one player.
    let c = t.hand(P0, "Charging Binox");
    t.lands(P0, "Forest", 9);
    helps(&mut t, P1, 2);
    helps(&mut t, P2, 2);
    t.cast(P0, c).go();
    t.resolve_all();
    assert_eq!(hands_and_lands(&t), [(1, 6), (1, 5), (0, 9)]);
    // One it takes both of them to pay for.
    let mut t = TestGame::new(3);
    t.battlefield(P0, "Yume, Chronicler of Valor");
    for (p, n) in [(P0, 1), (P1, 4), (P2, 3)] {
        t.lands(p, "Forest", n);
    }
    let c = t.hand(P0, "Charging Binox");
    t.g.turn.priority = Some(P0);
    let is_c = |a: &Action| matches!(a, Action::Cast { card, .. } if *card == c);
    assert!(t.g.legal_actions(P0).iter().any(is_c));
    helps(&mut t, P2, 3);
    helps(&mut t, P1, 4);
    t.cast(P0, c).go();
    t.resolve_all();
    assert_eq!(hands_and_lands(&t), [(1, 0), (1, 0), (1, 0)]);
    // Not with one land less.
    let mut t = TestGame::new(3);
    t.battlefield(P0, "Yume, Chronicler of Valor");
    for (p, n) in [(P0, 1), (P1, 4), (P2, 2)] {
        t.lands(p, "Forest", n);
    }
    let c = t.hand(P0, "Charging Binox");
    t.g.turn.priority = Some(P0);
    let is_c = |a: &Action| matches!(a, Action::Cast { card, .. } if *card == c);
    assert!(!t.g.legal_actions(P0).iter().any(is_c));
}

#[test]
fn yume_the_player_who_helped_has_left_and_two_yumes() {
    cr!("800.4a", "608.2h", "702.132a", "603.2c", "102.3");
    // P2 has lost the game before the ability resolves: you still draw.
    let mut t = yume(3);
    let c = t.hand(P0, "Craw Wurm");
    helps(&mut t, P2, 2);
    t.cast(P0, c).go();
    t.settle();
    assert_eq!(t.stack_len(), 2);
    t.g.players[2].life = 0;
    t.settle();
    assert!(t.has_lost(P2));
    t.resolve_all();
    assert_eq!(hands_and_lands(&t)[..2], [(1, 5), (0, 9)]);
    // The generic mana of {X}.
    let mut t = yume(2);
    let c = t.hand(P0, "Endless One");
    helps(&mut t, P1, 3);
    let s = t.cast(P0, c).x(4).go();
    t.resolve_all();
    assert_eq!(t.counters(s, P1P1), 4);
    assert_eq!(hands_and_lands(&t), [(1, 8), (1, 6)]);
    // A teammate is another player, and the opponents get nothing.
    let mut t = TestGame::with_config(4, GameConfig::two_headed_giant(vec![0, 0, 1, 1]));
    t.battlefield(P0, "Yume, Chronicler of Valor");
    t.lands(P0, "Forest", 3);
    t.lands(P1, "Forest", 4);
    let c = t.hand(P0, "Craw Wurm");
    helps(&mut t, P1, 3);
    t.cast(P0, c).go();
    t.resolve_all();
    assert!(t.on_battlefield(c));
    assert_eq!(hands_and_lands(&t), [(1, 0), (1, 1), (0, 0), (0, 0)]);
    // Two Yumes: two abilities trigger. With one other player, one can be chosen.
    let mut t = yume(2);
    t.battlefield(P0, "Mirror Gallery");
    t.battlefield(P0, "Yume, Chronicler of Valor");
    let c = t.hand(P0, "Craw Wurm");
    helps(&mut t, P1, 1);
    t.cast(P0, c).go();
    t.resolve_all();
    assert_eq!(hands_and_lands(&t), [(2, 4), (2, 8)]);
}

// --- Miss Highwater -----------------------------------------------------------------------------

fn names(v: &[&str]) -> Vec<String> {
    v.iter().map(|s| (*s).to_string()).collect()
}

#[test]
fn miss_highwater_twice_at_once() {
    cr!("603.4", "608.2c", "603.7d", "611.2b");
    // Two of them deal damage at the same time; each ability asks when it resolves.
    let two = |answers: [bool; 2]| {
        let mut t = TestGame::new(3);
        t.battlefield(P0, "Mirror Gallery");
        let m = [0, 1].map(|_| t.battlefield(P0, "Miss Highwater"));
        t.hand(P1, "Opt");
        t.advance_to(P0, Step::BeginningOfCombat);
        declare(&mut t, &m.map(|m| (m, P1.into())));
        t.advance_to(P0, Step::CombatDamage);
        t.settle();
        assert_eq!(t.stack_len(), 2);
        for yes in answers {
            t.answer_yes(P1, yes);
        }
        t.resolve_all();
        t.battlefield(P1, "Grizzly Bears");
        let counters = contract(&t, P1);
        lose(&mut t, P1);
        (counters, p0_tokens(&t).len())
    };
    // The one that resolves later doesn't ask again who has a counter; what it leaves lasts as
    // long as they have one, wherever it came from.
    assert_eq!(two([true, true]), (2, 2));
    assert_eq!(two([true, false]), (1, 2));
    assert_eq!(two([false, true]), (1, 1));
    assert_eq!(two([false, false]), (0, 0));
}

#[test]
fn miss_highwater_who_lost_with_what() {
    cr!("603.10f", "800.4a", "104.3a", "702.26b", "704.3");
    // Two players lose at the same time: what the one with the contract controlled, whoever
    // owned it.
    let (mut t, _) = highwater(4, true);
    let angel = t.battlefield(P2, "Serra Angel");
    let giant = t.battlefield(P1, "Hill Giant");
    for (o, p) in [(angel, P1), (giant, P2)] {
        play(&mut t, p, "Ray of Command", Some(o.into()));
        assert_eq!(t.obj_now(o).controller, p);
    }
    for p in [P1, P2] {
        t.g.players[p.idx()].life = 0;
    }
    t.settle();
    t.resolve_all();
    assert_eq!(p0_tokens(&t), names(&["Serra Angel"]));
    // Creatures destroyed as they lose: they controlled them until then, whoever loses with
    // them.
    for (who, both) in [(P1, false), (P1, true), (P2, true)] {
        let mut t = TestGame::new(4);
        let m = t.battlefield(P0, "Miss Highwater");
        t.advance_to(P0, Step::BeginningOfCombat);
        declare(&mut t, &[(m, who.into())]);
        t.advance_to(P0, Step::CombatDamage);
        t.answer_yes(who, true);
        t.resolve_all();
        for p in [P1, P2] {
            for name in ["Grizzly Bears", "Hill Giant", "Serra Angel"] {
                t.battlefield(p, name);
            }
            t.g.players[p.idx()].life = if both || p == who { 3 } else { 20 };
        }
        t.advance_to(P0, Step::PostcombatMain);
        rich(&mut t, P0);
        let c = t.hand(P0, "Earthquake");
        t.cast(P0, c).x(3).go();
        t.resolve_all();
        assert_eq!([P1, P2].map(|p| t.has_lost(p)), [true, both]);
        let copied = names(&["Grizzly Bears", "Hill Giant", "Serra Angel"]);
        assert_eq!(p0_tokens(&t), copied);
    }
    // A phased-out creature doesn't exist.
    let (mut t, _) = highwater(3, true);
    let wurm = t.battlefield(P1, "Craw Wurm");
    t.battlefield(P1, "Grizzly Bears");
    keyword_impls::phase_out(&mut t.g, vec![wurm]);
    lose(&mut t, P1);
    assert_eq!(p0_tokens(&t), names(&["Grizzly Bears"]));
    // Conceding is losing.
    let (mut t, _) = highwater(3, true);
    t.battlefield(P1, "Grizzly Bears");
    t.g.turn.priority = Some(P1);
    t.g.perform_action(P1, Action::Concede).unwrap();
    t.resolve_all();
    assert_eq!(p0_tokens(&t), names(&["Grizzly Bears"]));
    // With two players, the game is over.
    let (mut t, _) = highwater(2, true);
    t.battlefield(P1, "Grizzly Bears");
    lose(&mut t, P1);
    assert!(t.g.is_over());
}

#[test]
fn miss_highwater_copies_of_an_animated_land_a_vehicle_and_a_face_down_creature() {
    cr!("707.2", "708.2a", "603.10f");
    release_note!("Miss Highwater", "0f18f5ba");
    let (mut t, _) = highwater(3, true);
    t.advance_to(P1, Step::PrecombatMain);
    rich(&mut t, P1);
    // A creature as they lost, copied without what made it one.
    let vault = t.battlefield(P1, "Mutavault");
    t.activate(P1, vault, 1, &[]).unwrap();
    t.resolve_all();
    t.battlefield(P1, "Smuggler's Copter");
    let w = t.hand(P1, "Willbender");
    let morph = CastMethod::FaceDown(KeywordKind::Morph);
    t.cast(P1, w).method(morph).go();
    t.resolve_all();
    assert!(t.obj_now(vault).is(CardType::Creature));
    lose(&mut t, P1);
    assert_eq!(
        p0_tokens(&t),
        names(&["", "Mutavault", "Smuggler's Copter"])
    );
    for o in t.g.permanents().filter(|o| o.is_token()) {
        // The face-down creature's copy is face up, a 2/2 with no name.
        let nameless = o.chars.name.is_empty();
        assert_eq!((o.is(CardType::Creature), o.face_down), (nameless, false));
        assert!(!nameless || (o.power(), o.toughness()) == (2, 2));
    }
}

#[test]
fn miss_highwater_the_counter_they_get() {
    cr!("614.1a", "122.6", "608.2c");
    // Half of one counter, none, or two of them.
    for (p, name, counters) in [
        (P0, "Vorinclex, Monstrous Raider", 0),
        (P0, "Solemnity", 0),
        (P1, "Vorinclex, Monstrous Raider", 2),
    ] {
        let mut t = TestGame::new(3);
        let m = t.battlefield(P0, "Miss Highwater");
        t.battlefield(p, name);
        t.advance_to(P0, Step::BeginningOfCombat);
        declare(&mut t, &[(m, P1.into())]);
        t.advance_to(P0, Step::CombatDamage);
        t.answer_yes(P1, true);
        t.resolve_all();
        assert_eq!((contract(&t, P1), t.hand_size(P1)), (counters, 7));
        t.battlefield(P1, "Grizzly Bears");
        lose(&mut t, P1);
        let copies = p0_tokens(&t)
            .iter()
            .filter(|n| *n == "Grizzly Bears")
            .count();
        assert_eq!(copies, usize::from(counters > 0));
    }
}

// --- The Unluckiest Planeswalker ------------------------------------------------------------------

#[test]
fn the_unluckiest_planeswalker_a_creature_cast_bestowed_is_an_aura_spell() {
    cr!("106.6", "702.103b");
    for bestowed in [true, false] {
        let mut t = TestGame::new(2);
        let u = t.battlefield(P0, "The Unluckiest Planeswalker");
        let bears = t.battlefield(P0, "Grizzly Bears");
        t.answer(P0, DecisionKind::Option, Answer::Index(4));
        t.activate(P0, u, 0, &[]).unwrap();
        t.resolve_all();
        t.lands(P0, "Forest", if bestowed { 4 } else { 2 });
        let satyr = t.hand(P0, "Boon Satyr");
        let mut s = t.cast(P0, satyr);
        if bestowed {
            s = s
                .method(CastMethod::Keyword(KeywordKind::Bestow))
                .target(bears);
        }
        s.go();
        assert_eq!(
            untapped_lands(&t, P0) + t.g.player(P0).mana_pool.total() as usize,
            0
        );
        t.resolve_all();
        let gremlins = count_named(&t, P0, "Gremlin Token");
        assert_eq!(gremlins, usize::from(bestowed));
    }
}

#[test]
fn the_unluckiest_planeswalker_both_loyalty_abilities() {
    cr!("106.6", "606.3", "608.2c", "608.2h", "701.3a");
    // Bad luck so far: an opponent's Curse is on you.
    let mut t = TestGame::new(2);
    let u = t.battlefield(P0, "The Unluckiest Planeswalker");
    let bears = t.battlefield(P0, "Grizzly Bears");
    let curse = t.battlefield(P1, "Curse of Vitality");
    t.g.attach(curse, P0.into());
    t.g.add_counters(u.into(), "loyalty", 2, None);
    let loyalty = t.counters(u, "loyalty");
    t.answer(P0, DecisionKind::Option, Answer::Index(0));
    t.activate(P0, u, 0, &[]).unwrap();
    t.resolve_all();
    assert!(t.activate(P0, u, 1, &[]).is_err(), "one each turn");
    let strength = t.hand(P0, "Holy Strength");
    t.cast(P0, strength).target(bears).go();
    t.resolve_all();
    assert_eq!(count_named(&t, P0, "Gremlin Token"), 1);
    // At your next turn: the hand is discarded, the one Aura you control draws two cards, and
    // the Curse, which an opponent controls, goes to them.
    t.advance_to(P1, Step::PrecombatMain);
    t.advance_to(P0, Step::PrecombatMain);
    t.hand(P0, "Opt");
    let hand = t.g.player(P0).hand.clone();
    t.activate(P0, u, 1, &[]).unwrap();
    t.resolve_all();
    assert_eq!(t.counters(u, "loyalty"), loyalty + 1 - 3);
    assert_eq!(t.hand_size(P0), 2);
    assert_eq!(t.g.player(P0).graveyard.len(), hand.len());
    assert_eq!(t.obj_now(curse).attached_to, Some(P1.into()));
    assert_eq!(t.obj_now(strength).attached_to, Some(bears.into()));
    assert_eq!(count_named(&t, P0, "Gremlin Token"), 1);
}
