//! CR 616.1e–f, 616.2: the effects that modify how many counters are put (Doubling Season,
//! Vorinclex) are among the effects a permanent's controller orders as it enters, once it
//! would enter with counters they apply to: not only after every "enters with" effect. Each
//! is applied once to the whole entry (614.5), to counters of every kind it applies to.
//!
//! Each scenario is played once for every sequence of answers to the choices among
//! replacement effects ([`outcomes`]), so the tests pin every number the player can choose.

use crate::r614_audit_common::*;
use mtg_engine::decision::Answer;
use mtg_engine::testing::*;
use mtg_engine::types::*;
use mtg_engine::*;
use std::collections::BTreeSet;

/// What `play` returns for every way of answering the choices among replacement effects it
/// asks. `play` sets up a new game and applies the answers it's given, in order.
fn outcomes<R: Ord + Clone>(play: impl Fn(&[usize]) -> (TestGame, R)) -> BTreeSet<R> {
    let mut found = BTreeSet::new();
    let mut to_play: Vec<Vec<usize>> = vec![vec![]];
    while let Some(answers) = to_play.pop() {
        let (t, result) = play(&answers);
        found.insert(result);
        // The default answer is the first option: branch where one was given.
        let asked = replacement_choices(&t);
        let mut path = answers.clone();
        for (_, options) in asked.iter().skip(answers.len()) {
            for i in 1..options.len() {
                let mut other = path.clone();
                other.push(i);
                to_play.push(other);
            }
            path.push(0);
        }
    }
    found
}

/// `p` casts `spell` with `mine` and `theirs` (an opponent's) on the battlefield, answering
/// the choices with `answers`; the counters of `kinds` it enters with.
fn enters_with(
    p: PlayerId,
    spell: &str,
    mine: &[&str],
    theirs: &[&str],
    kinds: &[&str],
    answers: &[usize],
) -> (TestGame, Vec<u32>) {
    let mut t = TestGame::new(2);
    for c in mine {
        supported(c);
        t.battlefield(p, c);
    }
    for c in theirs {
        supported(c);
        t.battlefield(PlayerId(1 - p.0), c);
    }
    t.set_step(p, mtg_engine::turn::Step::PrecombatMain);
    for i in answers {
        t.answer(p, DecisionKind::Replacement, Answer::Index(*i));
    }
    let id = cast_resolve(&mut t, p, spell, &[]);
    let id = t.g.current(id);
    let n = kinds
        .iter()
        .map(|k| t.obj_now(id).counters.get(*k).copied().unwrap_or(0))
        .collect();
    (t, n)
}

fn set(v: &[&[u32]]) -> BTreeSet<Vec<u32>> {
    v.iter().map(|x| x.to_vec()).collect()
}

#[test]
fn doubling_season_goes_between_thing_in_the_ices_and_master_biomancers_counters() {
    cr!("616.1e", "616.1f", "616.2", "614.5");
    interp!("entering-counter-modifiers-after-enters-with");
    interp!("entering-counters-one-event");
    let play = |a: &[usize]| {
        enters_with(
            P0,
            "Thing in the Ice",
            &["Master Biomancer", "Doubling Season"],
            &[],
            &["ice", counters::PLUS1],
            a,
        )
    };
    // Both, then doubled: 8 and 4. Thing in the Ice's four, doubled, then Master
    // Biomancer's two: 8 and 2. The other way round: 4 and 4. Never 4 and 2: Doubling Season
    // applies once there are counters, whichever they are.
    assert_eq!(outcomes(play), set(&[&[8, 4], &[8, 2], &[4, 4]]));
    // An answer naming no order gives the most counters.
    assert_eq!(play(&[]).1, [8, 4]);
}

#[test]
fn an_opponents_vorinclex_can_halve_spike_feeders_own_counters_only() {
    cr!("616.1e", "616.1f", "616.2", "122.6a");
    interp!("entering-counter-modifiers-after-enters-with");
    // The Feeder's two halved, plus two: 3. Biomancer's two halved, plus two: 3. All halved: 2.
    let play = |a: &[usize]| {
        enters_with(
            P1,
            "Spike Feeder",
            &["Master Biomancer"],
            &["Vorinclex, Monstrous Raider"],
            &[counters::PLUS1],
            a,
        )
    };
    assert_eq!(outcomes(play), set(&[&[2], &[3]]));
}

#[test]
fn hardened_scales_adds_one_counter_wherever_it_goes() {
    cr!("614.5", "616.1f");
    ruling!(
        "Hardened Scales",
        "it enters with that many plus one instead"
    );
    interp!("entering-counters-one-event");
    let play = |a: &[usize]| {
        enters_with(
            P0,
            "Spike Feeder",
            &["Master Biomancer", "Hardened Scales"],
            &[],
            &[counters::PLUS1],
            a,
        )
    };
    assert_eq!(outcomes(play), set(&[&[5]]));
}

