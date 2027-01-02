//! A fast check of the comparison harness itself: a few scenarios, with the outcome each
//! should have (the heavy runs are the CLI's, README.md).

use mtg_engine::replace_log::{capture, EvSnap};
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::*;
use mtg_replace_compare::compare::{Comparison, Status, N};
use mtg_replace_compare::damage::Compared;
use mtg_replace_compare::{compare_records, damage, scenarios, Summary};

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
        "stunning_reversal_and_everyone_else_losing",
        "stunning_reversal_and_one_of_two_opponents_losing",
        "lichs_mirror_shuffles_another_players_mirror_away",
        "lichs_mirror_shuffles_its_owners_giant_cindermaw_away",
        "sculpting_steel_as_a_mox_diamond",
        "vesuva_as_a_lotus_vale",
        "copy_artifact_copies_an_artifact_under_kismet",
        // The copied Clone's own ability is handed to the reference too (CR 707.5, 707.9e).
        "clone_copies_a_clone_and_then_a_bear",
        // ... and that a creature is every creature type.
        "circle_of_solace_and_a_creature_of_every_type",
        // (A copy of a spell is neither a card nor a token.)
        "rest_in_peace_copy_of_a_prepare_spell",
        "festival_of_embers_twincast_copy",
        "necrodominance_twincast_copy",
        "hades_twincast_copy",
        "leyline_of_the_void_twincast_copy",
        // `dig-chosen-then-rest-separate-moves`: "put one into your hand and the rest into
        // your graveyard" is one move on both sides.
        "underrealm_lich_draw",
        "underrealm_lich_and_rest_in_peace",
        "two_lotus_vales_entering_together",
        "two_sheltered_valleys_entering_together",
        "lotus_vale_entering_as_a_forest_returns_to_hand",
        "a_forest_returning_to_hand_as_lotus_vale_enters",
        "plague_drone_dying_alone_to_the_darkness_crystal",
        "giant_cindermaw_dying_alone_to_the_darkness_crystal",
        "forests_dying_with_ambush_commander_to_the_darkness_crystal",
        "hyena_umbra_destroyed_as_another_creature_is",
        "hyena_umbra_destroyed_in_the_check_another_creature_dies_in",
        "cards_drawn_instead_of_life_gained_for_lifelink",
        // (A choice between effects the reference sees no difference between isn't one.)
        "discard_with_two_madness_abilities",
        "circle_of_solace_and_a_creature_of_every_type",
        // (A choice made before the move, as the spell resolved.)
        "adventure_exiled_by_one_of_two_opponents_effects",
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
        "tatterkite_enters_with_renata",
        "clone_copies_a_tatterkite_with_renata",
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

/// The counters that go with a copy effect are given only if something is copied, and a copy
/// effect applied after it takes them away (CR 707.9e; register
/// `enters-with-if-it-copied-lost-to-a-later-copy-effect`): worded as an exception (Altered Ego)
/// or not (The Mimeoplasm). `(name it enters with, +1/+1 counters)`, ours.
#[test]
fn the_sides_agree_on_counters_that_go_with_a_copy_effect() {
    for (scenario, counters) in [
        ("the_mimeoplasm_copies_a_giant", 2),
        ("essence_of_the_wild_and_then_the_mimeoplasm", 0),
        ("the_mimeoplasm_and_then_essence_of_the_wild", 0),
        ("the_mimeoplasm_copies_a_clone_that_copies_a_wurm", 0),
        ("the_mimeoplasm_copies_a_clone_that_copies_nothing", 3),
        ("altered_ego_copies_a_wurm", 3),
        ("altered_ego_copies_nothing", 0),
        ("altered_ego_copies_a_clone_that_copies_a_wurm", 0),
        ("altered_ego_and_then_essence_of_the_wild", 0),
    ] {
        agrees(scenario);
        let s = scenarios::all().into_iter().find(|s| s.name == scenario);
        let recs = scenarios::run_to_the_end(&s.unwrap());
        let recs = recs.unwrap_or_else(|_| panic!("{scenario} panicked"));
        let skipped: Vec<String> = compare_records(&recs)
            .into_iter()
            .filter(|c| matches!(c.status, Status::Skipped(_)))
            .map(|c| format!("{}: {:?}", c.label, c.status))
            .collect();
        assert!(skipped.is_empty(), "{scenario}: {skipped:?}");
        let entered: Vec<u32> = recs
            .iter()
            .flat_map(|r| &r.results)
            .filter_map(|e| match e {
                EvSnap::Move { to, counters, .. } if to == "battlefield" => Some(
                    counters
                        .iter()
                        .filter(|(k, _)| *k == "+1/+1")
                        .map(|(_, n)| *n)
                        .sum(),
                ),
                _ => None,
            })
            .collect();
        assert_eq!(entered.last(), Some(&counters), "{scenario}: {entered:?}");
    }
}

