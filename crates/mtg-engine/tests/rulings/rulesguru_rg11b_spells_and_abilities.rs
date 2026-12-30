//! Situations of RulesGuru's questions (docs/rulesguru/README.md, batch rg-11), in our own
//! words: spells and abilities resolving, keyword actions, copies, companions and combat
//! (CR 601–608, 700–702).

use crate::r_p102_common::alternatives;
use crate::r_residue_counters_common::{dealt_to, marked};
use crate::r_s01_common::{attack_with, stack_library};
use crate::r_s06_common::{activate_containing, attached_to};
use crate::r_s09_common::legal_attack;
use crate::r_s17_common::{face, name_of};
use crate::r_s24_common::controller;
use crate::rulesguru_common::*;
use crate::rulesguru_rg07_common::*;
use crate::rulesguru_rg08_common::*;
use mtg_engine::decision::{Action, Answer, SpecialAction};
use mtg_engine::keywords::KeywordKind;
use mtg_engine::object::{CastMethod, FaceState, Zone};
use mtg_engine::reveal::is_revealed;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::types::CardType;
use mtg_engine::*;

fn o(id: ObjectId) -> Entity {
    Entity::Object(id)
}

#[test]
fn neither_devil_deals_damage_once_one_of_the_fighters_is_gone() {
    cr!("608.2b", "701.14b", "702.127a");
    rulesguru!(529);
    for response in [true, false] {
        let mut t = game(&["Prepare // Fight", "Guerrilla Tactics", "Hulking Devil"]);
        let mine = t.battlefield(P0, "Hulking Devil");
        let theirs = t.battlefield(P1, "Hulking Devil");
        let fight = t.graveyard(P0, "Prepare // Fight");
        add_mana(&mut t, P0, "GCCC");
        t.cast(P0, fight)
            .method(CastMethod::Keyword(KeywordKind::Aftermath))
            .targets(&[o(mine), o(theirs)])
            .go();
        if response {
            respond(&mut t, P1, "Guerrilla Tactics", "RC", &[o(mine)]);
        }
        t.resolve_all();
        assert!(!t.on_battlefield(mine));
        assert_eq!(t.on_battlefield(theirs), response);
        let dealt = if response { vec![] } else { vec![5] };
        assert_eq!(dealt_to(&t, o(theirs)), dealt);
        assert_eq!(t.zone(fight), Zone::Exile);
    }
}

#[test]
fn volraths_shapeshifter_sees_the_exploring_that_gave_it_nicanzils_text() {
    cr!("701.44a", "701.44b", "603.2", "612.6");
    rulesguru!(693);
    // Merfolk Branchwalker explores and reveals Nicanzil, which is put into the graveyard
    // or stays on top of the library.
    for milled in [true, false] {
        let mut t = game(&[
            "Volrath's Shapeshifter",
            "Merfolk Branchwalker",
            "Nicanzil, Current Conductor",
        ]);
        let shifter = t.battlefield(P0, "Volrath's Shapeshifter");
        let nicanzil = t.library_top(P0, "Nicanzil, Current Conductor");
        t.answer_yes(P0, milled);
        cast_out(&mut t, P0, "Merfolk Branchwalker", "GC", &[]);
        assert_eq!(t.zone(nicanzil) == Zone::Graveyard(P0), milled);
        assert_eq!(t.counters(shifter, "+1/+1"), u32::from(milled));
        assert_eq!(t.pt(shifter), if milled { (3, 4) } else { (0, 1) });
    }
}

#[test]
fn adapt_does_nothing_once_hydra_trainer_has_a_counter() {
    cr!("701.46a", "608.2h");
    rulesguru!(819);
    for (response, counters) in [(true, 1), (false, 2)] {
        let mut t = game(&["Hydra Trainer", "Show of Confidence"]);
        let trainer = t.battlefield(P0, "Hydra Trainer");
        add_mana(&mut t, P0, "GCC");
        activate_containing(&mut t, P0, trainer, "Adapt").unwrap();
        if response {
            let show = t.hand(P0, "Show of Confidence");
            cast_for(&mut t, P0, show, "WC", &[o(trainer)]);
        }
        t.resolve_all();
        assert_eq!(t.counters(trainer, "+1/+1"), counters);
    }
}

