//! Situations Magic Online's patch notes name as fixed (docs/other-engines/index.tsv, source
//! `mtgo`): the notes of late 2024 to mid-2025.

use crate::r_p081_common::tapped;
use crate::r_p108_common::{obj, put_counters};
use crate::r_p144_common::on_top;
use crate::r_s01_common::{
    asked_since, attack_with, creatures, stack_library, supported, tokens, with_subtype,
};
use crate::r_s02_common::{can_activate, can_cast, create_token, destroy, target_candidates};
use crate::r_s06_common::{activate_containing, attached_to, give_control, has_kw};
use crate::r_s17_common::token_copy;
use crate::r_s24_common::choose_creature_type;
use crate::r_s25_common::{cast_new, lands_for_cost};
use mtg_engine::decision::{Action, Answer, Decision};
use mtg_engine::events::Event;
use mtg_engine::keywords::KeywordKind;
use mtg_engine::object::{CastMethod, FaceState, Zone};
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::types::*;
use mtg_engine::*;

fn pl(p: PlayerId) -> Entity {
    Entity::Player(p)
}

fn game() -> TestGame {
    game_of(2)
}

fn game_of(n: usize) -> TestGame {
    let mut t = TestGame::new(n);
    t.set_step(P0, Step::PrecombatMain);
    t
}

fn stacked_at(t: &mut TestGame, p: PlayerId, step: Step) -> usize {
    t.advance_to(p, step);
    t.settle();
    t.stack_len()
}

#[test]
fn an_unstoppable_slasher_come_back_wrong_goes_back_to_its_owner() {
    cr!("603.10a", "400.3", "400.7");
    supported("Come Back Wrong");
    supported("Unstoppable Slasher");
    let mut t = game();
    let slasher = t.battlefield(P1, "Unstoppable Slasher");
    cast_new(&mut t, P0, "Come Back Wrong", &[obj(slasher)]);
    t.resolve();
    let back = t.named_on_battlefield("Unstoppable Slasher");
    assert_eq!(back.len(), 1);
    assert_eq!(t.obj_now(back[0]).controller, P0);
    // The Slasher's own ability, from its first death, can't find it any more.
    t.resolve_all();
    assert_eq!(t.named_on_battlefield("Unstoppable Slasher"), back);
    // "Sacrifice it at the beginning of your next end step": it dies with no counters on it,
    // and its owner gets it.
    assert_eq!(stacked_at(&mut t, P0, Step::End), 1);
    t.resolve();
    assert!(t.in_graveyard(P1, "Unstoppable Slasher"));
    t.resolve_all();
    let back = t.named_on_battlefield("Unstoppable Slasher");
    assert_eq!(back.len(), 1);
    assert_eq!(t.obj_now(back[0]).controller, P1);
    assert!(tapped(&t, back[0]));
    assert_eq!(t.counters(back[0], "stun"), 2);
}

#[test]
fn a_land_doesnt_trigger_tetzin() {
    cr!("603.2", "712.1", "712.6c", "712.6e");
    supported("Tetzin, Gnome Champion");
    // A double-faced land is no artifact, though the Hostel's back face is one.
    for name in [
        "Forest",
        "Bala Ged Recovery // Bala Ged Sanctuary",
        "Hostile Hostel // Creeping Inn",
    ] {
        supported(name);
        let mut t = game();
        t.battlefield(P0, "Tetzin, Gnome Champion");
        let land = t.hand(P0, name);
        t.play_land(P0, land).unwrap();
        t.settle();
        assert!(t.on_battlefield(land), "{name}");
        assert_eq!(t.stack_len(), 0, "{name}");
    }
    // Nor does a single-faced artifact; a double-faced one does.
    let mut t = game();
    t.battlefield(P0, "Tetzin, Gnome Champion");
    t.enter(P0, "Mind Stone");
    t.settle();
    assert_eq!(t.stack_len(), 0);
    t.enter(P0, "Ore-Rich Stalactite");
    t.settle();
    assert_eq!(t.stack_len(), 1);
    // Halvar, God of Battle // Sword of the Realms is an artifact only with the Sword up.
    for (method, triggers) in [(CastMethod::Normal, 0), (CastMethod::Half(1), 1)] {
        let mut t = game();
        t.battlefield(P0, "Tetzin, Gnome Champion");
        t.lands(P0, "Plains", 4);
        let card = t.hand(P0, "Halvar, God of Battle // Sword of the Realms");
        t.cast(P0, card).method(method).go();
        t.resolve();
        assert_eq!(t.stack_len(), triggers);
    }
}

#[test]
fn karazikars_controller_isnt_their_own_opponent() {
    cr!("109.5", "508.3e");
    supported("Karazikar, the Eye Tyrant");
    // P1 controls P0's Karazikar and attacks P0: "Whenever you attack a player" triggers for
    // P1; "Whenever an opponent attacks another one of your opponents" doesn't for anyone.
    let mut t = game_of(3);
    let karazikar = t.battlefield(P0, "Karazikar, the Eye Tyrant");
    give_control(&mut t, karazikar, P1);
    t.g.objects[karazikar.0 as usize].summoning_sick = false;
    t.battlefield(P0, "Grizzly Bears");
    t.set_step(P1, Step::PrecombatMain);
    attack_with(&mut t, &[(karazikar, pl(P0))]);
    assert_eq!(t.stack_len(), 1);
    t.resolve_all();
    assert_eq!((t.life(P0), t.life(P1), t.life(P2)), (20, 20, 20));
}

