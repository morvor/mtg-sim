//! A fast check of the comparison harness itself: a few scenarios, with the outcome each
//! should have (the heavy runs are the CLI's, README.md).

use mtg_engine::replace_log::capture;
use mtg_engine::testing::*;
use mtg_engine::*;
use mtg_replace_compare::compare::Status;
use mtg_replace_compare::{compare_records, scenarios};

fn statuses(name: &str) -> Vec<Status> {
    let s = scenarios::all()
        .into_iter()
        .find(|s| s.name == name)
        .unwrap_or_else(|| panic!("no scenario {name}"));
    compare_records(&scenarios::run(&s))
        .into_iter()
        .map(|c| c.status)
        .filter(|s| !matches!(s, Status::Trivial))
        .collect()
}

fn agrees(name: &str) {
    let st = statuses(name);
    assert!(!st.is_empty(), "{name}: nothing compared");
    assert!(
        st.iter()
            .all(|s| matches!(s, Status::Agree | Status::Skipped(_))),
        "{name}: {st:?}"
    );
    assert!(
        st.iter().any(|s| matches!(s, Status::Agree)),
        "{name}: {st:?}"
    );
}

#[test]
fn the_sides_agree_where_the_rules_are_plain() {
    for name in [
        "rest_in_peace_bolted_bear",
        "furnace_bolt_face",
        "hardened_scales_then_doubling_season",
        "doubling_season_then_hardened_scales",
        "thought_reflection_draw",
        "breeding_pool_pay",
        "mox_diamond_discard_with_rest_in_peace",
        "two_devourers_entering_together",
        "copy_artifact_copies_an_artifact_under_kismet",
    ] {
        agrees(name);
    }
}

/// The counters a permanent enters with: its own (loyalty, defense and lore counters
/// included, which the log gives with its abilities), those other effects have it enter
/// with, and the effects modifying how many are put, in the order its controller chose
/// (register `entering-counter-modifiers-after-enters-with`).
#[test]
fn the_sides_agree_on_the_order_of_what_a_permanent_enters_with() {
    for name in [
        "doubling_season_between_two_enters_with_effects",
        "hardened_scales_between_two_enters_with_effects",
        "planeswalker_with_oath_of_gideon_and_doubling_season",
        "two_modular_abilities_and_doubling_season",
        "saga_with_doubling_season",
        "battle_with_doubling_season",
        "read_ahead_saga_with_doubling_season",
        "tokens_copying_a_planeswalker_with_doubling_season",
        "copy_enchantment_copies_a_saga_with_doubling_season",
        "solemnity_over_an_entry_with_counters",
    ] {
        agrees(name);
        let s = scenarios::all().into_iter().find(|s| s.name == name);
        let skipped: Vec<String> = compare_records(&scenarios::run(&s.unwrap()))
            .into_iter()
            .filter(|c| matches!(c.status, Status::Skipped(_)))
            .map(|c| format!("{}: {:?}", c.label, c.status))
            .collect();
        assert!(skipped.is_empty(), "{name}: {skipped:?}");
    }
}

#[test]
fn doubling_season_doesnt_double_counters_from_damage_on_either_side() {
    // Selesnya Loft Gardens' ruling; the reference doubled those of noncombat damage until
    // nversion-replacement-2. Neither side applies Doubling Season now.
    let st = statuses("doubling_season_and_noncombat_wither");
    assert!(
        st.iter()
            .all(|s| matches!(s, Status::Agree | Status::Skipped(_))),
        "{st:?}"
    );
}

#[test]
fn a_registered_reading_shows_as_a_disagreement() {
    // `dig-chosen-then-rest-separate-moves`: ours moves the chosen card, then the rest;
    // the reference moves them together.
    let s = scenarios::all()
        .into_iter()
        .find(|s| s.name == "underrealm_lich_draw")
        .unwrap();
    let cs = compare_records(&scenarios::run(&s));
    assert!(
        cs.iter().any(|c| matches!(&c.status, Status::Disagree(f)
            if f.iter().any(|x| x.kind == "grouping"))
            && c.reading == Some("dig-chosen-then-rest-separate-moves")),
        "{:?}",
        cs.iter().map(|c| &c.status).collect::<Vec<_>>()
    );
}