#[test]
fn grave_pact_triggers_for_each_of_three_bears_destroyed_together() {
    cr!("603.2c", "700.1");
    ruling!(
        "Grave Pact",
        "If multiple creatures you control die at the same time, Grave Pact's ability will trigger that many times."
    );
    rulesguru!(1004);
    let mut t = game(&["Grave Pact", "Plague Wind"]);
    t.battlefield(P0, "Grave Pact");
    for _ in 0..3 {
        t.battlefield(P0, "Golden Bear");
    }
    for _ in 0..4 {
        t.battlefield(P1, "Shorecomber Crab");
    }
    sorcery(&mut t, P1, "Plague Wind", "BBCCCCCCC", &[]);
    assert_eq!(waiting(&t), 3);
    t.resolve_all();
    assert_eq!(t.named_on_battlefield("Shorecomber Crab").len(), 1);
}

#[test]
fn a_second_rebound_exiles_blossoming_calm_only_once() {
    cr!("702.88a", "702.88c", "616.1");
    rulesguru!(1032);
    let mut t = game(&["Cast Through Time", "Blossoming Calm"]);
    t.battlefield(P0, "Cast Through Time");
    let calm = t.hand(P0, "Blossoming Calm");
    cast_for(&mut t, P0, calm, "W", &[]);
    t.resolve_all();
    assert_eq!(t.life(P0), 22);
    assert_eq!(t.zone(calm), Zone::Exile);
    t.advance_to(P1, Step::Upkeep);
    t.advance_to(P0, Step::Upkeep);
    t.settle();
    assert_eq!(waiting(&t), 1);
    t.answer_yes(P0, true);
    t.resolve_all();
    assert_eq!(t.life(P0), 24);
    // Cast from exile, it doesn't rebound again.
    assert_eq!(t.zone(calm), Zone::Graveyard(P0));
}

/// Polukranos becomes monstrous with X = `x` under Unbound Flourishing, aimed at a Wall of
/// Stone (0/8): its +1/+1 counters, the times its trigger went on the stack, and the
/// damage dealt to the Wall.
fn polukranos_under_unbound_flourishing(x: i64) -> (u32, usize, u32) {
    let mut t = game(&["Unbound Flourishing", "Polukranos, World Eater"]);
    t.battlefield(P0, "Unbound Flourishing");
    let polukranos = t.battlefield(P0, "Polukranos, World Eater");
    let wall = t.battlefield(P1, "Wall of Stone");
    let mana = format!("G{}", "CC".repeat(x as usize));
    add_mana(&mut t, P0, &mana);
    t.answer(P0, DecisionKind::X, Answer::Number(x));
    activate_containing(&mut t, P0, polukranos, "Monstrosity").unwrap();
    t.settle();
    let mut triggers = 0;
    while t.stack_len() > 0 {
        t.answer_targets(P0, &[o(wall)]);
        let before = t.stack_len();
        t.resolve();
        t.settle();
        let now = crate::r_s01_common::triggers_on_stack(&t, "becomes monstrous");
        triggers += usize::from(now > 0 && t.stack_len() == before);
        t.clear_answers();
    }
    (t.counters(polukranos, "+1/+1"), triggers, marked(&t, wall))
}

#[test]
fn a_copied_monstrosity_makes_polukranos_monstrous_once() {
    cr!("701.37a", "701.37b", "707.10");
    ruling!("Unbound Flourishing", "The copy has the same value of X.");
    rulesguru!(1047);
    assert_eq!(polukranos_under_unbound_flourishing(2), (2, 1, 2));
}

#[test]
fn polukranos_monstrous_with_x_five_gets_five_counters_and_deals_five() {
    cr!("701.37a", "701.37b", "107.3");
    rulesguru!(1172);
    assert_eq!(polukranos_under_unbound_flourishing(5), (5, 1, 5));
}