#[test]
fn valgavoth_sees_the_active_opponent_among_those_who_lose_life_together() {
    cr!("603.2c", "119.2");
    supported("Valgavoth, Harrower of Souls");
    // "Whenever an opponent loses life for the first time during each of their turns".
    let mut t = game_of(3);
    let v = t.battlefield(P0, "Valgavoth, Harrower of Souls");
    t.set_step(P1, Step::PrecombatMain);
    let hand = t.hand_size(P0);
    // Flame Rift: 4 damage to each player.
    cast_new(&mut t, P1, "Flame Rift", &[]);
    t.resolve_all();
    assert_eq!((t.life(P1), t.life(P2)), (16, 16));
    assert_eq!((t.counters(v, "+1/+1"), t.hand_size(P0)), (1, hand + 1));
}

#[test]
fn cruel_ultimatum_takes_what_there_is() {
    cr!("101.3", "609.3", "701.9a", "608.2c");
    supported("Cruel Ultimatum");
    let mut t = game();
    t.hand(P1, "Forest");
    let giant = t.graveyard(P0, "Hill Giant");
    t.answer_choose(P0, &[obj(giant)]);
    cast_new(&mut t, P0, "Cruel Ultimatum", &[pl(P1)]);
    t.resolve_all();
    assert_eq!((t.hand_size(P1), t.life(P1)), (0, 15));
    assert!(t.in_graveyard(P1, "Forest"));
    assert_eq!((t.hand_size(P0), t.life(P0)), (4, 25));
}

#[test]
fn mana_for_creature_abilities_doesnt_pay_as_a_triggered_ability_resolves() {
    cr!("106.6", "602.1c", "608.2g");
    supported("Gwenna, Eyes of Gaea");
    supported("Tranquil Frillback");
    // Gwenna's mana: "Spend this mana only to cast creature spells or activate abilities of
    // creature sources." Paying {G} for Frillback's ability is neither.
    for other_land in [false, true] {
        let mut t = game();
        t.battlefield(P0, "Gwenna, Eyes of Gaea");
        if other_land {
            t.lands(P0, "Forest", 1);
        }
        t.answer(P0, DecisionKind::Number, Answer::Number(1));
        t.answer(P0, DecisionKind::OptionalCost, Answer::Bool(true));
        t.answer_yes(P0, true);
        t.answer(P0, DecisionKind::Modes, Answer::Indices(vec![2]));
        t.enter(P0, "Tranquil Frillback");
        t.resolve_all();
        assert_eq!(t.life(P0), 20 + 4 * other_land as i32);
        assert!(!tapped(
            &t,
            t.named_on_battlefield("Gwenna, Eyes of Gaea")[0]
        ));
    }
}

#[test]
fn oskar_and_eris_cost_less_for_each_mana_value_in_the_graveyard() {
    cr!("601.2f", "202.3");
    supported("Oskar, Rubbish Reclaimer");
    supported("Eris, Roar of the Storm");
    // {3}{U}{B}: mana values 0, 1 and 2 (twice) make it {U}{B}.
    let mut t = game();
    for name in ["Forest", "Shock", "Mana Leak", "Grizzly Bears"] {
        t.graveyard(P0, name);
    }
    t.lands(P0, "Island", 1);
    let oskar = t.hand(P0, "Oskar, Rubbish Reclaimer");
    assert!(!can_cast(&mut t, P0, oskar, CastMethod::Normal));
    t.lands(P0, "Swamp", 1);
    assert!(can_cast(&mut t, P0, oskar, CastMethod::Normal));
    // Eris ({8}{U}{R}) costs {2} less for each different mana value among instant and sorcery
    // cards: 1 (twice), 2 and 3 make it {2}{U}{R}.
    let mut t = game();
    for name in [
        "Forest",
        "Shock",
        "Opt",
        "Mana Leak",
        "Divination",
        "Hill Giant",
    ] {
        t.graveyard(P0, name);
    }
    t.lands(P0, "Island", 2);
    t.lands(P0, "Mountain", 1);
    let eris = t.hand(P0, "Eris, Roar of the Storm");
    assert!(!can_cast(&mut t, P0, eris, CastMethod::Normal));
    t.lands(P0, "Mountain", 1);
    assert!(can_cast(&mut t, P0, eris, CastMethod::Normal));
}

#[test]
fn amped_raptor_casts_an_x_spell_with_x_0_and_only_after_a_cast_from_hand() {
    cr!("107.3b", "118.9", "601.2b");
    supported("Amped Raptor");
    supported("March of Otherworldly Light");
    // Cast from hand: March ({X}{W}, mana value 1) for {E} with X = 0.
    let mut t = game();
    let march = on_top(&mut t, P0, &["March of Otherworldly Light"])[0];
    let stone = t.battlefield(P1, "Mind Stone");
    let ring = t.battlefield(P1, "Ornithopter");
    let from = t.asked().len();
    t.answer_yes(P0, true);
    t.answer_targets(P0, &[obj(ring)]);
    cast_new(&mut t, P0, "Amped Raptor", &[]);
    t.resolve_all();
    for (_, d) in asked_since(&t, from) {
        if let Decision::ChooseX { max, .. } = d {
            assert_eq!(max, 0);
        }
    }
    assert_eq!(t.zone(march), Zone::Graveyard(P0));
    assert_eq!(crate::r_p015_common::energy(&t, P0), 1);
    assert!(!t.on_battlefield(ring) && t.on_battlefield(stone));
    // Put onto the battlefield: two energy and nothing more.
    let mut t = game();
    let top = on_top(&mut t, P0, &["Shock"])[0];
    t.enter(P0, "Amped Raptor");
    t.resolve_all();
    assert_eq!(crate::r_p015_common::energy(&t, P0), 2);
    assert_eq!(t.zone(top), Zone::Library(P0));
    // Cast from exile: the same.
    let mut t = game();
    let top = on_top(&mut t, P0, &["Amped Raptor", "Forest", "Shock"]);
    cast_new(&mut t, P0, "Reckless Impulse", &[]);
    t.resolve_all();
    assert_eq!(t.zone(top[0]), Zone::Exile);
    lands_for_cost(&mut t, P0, "Amped Raptor");
    let raptor = t.g.current(top[0]);
    t.cast(P0, raptor).go();
    t.resolve_all();
    assert!(t.on_battlefield(raptor));
    assert_eq!(crate::r_p015_common::energy(&t, P0), 2);
    assert_eq!(t.zone(top[2]), Zone::Library(P0));
}

