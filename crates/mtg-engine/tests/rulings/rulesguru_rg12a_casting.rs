//! Situations of RulesGuru's questions (docs/rulesguru/README.md, batch rg-12, first part),
//! in our own words: keywords about casting and activating (madness, suspend, morph,
//! miracle, split second, gravestorm, convoke, forecast; CR 702).

use crate::r_p001_common::castable;
use crate::r_p067_common::playable_land;
use crate::r_s01_common::{stack_library, triggers_on_stack};
use crate::r_s02_common::can_cast;
use crate::r_s06_common::attach_new;
use crate::rulesguru_common::*;
use crate::rulesguru_rg07_common::*;
use crate::rulesguru_rg08_common::yes_no_since;
use crate::rulesguru_rg12a_common::*;
use mtg_engine::decision::{Action, Answer, Decision};
use mtg_engine::keywords::KeywordKind;
use mtg_engine::object::{CastMethod, Zone};
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::*;

const FACE_DOWN: CastMethod = CastMethod::FaceDown(KeywordKind::Morph);

#[test]
fn a_morph_creature_with_granted_madness_is_cast_face_up_for_its_mana_cost() {
    cr!("118.9a", "514.3a", "702.35a", "702.37c");
    rulesguru!(6);
    // Five Swamps pay the madness cost, {3}{B}{B}. Three would pay {3}, the cost to cast it
    // face down, or {B}{B}{B}, to turn it face up, and neither is offered.
    for lands in [5, 3] {
        let mut t = game(&["Falkenrath Gorger", "Soul Collector"]);
        t.battlefield(P0, "Falkenrath Gorger");
        t.lands(P0, "Swamp", lands);
        let collector = t.hand(P0, "Soul Collector");
        for _ in 0..7 {
            t.hand(P0, "Forest");
        }
        assert_eq!(t.hand_size(P0), 8);
        t.set_step(P0, Step::End);
        t.answer_choose(P0, &[o(collector)]);
        t.advance_to(P0, Step::Cleanup);
        t.settle();
        assert_eq!(t.zone(collector), Zone::Exile);
        assert_eq!(triggers_on_stack(&t, "adness"), 1);
        let from = t.asked().len();
        t.answer_yes(P0, true);
        t.resolve();
        assert!(!t.offered_since(from).iter().any(|(_, d)| matches!(
            d,
            Decision::ChooseCastingMethod { .. } | Decision::ChooseOption { .. }
        )));
        t.resolve_all();
        let now = t.g.current(collector);
        if lands == 5 {
            assert!(t.on_battlefield(now) && !t.obj_now(now).face_down);
            let left = t.g.permanents().filter(|x| x.chars.name == "Swamp");
            assert!(left.into_iter().all(|x| x.tapped));
        } else {
            assert_eq!(t.zone(now), Zone::Graveyard(P0));
        }
    }
}

#[test]
fn a_card_cant_be_suspended_once_no_more_spells_can_be_cast() {
    cr!("116.2f", "702.62a", "702.62c");
    ruling!(
        "Ecstatic Beauty",
        "You can exile a card in your hand using suspend any time you could cast that card."
    );
    rulesguru!(26);
    for dragon_first in [true, false] {
        let mut t = game(&["Arcane Laboratory", "Goldspan Dragon", "Ecstatic Beauty"]);
        t.battlefield(P0, "Arcane Laboratory");
        let dragon = t.hand(P0, "Goldspan Dragon");
        let beauty = t.hand(P0, "Ecstatic Beauty");
        add_mana(&mut t, P0, "R");
        assert!(can_suspend(&mut t, P0, beauty));
        if dragon_first {
            cast_for(&mut t, P0, dragon, "RRCCC", &[]);
            t.resolve_all();
            assert!(t.on_battlefield(t.g.current(dragon)));
            add_mana(&mut t, P0, "R");
            assert!(!can_suspend(&mut t, P0, beauty));
            assert!(!suspend(&mut t, P0, beauty));
            assert_eq!(t.zone(beauty), Zone::Hand(P0));
        } else {
            // Suspending isn't casting: the other order works.
            assert!(suspend(&mut t, P0, beauty));
            assert_eq!(t.counters(beauty, "time"), 4);
            cast_for(&mut t, P0, dragon, "RRCCC", &[]);
            t.resolve_all();
            assert!(t.on_battlefield(t.g.current(dragon)));
        }
    }
}

