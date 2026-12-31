//! Situations of the question set No Mercy (docs/question-sets/README.md), in our own
//! words: casting spells and activating abilities, their costs, targets and modes (CR 115,
//! 118, 601, 602, 605, 700.2), and keywords about how cards are cast.

use crate::no_mercy_common::*;
use crate::r_s01_common::{attack_with, stack_library, triggers_on_stack};
use crate::r_s06_common::attach_new;
use crate::r_s17_common::token_copy;
use crate::r_s24_common::{pool, tapped};
use crate::rulesguru_common::*;
use mtg_engine::decision::{Answer, Decision};
use mtg_engine::events::MoveCause;
use mtg_engine::keywords::KeywordKind;
use mtg_engine::kw::offered_costs::OFFERED_ALT_COST;
use mtg_engine::mana::ManaType;
use mtg_engine::object::{CastMethod, FaceState, Zone};
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::*;

#[test]
fn illusionary_mask_with_a_double_faced_card_and_with_a_land_creature() {
    cr!("712.12", "708.3", "708.8", "701.27b", "118.6", "202.1b");
    question!("no-mercy", "1-2");
    ruling!(
        "Illusionary Mask",
        "Both the amount and types of mana you spend on {X} are taken into account"
    );
    let mut t = game(&["Illusionary Mask", "Huntmaster of the Fells", "Dryad Arbor"]);
    let mask = t.battlefield(P0, "Illusionary Mask");
    let arbor = t.hand(P0, "Dryad Arbor");
    let huntmaster = t.hand(P0, "Huntmaster of the Fells");
    let from = t.asked().len();
    // {R}{C}{C}{C} can't pay {2}{R}{G}.
    for mana in ["RCCC", "RGCC"] {
        assert_eq!(t.zone(huntmaster), Zone::Hand(P0));
        t.answer(P0, DecisionKind::X, Answer::Number(4));
        t.answer_choose(P0, &[obj(huntmaster)]);
        t.answer_yes(P0, true);
        use_ability(&mut t, P0, mask, "", mana, &[]).unwrap();
        t.resolve_all();
    }
    // A card without a mana cost is never one that mana could pay for.
    let arbor_offered = t.asked()[from..].iter().any(|(_, d)| {
        matches!(d, Decision::ChooseEntities { candidates, .. }
            if candidates.contains(&obj(arbor)))
    });
    assert!(!arbor_offered && t.zone(arbor) == Zone::Hand(P0));
    let it = t.g.current(huntmaster);
    assert!(t.on_battlefield(it) && t.obj_now(it).face_down);
    assert_eq!((t.pt(it), types(&mut t, it)), ((2, 2), "Creature".into()));
    // Neither entering face down nor being turned face up (as it becomes tapped, here by
    // attacking) is entering or transforming with its ability.
    let wolves = |t: &TestGame| t.named_on_battlefield("Wolf Token").len();
    assert_eq!((wolves(&t), t.life(P0)), (0, 20));
    t.g.objects[it.0 as usize].summoning_sick = false;
    attack_with(&mut t, &[(it, pl(P1))]);
    t.resolve_all();
    assert!(!t.obj_now(it).face_down && tapped(&t, it));
    assert_eq!(t.obj_now(it).face, FaceState::Front);
    assert_eq!(t.obj_now(it).chars.name, "Huntmaster of the Fells");
    assert_eq!((wolves(&t), t.life(P0)), (0, 20));
}

#[test]
fn fist_of_suns_pays_for_both_halves_of_a_fused_spell() {
    cr!("118.9", "702.102a", "702.102c", "601.2b");
    question!("no-mercy", "1-3");
    for fist in [true, false] {
        let mut t = game(&["Fist of Suns", "Beck // Call"]);
        if fist {
            t.battlefield(P0, "Fist of Suns");
        }
        let card = t.hand(P0, "Beck // Call");
        add_mana(&mut t, P0, "WUBRG");
        t.g.turn.priority = Some(P0);
        let fused = CastMethod::Keyword(KeywordKind::Fuse);
        let r = t.cast(P0, card).method(fused).try_go();
        assert_eq!(r.is_ok(), fist);
        if !fist {
            continue;
        }
        assert_eq!(t.g.players[0].mana_pool.total(), 0);
        for _ in 0..4 {
            t.answer_yes(P0, true);
        }
        t.resolve_all();
        // Four Birds, each of which drew a card.
        assert_eq!(t.named_on_battlefield("Bird Token").len(), 4);
        assert_eq!(t.hand_size(P0), 4);
        // Each half alone may be cast for it too.
        let other = t.hand(P0, "Beck // Call");
        let ways = t.g.cast_options(P0, other);
        assert!(ways.iter().any(
            |w| w.alt_source.is_some() && w.method == CastMethod::Alternative(OFFERED_ALT_COST)
        ));
    }
}