#[test]
fn a_dredge_in_place_of_a_draw_still_leaves_the_discard() {
    cr!("702.52a", "614.6", "608.2c");
    supported("Compulsive Research");
    supported("Stinkweed Imp");
    let mut t = game();
    t.graveyard(P0, "Stinkweed Imp");
    on_top(&mut t, P0, &["Shock"; 7]);
    t.answer_yes(P0, true);
    t.answer(P0, DecisionKind::Replacement, Answer::Index(0));
    cast_new(&mut t, P0, "Compulsive Research", &[pl(P0)]);
    t.resolve_all();
    // The Imp and two Shocks came to hand; two cards of the three are discarded, with five
    // milled and Compulsive Research itself.
    assert_eq!(t.hand_size(P0), 1);
    assert_eq!(t.graveyard_size(P0), 5 + 2 + 1);
}

#[test]
fn an_opponents_soldier_doesnt_untap_your_beachhead() {
    cr!("614.1c", "614.1d", "109.5");
    supported("Fortified Beachhead");
    for (controller, enters_tapped) in [(P1, true), (P0, false)] {
        let mut t = game();
        t.battlefield(controller, "Elite Vanguard");
        let land = t.enter(P0, "Fortified Beachhead");
        assert_eq!(tapped(&t, land), enters_tapped);
    }
}

#[test]
fn brainstorm_under_hullbreacher_puts_back_only_the_cards_there_are() {
    cr!("614.6", "101.3", "121.6");
    supported("Hullbreacher");
    supported("Brainstorm");
    supported("Jace, the Mind Sculptor");
    // Both: "Draw three cards, then put two cards from your hand on top of your library in any
    // order."
    for jace in [false, true] {
        let mut t = game();
        t.battlefield(P1, "Hullbreacher");
        let card = t.hand(P0, "Hill Giant");
        let library = t.library_size(P0);
        if jace {
            let jace = t.battlefield(P0, "Jace, the Mind Sculptor");
            activate_containing(&mut t, P0, jace, "Draw three cards").unwrap();
        } else {
            cast_new(&mut t, P0, "Brainstorm", &[]);
        }
        t.resolve_all();
        assert_eq!(with_subtype(&t, P1, "Treasure").len(), 3);
        assert_eq!((t.hand_size(P0), t.library_size(P0)), (0, library + 1));
        assert_eq!(t.g.library_top(P0), Some(t.g.current(card)));
    }
}

#[test]
fn a_saproling_made_after_its_burst_is_gone_dies() {
    cr!("107.2", "113.7a", "604.7", "704.5f");
    ruling!(
        "Saproling Burst",
        "Each token knows which Saproling Burst it came from."
    );
    supported("Saproling Burst");
    let mut t = game();
    let burst = t.enter(P0, "Saproling Burst");
    let other = t.enter(P0, "Saproling Burst");
    t.resolve_all();
    assert_eq!(
        (t.counters(burst, "fade"), t.counters(other, "fade")),
        (7, 7)
    );
    let bear = t.battlefield(P0, "Grizzly Bears");
    t.battlefield(P1, "Soul Warden");
    t.battlefield(P1, "Blood Artist");
    activate_containing(&mut t, P0, burst, "Remove a fade").unwrap();
    destroy(&mut t, burst);
    t.answer_targets(P1, &[pl(P0)]);
    t.resolve_all();
    // Its size is the number of counters on that Burst, not on the other one: it's created and
    // dies.
    assert_eq!((t.life(P0), t.life(P1)), (19, 22));
    assert!(tokens(&t, P0).is_empty());
    assert_eq!(creatures(&t, P0), vec![bear]);
    activate_containing(&mut t, P0, other, "Remove a fade").unwrap();
    t.resolve_all();
    let saproling = tokens(&t, P0);
    assert_eq!(saproling.len(), 1);
    assert_eq!(t.pt(saproling[0]), (6, 6));
}

#[test]
fn a_creature_valkyries_call_returns_enters_as_an_angel() {
    cr!("611.2e", "614.12", "614.1c", "122.6");
    supported("Valkyrie's Call");
    supported("Giada, Font of Hope");
    // Valkyrie's Call's counter, and Giada's one for the one Angel already here.
    let mut t = game();
    t.battlefield(P0, "Valkyrie's Call");
    t.battlefield(P0, "Giada, Font of Hope");
    let bear = t.battlefield(P0, "Grizzly Bears");
    destroy(&mut t, bear);
    t.resolve_all();
    assert!(t.obj_now(bear).chars.has_subtype("Angel"));
    assert_eq!(t.counters(bear, "+1/+1"), 2);
}