#[test]
fn gravestorm_counts_a_land_sacrificed_in_response_to_it() {
    cr!("608.2h", "702.69a");
    rulesguru!(113);
    for in_response in [true, false] {
        let mut t = game(&["Bitter Ordeal", "Ruins of Trokair"]);
        let ruins = t.battlefield(P0, "Ruins of Trokair");
        let (cards, wanted) = (t.library_size(P1), ["Craw Wurm", "Gray Ogre"]);
        let wanted = wanted.map(|n| t.library_top(P1, n));
        let ordeal = t.hand(P0, "Bitter Ordeal");
        cast_for(&mut t, P0, ordeal, "BCC", &[Entity::Player(P1)]);
        t.settle();
        assert_eq!(t.stack_len(), 2);
        if in_response {
            activate_containing_at(&mut t, P0, ruins, "Sacrifice", &[]).unwrap();
            assert!(t.in_graveyard(P0, "Ruins of Trokair"));
        }
        t.resolve();
        // The spell, and a copy for the land.
        assert_eq!(t.stack_len(), 1 + usize::from(in_response));
        for c in wanted {
            t.answer_choose(P0, &[o(c)]);
        }
        t.resolve_all();
        let exiled = wanted.map(|c| t.zone(c) == Zone::Exile);
        assert_eq!(exiled, [true, in_response]);
        let left = cards + 2 - 1 - usize::from(in_response);
        assert_eq!(t.library_size(P1), left);
    }
}

#[test]
fn a_revealed_miracle_card_can_be_taken_with_its_ability_on_the_stack() {
    cr!("603.11", "702.94a", "702.94b");
    ruling!(
        "Banishing Stroke",
        "If the card with miracle leaves your hand before the triggered ability resolves, you won’t be able to cast it using its miracle ability."
    );
    rulesguru!(163);
    for clique in [true, false] {
        let mut t = game(&["Banishing Stroke", "Vendilion Clique"]);
        t.set_step(P0, Step::Upkeep);
        t.battlefield(P1, "Gray Ogre");
        t.lands(P0, "Plains", 1);
        t.hand(P0, "Lightning Bolt");
        let stroke = stack_library(&mut t, P0, &["Banishing Stroke", "Forest"])[0];
        t.answer_yes(P0, true); // reveal it
        t.advance_to(P0, Step::Draw);
        t.settle();
        assert_eq!(triggers_on_stack(&t, "iracle"), 1);
        if clique {
            t.answer_targets(P1, &[Entity::Player(P0)]);
            respond(&mut t, P1, "Vendilion Clique", "UUC", &[]);
            assert_eq!(t.stack_len(), 2, "its ability is above the miracle's");
            let from = t.asked().len();
            t.answer_choose_moved(P1, &[o(stroke)]);
            t.resolve();
            let offered = choices(&t, P1, from);
            assert_eq!(offered[0].len(), 2, "both nonland cards");
            // It's the bottom card of the library, and P0 has drawn another.
            assert_eq!(t.g.player(P0).library.first(), Some(&t.g.current(stroke)));
            assert!(t.in_hand(P0, "Forest"));
        }
        let from = t.asked().len();
        t.answer_yes(P0, true); // cast it
        t.resolve();
        assert_eq!(yes_no_since(&t, P0, from), usize::from(!clique));
        assert_eq!(t.stack_len(), usize::from(!clique));
        t.resolve_all();
        assert_eq!(t.named_on_battlefield("Gray Ogre").is_empty(), !clique);
    }
}

#[test]
fn counterbalance_counters_a_split_second_spell() {
    cr!("702.61a", "702.61b");
    rulesguru!(169);
    for (top, countered) in [("Gray Ogre", true), ("Grizzly Bears", false)] {
        let mut t = game(&["Counterbalance", "Sudden Spoiling"]);
        t.battlefield(P1, "Counterbalance");
        let wurm = t.battlefield(P1, "Craw Wurm");
        t.library_top(P1, top);
        let counterspell = t.hand(P1, "Counterspell");
        let spoiling = t.hand(P0, "Sudden Spoiling");
        cast_for(&mut t, P0, spoiling, "BBC", &[Entity::Player(P1)]);
        t.settle();
        assert_eq!(triggers_on_stack(&t, "reveal the top card"), 1);
        add_mana(&mut t, P1, "UU");
        assert!(!castable(&mut t, P1, counterspell), "split second");
        let from = t.asked().len();
        t.answer_yes(P1, true);
        t.resolve();
        assert_eq!(yes_no_since(&t, P1, from), 1);
        assert_eq!(t.stack_len(), usize::from(!countered), "{top}");
        t.resolve_all();
        t.g.recompute();
        let pt = if countered { (6, 4) } else { (0, 2) };
        assert_eq!(t.pt(wurm), pt, "{top}");
    }
}