#[test]
fn an_escaping_spell_can_be_countered() {
    cr!("702.138a", "701.6a", "115.1");
    rulesguru!(1784);
    let mut t = game(&["Induce Paranoia", "Pharika's Spawn"]);
    t.set_step(P1, Step::PrecombatMain);
    let bear = t.battlefield(P0, "Golden Bear");
    let spawn = t.graveyard(P1, "Pharika's Spawn");
    for _ in 0..3 {
        t.graveyard(P1, "Lightning Bolt");
    }
    add_mana(&mut t, P1, "BCCCCC");
    t.g.turn.priority = Some(P1);
    let escape = CastMethod::Keyword(KeywordKind::Escape);
    let spell = t.cast(P1, spawn).method(escape).go();
    let library = t.library_size(P1);
    respond(&mut t, P0, "Induce Paranoia", "UUBC", &[o(spell)]);
    t.resolve_all();
    assert_eq!(t.zone(spawn), Zone::Graveyard(P1));
    assert_eq!(t.library_size(P1), library - 4);
    assert!(t.on_battlefield(bear), "it never entered");
}

#[test]
fn illuna_merged_over_soul_seizer_isnt_attached_as_it_transforms() {
    cr!("731.2a", "731.2i", "702.140e", "701.3b", "704.5m");
    rulesguru!(1933);
    let mut t = game(&["Soul Seizer", "Illuna, Apex of Wishes", "Water Elemental"]);
    let seizer = t.battlefield(P0, "Soul Seizer");
    let elemental = t.battlefield(P1, "Water Elemental");
    mutate_onto(&mut t, P0, "Illuna, Apex of Wishes", "RUUCCC", seizer, true);
    t.clear_answers();
    assert_eq!(name_of(&t, seizer), "Illuna, Apex of Wishes");
    assert!(has_text(&mut t, seizer, "you may transform it"));
    t.set_step(P0, Step::PrecombatMain);
    fight(&mut t, &[(seizer, Entity::Player(P1))], P1, &[]);
    t.answer_targets(P0, &[o(elemental)]);
    t.answer_yes(P0, true);
    t.resolve_all();
    // The Seizer's half turned over: the permanent has its back face's abilities now.
    assert!(!has_text(&mut t, seizer, "you may transform it"));
    assert!(has_text(&mut t, seizer, "You control enchanted creature"));
    assert_eq!(name_of(&t, seizer), "Illuna, Apex of Wishes");
    assert!(t.on_battlefield(seizer));
    assert!(t.obj_now(seizer).is(CardType::Creature));
    assert_eq!(attached_to(&t, seizer), None);
    assert_eq!(controller(&mut t, elemental), P1);
}

#[test]
fn grindstone_repeats_on_an_empty_library_before_hostility_is_shuffled_in() {
    cr!("608.2c", "603.3", "701.17b", "704.5b");
    rulesguru!(2049);
    let mut t = game(&["Grindstone", "Hostility"]);
    t.g.players[P1.idx()].library.clear();
    for _ in 0..2 {
        t.library_top(P1, "Hostility");
    }
    let stone = t.battlefield(P0, "Grindstone");
    add_mana(&mut t, P0, "CCC");
    let p1 = [Entity::Player(P1)];
    activate_containing_at(&mut t, P0, stone, "mills two cards", &p1).unwrap();
    t.resolve();
    t.settle();
    assert_eq!((t.library_size(P1), t.graveyard_size(P1)), (0, 2));
    assert_eq!(waiting(&t), 2);
    t.resolve_all();
    assert_eq!((t.library_size(P1), t.graveyard_size(P1)), (2, 0));
    assert!(!t.has_lost(P1));
}