#[test]
fn xolatoyac_untaps_every_permanent_with_a_counter() {
    cr!("603.2b", "109.5", "701.26b");
    supported("Xolatoyac, the Smiling Flood");
    // "At the beginning of your end step, untap each permanent you control with a counter on
    // it.": a counter of any kind.
    let mut t = game();
    t.battlefield(P0, "Xolatoyac, the Smiling Flood");
    let flooded = t.battlefield(P0, "Forest");
    let bear = t.battlefield(P0, "Grizzly Bears");
    let plain = t.battlefield(P0, "Forest");
    let theirs = t.battlefield(P1, "Forest");
    put_counters(&mut t, flooded, "flood", 1);
    put_counters(&mut t, theirs, "flood", 1);
    put_counters(&mut t, bear, "+1/+1", 1);
    for id in [flooded, bear, plain, theirs] {
        t.g.objects[id.0 as usize].tapped = true;
    }
    assert_eq!(stacked_at(&mut t, P0, Step::End), 1);
    t.resolve_all();
    assert!(!tapped(&t, flooded) && !tapped(&t, bear));
    assert!(tapped(&t, plain) && tapped(&t, theirs));
}

#[test]
fn counters_stay_on_creatures_without_abilities() {
    cr!("613.1f", "613.4c", "122.1a");
    supported("Dress Down");
    let mut t = game();
    let crow = t.battlefield(P0, "Storm Crow");
    let angel = t.battlefield(P0, "Serra Angel");
    put_counters(&mut t, crow, "+1/+1", 1);
    put_counters(&mut t, angel, "-1/-1", 1);
    assert!([crow, angel]
        .iter()
        .all(|c| has_kw(&t, *c, KeywordKind::Flying)));
    t.enter(P0, "Dress Down");
    assert!(![crow, angel]
        .iter()
        .any(|c| has_kw(&t, *c, KeywordKind::Flying)));
    assert_eq!((t.pt(crow), t.pt(angel)), ((2, 3), (3, 3)));
}

#[test]
fn an_artifact_sacrificed_as_a_cost_isnt_sacrificed_for_mana_too() {
    cr!("118.3", "601.2h", "701.21a");
    supported("Scrap Compactor");
    supported("Krark-Clan Ironworks");
    // {3}, {T}, Sacrifice this artifact. The Ironworks can sacrifice itself for {C}{C}; the
    // Compactor can't pay {C}{C} toward its own cost.
    for (lands, can) in [(0, false), (1, true)] {
        let mut t = game();
        let compactor = t.battlefield(P0, "Scrap Compactor");
        let ironworks = t.battlefield(P0, "Krark-Clan Ironworks");
        let giant = t.battlefield(P1, "Hill Giant");
        t.lands(P0, "Wastes", lands);
        assert_eq!(can_activate(&mut t, P0, compactor), can, "{lands} lands");
        t.answer_targets(P0, &[obj(giant)]);
        let done = activate_containing(&mut t, P0, compactor, "3 damage").is_ok();
        assert_eq!(done, can);
        t.resolve_all();
        assert_eq!(t.on_battlefield(ironworks), !can);
        assert_eq!(t.on_battlefield(giant), !can);
    }
}

#[test]
fn a_lifecraft_engine_without_abilities_gives_no_bonus() {
    cr!("613.1d", "613.1f", "613.1g");
    supported("Lifecraft Engine");
    let mut t = game();
    choose_creature_type(&mut t, P0, "Bear");
    let engine = t.enter(P0, "Lifecraft Engine");
    t.g.objects[engine.0 as usize].summoning_sick = false;
    let bear = t.battlefield(P0, "Grizzly Bears");
    let giant = t.battlefield(P0, "Hill Giant");
    assert_eq!(t.pt(bear), (3, 3));
    t.enter(P0, "Dress Down");
    // Not a creature, the Engine keeps its abilities.
    assert_eq!(t.pt(bear), (3, 3));
    t.answer_choose(P0, &[obj(giant)]);
    activate_containing(&mut t, P0, engine, "Crew").unwrap();
    t.resolve_all();
    // It became a Bear before it lost the ability that makes it one.
    assert!(t.obj_now(engine).is(CardType::Creature));
    assert!(t.obj_now(engine).chars.has_subtype("Bear"));
    assert_eq!(t.pt(bear), (2, 2));
}

#[test]
fn haste_from_mana_spent_outlasts_an_earlier_loss_of_abilities() {
    cr!("613.7b", "613.1f", "106.6");
    supported("Arena of Glory");
    supported("Dress Down");
    for dress_down_first in [true, false] {
        let mut t = game();
        let arena = t.battlefield(P0, "Arena of Glory");
        t.lands(P0, "Mountain", 1);
        if dress_down_first {
            t.enter(P0, "Dress Down");
        }
        activate_containing(&mut t, P0, arena, "Exert").unwrap();
        let piker = t.hand(P0, "Goblin Piker");
        let piker = t.cast(P0, piker).go();
        t.resolve_all();
        if !dress_down_first {
            assert!(has_kw(&t, piker, KeywordKind::Haste));
            t.enter(P0, "Dress Down");
        }
        assert_eq!(has_kw(&t, piker, KeywordKind::Haste), dress_down_first);
    }
}