/// An effect our player isn't offered because a process would go on forever if they kept
/// choosing it (CR 733.3): the reference offers it, and nothing else differs. The owner chose
/// the shuffle before that, and both sides did it.
#[test]
fn a_choice_a_loop_takes_away_is_that_reading() {
    for (name, reading) in [
        (
            "helm_of_obedience_and_a_card_its_owner_keeps_shuffling_back",
            "mill-until-exiles-what-could-return-forever",
        ),
        (
            "grindstone_and_two_cards_their_owner_keeps_shuffling_back",
            "repeated-process-exiles-what-could-return-forever",
        ),
    ] {
        let s = scenarios::all().into_iter().find(|s| s.name == name);
        let cs = compare_records(&scenarios::run(&s.unwrap()));
        assert!(
            cs.iter().any(|c| matches!(c.status, Status::Agree)),
            "{name}"
        );
        let differ: Vec<_> = cs
            .iter()
            .filter(|c| matches!(c.status, Status::Disagree(_)))
            .collect();
        assert!(!differ.is_empty(), "{name}");
        for c in differ {
            assert_eq!(c.reading, Some(reading), "{name}: {:?}", c.status);
        }
    }
}

#[test]
fn every_scenario_disagreement_is_at_a_registered_reading() {
    // A new disagreement is a finding to triage (README.md): our bug, the reference's, or
    // a reading to register.
    let mut untriaged = Vec::new();
    for s in scenarios::all() {
        // (A scenario that stops half-way would compare only what came before.)
        let Ok(recs) = scenarios::run_to_the_end(&s) else {
            panic!("scenario {} panicked", s.name);
        };
        for c in compare_records(&recs) {
            if let Status::Disagree(f) = &c.status {
                if c.reading.is_none() {
                    untriaged.push(format!("{}: {f:?}", c.label));
                }
            }
        }
    }
    assert!(untriaged.is_empty(), "{untriaged:#?}");
}

/// Lotus Vale with a land that can't be sacrificed (Assault Suit on Dryad Arbor): ours doesn't
/// count it among the two (CR 118.3, 701.21a), and the reference does, so the entry is
/// skipped, with that reason. Without the Suit the same entry agrees.
#[test]
fn a_sacrifice_isnt_compared_while_a_permanent_cant_be_sacrificed() {
    for equipped in [false, true] {
        let (_, recs) = capture("lotus_vale", || {
            let mut t = TestGame::new(2);
            let arbor = t.battlefield(P0, "Dryad Arbor");
            if equipped {
                let suit = t.battlefield(P0, "Assault Suit");
                assert!(t.g.attach(suit, Entity::Object(arbor)));
                t.g.recompute();
            }
            t.lands(P0, "Forest", 1);
            let vale = t.hand(P0, "Lotus Vale");
            t.play_land(P0, vale).unwrap();
            t.settle();
            assert_eq!(t.in_graveyard(P0, "Lotus Vale"), equipped);
        });
        let st: Vec<Status> = compare_records(&recs)
            .into_iter()
            .map(|c| c.status)
            .filter(|s| !matches!(s, Status::Trivial))
            .collect();
        let as_expected = |s: &Status| match s {
            Status::Skipped(why) => equipped && why.contains("can't be sacrificed"),
            s => !equipped && matches!(s, Status::Agree),
        };
        assert!(
            !st.is_empty() && st.iter().all(as_expected),
            "{equipped}: {st:?}"
        );
    }
}

/// `logs`: a group whose comparison panics (a panicking stub) is counted, and the groups
/// after it are still compared (harness-robustness-1).
#[test]
fn a_comparison_that_panics_is_counted_and_the_run_goes_on() {
    let s = scenarios::all().into_iter().next().expect("a scenario");
    let recs = scenarios::run(&s);
    let mut sum = mtg_replace_compare::Summary::default();
    let mut compared = 0;
    for (i, c) in compare_records(&recs).into_iter().enumerate() {
        if i == 0 {
            let got = sum.compare_guarded("the doctored group", || {
                panic!("a comparison panicked on a doctored group")
            });
            assert!(got.is_none());
        }
        if let Some(c) = sum.compare_guarded(&c.label.clone(), || c) {
            sum.add(&c);
            compared += 1;
        }
    }
    assert!(compared > 0);
    assert_eq!(
        sum.panicked.iter().collect::<Vec<_>>(),
        vec![(
            &"the doctored group: a comparison panicked on a doctored group".to_string(),
            &1
        )]
    );
    assert_eq!(
        sum.agree + sum.disagree + sum.trivial + sum.skipped.values().sum::<usize>(),
        compared
    );
}
