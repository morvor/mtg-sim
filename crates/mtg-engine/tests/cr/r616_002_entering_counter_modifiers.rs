//! CR 616.1e–f, 616.2: the effects that modify how many counters are put (Doubling Season,
//! Vorinclex) are among the effects a permanent's controller orders as it enters, once it
//! would enter with counters they apply to: not only after every "enters with" effect. Each
//! is applied once to the whole entry (614.5), to counters of every kind it applies to.
//!
//! Each scenario is played once for every sequence of answers to the choices among
//! replacement effects (`outcomes`), so the tests pin every number the player can choose.

use crate::r614_audit_common::*;
use mtg_engine::decision::Answer;
use mtg_engine::testing::*;
use mtg_engine::types::*;
use mtg_engine::*;
use std::collections::BTreeSet;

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
fn compleated_is_ordered_with_the_others_and_applied_last_by_default() {
    cr!("616.1e", "616.1f", "306.5b", "702.150a");
    interp!("compleated-is-ordered-with-other-replacements");
    interp!("entering-counter-modifiers-after-enters-with");
    ruling!(
        "Vraska, Betrayal's Sting",
        "Other replacement effects that would change the number of loyalty counters Vraska enters with will apply as normal."
    );
    // Vraska, Betrayal's Sting (loyalty 6), cast paying 2 life for her {B/P}: two fewer.
    let vraska = |mine: &'static [&'static str]| {
        move |a: &[usize]| {
            let mut t = TestGame::new(2);
            supported("Vraska, Betrayal's Sting");
            for c in mine {
                supported(c);
                t.battlefield(P0, c);
            }
            t.lands(P0, "Swamp", 5);
            for i in a {
                t.answer(P0, DecisionKind::Replacement, Answer::Index(*i));
            }
            let card = t.hand(P0, "Vraska, Betrayal's Sting");
            let spell = t.cast(P0, card).go();
            assert_eq!(t.life(P0), 18, "2 life paid for {{B/P}}");
            t.resolve_all();
            let n = vec![t.counters(t.g.current(spell), counters::LOYALTY)];
            (t, n)
        }
    };
    // 6 x 2 - 2 or (6 - 2) x 2. An answer naming no order leaves her own effect last among
    // those that modify the number, so with the most counters here.
    let play = vraska(&["Doubling Season"]);
    assert_eq!(outcomes(play), set(&[&[8], &[10]]));
    assert_eq!(play(&[]).1, [10]);
    // With Oath of Gideon's additional counter: (6 + 1) x 2 - 2 = 12; 6 x 2 + 1 - 2 = 11;
    // (6 + 1 - 2) x 2 = 10; (6 - 2) x 2 + 1 = 9; and 6 when the Oath's counter is the only
    // one there is to be doubled (1 x 2 + 6 - 2).
    let play = vraska(&["Doubling Season", "Oath of Gideon"]);
    assert_eq!(outcomes(play), set(&[&[6], &[9], &[10], &[11], &[12]]));
    assert_eq!(play(&[]).1, [12]);
}

/// P0 casts `copier` (which enters as a copy) with `mine` on the battlefield, copying P0's
/// own `copied`; the counters of `kinds` it enters with.
fn copies(
    copier: &str,
    copied: &str,
    mine: &[&str],
    kinds: &[&str],
    answers: &[usize],
) -> (TestGame, Vec<u32>) {
    let mut t = TestGame::new(2);
    for c in [copier, copied].iter().chain(mine) {
        supported(c);
    }
    for c in mine {
        t.battlefield(P0, c);
    }
    let original = t.battlefield(P0, copied);
    // (Spike Feeder is a 0/0.)
    t.g.objects[original.0 as usize]
        .counters
        .insert(counters::PLUS1.into(), 1);
    t.answer_yes(P0, true);
    t.answer_choose(P0, &[obj(original)]);
    for i in answers {
        t.answer(P0, DecisionKind::Replacement, Answer::Index(*i));
    }
    let copy = cast_resolve(&mut t, P0, copier, &[]);
    let copy = t.g.current(copy);
    assert!(t.on_battlefield(copy));
    assert_eq!(t.obj_now(copy).chars.name, copied);
    let n = kinds.iter().map(|k| t.counters(copy, k)).collect();
    (t, n)
}