#[test]
fn sporocyst_with_x_0_finds_no_land() {
    cr!("107.3m", "704.5f");
    supported("Sporocyst");
    for (x, lands) in [(0, 0), (1, 1)] {
        let mut t = game();
        t.lands(P0, "Forest", 1 + 2 * x);
        on_top(&mut t, P0, &["Forest", "Forest"]);
        let card = t.hand(P0, "Sporocyst");
        t.cast(P0, card).x(x as i64).go();
        t.resolve_all();
        assert_eq!(t.on_battlefield(card), x > 0);
        let now = crate::r_s01_common::with_subtype(&t, P0, "Forest").len();
        assert_eq!(now, 1 + 2 * x + lands, "X = {x}");
    }
}

#[test]
fn words_of_wind_activated_in_the_upkeep_replaces_the_draw_steps_draw() {
    cr!("614.3", "504.1", "614.6");
    for name in ["Words of Wind", "Words of Worship"] {
        supported(name);
        let mut t = TestGame::new(2);
        let words = t.battlefield(P0, name);
        let forest = t.lands(P0, "Forest", 1)[0];
        let theirs = t.battlefield(P1, "Grizzly Bears");
        t.set_step(P1, Step::End);
        t.advance_to(P0, Step::Upkeep);
        activate_containing(&mut t, P0, words, "The next time").unwrap();
        t.resolve_all();
        let (hand, library) = (t.hand_size(P0), t.library_size(P0));
        let wind = name == "Words of Wind";
        if wind {
            t.answer_choose(P0, &[obj(forest)]);
        }
        t.advance_to(P0, Step::PrecombatMain);
        assert_eq!(t.library_size(P0), library, "{name}: no card is drawn");
        assert_eq!(t.life(P0), if wind { 20 } else { 25 });
        assert_eq!(t.hand_size(P0), hand + wind as usize);
        assert_eq!(t.in_hand(P0, "Forest"), wind);
        assert_eq!(t.zone(theirs) == Zone::Hand(P1), wind);
    }
}

#[test]
fn a_token_that_exiles_itself_doesnt_return() {
    cr!("111.7", "111.8");
    supported("Fable of the Mirror-Breaker");
    let mut t = game();
    let fable = t.battlefield(P0, "Fable of the Mirror-Breaker");
    let token = token_copy(&mut t, P0, fable)[0];
    t.settle();
    t.resolve_all();
    let have = t.counters(token, "lore");
    put_counters(&mut t, token, "lore", 3 - have);
    t.settle();
    t.resolve_all();
    // Its last chapter exiled it, and it ceased to exist there.
    assert!(t.g.turn_events.iter().any(|e| matches!(
        e,
        Event::ZoneChange { old, from: Zone::Battlefield, to: Zone::Exile, .. } if *old == token
    )));
    assert!(t.g.exile.is_empty());
    assert!(!t.on_battlefield(token));
    assert!(t.named_on_battlefield("Reflection of Kiki-Jiki").is_empty());
}

#[test]
fn sword_of_the_meek_attaches_to_a_token() {
    cr!("603.6a", "701.3a");
    supported("Sword of the Meek");
    let mut t = game();
    let sword = t.graveyard(P0, "Sword of the Meek");
    t.answer_yes(P0, true);
    let token = create_token(&mut t, P0, "Goblin");
    t.settle();
    t.resolve_all();
    assert_eq!(attached_to(&t, sword), Some(obj(token)));
    assert_eq!(t.pt(token), (2, 3));
}

#[test]
fn welcome_the_dead_counts_cards_no_longer_in_the_graveyard() {
    cr!("608.2h", "608.2i");
    supported("Welcome the Dead");
    let mut t = game();
    let first = t.hand(P0, "Forest");
    t.g.discard(P0, first, None);
    let milled = t.library_top(P0, "Island");
    t.g.mill(P0, 1);
    t.settle();
    for card in [first, milled] {
        let card = t.g.current(card);
        t.g.move_object(
            card,
            Zone::Exile,
            mtg_engine::events::MoveCause::Effect,
            None,
        );
    }
    assert_eq!(t.graveyard_size(P0), 0);
    let discarded = t.hand(P0, "Hill Giant");
    t.answer_choose_moved(P0, &[obj(discarded)]);
    cast_new(&mut t, P0, "Welcome the Dead", &[]);
    t.resolve_all();
    // The Forest and the milled Island (now in exile) and the card this spell had P0 discard.
    let zombies = with_subtype(&t, P0, "Zombie");
    assert_eq!(zombies.len(), 3);
    assert!(zombies.iter().all(|z| tapped(&t, *z)));
}

#[test]
fn satoru_put_onto_the_battlefield_draws_a_card() {
    cr!("603.6a", "603.4", "400.7d");
    supported("Satoru, the Infiltrator");
    let mut t = game();
    let hand = t.hand_size(P0);
    t.enter(P0, "Satoru, the Infiltrator");
    t.resolve_all();
    assert_eq!(t.hand_size(P0), hand + 1);
    let mut t = game();
    cast_new(&mut t, P0, "Satoru, the Infiltrator", &[]);
    t.resolve_all();
    assert_eq!(t.hand_size(P0), 0, "cast with mana");
    // "... or no mana was spent to cast them": cast without paying its mana cost.
    let mut t = game();
    t.battlefield(P0, "Omniscience");
    let card = t.hand(P0, "Satoru, the Infiltrator");
    t.cast(P0, card).method(CastMethod::Free).go();
    t.resolve_all();
    assert_eq!(t.hand_size(P0), 1, "cast for nothing");
}