#[test]
fn the_only_card_selective_adaptation_can_choose_is_put_onto_the_battlefield() {
    cr!("608.2c", "608.2d", "701.23b");
    rulesguru!(2091);
    let mut t = game(&["Selective Adaptation", "Desert Drake"]);
    let mut cards = ["Island"; 7];
    cards[3] = "Desert Drake";
    let drake = stack_library(&mut t, P0, &cards)[3];
    // Its player tries to choose nothing.
    for _ in 0..3 {
        t.answer_choose(P0, &[]);
    }
    let adaptation = t.hand(P0, "Selective Adaptation");
    cast_for(&mut t, P0, adaptation, "GGCCCC", &[]);
    t.resolve_all();
    assert!(t.on_battlefield(drake));
    assert_eq!(count_in(&t, Zone::Graveyard(P0), "Island"), 6);
}

#[test]
fn glasspool_mimic_turns_over_but_stays_a_copy_of_hinterland_hermit() {
    cr!("701.27a", "701.27d", "712.3", "712.7", "707.2");
    rulesguru!(2205);
    // (RulesGuru's answer is from when a modal double-faced card couldn't transform.)
    let mut t = game(&["Glasspool Mimic", "Hinterland Hermit", "Moonmist"]);
    let hermit = t.battlefield(P0, "Hinterland Hermit");
    t.answer_yes(P0, true);
    t.answer_choose(P0, &[o(hermit)]);
    let mimic = cast_out(&mut t, P0, "Glasspool Mimic", "UCC", &[]);
    assert_eq!(name_of(&t, mimic), "Hinterland Hermit");
    respond(&mut t, P0, "Moonmist", "GC", &[]);
    t.g.recompute();
    assert_eq!(name_of(&t, hermit), "Hinterland Scourge");
    assert_eq!(face(&t, mimic), FaceState::Back);
    assert_eq!(name_of(&t, mimic), "Hinterland Hermit");
    assert_eq!(
        types(&mut t, mimic),
        "Creature — Human Rogue Shapeshifter Werewolf"
    );
}

#[test]
fn stronghold_arena_triggers_for_each_of_two_players_dealt_damage() {
    cr!("603.2c", "510.2");
    ruling!(
        "Stronghold Arena",
        "Stronghold Arena's last ability triggers once for each opponent that creatures you control dealt combat damage to, regardless of how many creatures were dealing that damage."
    );
    rulesguru!(2506);
    let mut t = game_of(3, &["Stronghold Arena"]);
    t.battlefield(P0, "Stronghold Arena");
    let bears = [(); 3].map(|_| t.battlefield(P0, "Grizzly Bears"));
    let [p1, p2] = [P1, P2].map(Entity::Player);
    fight(
        &mut t,
        &[(bears[0], p1), (bears[1], p2), (bears[2], p2)],
        P1,
        &[],
    );
    t.settle();
    assert_eq!((t.life(P1), t.life(P2)), (18, 16));
    assert_eq!(waiting(&t), 2);
}

#[test]
fn a_player_who_chose_not_to_search_didnt_for_archive_trap() {
    cr!("118.9", "701.23a", "603.5");
    rulesguru!(2848);
    for searches in [false, true] {
        let mut t = game(&["Sazh Katzroy", "Archive Trap"]);
        t.library_top(P0, "Forest");
        t.answer_yes(P0, searches);
        cast_out(&mut t, P0, "Sazh Katzroy", "GCCC", &[]);
        let trap = t.hand(P1, "Archive Trap");
        t.g.turn.priority = Some(P1);
        assert_eq!(!alternatives(&mut t, P1, trap).is_empty(), searches);
    }
}