/// Counters several players put on one permanent at once are one event with a part for each
/// player (register `damage-counters-put-by-different-players-one-event`): which effects apply,
/// whose part a fixed change is made to, and who puts how many in the end.
#[test]
fn the_sides_agree_on_counters_several_players_put_at_once() {
    for (name, expected) in [
        (
            "doom_counters_of_two_players_and_winding_constrictor",
            vec![(0, 1), (1, 2)],
        ),
        (
            "doom_counters_of_two_players_and_doubling_season",
            vec![(0, 2), (1, 2)],
        ),
        ("doom_counters_of_two_players_and_solemnity", vec![]),
        (
            "doom_counters_of_two_players_winding_constrictor_then_vorinclex",
            vec![(1, 4)],
        ),
        (
            "doom_counters_of_two_players_vorinclex_then_winding_constrictor",
            vec![(1, 3)],
        ),
        (
            "infect_damage_of_two_opponents_and_vizier_of_remedies",
            vec![(1, 2), (2, 1)],
        ),
        (
            "infect_damage_of_two_opponents_and_two_viziers_of_remedies",
            vec![(1, 2)],
        ),
        (
            "infect_damage_of_two_opponents_and_vorinclex",
            vec![(1, 1), (2, 1)],
        ),
        (
            "infect_and_toxic_attackers_and_winding_constrictor",
            vec![(0, 3)],
        ),
        (
            "infect_blockers_of_two_teammates_and_vizier_of_remedies",
            vec![(2, 1), (3, 1)],
        ),
        (
            "infect_attackers_of_two_teammates_and_winding_constrictor",
            vec![(0, 1), (1, 3)],
        ),
    ] {
        agrees(name);
        let s = scenarios::all().into_iter().find(|s| s.name == name);
        let compared = compare_records(&scenarios::run(&s.unwrap()));
        let skipped = |c: &Comparison| matches!(c.status, Status::Skipped(_));
        assert!(!compared.iter().any(skipped), "{name}");
        // Theirs, which `agrees` found the same as ours: who puts how many.
        let put = compared
            .iter()
            .flat_map(|c| &c.theirs)
            .find_map(|n| match n {
                N::Counters { by, .. } => Some(by.clone()),
                _ => None,
            });
        assert_eq!(put.unwrap_or_default(), expected, "{name}");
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
        "a_token_copy_of_mox_diamond_with_no_land_card",
        "a_token_copy_of_mox_diamond_with_a_land_card",
        "a_tapped_token_copy_of_lotus_vale",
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

/// The loyalty counter of a +1 ability's cost, which Vorinclex makes two: an effect puts them
/// then, and Doubling Season applies (CR 614.16).
#[test]
fn a_cost_another_effect_changed_agrees_with_doubling_season() {
    for season in [false, true] {
        let (_, recs) = capture("loyalty_cost", || {
            let mut t = TestGame::new(2);
            t.battlefield(P0, "Vorinclex, Monstrous Raider");
            if season {
                t.battlefield(P0, "Doubling Season");
            }
            let ajani = t.battlefield(P0, "Ajani, Caller of the Pride");
            let before = t.counters(ajani, "loyalty");
            t.set_step(P0, Step::PrecombatMain);
            t.activate(P0, ajani, 0, &[]).unwrap();
            let expected = if season { 4 } else { 2 };
            assert_eq!(t.counters(ajani, "loyalty") - before, expected);
        });
        let st: Vec<Status> = compare_records(&recs)
            .into_iter()
            .map(|c| c.status)
            .filter(|s| !matches!(s, Status::Trivial))
            .collect();
        assert!(
            !st.is_empty() && st.iter().all(|s| matches!(s, Status::Agree)),
            "{season}: {st:?}"
        );
    }
}

/// All that `name` compares agrees, and none of it is skipped.
fn agrees_in_all(name: &str) {
    let st = statuses(name);
    assert!(
        !st.is_empty() && st.iter().all(|s| matches!(s, Status::Agree)),
        "{name}: {st:?}"
    );
}

/// The same for the counters of a cost, of damage and of several players' damage at once.
#[test]
fn the_sides_agree_on_counters_no_effect_put_until_one_changed_how_many() {
    for name in [
        "doubling_season_and_vorinclex_with_a_loyalty_cost",
        "doubling_season_and_vizier_of_remedies_with_combat_wither",
        "infect_damage_of_two_opponents_innkeepers_talent_and_doubling_season",
        "infect_damage_of_two_opponents_doubling_season_between_vorinclexs_effects",
        "infect_blockers_of_two_teammates_winding_constrictor_and_doubling_season",
    ] {
        agrees_in_all(name);
    }
}

/// What replace-ref-614-16 has the sides compare (each scenario checks the numbers the rules
/// give): an effect's counters and tokens (614.16), a life total reduced to 0 (Enduring Angel),
/// what follows a prevention for each source and opponent (615.5), and effects on milling.
#[test]
fn the_sides_agree_on_what_replace_ref_614_16_added() {
    let mut bad = Vec::new();
    for name in [
        "pir_and_doubling_season_with_a_plus_two",
        "pir_vorinclex_and_doubling_season_with_a_plus_two",
        "vorinclex_pir_and_doubling_season_with_a_plus_two",
        "pir_and_a_sagas_next_chapter",
        "pir_and_doubling_season_with_a_sagas_next_chapter",
        "enduring_angel_and_life_gained_in_the_same_event",
        "enduring_angel_not_needed_for_life_gained_in_the_same_event",
        "enduring_angel_with_tainted_remedy_and_lifelink",
        "enduring_angel_with_tainted_remedy",
        "a_clone_of_enduring_angel_cant_transform",
        "mindskinner_with_sources_damaging_two_opponents",
        "mindskinner_with_two_sources_damaging_one_opponent",
        "mindskinner_and_the_water_crystal_with_two_opponents",
        "mindskinner_and_the_water_crystal_with_one_opponent_damaged",
        "mindskinner_and_damage_that_cant_be_prevented",
        "the_water_crystal_and_bruvac",
        "bruvac_and_the_water_crystal",
        "undead_alchemist_and_the_water_crystal",
        "hostility_with_a_spell_damaging_two_opponents",
        "hostility_and_doubling_season_with_two_opponents",
        "war_riders_upkeep_with_doubling_season",
        "war_riders_upkeep_with_primal_vigor",
        "war_riders_upkeep_with_doubling_season_and_primal_vigor",
        "goblins_as_a_cost_with_doubling_season",
        "goblins_as_a_cost_with_primal_vigor",
        "goblins_as_a_cost_with_doubling_season_and_primal_vigor",
    ] {
        let st = statuses(name);
        if st.is_empty() || !st.iter().all(|s| matches!(s, Status::Agree)) {
            bad.push(format!("{name}: {st:?}"));
        }
    }
    assert!(bad.is_empty(), "{bad:#?}");
}

#[test]
fn damage_dealt_as_though_its_source_had_infect_isnt_compared() {
    // Phyrexian Unlife: "As long as you have 0 or less life, all damage is dealt to you as
    // though its source had infect." The reference goes by the source's keywords.
    let st = statuses("furnace_and_phyrexian_unlife");
    assert!(
        matches!(&st[..], [Status::Agree, Status::Skipped(why)] if why.contains("infect")),
        "{st:?}"
    );
}

#[test]
fn an_effect_of_what_entered_since_the_event_was_proposed_isnt_compared() {
    // With Thought Reflection one draw is two, and Words of Wilding creates a token instead
    // of each. The first token enters as a copy of Essence of the Wild, so it has an effect
    // on how the second enters: one the game the reference is given doesn't have.
    let st = statuses("a_token_instead_of_each_of_two_draws_with_essence_of_the_wild");
    assert!(
        matches!(&st[..], [Status::Skipped(why), Status::Agree] if why.contains("entered or became a copy")),
        "{st:?}"
    );
}

/// Phytohydra's effect, used on what a blocker deals it before Pariah's has what P0 would be dealt
/// dealt to it: ours doesn't apply it to that (CR 614.5), and the Hydra is dealt 2 damage; the
/// reference has more counters put instead. Mending Hands on P0 leaves 1 of the damage Pariah moves
/// in the other. Likewise Force Bubble's effect, used on what P0 is dealt before 2 damage to P1 is
/// dealt to a creature of P0's (Pariah) and then to P0 (Harm's Way) instead.
#[test]
fn a_replacement_effect_used_before_a_redirection_is_that_reading() {
    for (name, dealt) in [
        ("phytohydra_before_the_pariah_on_it", 2),
        (
            "pariah_then_mending_hands_for_what_phytohydras_effect_waits_for",
            1,
        ),
        ("force_bubble_before_what_two_redirections_bring", 2),
    ] {
        let s = scenarios::all().into_iter().find(|s| s.name == name);
        let cs = compare_records(&scenarios::run(&s.unwrap()));
        let differ: Vec<_> = (cs.iter())
            .filter_map(|c| match &c.status {
                Status::Disagree(f) => Some((f, c.reading)),
                _ => None,
            })
            .collect();
        assert!(!differ.is_empty(), "{name}");
        let ours = format!("amount: {dealt},");
        for (f, reading) in &differ {
            assert_eq!(
                *reading,
                Some("effects-on-damage-that-would-be-dealt-apply-once-for-all-of-it"),
                "{name}: {f:?}"
            );
        }
        assert!(
            differ
                .iter()
                .any(|(f, _)| f.iter().any(|x| x.kind == "events"
                    && x.detail.starts_with("only ours: [Damage {")
                    && x.detail.contains(&ours)
                    && x.detail.contains("only reference: [Counters {"))),
            "{name}: {differ:?}"
        );
    }
}

/// Treacherous Link has what P1's creature would be dealt dealt to P1, and Protector of the Crown
/// what P1 would be dealt to itself. With the Link's effect first the Protector is dealt all of it
/// on both sides, and only ours has something to ask: with the other first, P1 is dealt what the
/// Link brings (CR 614.5), and in the reference the Protector still is. Nor does ours ask whether
/// Crumbling Sanctuary's effect, used before the Link's, or Empyrial Archangel's is applied to what
/// the Link brings.
#[test]
fn a_redirection_used_before_another_brings_more_is_that_reading() {
    agrees("treacherous_link_before_protector_of_the_crown");
    for name in [
        "protector_of_the_crown_before_treacherous_link",
        "crumbling_sanctuary_before_treacherous_link_then_empyrial_archangel",
    ] {
        let s = scenarios::all().into_iter().find(|s| s.name == name);
        let cs = compare_records(&scenarios::run(&s.unwrap()));
        let [c] = &cs[..] else {
            panic!("{name}: {cs:?}");
        };
        assert!(
            matches!(c.status, Status::Disagree(_)),
            "{name}: {:?}",
            c.status
        );
        assert_eq!(
            c.reading,
            Some("effects-on-damage-that-would-be-dealt-apply-once-for-all-of-it"),
            "{name}: {:?}",
            c.status
        );
    }
}

#[test]
fn a_registered_reading_shows_as_a_disagreement() {
    // `replacing-instructions-run-as-the-effect-applies`: ours performs what replaces a loss
    // of the game (Lich's Mirror's shuffle) before the check's zone changes; the reference
    // does with them.
    let s = scenarios::all()
        .into_iter()
        .find(|s| s.name == "lichs_mirror_and_a_creature_dying_together")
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

/// An effect our player isn't offered because a process would go on forever if they kept
/// choosing it (CR 733.3): the reference offers it, and nothing else differs. The owner chose
/// the shuffle before that, and both sides did it.
#[test]
fn a_choice_a_loop_takes_away_is_that_reading() {
    for (name, reading) in [
        (
            "helm_of_obedience_mills_darksteel_colossus_into_leyline_of_the_void",
            "mill-until-exiles-what-could-return-forever",
        ),
        (
            "grindstone_mills_darksteel_colossus_and_progenitus_into_leyline_of_the_void",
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
fn the_sides_agree_on_what_another_effect_said_of_an_entering_replaced_since() {
    // `settled-entry-survives-its-own-instead`: it stays, applied before the permanent's own
    // "instead" effect or after it.
    for name in [
        "kismet_after_lotus_vales_own_effect",
        "doubling_season_after_mox_diamonds_own_effect",
        "kismet_before_lotus_vales_own_effect",
        "doubling_season_before_mox_diamonds_own_effect",
    ] {
        agrees(name);
    }
}

#[test]
fn every_scenario_disagreement_is_at_a_registered_reading() {
    // A new disagreement is a finding to triage (README.md): our bug, the reference's, or
    // a reading to register. A scenario that compares nothing shows none (one whose spell
    // can't be cast, or never resolves): only these are about an effect that applies to
    // nothing on either side.
    let nothing_applies = [
        "doubling_season_opponents_creature",
        "doubling_season_and_noncombat_wither",
        "doubling_season_and_combat_wither",
        "vorinclex_and_the_time_counters_of_a_suspended_card",
        "melira_infect",
        "notion_thief_after_a_draw_from_an_empty_library",
        "enduring_angel_not_needed_at_one_life",
        "the_water_crystal_and_a_mill_of_no_cards",
    ];
    let mut untriaged = Vec::new();
    let mut nothing_compared = Vec::new();
    for s in scenarios::all() {
        let mut compared = false;
        // (A scenario that stops half-way would compare only what came before.)
        let Ok(recs) = scenarios::run_to_the_end(&s) else {
            panic!("scenario {} panicked", s.name);
        };
        for c in compare_records(&recs) {
            compared |= matches!(c.status, Status::Agree | Status::Disagree(_));
            if let Status::Disagree(f) = &c.status {
                if c.reading.is_none() {
                    untriaged.push(format!("{}: {f:?}", c.label));
                }
            }
        }
        if !compared {
            nothing_compared.push(s.name);
        }
    }
    assert!(untriaged.is_empty(), "{untriaged:#?}");
    assert_eq!(nothing_compared, nothing_applies);
}

/// Lotus Vale with a land that can't be sacrificed (Assault Suit on Dryad Arbor): neither
/// counts it among the two (CR 118.3, 701.21a), so with one other land nothing is sacrificed.
#[test]
fn a_land_that_cant_be_sacrificed_doesnt_pay_for_lotus_vale_on_either_side() {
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
        assert!(
            !st.is_empty() && st.iter().all(|s| matches!(s, Status::Agree)),
            "{equipped}: {st:?}"
        );
    }
}

/// Sakashima the Impostor's own effect isn't translated ("except its name is Sakashima the
/// Impostor, it's legendary ..., and it has ..."), whatever it enters as a copy of: Platinum
/// Angel's "you can't lose the game" isn't taken for it.
#[test]
fn an_untranslated_effect_of_what_enters_as_a_copy_isnt_taken_for_a_cant_effect() {
    let (_, recs) = capture("sakashima", || {
        let mut t = TestGame::new(2);
        t.set_step(P0, Step::PrecombatMain);
        t.lands(P0, "Island", 4);
        let angel = t.battlefield(P1, "Platinum Angel");
        let sakashima = t.hand(P0, "Sakashima the Impostor");
        t.answer_choose(P0, &[Entity::Object(angel)]);
        t.cast(P0, sakashima).go();
        t.resolve_all();
        assert_eq!(t.g.battlefield.len(), 6);
    });
    let st: Vec<Status> = compare_records(&recs)
        .into_iter()
        .map(|c| c.status)
        .filter(|s| !matches!(s, Status::Trivial))
        .collect();
    let untranslated = "untranslated effect: Sakashima the Impostor";
    assert!(
        matches!(&st[..], [Status::Skipped(why)] if why == untranslated),
        "{st:?}"
    );
}

/// What Thought Reflection makes of a draw, "draw two cards", is replaced itself: "If an
/// opponent would draw two or more cards, instead you and that player each draw a card." (Alms
/// Collector) That effect isn't translated, and the log has it as a step.
#[test]
fn an_effect_on_the_several_draws_another_effect_makes_isnt_compared() {
    let (_, recs) = capture("alms_collector", || {
        let mut t = TestGame::new(2);
        t.battlefield(P0, "Thought Reflection");
        t.battlefield(P1, "Alms Collector");
        t.g.draw_cards(P0, 1);
        assert_eq!((t.hand_size(P0), t.hand_size(P1)), (1, 1));
    });
    let st: Vec<Status> = compare_records(&recs)
        .into_iter()
        .map(|c| c.status)
        .filter(|s| !matches!(s, Status::Trivial))
        .collect();
    assert!(
        matches!(&st[..], [Status::Skipped(why)] if why == "untranslated effect: Alms Collector"),
        "{st:?}"
    );
}

/// Danitha, Benalia's Hope puts Masterwork of Ingenuity ("You may have this Equipment enter as
/// a copy of any Equipment on the battlefield.") onto the battlefield attached to her, and
/// Authority of the Consuls taps creatures entering. As a copy of Rabbit Battery, which has
/// reconfigure, it isn't one (CR 702.151b), which the reference isn't told; one of Bonesplitter
/// is compared.
#[test]
fn a_copy_of_an_equipment_with_reconfigure_entering_attached_isnt_compared() {
    for (copied, compared) in [("Rabbit Battery", false), ("Bonesplitter", true)] {
        let (_, recs) = capture("masterwork_of_ingenuity", || {
            let mut t = TestGame::new(2);
            t.set_step(P0, Step::PrecombatMain);
            t.battlefield(P1, "Authority of the Consuls");
            let copied = t.battlefield(P1, copied);
            let masterwork = t.graveyard(P0, "Masterwork of Ingenuity");
            for chosen in [masterwork, copied] {
                t.answer_yes(P0, true);
                t.answer_choose(P0, &[Entity::Object(chosen)]);
            }
            t.lands(P0, "Plains", 5);
            let danitha = t.hand(P0, "Danitha, Benalia's Hope");
            t.cast(P0, danitha).go();
            t.resolve_all();
            let copy = t.obj_now(masterwork);
            assert!(copy.attached_to.is_some() && !copy.tapped, "{copied}");
        });
        let st: Vec<Status> = compare_records(&recs)
            .into_iter()
            .map(|c| c.status)
            .filter(|s| !matches!(s, Status::Trivial))
            .collect();
        // (Danitha enters tapped first.)
        let as_it_should = match &st[..] {
            [Status::Agree, Status::Agree] => compared,
            [Status::Agree, Status::Skipped(why)] => !compared && why.contains("reconfigure"),
            _ => false,
        };
        assert!(as_it_should, "{copied}: {st:?}");
    }
}

/// Littjara Mirrorlake ("Create a token that's a copy of target creature you control, except it
/// enters with an additional +1/+1 counter on it.") with Essence of the Wild: the reference can't
/// be told of the counter, so the creation isn't compared. Without the Essence nothing replaces
/// anything.
#[test]
fn a_token_created_with_a_counter_isnt_compared() {
    for (essence, skipped) in [(true, true), (false, false)] {
        let (_, recs) = capture("littjara_mirrorlake", || {
            let mut t = TestGame::new(2);
            t.set_step(P0, Step::PrecombatMain);
            let giant = t.battlefield(P0, "Hill Giant");
            if essence {
                t.battlefield(P0, "Essence of the Wild");
            }
            let lake = t.battlefield(P0, "Littjara Mirrorlake");
            t.lands(P0, "Forest", 2);
            t.lands(P0, "Island", 3);
            t.activate(P0, lake, 1, &[Entity::Object(giant)]).unwrap();
            t.resolve_all();
            let token = |o: &&ObjectId| t.g.obj(**o).is_token();
            let token = *t.g.battlefield.iter().find(token).expect("a token");
            assert_eq!(t.counters(token, "+1/+1"), 1);
        });
        let statuses = compare_records(&recs).into_iter().map(|c| c.status);
        let st: Vec<Status> = statuses.filter(|s| !matches!(s, Status::Trivial)).collect();
        let as_it_should = match &st[..] {
            [] => !skipped,
            [Status::Skipped(why)] => skipped && why.contains("created with counters"),
            _ => false,
        };
        assert!(as_it_should, "{st:?}");
    }
}

/// Wire Surgeons ("Each artifact creature card in your graveyard has encore. Its encore cost is
/// equal to its mana cost."): the three tokens are created at once as copies of one card in exile,
/// and each has that card's abilities: each Metallic Mimic has a creature type chosen for it once,
/// each Arcbound Worker has one counter, and each Phyrexian Metamorph enters as a copy of the
/// Surgeons (the other two disagree if the reference is given the abilities once for each token).
#[test]
fn tokens_copying_one_card_have_its_abilities_once_each() {
    for (name, mana, counters) in [
        ("Metallic Mimic", 2, 0),
        ("Arcbound Worker", 1, 1),
        ("Phyrexian Metamorph", 4, 0),
    ] {
        let (_, recs) = capture("encore", || {
            let mut t = TestGame::new(4);
            t.set_step(P0, Step::PrecombatMain);
            let surgeons = t.battlefield(P0, "Wire Surgeons");
            t.lands(P0, "Island", mana);
            for _ in 0..3 {
                t.answer_yes(P0, true);
                t.answer_choose(P0, &[Entity::Object(surgeons)]);
            }
            let card = t.graveyard(P0, name);
            t.activate(P0, card, 0, &[]).unwrap();
            t.resolve_all();
            let tokens = t.g.permanents().filter(|o| o.is_token());
            let with = tokens.map(|o| o.counter("+1/+1")).collect::<Vec<_>>();
            assert_eq!(with, [counters; 3], "{name}");
        });
        let statuses = compare_records(&recs).into_iter().map(|c| c.status);
        let st: Vec<Status> = statuses.filter(|s| !matches!(s, Status::Trivial)).collect();
        assert!(matches!(&st[..], [Status::Agree]), "{name}: {st:?}");
    }
}

/// Nine-Lives Familiar ("enters with eight revival counters on it if you cast it") taken by
/// Gather Specimens as it enters: ours judges the condition for the player it enters under,
/// who didn't cast it (CR 614.12); the log, and so the reference, has it as the event was
/// proposed, for the player who did. That entry is skipped, with that reason; without Gather
/// Specimens it agrees.
#[test]
fn an_if_you_condition_isnt_compared_when_the_permanent_enters_for_another_player() {
    for taken in [false, true] {
        let (_, recs) = capture("nine_lives_familiar", || {
            let mut t = TestGame::new(2);
            t.set_step(P0, Step::PrecombatMain);
            t.lands(P0, "Swamp", 3);
            t.lands(P1, "Island", 6);
            let familiar = t.hand(P0, "Nine-Lives Familiar");
            let familiar = t.cast(P0, familiar).go();
            if taken {
                let specimens = t.hand(P1, "Gather Specimens");
                t.cast(P1, specimens).go();
            }
            t.resolve_all();
            let now = t.obj_now(familiar);
            assert_eq!(now.controller, if taken { P1 } else { P0 });
            assert_eq!(now.counters.values().sum::<u32>(), 8 * u32::from(!taken));
        });
        let compared = compare_records(&recs);
        let its = |c: &&Comparison| c.cards.iter().any(|n| n == "Nine-Lives Familiar");
        let agrees = compared
            .iter()
            .filter(its)
            .any(|c| matches!(c.status, Status::Agree));
        // Every other group agrees in both games.
        let other: Vec<&Status> = compared
            .iter()
            .map(|c| &c.status)
            .filter(|s| !matches!(s, Status::Trivial | Status::Agree))
            .collect();
        let skipped = |s: &&Status| matches!(s, Status::Skipped(why) if why.contains("another player's control"));
        assert!(
            agrees != taken && other.len() == usize::from(taken) && other.iter().all(skipped),
            "{taken}: {agrees} {other:?}"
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

#[test]
fn an_effect_the_reference_isnt_given_is_counted() {
    // Nefarious Lich's "If damage would be dealt to you, exile that many cards from your
    // graveyard instead" isn't translated. Nobody is dealt damage here; were our engine to
    // miss it where it applies, only this count would show it.
    let name = "notion_thief_devoured_and_the_draws_its_exile_causes";
    let all = scenarios::all();
    let s = all.iter().find(|s| s.name == name).expect(name);
    let mut summary = Summary::default();
    for c in compare_records(&scenarios::run(s)) {
        summary.add(&c);
    }
    assert_eq!(summary.left_out.0, 1);
    let effects: Vec<&String> = summary.effects_left_out.keys().collect();
    assert_eq!(effects.len(), 1, "{effects:?}");
    assert!(
        effects[0].starts_with("Nefarious Lich: If damage would be dealt to you"),
        "{effects:?}"
    );
}

/// The label for a card its owner may not have shuffled back into their library forever
/// (register `mill-until-exiles-what-could-return-forever`) is for that effect alone: were
/// another one missing from the choice as well, that would be a bug of our engine's.
#[test]
fn a_choice_that_would_go_on_forever_is_labelled_only_if_the_shuffle_alone_isnt_offered() {
    let name = "helm_of_obedience_mills_darksteel_colossus_with_two_effects_exiling_it";
    let all = scenarios::all();
    let s = all.iter().find(|s| s.name == name).expect(name);
    let mut recs = scenarios::run(s);
    let disagreements = |recs: &[mtg_engine::replace_log::Record]| -> Vec<Option<&'static str>> {
        (compare_records(recs).into_iter())
            .filter(|c| matches!(c.status, Status::Disagree(_)))
            .map(|c| c.reading)
            .collect()
    };
    let reading = Some("mill-until-exiles-what-could-return-forever");
    assert_eq!(disagreements(&recs), [reading]);
    // The same log, had ours offered nothing beside Leyline of the Void's effect.
    let steps = recs.iter_mut().flat_map(|r| &mut r.steps);
    let mut doctored = 0;
    for step in steps.filter(|s| s.no_return.is_some()) {
        assert_eq!((step.cands.len(), step.picked, step.asked), (2, 0, true));
        step.cands.truncate(1);
        step.asked = false;
        doctored += 1;
    }
    assert_eq!(doctored, 1);
    assert_eq!(disagreements(&recs), [None]);
}

/// An effect applies once to all the damage dealt at the same time, or to each source's, as its
/// words say (register `effects-on-damage-that-would-be-dealt-apply-once-for-all-of-it`, the
/// reference's reading 32).
#[test]
fn the_sides_agree_on_damage_from_several_sources() {
    for name in [
        "two_force_bubbles_and_two_attackers",
        "two_pariahs_and_three_attackers",
        "phytohydra_and_hardened_scales_and_two_blockers",
        "pariah_then_force_bubble",
        "force_bubble_then_pariah",
        "two_palisade_giants_and_a_blocked_trampler",
        "two_palisade_giants_the_other_first",
        "nine_lives_then_force_bubble",
        "nine_lives_for_each_and_force_bubble",
        "nine_lives_after_force_bubble",
        "pariah_on_a_phytohydra_that_is_dealt_damage_too",
        "energy_field_and_force_bubble",
        "nine_lives_and_two_attackers",
        "vigor_and_palisade_giant_for_two_blocked_attackers",
        "palisade_giant_and_vigor_for_two_blocked_attackers",
        "chant_of_vitu_ghazi_and_force_bubble",
        "palisade_giant_then_torbran_for_a_blocked_trampler",
        "torbran_then_palisade_giant_for_a_blocked_trampler",
        "torbran_for_a_blockers_damage_then_palisade_giant",
        "arc_lightning_with_torbran_then_palisade_giant",
        "mending_hands_and_phytohydra_for_three_blockers",
        "phytohydra_and_mending_hands_for_three_blockers",
        "mending_hands_on_palisade_giant_for_three_attackers",
        "pariahs_creature_dealt_damage_by_the_same_source_then_doubled",
        "pariahs_creature_dealt_damage_twice_by_the_same_source_then_doubled",
        "three_en_kor_shields_and_three_blockers",
        "six_en_kor_shields_and_three_blockers",
        "vigor_and_argothian_treefolk_for_the_second_blockers_damage",
        "vigor_and_argothian_treefolk_for_the_first_blockers_damage",
        "earthquake_with_effects_on_each_recipients_damage",
        "a_shield_counter_on_palisade_giant_beside_effects_on_amounts",
    ] {
        agrees(name);
    }
    // Ours looks at the damage that may be dealt to something else instead first, and asks about
    // it in that order, and it asks once about all the damage of which its player makes the same
    // choice: only the questions differ.
    for (name, dealt) in [
        ("arc_lightning_with_palisade_giant_then_torbran", vec![5]),
        (
            "two_sources_damage_with_palisade_giant_then_torbran",
            vec![4, 5],
        ),
        (
            "chant_of_vitu_ghazi_before_the_pariah_on_vigors_creature",
            vec![],
        ),
        ("blessed_sanctuary_before_a_shield_counter", vec![]),
        (
            "shield_counter_before_what_warrior_en_kor_has_dealt_there",
            vec![],
        ),
        ("marauders_then_pariah_then_chant_of_vitu_ghazi", vec![]),
    ] {
        let s = scenarios::all().into_iter().find(|s| s.name == name);
        let mut found = Vec::new();
        for c in compare_records(&scenarios::run(&s.unwrap())) {
            match &c.status {
                Status::Trivial => continue,
                Status::Disagree(findings) if c.reading.is_some() => {
                    let questions = findings.iter().all(|f| f.kind == "decision");
                    assert!(questions, "{name}: {findings:?}");
                }
                status => assert!(matches!(status, Status::Agree), "{name}: {status:?}"),
            }
            let (mut ours, mut theirs) = (c.ours, c.theirs);
            ours.sort();
            theirs.sort();
            assert_eq!(ours, theirs, "{name}");
            found.extend(ours.iter().filter_map(|n| match n {
                N::Damage { amount, .. } => Some(*amount),
                _ => None,
            }));
        }
        found.sort();
        assert_eq!(found, dealt, "{name}");
    }
}

/// Life paid is life lost, so effects on losing life apply to it (CR 119.4), those on paying it
/// first (register `effects-on-paying-life-come-before-effects-on-losing-it`; the reference's
/// reading 33).
#[test]
fn the_sides_agree_on_life_paid() {
    for (name, lost) in [
        ("fetch_land_paid_for_under_bloodletter", vec![2]),
        ("breeding_pool_paid_for_under_bloodletter", vec![4]),
        (
            "breeding_pool_paid_for_with_ashiok_under_bloodletter",
            vec![],
        ),
        ("breeding_pool_pay", vec![2]),
    ] {
        agrees(name);
        let s = scenarios::all().into_iter().find(|s| s.name == name);
        let theirs: Vec<N> = compare_records(&scenarios::run(&s.unwrap()))
            .into_iter()
            .flat_map(|c| c.theirs)
            .collect();
        let losses = theirs.iter().filter_map(|n| match n {
            N::LoseLife { amount, .. } => Some(*amount),
            _ => None,
        });
        assert_eq!(losses.collect::<Vec<_>>(), lost, "{name}: {theirs:?}");
    }
}

/// On boards at random with effects on damage and shields, what becomes of damage dealt at the
/// same time is what the reference says, and by its players' choices it can come to the same in
/// whatever order it's given.
#[test]
fn damage_on_boards_at_random_agrees_in_any_order() {
    let cards = damage::cards();
    let (mut agree, mut all_ways) = (0, 0);
    // (The last: whether Channel Harm dealt its damage before a shield counter was removed for the
    // same damage depended on the order it was given in, not on a choice; register `rider-order`.)
    for seed in (0..200).chain([2026123017101]) {
        let (dealt, compared) = damage::compared(seed, &cards);
        for c in compared {
            agree += usize::from(matches!(c.status, Status::Agree));
            if let (Status::Disagree(findings), None) = (&c.status, c.reading) {
                panic!("damage {seed}: {}: {findings:?}", dealt.board);
            }
        }
        match damage::in_another_order(seed, &cards) {
            Some(Compared::Same) => all_ways += 1,
            Some(Compared::Different(found)) => panic!("damage {seed}: {found:#?}"),
            Some(Compared::SharesAShield(_)) | None => (),
        }
    }
    assert!(
        agree > 50 && all_ways > 150,
        "{agree} agree, {all_ways} in any order"
    );
}

/// Which of two effects comes first is one choice for all the damage both apply to, and ours asks
/// it once. Had it applied the other one first to some of it without asking, the reference, whose
/// player may choose for that part alone, would come to the same. That's a finding all the same,
/// not the registered reading.
#[test]
fn an_effect_applied_against_its_players_choice_is_a_finding() {
    let name = "mending_hands_waits_for_what_an_adamantoise_would_be_dealt";
    let s = scenarios::all().into_iter().find(|s| s.name == name);
    let mut recs = scenarios::run(&s.unwrap());
    // P0 chose Mending Hands over Ancient Adamantoise's effect for the damage to Palisade Giant.
    // The last damage is redirected there, and so Mending Hands prevents 1 of it before it's
    // redirected to the Adamantoise. Here it's redirected first, which leaves nothing to prevent.
    recs.pop(); // (the game afterwards)
    let last = recs.last_mut().unwrap();
    let applied: Vec<&str> = (last.steps.iter())
        .map(|s| &s.cands[s.picked].text[..13])
        .collect();
    assert_eq!(applied, ["Palisade Gian", "Mending Hands", "Ancient Adama"]);
    last.steps.remove(1);
    let EvSnap::Damage { amount, .. } = last.event else {
        panic!("{:?}", last.event);
    };
    for e in last.results.iter_mut().chain([&mut last.steps[1].event]) {
        if let EvSnap::Damage { amount: n, .. } = e {
            *n = amount;
        }
    }
    let found: Vec<Comparison> = (compare_records(&recs).into_iter())
        .filter(|c| !matches!(c.status, Status::Trivial))
        .collect();
    let [Comparison {
        status: Status::Disagree(findings),
        reading: None,
        ..
    }] = &found[..]
    else {
        let status = |c: &Comparison| format!("{:?} {:?}", c.status, c.reading);
        panic!("{:#?}", found.iter().map(status).collect::<Vec<_>>());
    };
    let kinds: Vec<&str> = findings.iter().map(|f| f.kind.as_str()).collect();
    assert_eq!(kinds, ["decision", "order"], "{findings:?}");
}