#[test]
fn tormod_leaving_the_graveyard_doesnt_trigger_itself() {
    cr!("603.10a", "113.6");
    supported("Tormod, the Desecrator");
    let mut t = game();
    let tormod = t.graveyard(P0, "Tormod, the Desecrator");
    cast_new(&mut t, P0, "Reanimate", &[obj(tormod)]);
    t.resolve_all();
    assert!(t.on_battlefield(tormod));
    assert!(tokens(&t, P0).is_empty());
    // A second one, returned while the first is there, does.
    let other = t.graveyard(P0, "Hill Giant");
    cast_new(&mut t, P0, "Reanimate", &[obj(other)]);
    t.resolve_all();
    assert_eq!(tokens(&t, P0).len(), 1);
}

#[test]
fn a_vehicle_crewed_by_a_canyon_vaulter_flies() {
    cr!("702.122a", "702.122b", "603.2");
    supported("Canyon Vaulter");
    for vaulter_crews in [true, false] {
        let mut t = game();
        let copter = t.battlefield(P0, "Aradara Express");
        let vaulter = t.battlefield(P0, "Canyon Vaulter");
        let bears: Vec<_> = (0..2).map(|_| t.battlefield(P0, "Hill Giant")).collect();
        let crew = if vaulter_crews {
            vec![obj(vaulter), obj(bears[0])]
        } else {
            vec![obj(bears[0]), obj(bears[1])]
        };
        t.answer_choose(P0, &crew);
        activate_containing(&mut t, P0, copter, "Crew").unwrap();
        t.settle();
        t.resolve_all();
        assert!(t.obj_now(copter).is(CardType::Creature));
        assert_eq!(has_kw(&t, copter, KeywordKind::Flying), vaulter_crews);
        t.advance_to(P1, Step::Upkeep);
        assert!(!has_kw(&t, copter, KeywordKind::Flying));
    }
}

#[test]
fn a_bounce_land_could_produce_colorless_under_a_damping_sphere() {
    cr!("106.7", "614.1a", "601.2c");
    supported("Break the Ice");
    supported("Damping Sphere");
    for sphere in [false, true] {
        let mut t = game();
        if sphere {
            t.battlefield(P1, "Damping Sphere");
        }
        let karoo = t.battlefield(P1, "Simic Growth Chamber");
        let forest = t.battlefield(P1, "Forest");
        let wastes = t.battlefield(P1, "Wastes");
        let from = t.asked().len();
        let target = if sphere { karoo } else { wastes };
        cast_new(&mut t, P0, "Break the Ice", &[obj(target)]);
        let offered = target_candidates(&t, P0, from).concat();
        assert_eq!(offered.contains(&obj(karoo)), sphere);
        assert!(offered.contains(&obj(wastes)) && !offered.contains(&obj(forest)));
        t.resolve_all();
        assert_eq!(t.zone(target), Zone::Graveyard(P1));
    }
}

#[test]
fn an_enduring_glimmer_returns_past_containment_priest() {
    cr!("614.12", "611.2e", "205.1a");
    ruling!(
        "Containment Priest",
        "if a creature card wasn't cast and is entering the battlefield as a noncreature permanent"
    );
    for name in [
        "Enduring Innocence",
        "Enduring Courage",
        "Enduring Curiosity",
        "Enduring Tenacity",
        "Enduring Vitality",
    ] {
        supported(name);
        let mut t = game();
        t.battlefield(P1, "Containment Priest");
        let glimmer = t.battlefield(P0, name);
        destroy(&mut t, glimmer);
        t.resolve_all();
        assert!(t.on_battlefield(glimmer), "{name}");
        let now = t.obj_now(glimmer);
        assert!(now.is(CardType::Enchantment), "{name}");
        assert!(!now.is(CardType::Creature), "{name}");
        assert!(!now.chars.has_subtype("Glimmer"), "{name}");
        // A creature that isn't cast is exiled instead.
        let bears = t.enter(P0, "Grizzly Bears");
        assert_eq!(t.zone(bears), Zone::Exile);
    }
}

#[test]
fn a_face_down_card_in_exile_has_no_abilities() {
    cr!("406.3a", "113.6b", "603.2f");
    supported("Senu, Keen-Eyed Protector");
    for face_down in [false, true] {
        let mut t = game();
        // Necropotence: "Pay 1 life: Exile the top card of your library face down."
        let senu = if face_down {
            let necropotence = t.battlefield(P0, "Necropotence");
            let senu = on_top(&mut t, P0, &["Senu, Keen-Eyed Protector"])[0];
            activate_containing(&mut t, P0, necropotence, "Exile the top card").unwrap();
            t.resolve_all();
            senu
        } else {
            t.exile(P0, "Senu, Keen-Eyed Protector")
        };
        assert_eq!(t.zone(senu), Zone::Exile);
        let legend = t.battlefield(P0, "Isamaru, Hound of Konda");
        t.attack(&[(legend, pl(P1))], &[]);
        t.resolve_all();
        assert_eq!(t.on_battlefield(senu), !face_down);
    }
}