#[test]
fn hardened_scales_and_doubling_season_go_in_any_order_among_the_enters_with_effects() {
    cr!("616.1e", "616.1f");
    ruling!(
        "Hardened Scales",
        "you choose the order to apply those effects, no matter who controls the sources of those effects"
    );
    let play = |a: &[usize]| {
        enters_with(
            P0,
            "Spike Feeder",
            &[
                "Hardened Scales",
                "Doubling Season",
                "Grumgully, the Generous",
            ],
            &[],
            &[counters::PLUS1],
            a,
        )
    };
    // The Feeder's two (F), Grumgully's one (G), plus one (S) and doubled (D), S and D once
    // F or G has been applied: G D F S is 5, F D G S 6, F G D S 7, F G S D 8.
    assert_eq!(outcomes(play), set(&[&[5], &[6], &[7], &[8]]));
    assert!(play(&[]).1[0] >= 7);
}

#[test]
fn a_planeswalkers_loyalty_is_one_of_the_effects_ordered() {
    cr!("306.5b", "616.1e", "616.2");
    interp!("entering-counter-modifiers-after-enters-with");
    // Oath of Gideon: "Each planeswalker you control enters with an additional loyalty
    // counter on it." Ajani Goldmane's loyalty is 4: (4 + 1) x 2, 4 x 2 + 1, 1 x 2 + 4.
    let play = |a: &[usize]| {
        enters_with(
            P0,
            "Ajani Goldmane",
            &["Oath of Gideon", "Doubling Season"],
            &[],
            &[counters::LOYALTY],
            a,
        )
    };
    assert_eq!(outcomes(play), set(&[&[10], &[9], &[6]]));
    assert_eq!(play(&[]).1, [10]);
}

#[test]
fn a_sagas_lore_counter_is_doubled() {
    cr!("715.3a", "614.1c");
    let (t, n) = enters_with(
        P0,
        "The Eldest Reborn",
        &["Doubling Season"],
        &[],
        &[counters::LORE],
        &[],
    );
    assert_eq!(n, [2]);
    // One effect applies at a time: nothing to choose.
    assert!(replacement_choices(&t).is_empty());
}

#[test]
fn counters_that_cant_be_put_are_neither_put_nor_modified() {
    cr!("614.17", "614.17c", "616.2");
    let (t, n) = enters_with(
        P0,
        "Spike Feeder",
        &["Solemnity", "Doubling Season"],
        &[],
        &[counters::PLUS1],
        &[],
    );
    assert_eq!(n, [0]);
    assert!(replacement_choices(&t).is_empty());
    // (Spike Feeder is a 0/0.)
    assert_eq!(t.named_on_battlefield("Spike Feeder").len(), 0);
}

#[test]
fn a_creature_exiled_instead_of_entering_has_none_of_the_counters_it_would_have_entered_with() {
    cr!("614.6", "616.1e", "122.6");
    supported("Containment Priest");
    // Reanimate puts Spike Feeder onto the battlefield without casting it, so Containment
    // Priest exiles it, whichever effect is applied first.
    let play = |a: &[usize]| {
        let mut t = TestGame::new(2);
        t.battlefield(P1, "Containment Priest");
        let feeder = t.graveyard(P0, "Spike Feeder");
        for i in a {
            t.answer(P0, DecisionKind::Replacement, Answer::Index(*i));
        }
        cast_resolve(&mut t, P0, "Reanimate", &[obj(feeder)]);
        let o = t.g.current(feeder);
        let r = (
            t.zone(o) == mtg_engine::object::Zone::Exile,
            t.obj_now(o).counters.values().sum::<u32>(),
        );
        (t, r)
    };
    assert_eq!(outcomes(play), [(true, 0)].into_iter().collect());
}

#[test]
fn the_part_hardened_scales_adds_to_depends_on_when_its_applied() {
    cr!("616.1e", "616.2", "122.6a", "702.104a");
    interp!("entering-counter-addition-goes-to-the-controllers-part");
    interp!("entering-counter-modifiers-after-enters-with");
    // P0 has Hardened Scales and Master Biomancer; P1 has Vorinclex and pays tribute 1 for
    // P0's Fanatic of Xenagos. P0's part: 2, halved; P1's: 1, doubled. Scales adds one to
    // P0's part once it has one (before the halving: 3 in all; after it: 4), or to P1's
    // while that's the only one there is (2, doubled, and 1: 5).
    let play = |a: &[usize]| {
        let mut t = TestGame::new(2);
        for c in ["Hardened Scales", "Master Biomancer"] {
            t.battlefield(P0, c);
        }
        t.battlefield(P1, "Vorinclex, Monstrous Raider");
        t.answer_yes(P1, true);
        for i in a {
            t.answer(P0, DecisionKind::Replacement, Answer::Index(*i));
        }
        let f = cast_resolve(&mut t, P0, "Fanatic of Xenagos", &[]);
        let f = t.g.current(f);
        let n = plus_counters(&t, f);
        (t, n)
    };
    assert_eq!(outcomes(play).into_iter().collect::<Vec<_>>(), [3, 4, 5]);
}