#[test]
fn the_counters_a_copy_exception_adds_come_with_the_copy_effect() {
    cr!("707.9e", "616.1c", "616.1e", "616.2");
    interp!("entering-counter-modifiers-after-enters-with");
    ruling!(
        "Spark Double",
        "If it copies a planeswalker, Spark Double enters with the appropriate number of loyalty counters as printed on the card plus one. If it copies a creature, Spark Double enters with a +1/+1 counter on it, plus any counters that will be put on it from abilities it copied and other abilities of other objects."
    );
    // Spark Double's exception ("except it enters with an additional +1/+1 counter on it if
    // it's a creature ...") is an additional effect of its copy effect, so its counter is
    // there once that is applied: Doubling Season doubles it alone (1 x 2 + 2) or with
    // Spike Feeder's two ((1 + 2) x 2), and never the Feeder's two alone (2 x 2 + 1).
    let feeder = |a: &[usize]| {
        copies(
            "Spark Double",
            "Spike Feeder",
            &["Doubling Season"],
            &[counters::PLUS1],
            a,
        )
    };
    assert_eq!(outcomes(feeder), set(&[&[4], &[6]]));
    let (t, n) = feeder(&[]);
    assert_eq!(n, [6]);
    // The one question is about the Feeder's ability and Doubling Season.
    let asked = replacement_choices(&t);
    assert_eq!(asked.len(), 1, "{asked:?}");
    assert_eq!(asked[0].1.len(), 2, "{asked:?}");
    assert!(asked[0].1[0].starts_with("Spike Feeder: "), "{asked:?}");
    assert!(asked[0].1[1].starts_with("Doubling Season: "), "{asked:?}");
    // Ajani Goldmane's loyalty is 4: 1 x 2 + 4 or (1 + 4) x 2, never 4 x 2 + 1.
    let ajani = |a: &[usize]| {
        copies(
            "Spark Double",
            "Ajani Goldmane",
            &["Doubling Season"],
            &[counters::LOYALTY],
            a,
        )
    };
    assert_eq!(outcomes(ajani), set(&[&[6], &[10]]));
}

#[test]
fn the_counters_of_an_ability_a_copy_exception_gives_are_ordered_as_the_abilitys_own() {
    cr!("707.9a", "702.63a", "616.1e", "616.1f");
    interp!("entering-counter-modifiers-after-enters-with");
    // Flesh Duplicate: "... except it has vanishing 3 if that creature doesn't have
    // vanishing." The copy of Spike Feeder has both abilities: "enters with three time
    // counters on it" and "enters with two +1/+1 counters on it", in either order, and
    // Doubling Season after the first or both.
    let play = |a: &[usize]| {
        copies(
            "Flesh Duplicate",
            "Spike Feeder",
            &["Doubling Season"],
            &["time", counters::PLUS1],
            a,
        )
    };
    assert_eq!(outcomes(play), set(&[&[6, 4], &[6, 2], &[3, 4]]));
}

#[test]
fn a_modifier_goes_between_two_instances_of_one_keyword() {
    cr!("616.1e", "616.1f", "702.43b", "702.136b");
    interp!("entering-counter-modifiers-after-enters-with");
    interp!("questions-only-for-a-choice");
    // Blaster, Combat DJ: "Other nontoken artifact creatures and Vehicles you control have
    // modular 1." Arcbound Worker has it twice: 1 + 1, doubled, or 1, doubled, and 1.
    let blaster = "Blaster, Combat DJ // Blaster, Morale Booster";
    let worker = |a: &[usize]| {
        enters_with(
            P0,
            "Arcbound Worker",
            &[blaster, "Doubling Season"],
            &[],
            &[counters::PLUS1],
            a,
        )
    };
    assert_eq!(outcomes(worker), set(&[&[3], &[4]]));
    // The two are one option, as nothing tells them apart: alone, there's no question.
    assert_eq!(replacement_choices(&worker(&[]).0)[0].1.len(), 2);
    let (t, n) = enters_with(
        P0,
        "Arcbound Worker",
        &[blaster],
        &[],
        &[counters::PLUS1],
        &[],
    );
    assert_eq!(n, [2]);
    assert!(replacement_choices(&t).is_empty());
    // Rhythm of the Wild: "Nontoken creatures you control have riot." Zhur-Taa Goblin has
    // riot already, and P0 chooses the counter both times.
    let goblin = |a: &[usize]| {
        enters_with(
            P0,
            "Zhur-Taa Goblin",
            &["Rhythm of the Wild", "Doubling Season"],
            &[],
            &[counters::PLUS1],
            a,
        )
    };
    assert_eq!(outcomes(goblin), set(&[&[3], &[4]]));
}