#[test]
fn a_creature_spells_ability_cant_target_teysa() {
    cr!("702.16a", "702.16b");
    rulesguru!(229);
    let mut t = game(&[
        "Teysa, Envoy of Ghosts",
        "Lashweed Lurker",
        "Moonglove Extract",
    ]);
    let teysa = t.battlefield(P1, "Teysa, Envoy of Ghosts");
    let ogre = t.battlefield(P1, "Gray Ogre");
    let lurker = t.hand(P0, "Lashweed Lurker");
    let from = t.asked().len();
    t.answer_targets(P0, &[o(ogre)]);
    t.answer_yes(P0, true);
    cast_for(&mut t, P0, lurker, "CCCCCCCC", &[]);
    t.settle();
    assert_eq!(t.stack_len(), 2, "the creature spell, and its ability");
    let offered = t.offered_since(from);
    let candidates = offered.iter().find_map(|(_, d)| match d {
        Decision::ChooseTargets { candidates, .. } => Some(candidates.clone()),
        _ => None,
    });
    let candidates = candidates.expect("a target to choose");
    assert!(candidates.contains(&o(ogre)) && !candidates.contains(&o(teysa)));
    t.resolve();
    assert_eq!(t.zone(ogre), Zone::Library(P1));
    // An artifact's ability can.
    let extract = t.battlefield(P0, "Moonglove Extract");
    let from = t.asked().len();
    activate_containing_at(&mut t, P0, extract, "Sacrifice", &[o(teysa)]).unwrap();
    assert!(targets_offered(&t, from).contains(&o(teysa)));
}

#[test]
fn aether_rift_doesnt_find_a_card_discarded_with_madness() {
    cr!("608.2c", "702.35a");
    rulesguru!(254);
    for (card, cast) in [
        ("Stromkirk Occultist", true),
        ("Stromkirk Occultist", false),
        ("Grizzly Bears", false),
    ] {
        let mut t = game(&["Aether Rift", "Stromkirk Occultist"]);
        t.set_step(P1, Step::End);
        t.battlefield(P0, "Aether Rift");
        t.lands(P0, "Mountain", 2);
        let c = t.hand(P0, card);
        t.advance_to(P0, Step::Upkeep);
        t.settle();
        assert_eq!(t.stack_len(), 1);
        t.answer_yes(P0, false);
        t.answer_yes(P1, false);
        let from = t.asked().len();
        t.resolve();
        for p in [P0, P1] {
            assert_eq!(yes_no_since(&t, p, from), 1, "asked to pay 5 life");
        }
        if card == "Grizzly Bears" {
            assert_eq!(t.zone(c), Zone::Battlefield);
            continue;
        }
        // Nobody paid 5 life, and it stays in exile until the madness ability resolves.
        assert_eq!([t.life(P0), t.life(P1)], [20, 20]);
        assert_eq!(t.zone(c), Zone::Exile);
        t.clear_answers();
        t.settle();
        assert_eq!(triggers_on_stack(&t, "adness"), 1);
        t.answer_yes(P0, cast);
        t.resolve();
        let then = if cast {
            Zone::Stack
        } else {
            Zone::Graveyard(P0)
        };
        assert_eq!(t.zone(c), then);
        t.resolve_all();
        assert_eq!(t.named_on_battlefield(card).len(), usize::from(cast));
    }
}

#[test]
fn a_card_on_top_of_the_library_can_be_cast_but_not_suspended() {
    cr!("116.2f", "702.62a", "702.62c");
    rulesguru!(309);
    let mut t = game(&["Experimental Frenzy", "Nihilith"]);
    let held = t.hand(P0, "Nihilith");
    add_mana(&mut t, P0, "BBCCCC");
    assert!(can_suspend(&mut t, P0, held));
    t.battlefield(P0, "Experimental Frenzy");
    let top = t.library_top(P0, "Nihilith");
    assert!(castable(&mut t, P0, top));
    assert!(!can_suspend(&mut t, P0, top));
    assert!(!suspend(&mut t, P0, top));
    assert_eq!(t.zone(top), Zone::Library(P0));
    // Nor the one in the hand, which can't be cast now.
    assert!(!castable(&mut t, P0, held));
    assert!(!can_suspend(&mut t, P0, held));
}

#[test]
fn playing_lands_from_the_graveyard_doesnt_include_casting_one_face_down() {
    cr!("305.1", "601.3e", "702.37c", "708.4");
    rulesguru!(345);
    let mut t = game(&["Glacierwood Siege", "Zoetic Cavern"]);
    t.answer(P0, DecisionKind::Option, Answer::Index(1)); // Sultai
    t.enter(P0, "Glacierwood Siege");
    t.settle();
    let cavern = t.graveyard(P0, "Zoetic Cavern");
    let held = t.hand(P0, "Zoetic Cavern");
    add_mana(&mut t, P0, "CCC");
    assert!(can_cast(&mut t, P0, held, FACE_DOWN));
    assert!(!can_cast(&mut t, P0, cavern, FACE_DOWN));
    assert!(!castable(&mut t, P0, cavern));
    assert!(t.cast(P0, cavern).method(FACE_DOWN).try_go().is_err());
    assert_eq!(t.zone(cavern), Zone::Graveyard(P0));
    assert!(playable_land(&mut t, P0, cavern));
    t.play_land(P0, cavern).unwrap();
    assert!(t.on_battlefield(t.g.current(cavern)));
    assert!(!t.obj_now(cavern).face_down);
}