#[test]
fn six_doesnt_give_retrace_to_an_adventure() {
    cr!("716.3a", "601.3e", "702.81a");
    supported("Six");
    supported("Bonecrusher Giant");
    let mut t = game();
    t.battlefield(P0, "Six");
    let giant = t.graveyard(P0, "Bonecrusher Giant");
    let shock = t.graveyard(P0, "Shock");
    let forest = t.hand(P0, "Forest");
    t.lands(P0, "Mountain", 5);
    t.g.turn.priority = Some(P0);
    t.g.recompute();
    // Only as the creature. A card's faces cast by the same method are one action, so this looks
    // at the ways of casting it.
    let retrace = CastMethod::Keyword(KeywordKind::Retrace);
    let ways = t.g.cast_options(P0, giant);
    assert!(!ways.is_empty());
    assert!(ways
        .iter()
        .all(|w| w.method == retrace && w.face == FaceState::Front));
    assert!(t.g.cast_options(P0, shock).is_empty());
    let from = t.asked().len();
    t.answer_choose(P0, &[obj(forest)]);
    t.cast(P0, giant).method(retrace).go();
    assert!(!t.asked()[from..]
        .iter()
        .any(|(_, d)| matches!(d, Decision::ChooseOption { .. })));
    t.resolve_all();
    assert_eq!(t.named_on_battlefield("Bonecrusher Giant").len(), 1);
    assert_eq!((t.life(P0), t.life(P1)), (20, 20));
}

#[test]
fn parapet_thrasher_triggers_for_each_opponent_your_dragons_damage() {
    cr!("603.2c", "510.2");
    supported("Parapet Thrasher");
    let mut t = game_of(3);
    let thrasher = t.battlefield(P0, "Parapet Thrasher");
    let one = t.battlefield(P0, "Shivan Dragon");
    let two = t.battlefield(P0, "Shivan Dragon");
    let from = t.asked().len();
    attack_with(&mut t, &[(thrasher, pl(P1)), (one, pl(P1)), (two, pl(P2))]);
    t.advance_to(P0, Step::CombatDamage);
    t.settle();
    let modes = asked_since(&t, from)
        .iter()
        .filter(|(_, d)| matches!(d, Decision::ChooseModes { .. }))
        .count();
    assert_eq!(modes, 2, "one ability for P1 and one for P2");
    t.resolve_all();
}

#[test]
fn vorinclex_doubles_no_counters_on_cards_in_exile() {
    cr!("110.1", "122.1", "614.1a");
    supported("Vorinclex, Monstrous Raider");
    // "If you would put one or more counters on a permanent or player, put twice that many ...
    // If an opponent would ..., they put half that many ..., rounded down.": a suspended card is
    // neither. The Bears are a permanent.
    for (p, on_bears) in [(P0, 2), (P1, 0)] {
        let mut t = game();
        t.set_step(p, Step::PrecombatMain);
        t.battlefield(P0, "Vorinclex, Monstrous Raider");
        let vision = t.hand(p, "Ancestral Vision");
        t.lands(p, "Island", 1);
        let action = mtg_engine::decision::SpecialAction::Suspend { card: vision };
        t.g.take_action(p, Action::Special(action));
        assert_eq!(t.zone(vision), Zone::Exile);
        assert_eq!(t.counters(vision, "time"), 4, "{p}");
        let bears = t.battlefield(p, "Grizzly Bears");
        cast_new(&mut t, p, "Battlegrowth", &[obj(bears)]);
        t.resolve_all();
        assert_eq!(t.counters(bears, "+1/+1"), on_bears, "{p}");
    }
}

#[test]
fn prowl_and_freerunning_need_combat_damage() {
    cr!("702.76a", "702.173a", "120.2a", "120.2b");
    for (name, keyword, creature, subtype, power) in [
        (
            "Notorious Throng",
            KeywordKind::Prowl,
            "Oona's Prowler",
            "Rogue",
            3,
        ),
        (
            "Eagle Vision",
            KeywordKind::Freerunning,
            "Nekrataal",
            "Assassin",
            2,
        ),
    ] {
        supported(name);
        for combat in [true, false] {
            let mut t = game();
            t.lands(P0, "Island", 6);
            let source = t.battlefield(P0, creature);
            assert!(t.obj_now(source).chars.has_subtype(subtype));
            let card = t.hand(P0, name);
            if combat {
                t.attack(&[(source, pl(P1))], &[]);
                t.advance_to(P0, Step::PostcombatMain);
            } else {
                t.g.deal_damage(source, pl(P1), power, false);
                t.settle();
            }
            assert_eq!(t.life(P1), 20 - power as i32);
            let method = CastMethod::Keyword(keyword);
            assert_eq!(can_cast(&mut t, P0, card, method), combat, "{name}");
        }
    }
}

#[test]
fn a_chapter_that_sacrifices_a_mountain_needs_one() {
    cr!("118.12", "701.21a");
    supported("The First Eruption");
    // "Sacrifice a Mountain. If you do, this Saga deals 3 damage to each creature."
    for mountain in [false, true] {
        let mut t = game();
        let land = t.battlefield(P0, if mountain { "Mountain" } else { "Forest" });
        let theirs = t.battlefield(P1, "Mountain");
        let saga = t.battlefield(P0, "The First Eruption");
        let bear = t.battlefield(P1, "Grizzly Bears");
        put_counters(&mut t, saga, "lore", 2);
        t.settle();
        t.resolve_all();
        put_counters(&mut t, saga, "lore", 1);
        t.settle();
        // It isn't optional.
        t.answer_yes(P0, false);
        t.resolve_all();
        assert_eq!(t.on_battlefield(bear), !mountain);
        assert_eq!(with_subtype(&t, P0, "Forest").len(), !mountain as usize);
        assert_eq!(t.on_battlefield(land), !mountain);
        assert_eq!(t.in_graveyard(P0, "Mountain"), mountain);
        assert!(t.on_battlefield(theirs));
    }
}