#[test]
fn a_forecast_ability_isnt_activated_in_a_second_upkeep_of_the_turn() {
    cr!("702.57b", "500.9");
    question!("no-mercy", "1-12");
    let mut t = game(&["Paradox Haze", "Govern the Guildless"]);
    attach_new(&mut t, P0, "Paradox Haze", pl(P0));
    let bears = t.battlefield(P0, "Grizzly Bears");
    let card = t.hand(P0, "Govern the Guildless");
    upkeep(&mut t, P0, P1);
    t.resolve_all();
    let turn = t.g.turn.number;
    let forecast = "Forecast";
    use_ability(&mut t, P0, card, forecast, "UC", &[obj(bears)]).unwrap();
    t.resolve_all();
    assert!(use_ability(&mut t, P0, card, forecast, "UC", &[obj(bears)]).is_err());
    t.clear_answers();
    // The rest of this upkeep, then the additional one of the same turn.
    t.g.turn.priority = Some(P0);
    let mut left = false;
    let ok = t.g.run_until(10_000, |g| {
        left |= g.turn.step != Step::Upkeep || g.turn.stage != turn::Stage::Priority;
        left && g.turn.step == Step::Upkeep && g.turn.stage == turn::Stage::Priority
    });
    assert!(ok && t.g.turn.number == turn && t.zone(card) == Zone::Hand(P0));
    assert!(use_ability(&mut t, P0, card, forecast, "UC", &[obj(bears)]).is_err());
    t.clear_answers();
    // In the next turn of theirs, again.
    upkeep(&mut t, P0, P1);
    assert!(use_ability(&mut t, P0, card, forecast, "UC", &[obj(bears)]).is_ok());
}

#[test]
fn a_returned_token_of_a_spirit_guide_makes_no_mana() {
    cr!("111.8", "111.7", "608.2c", "605.3a");
    question!("no-mercy", "1-14");
    for token in [true, false] {
        let mut t = game(&["Withdraw", "Simian Spirit Guide"]);
        let mut guide = t.battlefield(P1, "Simian Spirit Guide");
        if token {
            let copy = token_copy(&mut t, P1, guide)[0];
            t.g.move_object(guide, Zone::Exile, MoveCause::Effect, Some(P0));
            guide = copy;
        }
        let bears = t.battlefield(P1, "Grizzly Bears");
        t.answer_yes(P1, true);
        cast_out(&mut t, P0, "Withdraw", "UU", &[obj(guide), obj(bears)]);
        // A card in hand can be exiled for the {1}; a token that left can't change zones.
        assert_eq!(t.on_battlefield(bears), !token, "{}", t.dump_log());
        assert_eq!(t.in_hand(P1, "Grizzly Bears"), token);
        assert!(!t.in_hand(P1, "Simian Spirit Guide"));
    }
}