#[test]
fn instances_of_a_keyword_with_different_numbers_are_different_options() {
    cr!("616.1e", "616.1f", "702.54c");
    interp!("entering-counter-modifiers-after-enters-with");
    ruling!(
        "Bloodlord of Vaasgoth",
        "Multiple instances of bloodthirst are cumulative"
    );
    for c in [
        "Bloodlord of Vaasgoth",
        "Vampire Outcasts",
        "Doubling Season",
    ] {
        supported(c);
    }
    // P1 was dealt damage. Vampire Outcasts has bloodthirst 2, and Bloodlord of Vaasgoth
    // gives it bloodthirst 3 as it's cast: 2 x 2 + 3, 3 x 2 + 2, or 5 x 2.
    let play = |a: &[usize]| {
        let mut t = TestGame::new(2);
        t.battlefield(P0, "Bloodlord of Vaasgoth");
        t.battlefield(P0, "Doubling Season");
        cast_resolve(&mut t, P0, "Shock", &[Entity::Player(P1)]);
        for i in a {
            t.answer(P0, DecisionKind::Replacement, Answer::Index(*i));
        }
        let v = cast_resolve(&mut t, P0, "Vampire Outcasts", &[]);
        let v = t.g.current(v);
        let n = plus_counters(&t, v);
        (t, n)
    };
    assert_eq!(outcomes(play).into_iter().collect::<Vec<_>>(), [7, 8, 10]);
    let (t, _) = play(&[]);
    let options = &replacement_choices(&t)[0].1;
    for text in ["Bloodthirst 2", "Bloodthirst 3"] {
        assert!(options.iter().any(|o| o.ends_with(text)), "{options:?}");
    }
}

#[test]
fn the_counters_are_those_of_the_player_a_permanent_enters_under() {
    cr!("616.1b", "616.1e", "122.6a");
    ruling!(
        "Gather Specimens",
        "The Gather Specimens replacement effect is applied before any other replacement effects that would also modify how the creature enters."
    );
    ruling!(
        "Vorinclex, Monstrous Raider",
        "If the effect doesn’t specify a player, the object’s controller puts those counters on it."
    );
    // In P1's turn, with P0's Gather Specimens resolved: "If a creature would enter the
    // battlefield under an opponent's control this turn, it enters under your control
    // instead."
    let specimens = |mine: &str, theirs: Option<&str>| {
        let mut t = TestGame::new(2);
        t.battlefield(P0, mine);
        if let Some(c) = theirs {
            t.battlefield(P1, c);
        }
        t.set_step(P1, mtg_engine::turn::Step::PrecombatMain);
        cast_resolve(&mut t, P0, "Gather Specimens", &[]);
        t.set_step(P1, mtg_engine::turn::Step::PrecombatMain);
        t
    };
    let entered = |t: &mut TestGame, name: &str| {
        let id = t.named_on_battlefield(name)[0];
        (controller(t, id), plus_counters(t, id))
    };
    // P1 casts Spike Feeder: P0 puts its two counters, which P0's Vorinclex doubles (P1's
    // would be halved).
    let mut t = specimens("Vorinclex, Monstrous Raider", None);
    cast_resolve(&mut t, P1, "Spike Feeder", &[]);
    assert_eq!(entered(&mut t, "Spike Feeder"), (P0, 4));
    // P1's Living Death puts Spike Feeder and Triskelion onto the battlefield at once: P0's
    // Hardened Scales adds one to each one's counters, and P1's Doubling Season nothing.
    let mut t = specimens("Hardened Scales", Some("Doubling Season"));
    t.graveyard(P1, "Spike Feeder");
    t.graveyard(P1, "Triskelion");
    cast_resolve(&mut t, P1, "Living Death", &[]);
    assert_eq!(entered(&mut t, "Spike Feeder"), (P0, 3));
    assert_eq!(entered(&mut t, "Triskelion"), (P0, 4));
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
    // P0's part (before the halving: 3 in all; after it: 4), or to P1's (2, doubled, and 1:
    // 5), P0 choosing once there are both; while there's only one of them, to that one, with
    // no choice.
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
        let asked = t.asked().iter().any(|(p, d)| {
            *p == P0
                && matches!(d, mtg_engine::decision::Decision::ChooseEntities { candidates, .. }
                    if *candidates == [Entity::Player(P0), Entity::Player(P1)])
        });
        (t, (asked, n))
    };
    // (Asked, P0's own part: the first one.)
    assert_eq!(
        outcomes(play).into_iter().collect::<Vec<_>>(),
        [(false, 3), (false, 4), (false, 5), (true, 3), (true, 4)]
    );
}