#[test]
fn convoke_doesnt_help_pay_a_permanents_mana_cost() {
    cr!("118.12", "702.51a");
    rulesguru!(595);
    for lands in [0, 6] {
        let mut t = game(&["Will-Forged Golem", "Disruption Aura"]);
        t.set_step(P1, Step::End);
        let golem = t.battlefield(P0, "Will-Forged Golem");
        attach_new(&mut t, P1, "Disruption Aura", o(golem));
        let bears = [0; 6].map(|_| t.battlefield(P0, "Grizzly Bears"));
        t.lands(P0, "Wastes", lands);
        t.advance_to(P0, Step::Upkeep);
        t.settle();
        assert_eq!(t.stack_len(), 1);
        t.answer_yes(P0, true);
        t.resolve_all();
        assert_eq!(t.g.is_live(golem), lands == 6);
        assert!(bears.iter().all(|b| !t.obj_now(*b).tapped));
    }
}

#[test]
fn a_forecast_ability_isnt_activated_again_in_an_additional_upkeep() {
    cr!("500.9", "702.57b");
    rulesguru!(610);
    let mut t = game(&["Paradox Haze", "Proclamation of Rebirth"]);
    t.set_step(P1, Step::End);
    attach_new(&mut t, P0, "Paradox Haze", Entity::Player(P0));
    t.lands(P0, "Plains", 12);
    let proclamation = t.hand(P0, "Proclamation of Rebirth");
    let savannah = t.graveyard(P0, "Savannah Lions");
    let elves = t.graveyard(P0, "Llanowar Elves");
    let forecast = |t: &mut TestGame| {
        t.g.turn.priority = Some(P0);
        let actions = t.g.legal_actions(P0);
        actions
            .iter()
            .any(|a| matches!(a, Action::Activate { source, .. } if *source == proclamation))
    };
    t.advance_to(P0, Step::Upkeep);
    t.resolve_all(); // the Haze's ability: another upkeep step
    assert!(forecast(&mut t));
    activate_containing_at(&mut t, P0, proclamation, "Forecast", &[o(savannah)]).unwrap();
    t.resolve_all();
    assert_eq!(t.named_on_battlefield("Savannah Lions").len(), 1);
    let turn = t.g.turn.number;
    t.advance_to(P0, Step::Upkeep);
    t.settle();
    assert_eq!((t.g.turn.number, t.stack_len()), (turn, 0), "the second");
    assert!(!forecast(&mut t));
    assert!(activate_containing_at(&mut t, P0, proclamation, "Forecast", &[o(elves)]).is_err());
    t.clear_answers();
    // In the next turn's first upkeep, it can.
    next_upkeep(&mut t, P0);
    assert!(t.g.turn.number > turn && forecast(&mut t));
}

#[test]
fn a_card_with_suspend_in_the_triplets_victims_hand_can_be_suspended_by_neither() {
    cr!("109.5", "116.2f", "702.62a", "702.62c");
    rulesguru!(781);
    for triplets in [true, false] {
        let mut t = game(&[
            "Sen Triplets",
            "Greater Gargadon",
            "Leyline of Anticipation",
        ]);
        t.set_step(P1, Step::End);
        if triplets {
            t.battlefield(P0, "Sen Triplets");
        }
        // (With it, P1 could suspend the card in P0's turn.)
        t.battlefield(P1, "Leyline of Anticipation");
        let gargadon = t.hand(P1, "Greater Gargadon");
        t.advance_to(P0, Step::Upkeep);
        t.answer_targets(P0, &[Entity::Player(P1)]);
        t.resolve_all();
        t.advance_to(P0, Step::PrecombatMain);
        t.settle();
        for p in [P0, P1] {
            add_mana(&mut t, p, "RCCCCCCCCC");
        }
        assert_eq!(castable(&mut t, P0, gargadon), triplets);
        assert!(!can_suspend(&mut t, P0, gargadon));
        assert!(!suspend(&mut t, P0, gargadon));
        assert_eq!(can_suspend(&mut t, P1, gargadon), !triplets);
        assert_eq!(suspend(&mut t, P1, gargadon), !triplets);
        let then = if triplets {
            Zone::Hand(P1)
        } else {
            Zone::Exile
        };
        assert_eq!(t.zone(gargadon), then);
    }
}