#[test]
fn volcanic_offerings_second_targets_are_the_opponents_choice() {
    cr!("601.2c", "115.3", "601.7", "601.7b");
    question!("no-mercy", "1-18");
    ruling!(
        "Volcanic Offering",
        "may choose the same target nonbasic land or creature you don’t control that you did"
    );
    for same in [true, false] {
        let mut t = game(&["Volcanic Offering", "Tropical Island"]);
        let mine = [
            t.battlefield(P0, "Mutavault"),
            t.battlefield(P0, "Hill Giant"),
        ];
        let lands = t.lands(P1, "Tropical Island", 2);
        let bears = [0, 1].map(|_| t.battlefield(P1, "Grizzly Bears"));
        t.set_step(P1, Step::End);
        let second = usize::from(!same);
        t.answer_targets(P1, &[obj(lands[second])]);
        t.answer_targets(P1, &[obj(bears[second])]);
        let from = t.asked().len();
        let targets = [obj(lands[0]), obj(bears[0])];
        cast_out(&mut t, P0, "Volcanic Offering", "RCCCC", &targets);
        assert!(!t.on_battlefield(lands[0]) && !t.on_battlefield(bears[0]));
        assert_eq!(t.on_battlefield(lands[1]), same);
        assert_eq!(t.on_battlefield(bears[1]), same);
        // The caster chose first, and nothing they control was ever a possible target.
        let mut choosers = Vec::new();
        for (p, d) in &t.asked()[from..] {
            if let Decision::ChooseTargets { candidates, .. } = d {
                choosers.push(*p);
                assert!(mine.iter().all(|m| !candidates.contains(&obj(*m))));
            }
        }
        assert_eq!(choosers, [P0, P0, P1, P1]);
    }
}

#[test]
fn selvala_cant_be_activated_to_pay_for_a_spell() {
    cr!("605.1a", "601.2g", "602.5");
    question!("no-mercy", "2-11");
    ruling!(
        "Selvala, Explorer Returned",
        "it can’t be activated in the middle of paying for a cost"
    );
    let mut t = game(&[
        "Garruk's Horde",
        "Selvala, Explorer Returned",
        "Elvish Spirit Guide",
    ]);
    t.battlefield(P0, "Garruk's Horde");
    let selvala = t.battlefield(P0, "Selvala, Explorer Returned");
    let top = stack_library(&mut t, P0, &["Grizzly Bears", "Elvish Spirit Guide"]);
    stack_library(&mut t, P1, &["Island"]);
    assert!(!castable(&mut t, P0, top[0]));
    t.g.turn.priority = Some(P0);
    assert!(t.cast(P0, top[0]).try_go().is_err());
    assert_eq!(t.zone(top[0]), Zone::Library(P0));
    assert!(!tapped(&t, selvala));
    // With enough mana, the card on top of the library can be cast.
    add_mana(&mut t, P0, "GC");
    assert!(castable(&mut t, P0, top[0]));
    t.g.players[0].mana_pool = Default::default();
    // Activated beforehand, it draws the Bears: one nonland card revealed, {G}.
    use_ability(&mut t, P0, selvala, "", "", &[]).unwrap();
    assert_eq!(t.stack_len(), 1);
    t.resolve_all();
    assert_eq!(pool(&t, P0, ManaType::G), 1);
    assert_eq!(t.zone(top[0]), Zone::Hand(P0));
    assert!(!castable(&mut t, P0, top[0]));
}

#[test]
fn a_replicate_cost_paid_with_the_djinn_sacrificed_to_the_same_spell_copies_nothing() {
    cr!("702.56a", "601.2b", "601.2f", "601.2h", "601.2i");
    question!("no-mercy", "2-16");
    let mut t = game(&["Djinn Illuminatus", "Altar's Reap"]);
    let djinn = t.battlefield(P0, "Djinn Illuminatus");
    let reap = t.hand(P0, "Altar's Reap");
    t.answer(P0, DecisionKind::OptionalCost, Answer::Number(1));
    t.answer_choose(P0, &[obj(djinn)]);
    cast_for(&mut t, P0, reap, "BBCC", &[]);
    assert_eq!(t.g.players[0].mana_pool.total(), 0);
    assert!(!t.on_battlefield(djinn));
    // As it becomes cast nothing gives it replicate any more.
    t.settle();
    assert_eq!((t.stack_len(), triggers_on_stack(&t, "eplicate")), (1, 0));
    t.resolve_all();
    assert_eq!(t.hand_size(P0), 2);
}

#[test]
fn spellskite_may_target_the_spheres_ability_to_no_effect() {
    cr!("605.1a", "115.7b", "115.5");
    question!("no-mercy", "3-1");
    ruling!(
        "Spellskite",
        "or even if that spell or ability has no targets"
    );
    let mut t = game(&["Spellskite", "Chromatic Sphere"]);
    let skite = t.battlefield(P0, "Spellskite");
    let sphere = t.battlefield(P1, "Chromatic Sphere");
    use_ability(&mut t, P1, sphere, "", "C", &[]).unwrap();
    let ability = *t.g.stack.last().unwrap();
    use_ability(&mut t, P0, skite, "", "U", &[obj(ability)]).unwrap();
    assert_eq!(t.stack_len(), 2);
    t.resolve_all();
    assert_eq!(t.hand_size(P1), 1);
    assert!(t.on_battlefield(skite));
}