#[test]
fn a_goaded_creature_that_phased_out_must_attack_once_its_back() {
    cr!("701.15a", "701.15b", "702.26f", "508.1d");
    rulesguru!(4256);
    let mut t = game(&["Seifer, Balamb Rival", "Brokers Confluence"]);
    let seifer = t.battlefield(P0, "Seifer, Balamb Rival");
    let giant = t.battlefield(P1, "Hill Giant");
    t.answer_targets(P0, &[o(giant)]);
    attack_with(&mut t, &[(seifer, Entity::Player(P1))]);
    t.resolve_all();
    let confluence = t.hand(P1, "Brokers Confluence");
    add_mana(&mut t, P1, "GWUCC");
    t.g.turn.priority = Some(P1);
    t.cast(P1, confluence).modes(&[0, 0, 1]).target(giant).go();
    t.resolve_all();
    assert!(t.obj_now(giant).phased_out);
    t.advance_to(P1, Step::BeginningOfCombat);
    assert!(!t.obj_now(giant).phased_out);
    // It has to attack, and there is only P0 to attack.
    assert!(!legal_attack(&mut t, &[]));
    assert!(legal_attack(&mut t, &[(giant, Entity::Player(P0))]));
}

#[test]
fn an_opponent_sees_whether_masterminds_acquisition_took_the_companion() {
    cr!("103.2b", "702.139a", "701.20a", "400.11b");
    interp!("companion-stays-revealed-outside-the-game");
    ruling!(
        "Zirda, the Dawnwaker",
        "It remains revealed outside the game as the game begins."
    );
    rulesguru!(4325);
    for companion_taken in [true, false] {
        let mut t = game(&["Zirda, the Dawnwaker", "Mastermind's Acquisition"]);
        let [zirda, ring] = ["Zirda, the Dawnwaker", "Sol Ring"]
            .map(|c| t.place_def(P0, mtg_engine::card::card(c), Zone::Outside(P0)));
        assert!(mtg_engine::kw::companion::choose_companion(
            &mut t.g, P0, zirda
        ));
        t.g.flush_events();
        let taken = if companion_taken { zirda } else { ring };
        let acquisition = t.hand(P0, "Mastermind's Acquisition");
        t.answer_choose(P0, &[o(taken)]);
        add_mana(&mut t, P0, "BBCC");
        t.cast(P0, acquisition).modes(&[1]).go();
        t.resolve_all();
        // The card taken isn't shown, but the companion is, for as long as it's outside.
        let taken = t.g.current(taken);
        assert_eq!(t.zone(taken), Zone::Hand(P0));
        assert!(!is_revealed(&t.g, taken));
        assert_eq!(is_revealed(&t.g, zirda), !companion_taken);
        // It can be put into the hand for {3} only if it's still there.
        add_mana(&mut t, P0, "CCC");
        t.g.turn.priority = Some(P0);
        let special = Action::Special(SpecialAction::CompanionToHand { card: zirda });
        assert_eq!(t.g.legal_actions(P0).contains(&special), !companion_taken);
    }
}

#[test]
fn delver_of_secrets_transforms_once_though_it_triggers_twice() {
    cr!("701.27g", "603.2d");
    rulesguru!(4542);
    let mut t = game(&["Harmonic Prodigy", "Delver of Secrets"]);
    t.battlefield(P0, "Harmonic Prodigy");
    let delver = t.battlefield(P0, "Delver of Secrets");
    t.library_top(P0, "Rite of Replication");
    t.set_step(P0, Step::Untap);
    t.advance_to(P0, Step::Upkeep);
    t.settle();
    assert_eq!(waiting(&t), 2);
    let from = t.asked().len();
    for _ in 0..2 {
        t.answer_yes(P0, true);
        t.resolve();
        t.settle();
        assert_eq!(face(&t, delver), FaceState::Back);
        assert_eq!(name_of(&t, delver), "Insectile Aberration");
    }
    // The card may be revealed each time.
    assert_eq!(yes_no_since(&t, P0, from), 2);
}