#[test]
fn a_goaded_creature_whose_taxes_cant_be_paid_stays_home() {
    cr!("701.15b", "508.1d");
    supported("Propaganda");
    // Taunt from the Rampart: "Goad all creatures your opponents control."
    supported("Taunt from the Rampart");
    // P1 can't pay for P2's Propaganda: its creature must attack P0, unless P0 has one too.
    for (both, life) in [(false, 18), (true, 20)] {
        let mut t = game_of(3);
        if both {
            t.battlefield(P0, "Propaganda");
        }
        t.battlefield(P2, "Propaganda");
        let bear = t.battlefield(P1, "Grizzly Bears");
        cast_new(&mut t, P0, "Taunt from the Rampart", &[]);
        t.resolve_all();
        t.advance_to(P1, Step::PostcombatMain);
        assert!(t.on_battlefield(bear));
        assert_eq!(tapped(&t, bear), !both);
        assert_eq!((t.life(P0), t.life(P2)), (life, 20));
    }
}

#[test]
fn do_this_only_once_each_turn_stops_a_copy_of_the_ability_too() {
    cr!("603.2h", "707.10");
    supported("Tidus, Yuna's Guardian");
    supported("Strionic Resonator");
    let mut t = game();
    let tidus = t.battlefield(P0, "Tidus, Yuna's Guardian");
    put_counters(&mut t, tidus, "+1/+1", 1);
    // "Enchanted creature has double strike."
    crate::r_s06_common::attach_new(&mut t, P0, "Battle Mastery", tidus);
    let resonator = t.battlefield(P0, "Strionic Resonator");
    t.lands(P0, "Forest", 2);
    let hand = t.hand_size(P0);
    attack_with(&mut t, &[(tidus, pl(P1))]);
    t.advance_to(P0, Step::FirstStrikeDamage);
    t.settle();
    assert_eq!(t.stack_len(), 1);
    let trigger = *t.g.stack.last().unwrap();
    t.answer_targets(P0, &[obj(trigger)]);
    activate_containing(&mut t, P0, resonator, "Copy target").unwrap();
    t.resolve();
    assert_eq!(t.stack_len(), 2);
    t.answer_yes(P0, true);
    t.answer_yes(P0, true);
    t.answer_choose(P0, &[obj(tidus)]);
    t.resolve_all();
    assert_eq!(t.hand_size(P0), hand + 1);
    assert_eq!(t.counters(tidus, "+1/+1"), 2);
    // The action has been taken this turn: the regular damage (5 after 4) doesn't trigger it.
    assert_eq!(stacked_at(&mut t, P0, Step::CombatDamage), 0);
    assert_eq!(t.life(P1), 11);
}

#[test]
fn a_copy_of_an_ability_that_triggers_only_once_each_turn_works() {
    cr!("707.10");
    supported("Tom Bombadil");
    supported("Strionic Resonator");
    // "Whenever the final chapter ability of a Saga you control resolves, reveal cards ...
    // until you reveal a Saga card. Put that card onto the battlefield ... This ability
    // triggers only once each turn." A copy hasn't triggered, and nothing limits what it does.
    let mut t = game();
    t.battlefield(P0, "Tom Bombadil");
    let resonator = t.battlefield(P0, "Strionic Resonator");
    t.lands(P0, "Forest", 2);
    let top = stack_library(
        &mut t,
        P0,
        &["Forest", "The Eldest Reborn", "Forest", "Fall of the Thran"],
    );
    let saga = t.battlefield(P0, "History of Benalia");
    put_counters(&mut t, saga, "lore", 2);
    t.settle();
    t.resolve_all();
    put_counters(&mut t, saga, "lore", 1);
    t.settle();
    assert_eq!(t.stack_len(), 1, "the final chapter ability");
    t.resolve();
    t.settle();
    assert_eq!(t.stack_len(), 1, "Tom Bombadil's ability");
    let trigger = *t.g.stack.last().unwrap();
    t.answer_targets(P0, &[obj(trigger)]);
    activate_containing(&mut t, P0, resonator, "Copy target").unwrap();
    t.resolve_all();
    assert!(t.on_battlefield(top[1]) && t.on_battlefield(top[3]));
}

#[test]
fn mizzixs_mastery_casts_one_copy_and_overloaded_each() {
    cr!("707.12", "702.96a");
    supported("Mizzix's Mastery");
    let mut t = game();
    let bolt = t.graveyard(P0, "Lightning Bolt");
    let shock = t.graveyard(P0, "Shock");
    t.answer_yes(P0, true);
    cast_new(&mut t, P0, "Mizzix's Mastery", &[obj(bolt)]);
    t.answer_targets(P0, &[pl(P1)]);
    t.resolve_all();
    assert_eq!(t.life(P1), 17);
    assert_eq!(t.zone(bolt), Zone::Exile);
    assert_eq!(t.zone(shock), Zone::Graveyard(P0));
    // Overloaded, it copies each of the cards.
    let mut t = game();
    let cards = ["Lightning Bolt", "Shock"].map(|n| t.graveyard(P0, n));
    t.lands(P0, "Mountain", 8);
    let mastery = t.hand(P0, "Mizzix's Mastery");
    t.cast(P0, mastery)
        .method(CastMethod::Keyword(KeywordKind::Overload))
        .go();
    for _ in cards {
        t.answer_yes(P0, true);
        t.answer_targets(P0, &[pl(P1)]);
    }
    t.resolve_all();
    assert_eq!(t.life(P1), 15);
    assert_eq!(cards.map(|c| t.zone(c)), [Zone::Exile; 2]);
}