#[test]
fn ways_to_hack_more_islands_for_tidewalker() {
    cr!("612.1", "612.2", "613.1c", "305.7", "614.12");
    question!("no-mercy", "3-10");
    // (what's changed, from which type to which, time counters)
    let islands = |t: &TestGame| with_type(t, P0, "Island");
    for (what, from, to, counters) in [
        ("", 0, 0, 0),
        ("Tidewalker", 1, 3, 2),
        ("Blood Moon", 3, 1, 1),
        ("Mountain", 3, 1, 1),
        ("Volcanic Island", 3, 1, 0),
        ("Volcanic Island", 1, 3, 0),
    ] {
        let mut t = game(&["Tidewalker", "Blood Moon", "Magical Hack"]);
        t.battlefield(P0, "Mountain");
        t.battlefield(P0, "Volcanic Island");
        t.battlefield(P1, "Blood Moon");
        assert_eq!(islands(&t), 0);
        let spell = put_on_stack(&mut t, P0, "Tidewalker", "UCC", &[]);
        if !what.is_empty() {
            let target = match what {
                "Tidewalker" => spell,
                "Mountain" => {
                    let all = t.named_on_battlefield("Mountain");
                    all[0]
                }
                _ => the(&t, what),
            };
            // The five basic land types, then the four others.
            pick(&mut t, P0, from);
            pick(&mut t, P0, if to > from { to - 1 } else { to });
            put_on_stack(&mut t, P0, "Magical Hack", "U", &[obj(target)]);
            t.resolve();
        }
        t.resolve();
        t.g.recompute();
        let it = t.g.current(spell);
        assert_eq!(count(&t, it, "time"), counters, "{what} {from} {to}");
        t.settle();
        assert_eq!(t.on_battlefield(it), counters > 0, "{what}");
    }
}

/// How many lands `p` controls have the land type `subtype`.
fn with_type(t: &TestGame, p: PlayerId, subtype: &str) -> usize {
    crate::r_s01_common::with_subtype(t, p, subtype).len()
}

#[test]
fn spellskite_takes_every_target_of_a_confluence_one_activation_each() {
    cr!("700.2d", "115.7b", "601.2c", "608.2b");
    question!("no-mercy", "4-5");
    ruling!(
        "Spellskite",
        "you choose which one target you're changing to Spellskite as Spellskite's ability resolves"
    );
    let mut t = game(&["Mystic Confluence", "Spellskite"]);
    let skite = t.battlefield(P1, "Spellskite");
    let bears = [0, 1].map(|_| t.battlefield(P1, "Grizzly Bears"));
    let card = t.hand(P0, "Mystic Confluence");
    add_mana(&mut t, P0, "UUCCC");
    t.g.turn.priority = Some(P0);
    let targets = [obj(skite), obj(bears[0]), obj(bears[1])];
    let spell = t.cast(P0, card).modes(&[1, 1, 1]).targets(&targets).go();
    for _ in 0..2 {
        use_ability(&mut t, P1, skite, "", "U", &[obj(spell)]).unwrap();
        t.resolve();
    }
    let now = crate::r_s25_common::targets_of(&t, spell);
    assert_eq!(now, [obj(skite); 3]);
    t.resolve_all();
    assert!(t.in_hand(P1, "Spellskite"));
    assert!(bears.iter().all(|b| t.on_battlefield(*b)));
}