#[test]
fn a_creature_given_back_with_the_thiefs_boots_on_it_is_modified() {
    cr!("700.9", "301.5", "701.3d");
    ruling!(
        "Sephiroth, Fallen Hero",
        "A creature that is equipped is considered modified no matter who controls the Equipment that's attached to it."
    );
    rulesguru!(4853);
    // P0 takes the Swine and equips it with the Boots' own ability; or has Unexpected
    // Request attach them, which also unattaches them at the end step.
    for equipped in [true, false] {
        let mut t = game(&[
            "Unexpected Request",
            "Swiftfoot Boots",
            "Sephiroth, Fallen Hero",
        ]);
        let swine = t.battlefield(P1, "Nettle Swine");
        let sephiroth = t.battlefield(P1, "Sephiroth, Fallen Hero");
        let boots = t.battlefield(P0, "Swiftfoot Boots");
        let request = t.hand(P0, "Unexpected Request");
        t.answer_yes(P0, !equipped);
        cast_for(&mut t, P0, request, "RCC", &[o(swine)]);
        t.answer_choose(P0, &[o(boots)]);
        t.resolve_all();
        t.clear_answers();
        assert_eq!(controller(&mut t, swine), P0);
        if equipped {
            add_mana(&mut t, P0, "C");
            activate_containing_at(&mut t, P0, boots, "Equip", &[o(swine)]).unwrap();
            t.resolve_all();
        }
        assert_eq!(attached_to(&t, boots), Some(o(swine)));
        t.advance_to(P1, Step::BeginningOfCombat);
        assert_eq!(controller(&mut t, swine), P1);
        assert_eq!(attached_to(&t, boots).is_some(), equipped);
        t.answer_targets(P1, &[o(sephiroth)]);
        t.answer_yes(P1, false);
        attack_with(&mut t, &[(sephiroth, Entity::Player(P0))]);
        t.resolve_all();
        let pt = if equipped { (7, 5) } else { (4, 3) };
        assert_eq!(t.pt(swine), pt, "equipped: {equipped}");
    }
}

#[test]
fn a_party_of_two_lowers_shatterskull_minotaurs_cost_by_two() {
    cr!("700.8", "700.8a", "601.2f");
    ruling!(
        "Shatterskull Minotaur",
        "You can't choose to exclude creatures from this count to lower the number."
    );
    rulesguru!(5006);
    for (mana, casts, lost) in [("RRC", false, 3), ("RRCC", true, 0), ("RRCCC", true, 1)] {
        let mut t = game(&[
            "Shatterskull Minotaur",
            "Tetsuko Umezawa, Fugitive",
            "Soltari Monk",
            "Yurlok of Scorch Thrash",
        ]);
        t.battlefield(P0, "Tetsuko Umezawa, Fugitive");
        t.battlefield(P0, "Soltari Monk");
        t.battlefield(P1, "Yurlok of Scorch Thrash");
        let minotaur = t.hand(P0, "Shatterskull Minotaur");
        add_mana(&mut t, P0, mana);
        assert_eq!(t.cast(P0, minotaur).try_go().is_ok(), casts, "{mana}");
        t.resolve_all();
        // What wasn't spent is lost, and life with it: the fifth mana can't be used up.
        t.advance_to(P0, Step::BeginningOfCombat);
        assert_eq!(t.life(P0), 20 - lost, "{mana}");
    }
}

#[test]
fn erebos_returned_by_animate_dead_is_no_creature_and_is_sacrificed() {
    cr!("704.5m", "303.4c", "702.5c", "608.2c");
    ruling!(
        "Animate Dead",
        "It will be put into the graveyard as a state-based action, causing its delayed triggered ability to trigger. When the trigger resolves, if the creature's still on the battlefield, its controller will sacrifice it."
    );
    rulesguru!(5602);
    let mut t = game(&["Animate Dead", "Erebos, God of the Dead"]);
    let erebos = t.graveyard(P0, "Erebos, God of the Dead");
    let animate = t.hand(P0, "Animate Dead");
    cast_for(&mut t, P0, animate, "BC", &[o(erebos)]);
    t.resolve();
    t.settle();
    t.resolve();
    t.settle();
    assert!(t.on_battlefield(erebos));
    assert!(!t.obj_now(erebos).is(CardType::Creature));
    assert_eq!(t.zone(animate), Zone::Graveyard(P0));
    assert_eq!(waiting(&t), 1);
    t.resolve_all();
    assert_eq!(t.zone(erebos), Zone::Graveyard(P0));
}
