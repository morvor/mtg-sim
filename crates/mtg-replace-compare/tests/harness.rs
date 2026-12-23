//! A fast check of the comparison harness itself: a few scenarios, with the outcome each
//! should have (the heavy runs are the CLI's, README.md).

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
        // `dig-chosen-then-rest-separate-moves`: "put one into your hand and the rest into
        // your graveyard" is one move on both sides.
        "underrealm_lich_draw",
        "underrealm_lich_and_rest_in_peace",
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

/// An entry that a permanent's own "instead" replaces keeps what was settled about it
/// (register `settled-entry-survives-its-own-instead`), one sent to another zone nothing of
/// it, and a permanent spell another player gained control of enters as that player's.
#[test]
fn the_sides_agree_on_what_becomes_of_an_entry_that_is_replaced() {
    for name in [
        "mox_diamond_tapped_by_manglehorn_before_the_discard",
        "mox_diamond_tapped_by_manglehorn_after_the_discard",
        "creature_mox_diamond_given_grumgullys_counter_before_the_discard",
        "creature_mox_diamond_given_grumgullys_counter_after_the_discard",
        "gather_specimens_takes_a_creature_mox_diamond",
        "two_vesuvas_returned_together",
        "heart_of_yavimaya_tapped_untapped_then_paid_for",
        "heart_of_yavimaya_untapped_paid_for_then_tapped",
        "soldevi_excavations_with_a_tapped_and_an_untapped_island",
        "the_other_lands_that_cost_a_land_with_kismet",
        "manifested_card_exiled_by_containment_priest",
        "an_aura_enters_as_containment_priest_exiles_a_creature",
        "loyal_cathar_returned_into_containment_priests_exile",
        "commandeered_mox_diamond_under_its_casters_manglehorn",
        "taken_bears_with_both_players_grumgullys",
    ] {
        agrees(name);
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
    // `replacing-instructions-run-as-the-effect-applies`: ours exiles a creature and creates
    // Kalitas's token as the effect applies; the reference does with the other events.
    let s = scenarios::all()
        .into_iter()
        .find(|s| s.name == "kalitas_dying_at_the_same_time")
        .unwrap();
    let cs = compare_records(&scenarios::run(&s));
    assert!(
        cs.iter().any(|c| matches!(&c.status, Status::Disagree(f)
            if f.iter().any(|x| x.kind == "grouping"))
            && c.reading == Some("replacing-instructions-run-as-the-effect-applies")),
        "{:?}",
        cs.iter().map(|c| &c.status).collect::<Vec<_>>()
    );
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