#[test]
fn fiery_confluences_damage_to_each_opponent_stays_off_their_planeswalkers() {
    cr!("700.2d", "120.1", "306.8");
    question!("no-mercy", "4-6");
    let mut t = game(&["Fiery Confluence"]);
    let walkers = ["Jace Beleren", "Liliana Vess", "Chandra Nalaar"].map(|n| {
        let w = t.battlefield(P1, n);
        (w, count(&t, w, "loyalty"))
    });
    let card = t.hand(P0, "Fiery Confluence");
    add_mana(&mut t, P0, "RRCC");
    t.g.turn.priority = Some(P0);
    t.cast(P0, card).modes(&[1, 1, 1]).go();
    let from = t.asked().len();
    t.resolve_all();
    assert_eq!(t.life(P1), 14);
    for (w, loyalty) in walkers {
        assert_eq!(count(&t, w, "loyalty"), loyalty);
    }
    let asked = t.asked();
    let choices = asked[from..].iter();
    let choices = choices.filter(|(_, d)| !matches!(d, Decision::Priority { .. }));
    assert_eq!(choices.count(), 0);
}

#[test]
fn a_necromancy_played_by_a_hideaway_land_stays() {
    cr!("702.75a", "608.2g", "601.3b");
    question!("no-mercy", "4-7");
    ruling!(
        "Necromancy",
        "The sacrifice occurs only if you cast it using its own ability."
    );
    let mut t = game(&["Howltooth Hollow", "Necromancy"]);
    let hidden = stack_library(&mut t, P0, &["Necromancy", "Forest", "Forest", "Forest"])[0];
    let giant = t.graveyard(P0, "Hill Giant");
    let hollow = t.enter(P0, "Howltooth Hollow");
    t.answer_choose(P0, &[obj(hidden)]);
    t.resolve_all();
    assert_eq!(t.zone(hidden), Zone::Exile);
    t.set_step(P1, Step::End);
    t.g.objects[hollow.0 as usize].tapped = false;
    t.answer_yes(P0, true);
    t.answer_targets(P0, &[obj(giant)]);
    t.answer_targets(P0, &[obj(giant)]);
    use_ability(&mut t, P0, hollow, "without paying", "B", &[]).unwrap();
    t.resolve_all();
    assert!(t.on_battlefield(hidden) && t.on_battlefield(giant));
    t.advance_to(P0, Step::PrecombatMain);
    assert!(t.on_battlefield(hidden) && t.on_battlefield(giant));
}

#[test]
fn a_terminus_drawn_from_a_sphere_costs_white_once_trinisphere_is_smelted() {
    cr!("605.1a", "702.94a", "601.2f", "118.9d");
    question!("no-mercy", "4-8");
    // P0 has only Plains: {R} comes from the Sphere alone.
    for smelt_first in [true, false] {
        let mut t = game(&["Trinisphere", "Smelt", "Chromatic Sphere", "Terminus"]);
        let trinisphere = t.battlefield(P1, "Trinisphere");
        let sphere = t.battlefield(P0, "Chromatic Sphere");
        t.lands(P0, "Plains", 6);
        let smelt = t.hand(P0, "Smelt");
        let terminus = stack_library(&mut t, P0, &["Terminus"])[0];
        t.battlefield(P1, "Hill Giant");
        t.set_step(P1, Step::End);
        assert!(!castable(&mut t, P0, smelt));
        use_ability(&mut t, P0, sphere, "", "", &[]).unwrap();
        pick(&mut t, P0, 3);
        t.answer_yes(P0, true);
        t.resolve();
        t.settle();
        assert_eq!(pool(&t, P0, ManaType::R), 1);
        assert_eq!(triggers_on_stack(&t, "iracle"), 1);
        let used = |t: &TestGame| crate::r_s01_common::tapped_lands(t, P0);
        if smelt_first {
            // Under Trinisphere Smelt itself takes three mana.
            t.g.turn.priority = Some(P0);
            t.cast_with(P0, smelt, &[obj(trinisphere)]).unwrap();
            t.resolve();
            assert!(!t.on_battlefield(trinisphere));
            assert_eq!((used(&t), pool(&t, P0, ManaType::R)), (3, 0));
        } else {
            t.g.players[0].mana_pool = Default::default();
        }
        let before = used(&t);
        t.answer_yes(P0, true);
        t.resolve_all();
        assert_eq!(t.zone(terminus), Zone::Graveyard(P0));
        assert!(t.named_on_battlefield("Hill Giant").is_empty());
        assert_eq!(used(&t) - before, if smelt_first { 1 } else { 3 });
    }
}
