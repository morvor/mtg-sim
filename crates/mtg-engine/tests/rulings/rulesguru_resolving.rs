//! Situations of RulesGuru's questions (docs/rulesguru/README.md, batch rg-09), in our own
//! words: casting, resolving, triggered abilities, zone changes and combat.

use crate::r_residue_counters_common::{obj, stack_library, supported};
use crate::r_s06_common::{activate_containing, attached_to};
use crate::r_s11_common::triggered_from;
use crate::r_s21_common::castable;
use crate::r_s24_common::tapped;
use crate::rulesguru_common::*;
use mtg_engine::decision::{Action, Answer};
use mtg_engine::keywords::KeywordKind;
use mtg_engine::object::{CastMethod, Zone};
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::*;

/// `p` casts `name` at `targets` in response, and only it resolves.
fn respond(t: &mut TestGame, p: PlayerId, name: &str, mana: &str, targets: &[Entity]) {
    let c = t.hand(p, name);
    cast_for(t, p, c, mana, targets);
    t.resolve();
    t.settle();
}

#[test]
fn a_spell_that_returns_itself_never_goes_to_the_graveyard() {
    cr!("608.2n", "614.6");
    rulesguru!(47, 48);
    supported("Hanabi Blast");
    supported("Recross the Paths");
    // Rest in Peace and Dryad Militant replace only going to a graveyard.
    let mut t = main_phase(2);
    t.battlefield(P1, "Rest in Peace");
    let island = t.hand(P0, "Island");
    let blast = t.hand(P0, "Hanabi Blast");
    cast_for(&mut t, P0, blast, "RRC", &[Entity::Player(P1)]);
    t.answer_choose(P0, &[obj(island)]);
    t.resolve_all();
    assert_eq!(t.life(P1), 18);
    // It returned; then one of the two cards was discarded at random (and exiled).
    assert_eq!(t.hand_size(P0), 1);
    assert_eq!(t.g.exile.len(), 1);
    assert_eq!(t.graveyard_size(P0), 0);
    let mut t = main_phase(2);
    t.battlefield(P1, "Dryad Militant");
    stack_library(&mut t, P0, &["Forest", "Colossal Dreadmaw"]);
    stack_library(&mut t, P1, &["Island"]);
    cast_out(&mut t, P0, "Recross the Paths", "GCC", &[]);
    assert!(t.in_hand(P0, "Recross the Paths"));
}

#[test]
fn lich_sacrifices_all_the_permanents_or_none() {
    cr!("118.12", "118.3", "101.2", "104.3e");
    interp!("enter-sacrifice-instead-partial");
    rulesguru!(175);
    supported("Lich");
    // P0 controls Lich, `n` Forests and maybe Platinum Angel, and is dealt 3 damage.
    // "Sacrifice that many nontoken permanents" is a cost for "if you can't" (as for Egon,
    // God of Death, by its ruling): with too few, none is sacrificed.
    for (forests, angel, sacrificed, lost) in [
        (0, true, 0, false),
        (1, true, 3, true),
        (1, false, 0, true),
        (5, false, 3, false),
    ] {
        let mut t = main_phase(2);
        let lich = t.enter(P0, "Lich");
        let lands: Vec<ObjectId> = (0..forests).map(|_| t.battlefield(P0, "Forest")).collect();
        if angel {
            t.battlefield(P0, "Platinum Angel");
        }
        assert_eq!(t.life(P0), 0);
        if forests == 5 {
            let three: Vec<Entity> = lands[..3].iter().map(|l| obj(*l)).collect();
            t.answer_choose(P0, &three);
        }
        cast_out(&mut t, P1, "Lightning Bolt", "R", &[Entity::Player(P0)]);
        let what = format!("{forests} Forests, Angel: {angel}");
        assert_eq!(t.graveyard_size(P0), sacrificed, "{what}");
        assert_eq!(t.has_lost(P0), lost, "{what}");
        assert_eq!(
            t.on_battlefield(lich),
            sacrificed == 0 || forests == 5,
            "{what}"
        );
    }
}

#[test]
fn infernal_denizen_with_one_swamp_keeps_it_and_is_tapped() {
    cr!("118.12", "118.3");
    interp!("enter-sacrifice-instead-partial");
    supported("Infernal Denizen");
    for (swamps, left) in [(1, 1), (3, 1)] {
        let mut t = main_phase(2);
        let denizen = t.battlefield(P0, "Infernal Denizen");
        t.lands(P0, "Swamp", swamps);
        t.set_step(P1, Step::End);
        t.advance_to(P0, Step::Upkeep);
        t.resolve_all();
        assert_eq!(t.named_on_battlefield("Swamp").len(), left);
        assert_eq!(tapped(&t, denizen), swamps < 2);
    }
}

#[test]
fn an_instruction_after_the_sacrifice_is_followed_if_you_cant_too() {
    cr!("118.12", "118.3", "608.2c");
    interp!("enter-sacrifice-instead-partial");
    // (No printed card has an instruction between the two and more than one permanent to
    // sacrifice.)
    let text = "Sacrifice two creatures and you lose 3 life. If you can't sacrifice two \
                creatures, draw a card.";
    for creatures in [1, 2] {
        let mut t = main_phase(2);
        for _ in 0..creatures {
            t.battlefield(P0, "Grizzly Bears");
        }
        let def = crate::r_s01_common::custom_card("Hard Bargain", "Sorcery", "{B}", None, text);
        let card = t.custom(P0, def, Zone::Hand(P0));
        cast_for(&mut t, P0, card, "B", &[]);
        let hand = t.hand_size(P0);
        t.resolve_all();
        assert_eq!(t.named_on_battlefield("Grizzly Bears").len(), creatures % 2);
        assert_eq!(t.life(P0), 17);
        assert_eq!(t.hand_size(P0), hand + creatures % 2);
    }
}

#[test]
fn a_this_turn_trigger_still_works_early_in_the_cleanup_step() {
    cr!("514.2", "514.3a", "603.7b", "611.2a");
    interp!("this-turn-delayed-triggers-end-with-until-end-of-turn-effects");
    rulesguru!(280);
    supported("Soar");
    supported("Duskmantle Guildmage");
    let mut t = main_phase(2);
    let bears = t.battlefield(P0, "Grizzly Bears");
    t.set_step(P0, Step::DeclareBlockers);
    let soar = t.hand(P0, "Soar");
    add_mana(&mut t, P0, "UC");
    // (With flash, as its own ability allows.)
    let flash = t.g.legal_actions(P0).into_iter().find_map(|a| match a {
        Action::Cast { card, method } if card == soar => Some(method),
        _ => None,
    });
    let method = flash.expect("castable with flash");
    t.cast(P0, soar).method(method).target(bears).go();
    t.resolve_all();
    assert_eq!(attached_to(&t, soar), Some(obj(bears)));
    t.advance_to(P0, Step::End);
    let mage = t.battlefield(P1, "Duskmantle Guildmage");
    add_mana(&mut t, P1, "UBC");
    t.activate(P1, mage, 0, &[]).unwrap();
    t.resolve_all();
    t.advance_to(P1, Step::Upkeep);
    assert!(t.in_graveyard(P0, "Soar"));
    assert_eq!(t.life(P0), 19);
}

#[test]
fn a_god_entering_with_a_devouring_creature_enters_tapped_as_a_noncreature() {
    cr!("614.12", "614.13a", "603.6a", "702.82a");
    interp!("entries-worked-out-before-anything-moves");
    rulesguru!(299);
    ruling!(
        "Nylea, God of the Hunt",
        "As a God enters the battlefield, your devotion to its color will determine whether any replacement effects that affect creatures entering the battlefield apply to that God."
    );
    supported("Ribtruss Roaster");
    let mut t = main_phase(2);
    let consuls = t.battlefield(P1, "Authority of the Consuls");
    let disciples: Vec<Entity> = (0..3)
        .map(|_| obj(t.battlefield(P0, "Nylea's Disciple")))
        .collect();
    t.answer_choose(P0, &disciples);
    let ids = crate::r_s24_common::enter_together(
        &mut t,
        &[(P0, "Nylea, God of the Hunt"), (P0, "Ribtruss Roaster")],
    );
    let (nylea, roaster) = (ids[0], ids[1]);
    assert_eq!(t.counters(roaster, "+1/+1"), 3);
    assert!(t.named_on_battlefield("Nylea's Disciple").is_empty());
    assert!(tapped(&t, nylea) && tapped(&t, roaster));
    assert_eq!(types(&mut t, nylea), "Enchantment");
    // Only the Roaster's entering triggers Authority of the Consuls.
    assert_eq!(triggered_from(&t, consuls), 1);
}

#[test]
fn a_resolving_spell_isnt_in_the_graveyard_yet() {
    cr!("608.2n", "608.2h");
    rulesguru!(356, 689);
    // Spite of Mogis and Beacon Bolt count cards elsewhere: none.
    for (name, mana, victim) in [
        ("Spite of Mogis", "R", "Python"),
        ("Beacon Bolt", "URC", "Dakmor Scorpion"),
    ] {
        supported(name);
        let mut t = main_phase(2);
        let v = t.battlefield(P1, victim);
        cast_out(&mut t, P0, name, mana, &[obj(v)]);
        assert!(t.in_graveyard(P0, name));
        assert_eq!(t.obj_now(v).damage, 0, "{name}");
    }
}

#[test]
fn slum_reaper_alone_is_sacrificed() {
    cr!("701.21a", "609.3", "101.4");
    rulesguru!(472);
    let mut t = main_phase(2);
    cast_out(&mut t, P0, "Slum Reaper", "BCCC", &[]);
    assert!(t.in_graveyard(P0, "Slum Reaper"));
}

#[test]
fn leonin_arbiter_exiled_by_path_doesnt_stop_the_search() {
    cr!("608.2c", "611.3a");
    rulesguru!(683);
    let mut t = main_phase(2);
    let arbiter = t.battlefield(P1, "Leonin Arbiter");
    let plains = t.library_top(P1, "Plains");
    let path = t.hand(P0, "Path to Exile");
    cast_for(&mut t, P0, path, "W", &[obj(arbiter)]);
    t.answer_yes(P1, true);
    t.answer_choose(P1, &[obj(plains)]);
    t.resolve_all();
    assert!(t.in_exile("Leonin Arbiter"));
    assert!(t.on_battlefield(plains) && tapped(&t, plains));
}

#[test]
fn library_of_leng_with_a_discard_an_effect_offers() {
    cr!("118.12", "701.9a", "614.1a", "609.1");
    ruling!(
        "Library of Leng",
        "The ability applies any time a spell or ability has you discard as part of its effect."
    );
    rulesguru!(713);
    let mut t = main_phase(2);
    t.battlefield(P0, "Library of Leng");
    t.battlefield(P0, "Quicksmith Genius");
    let giant = t.hand(P0, "Hill Giant");
    t.enter(P0, "Ornithopter");
    t.settle();
    assert_eq!(t.stack_len(), 1);
    t.answer_yes(P0, true);
    t.answer_choose(P0, &[obj(giant)]);
    t.answer_yes(P0, true);
    t.answer(P0, DecisionKind::Replacement, Answer::Index(0));
    t.resolve_all();
    // Discarded onto the library, then drawn.
    assert_eq!(t.graveyard_size(P0), 0);
    assert!(t.in_hand(P0, "Hill Giant"));
    assert_eq!(t.hand_size(P0), 1);
}

#[test]
fn tezzeret_counts_artifacts_as_the_ability_resolves() {
    cr!("608.2h", "107.3i");
    rulesguru!(944);
    let mut t = main_phase(2);
    let tez = t.enter(P0, "Tezzeret, Master of the Bridge");
    let arts: Vec<ObjectId> = (0..5).map(|_| t.battlefield(P0, "Ornithopter")).collect();
    t.activate(P0, tez, 0, &[]).unwrap();
    respond(&mut t, P1, "Unsummon", "U", &[obj(arts[0])]);
    t.resolve_all();
    assert_eq!((t.life(P0), t.life(P1)), (24, 16));
}

#[test]
fn each_granted_enters_trigger_triggers_separately() {
    cr!("113.2c", "603.6a", "611.3c");
    rulesguru!(1090);
    supported("Lavabelly Sliver");
    let mut t = main_phase(2);
    for _ in 0..3 {
        t.battlefield(P0, "Lavabelly Sliver");
    }
    for _ in 0..4 {
        t.answer_targets(P0, &[Entity::Player(P1)]);
    }
    let s = cast_out(&mut t, P0, "Lavabelly Sliver", "RWC", &[]);
    assert_eq!(triggered_from(&t, s), 4);
    assert_eq!((t.life(P0), t.life(P1)), (24, 16));
}

#[test]
fn palace_jailer_waits_for_an_opponent_to_become_the_monarch() {
    cr!("610.3", "726.1", "726.2");
    ruling!(
        "Palace Jailer",
        "If you're not the monarch as Palace Jailer's second ability resolves, the creature will be exiled until there's a new monarch and that player is one of your opponents. The creature won't immediately return just because an opponent is the monarch."
    );
    ruling!(
        "Palace Jailer",
        "The opponent that controlled the exiled card doesn't have to be the same opponent that becomes the monarch in order to cause that card to return to the battlefield."
    );
    rulesguru!(1164, 1165);
    supported("Palace Jailer");
    // P1 is the monarch and counters the trigger that would make P0 the monarch.
    let mut t = main_phase(3);
    mtg_engine::designations::become_monarch(&mut t.g, P1);
    let wurm = t.battlefield(P2, "Winding Wurm");
    t.g.objects[wurm.0 as usize].summoning_sick = false;
    let bears = t.battlefield(P2, "Grizzly Bears");
    t.answer_targets(P0, &[obj(wurm)]);
    let jailer = t.enter(P0, "Palace Jailer");
    t.settle();
    assert_eq!(t.stack_len(), 2);
    let becomes =
        t.g.stack
            .iter()
            .copied()
            .find(|a| {
                let targets = crate::r_s25_common::targets_of(&t, *a);
                targets.is_empty()
            })
            .unwrap();
    let repudiate = t.hand(P1, "Repudiate // Replicate");
    add_mana(&mut t, P1, "GU");
    t.g.turn.priority = Some(P1);
    t.cast(P1, repudiate)
        .method(CastMethod::Half(0))
        .target(becomes)
        .go();
    t.resolve_all();
    assert!(t.on_battlefield(jailer));
    assert_eq!(t.g.monarch, Some(P1));
    assert_eq!(t.zone(wurm), Zone::Exile);
    // P2's creature deals combat damage to P1: P2 becomes the monarch.
    t.advance_to(P2, Step::PrecombatMain);
    assert_eq!(t.zone(wurm), Zone::Exile);
    t.attack(&[(bears, Entity::Player(P1))], &[]);
    t.resolve_all();
    assert_eq!(t.g.monarch, Some(P2));
    assert_eq!(t.named_on_battlefield("Winding Wurm").len(), 1);
}

#[test]
fn a_creature_card_that_cant_enter_stays_on_the_library() {
    cr!("609.3", "101.2", "608.2c");
    rulesguru!(1441);
    let mut t = main_phase(2);
    t.battlefield(P1, "Grafdigger's Cage");
    t.battlefield(P1, "Grizzly Bears");
    t.battlefield(P0, "Oath of Druids");
    stack_library(&mut t, P0, &["Forest", "Island", "Silverback Ape"]);
    let size = t.library_size(P0);
    t.advance_to(P1, Step::End);
    t.answer_targets(P0, &[Entity::Player(P1)]);
    t.answer_yes(P0, true);
    t.advance_to(P0, Step::Upkeep);
    t.resolve_all();
    assert!(t.named_on_battlefield("Silverback Ape").is_empty());
    assert_eq!(t.library_size(P0), size - 2);
    let top = t.g.library_top(P0).unwrap();
    assert_eq!(t.obj(top).chars.name.as_str(), "Silverback Ape");
    assert!(t.in_graveyard(P0, "Forest") && t.in_graveyard(P0, "Island"));
}

#[test]
fn permissions_to_cast_a_card_allow_its_alternative_costs() {
    cr!("118.9", "609.4b", "702.137a", "702.74a");
    rulesguru!(1652, 7121);
    supported("Light Up the Stage");
    supported("Aethersnipe");
    // Robber of the Rich lets P0 spend mana as though it were any color: {C} pays the
    // spectacle cost {R}.
    let mut t = main_phase(2);
    let robber = t.battlefield(P0, "Robber of the Rich");
    for _ in 0..2 {
        t.hand(P1, "Island");
    }
    let stage = t.library_top(P1, "Light Up the Stage");
    t.attack(&[(robber, Entity::Player(P1))], &[]);
    t.advance_to(P0, Step::PostcombatMain);
    assert_eq!(t.life(P1), 18);
    let stage = t.g.current(stage);
    assert_eq!(t.zone(stage), Zone::Exile);
    add_mana(&mut t, P0, "C");
    t.cast(P0, stage)
        .method(CastMethod::Keyword(KeywordKind::Spectacle))
        .go();
    t.resolve_all();
    assert!(t.in_graveyard(P1, "Light Up the Stage"));
    // Ragavan exiles Aethersnipe, which P0 may cast for its evoke cost.
    let mut t = main_phase(2);
    let ragavan = t.battlefield(P0, "Ragavan, Nimble Pilferer");
    let bears = t.battlefield(P1, "Grizzly Bears");
    let snipe = t.library_top(P1, "Aethersnipe");
    t.attack(&[(ragavan, Entity::Player(P1))], &[]);
    t.advance_to(P0, Step::PostcombatMain);
    let snipe = t.g.current(snipe);
    assert_eq!(t.zone(snipe), Zone::Exile);
    add_mana(&mut t, P0, "UUC");
    t.answer_targets(P0, &[obj(bears)]);
    t.cast(P0, snipe)
        .method(CastMethod::Keyword(KeywordKind::Evoke))
        .go();
    t.resolve_all();
    assert!(t.in_hand(P1, "Grizzly Bears"));
    assert!(t.in_graveyard(P1, "Aethersnipe"));
}

#[test]
fn unpreventable_damage_still_removes_oathsworn_knights_counter() {
    cr!("615.12", "101.2", "704.5g");
    rulesguru!(1775);
    supported("Oathsworn Knight");
    let mut t = main_phase(2);
    let excruciator = t.battlefield(P0, "Excruciator");
    let knight = t.enter(P1, "Oathsworn Knight");
    assert_eq!(t.counters(knight, "+1/+1"), 4);
    let power = t.pt(knight).0;
    t.attack(
        &[(excruciator, Entity::Player(P1))],
        &[(knight, excruciator)],
    );
    assert!(t.in_graveyard(P1, "Oathsworn Knight"));
    // It left with three counters (its last known information).
    let last = t.obj(knight);
    assert_eq!(last.counters.get("+1/+1").copied().unwrap_or(0), 3);
    assert_eq!(t.obj_now(excruciator).damage as i32, power);
    assert_eq!(t.life(P1), 20);
}

#[test]
fn thoughtseize_with_an_empty_hand_costs_two_life() {
    cr!("609.3", "608.2b", "608.2c");
    rulesguru!(1796);
    let mut t = main_phase(2);
    assert_eq!(t.hand_size(P1), 0);
    cast_out(&mut t, P0, "Thoughtseize", "B", &[Entity::Player(P1)]);
    assert_eq!(t.life(P0), 18);
}

#[test]
fn an_effect_outlasts_its_controllers_leaving() {
    cr!("611.2a", "800.4a");
    rulesguru!(2087);
    supported("Vorinclex, Voice of Hunger");
    let mut t = main_phase(3);
    t.battlefield(P2, "Vorinclex, Voice of Hunger");
    let forest = t.battlefield(P0, "Forest");
    let other = t.battlefield(P0, "Forest");
    t.activate(P0, forest, 0, &[]).unwrap();
    t.resolve_all();
    t.g.objects[other.0 as usize].tapped = true;
    t.set_step(P1, Step::PrecombatMain);
    let door = t.battlefield(P1, "Door to Nothingness");
    add_mana(&mut t, P1, "WWUUBBRRGG");
    t.activate(P1, door, 0, &[Entity::Player(P2)]).unwrap();
    t.resolve_all();
    assert!(t.has_lost(P2));
    t.advance_to(P0, Step::Upkeep);
    assert!(tapped(&t, forest));
    assert!(!tapped(&t, other));
}

#[test]
fn four_yidaros_cycled_before_any_trigger_resolves_all_enter() {
    cr!("608.2h", "702.29c", "704.5j");
    rulesguru!(2093);
    supported("Yidaro, Wandering Monster");
    let mut t = main_phase(2);
    // (Mirror Gallery keeps the legend rule out of the way.)
    t.battlefield(P0, "Mirror Gallery");
    let cards: Vec<ObjectId> = (0..4)
        .map(|_| t.hand(P0, "Yidaro, Wandering Monster"))
        .collect();
    for c in &cards {
        add_mana(&mut t, P0, "RC");
        t.activate(P0, *c, 0, &[]).unwrap();
        t.settle();
    }
    t.resolve_all();
    assert_eq!(t.named_on_battlefield("Yidaro, Wandering Monster").len(), 4);
}

#[test]
fn helm_of_the_host_copies_what_it_equips_as_its_trigger_resolves() {
    cr!("603.3b", "608.2h", "603.2");
    rulesguru!(2478);
    supported("Halvar, God of Battle // Sword of the Realms");
    let mut got = std::collections::BTreeSet::new();
    for order in [vec![0, 1], vec![1, 0]] {
        let mut t = main_phase(2);
        let halvar = t.battlefield(P0, "Halvar, God of Battle // Sword of the Realms");
        let bears = t.battlefield(P0, "Grizzly Bears");
        let helm = crate::r_s06_common::attach_new(&mut t, P0, "Helm of the Host", bears);
        t.answer(P0, DecisionKind::Order, Answer::Indices(order));
        t.answer_targets(P0, &[obj(helm)]);
        t.answer_targets(P0, &[obj(halvar)]);
        t.answer_yes(P0, true);
        t.advance_to(P0, Step::BeginningOfCombat);
        t.resolve_all();
        assert_eq!(attached_to(&t, helm), Some(obj(halvar)));
        got.insert(token_names(&t, P0));
    }
    let want: std::collections::BTreeSet<Vec<String>> = [
        vec!["Grizzly Bears".to_string()],
        vec!["Halvar, God of Battle".to_string()],
    ]
    .into_iter()
    .collect();
    assert_eq!(got, want);
}

#[test]
fn a_returned_creature_sees_the_rest_of_the_spells_resolution() {
    cr!("610.3", "608.2c", "614.1a", "119.9");
    rulesguru!(2711);
    supported("Aerial Assault");
    supported("Aerith Gainsborough");
    let mut t = main_phase(2);
    t.battlefield(P0, "Angel of Vitality");
    let aerith = t.battlefield(P0, "Aerith Gainsborough");
    let tyrant = t.battlefield(P1, "Trapjaw Tyrant");
    t.answer_targets(P1, &[obj(aerith)]);
    crate::r_s06_common::damage(&mut t, tyrant, 1, tyrant);
    t.resolve_all();
    assert!(t.in_exile("Aerith Gainsborough"));
    t.g.objects[tyrant.0 as usize].tapped = true;
    t.g.recompute();
    cast_out(&mut t, P0, "Aerial Assault", "WCC", &[obj(tyrant)]);
    // One Angel with flying: 1 life, plus 1; one event.
    assert_eq!(t.life(P0), 22);
    let aerith = t.named_on_battlefield("Aerith Gainsborough")[0];
    assert_eq!(t.counters(aerith, "+1/+1"), 1);
}

#[test]
fn arcane_denial_on_your_own_uncounterable_spell() {
    cr!("101.2", "609.3", "603.7a");
    rulesguru!(2871);
    supported("Arcane Denial");
    let mut t = main_phase(2);
    let horse = {
        let bears = t.battlefield(P1, "Grizzly Bears");
        t.g.objects[bears.0 as usize].kind = mtg_engine::object::ObjKind::Token;
        bears
    };
    let decay = t.hand(P0, "Abrupt Decay");
    let spell = cast_for(&mut t, P0, decay, "BG", &[obj(horse)]);
    respond(&mut t, P0, "Arcane Denial", "UC", &[obj(spell)]);
    assert!(t.on_battlefield(horse) && t.stack_len() == 1);
    t.resolve_all();
    assert!(!t.on_battlefield(horse));
    let hand = t.hand_size(P0);
    t.answer(P0, DecisionKind::Number, Answer::Number(2));
    t.advance_to(P1, Step::Upkeep);
    t.resolve_all();
    assert_eq!(t.hand_size(P0), hand + 3);
}

#[test]
fn extra_beasts_of_ezuris_predation_dont_fight() {
    cr!("609.3", "701.14a", "614.1a");
    ruling!(
        "Ezuri's Predation",
        "the extra tokens won't fight any creature."
    );
    rulesguru!(3597);
    let mut t = main_phase(2);
    t.battlefield(P0, "Parallel Lives");
    let snapper = t.battlefield(P1, "Slavering Branchsnapper");
    cast_out(&mut t, P0, "Ezuri's Predation", "GGGCCCCC", &[]);
    assert_eq!(t.obj_now(snapper).damage, 4);
    // One Beast was dealt 7 damage and died; the other is unharmed.
    let beasts: Vec<ObjectId> =
        t.g.permanents()
            .filter(|o| o.is_token())
            .map(|o| o.id)
            .collect();
    assert_eq!(beasts.len(), 1);
    assert_eq!(t.obj(beasts[0]).damage, 0);
}

#[test]
fn a_card_that_may_be_played_may_be_played_with_either_face() {
    cr!("601.3e", "712.8b", "611.2c");
    rulesguru!(3614);
    supported("Kethis, the Hidden Hand");
    supported("Jadzi, Oracle of Arcavios // Journey to the Oracle");
    let mut t = main_phase(2);
    let kethis = t.battlefield(P0, "Kethis, the Hidden Hand");
    let jadzi = t.graveyard(P0, "Jadzi, Oracle of Arcavios // Journey to the Oracle");
    let fuel: Vec<Entity> = (0..2)
        .map(|_| obj(t.graveyard(P0, "Isamaru, Hound of Konda")))
        .collect();
    t.answer_choose(P0, &fuel);
    t.activate(P0, kethis, 0, &[]).unwrap();
    t.resolve_all();
    let mana = card_mana("Jadzi, Oracle of Arcavios // Journey to the Oracle", 1);
    add_mana(&mut t, P0, &mana);
    t.cast(P0, jadzi).method(CastMethod::Half(1)).go();
    let top = *t.g.stack.last().unwrap();
    assert_eq!(t.obj(top).chars.name.as_str(), "Journey to the Oracle");
}

/// The mana for a face's mana cost, as letters.
fn card_mana(name: &str, face: usize) -> String {
    let c = mtg_engine::card::card(name);
    let cost = c.faces[face].chars.mana_cost.clone().unwrap_or_default();
    let mut out = String::new();
    for sym in format!("{cost}")
        .split('}')
        .filter_map(|s| s.strip_prefix('{'))
    {
        match sym.parse::<usize>() {
            Ok(n) => out.push_str(&"C".repeat(n)),
            Err(_) => out.push_str(sym),
        }
    }
    out
}

#[test]
fn a_spell_that_destroys_the_permanent_that_would_exile_it() {
    cr!("608.2n", "614.4", "611.3a");
    rulesguru!(4295, 6885);
    // Hero's Downfall destroys Dryad Militant; Ray of Revelation destroys Leyline of the
    // Void: each spell is put into the graveyard afterwards.
    for (exiler, spell, mana) in [
        ("Dryad Militant", "Hero's Downfall", "BBC"),
        ("Leyline of the Void", "Ray of Revelation", "WC"),
    ] {
        let mut t = main_phase(2);
        let e = t.battlefield(P1, exiler);
        cast_out(&mut t, P0, spell, mana, &[obj(e)]);
        assert!(!t.on_battlefield(e));
        assert!(t.in_graveyard(P0, spell), "{spell}");
    }
}

#[test]
fn countering_dashs_delayed_trigger_keeps_the_creature() {
    cr!("702.109a", "603.7a", "603.7b");
    rulesguru!(4491);
    supported("Death-Greeter's Champion");
    let mut t = main_phase(2);
    let champion = t.hand(P0, "Death-Greeter's Champion");
    add_mana(&mut t, P0, "RCCC");
    t.answer_targets(P0, &[]);
    t.cast(P0, champion)
        .method(CastMethod::Keyword(KeywordKind::Dash))
        .go();
    t.resolve_all();
    let champion = t.g.current(champion);
    assert!(t.on_battlefield(champion));
    assert!(has(&mut t, champion, KeywordKind::Haste));
    t.advance_to(P0, Step::End);
    t.settle();
    assert_eq!(t.stack_len(), 1);
    let trigger = t.g.stack[0];
    let repudiate = t.hand(P0, "Repudiate // Replicate");
    add_mana(&mut t, P0, "GU");
    t.g.turn.priority = Some(P0);
    t.cast(P0, repudiate)
        .method(CastMethod::Half(0))
        .target(trigger)
        .go();
    t.resolve_all();
    // It doesn't trigger again, and the creature keeps haste.
    t.advance_to(P1, Step::End);
    assert!(t.on_battlefield(champion));
    assert!(has(&mut t, champion, KeywordKind::Haste));
}

#[test]
fn unified_will_compares_as_it_resolves() {
    cr!("608.2h", "115.1");
    rulesguru!(5400);
    supported("Unified Will");
    for (extra, countered) in [(false, false), (true, true)] {
        let mut t = main_phase(2);
        let mine = t.battlefield(P0, "Primordial Wurm");
        t.battlefield(P1, "Primordial Wurm");
        if extra {
            t.battlefield(P0, "Grizzly Bears");
        }
        t.set_step(P1, Step::PrecombatMain);
        let murder = t.hand(P1, "Murder");
        let spell = cast_for(&mut t, P1, murder, "BBC", &[obj(mine)]);
        respond(&mut t, P0, "Unified Will", "UC", &[obj(spell)]);
        assert_eq!(t.stack_len(), usize::from(!countered));
        t.resolve_all();
        assert_eq!(t.on_battlefield(mine), countered);
    }
}

#[test]
fn convoke_doesnt_spend_mana_as_though_it_were_another_color() {
    cr!("702.51a", "609.4b");
    rulesguru!(5661);
    supported("Venerated Loxodon");
    // Hostage Taker lets P0 spend mana of any type on the exiled {4}{W} card; five black
    // creatures still pay only for {4}.
    for (mana, ok) in [("", false), ("B", true)] {
        let mut t = main_phase(2);
        let loxodon = t.battlefield(P1, "Venerated Loxodon");
        t.answer_targets(P0, &[obj(loxodon)]);
        let taker = t.enter(P0, "Hostage Taker");
        t.resolve_all();
        t.g.objects[taker.0 as usize].tapped = true;
        for _ in 0..5 {
            t.battlefield(P0, "Shadowborn Apostle");
        }
        let card = t.g.current(loxodon);
        assert_eq!(t.zone(card), Zone::Exile);
        add_mana(&mut t, P0, mana);
        assert_eq!(castable(&mut t, P0, card), ok, "mana: {mana:?}");
        if ok {
            t.cast(P0, card).go();
            t.resolve_all();
            let apostles = t.named_on_battlefield("Shadowborn Apostle");
            assert_eq!(apostles.iter().filter(|a| tapped(&t, **a)).count(), 4);
        }
    }
}

#[test]
fn dance_of_the_dead_triggering_twice_returns_the_creature_once() {
    cr!("603.6a", "611.3c", "609.3");
    rulesguru!(5768);
    supported("Dance of the Dead");
    let mut t = main_phase(2);
    t.battlefield(P0, "Panharmonicon");
    t.battlefield(P0, "Mycosynth Lattice");
    let minotaur = t.graveyard(P0, "Minotaur Warrior");
    let marauder = t.graveyard(P0, "Nyxborn Marauder");
    let dance = t.hand(P0, "Dance of the Dead");
    cast_for(&mut t, P0, dance, "BC", &[obj(minotaur)]);
    t.resolve();
    t.settle();
    let dance = t.g.current(dance);
    assert_eq!(attached_to(&t, dance), Some(obj(minotaur)));
    assert_eq!(t.stack_len(), 2);
    t.resolve_all();
    let minotaur = t.g.current(minotaur);
    assert!(t.on_battlefield(minotaur) && tapped(&t, minotaur));
    assert_eq!(attached_to(&t, dance), Some(obj(minotaur)));
    assert_eq!(t.zone(marauder), Zone::Graveyard(P0));
}

#[test]
fn shaman_of_the_pack_killed_in_response_counts_no_elves() {
    cr!("608.2h", "113.7a");
    rulesguru!(6697);
    let mut t = main_phase(2);
    t.answer_targets(P0, &[Entity::Player(P1)]);
    let shaman = t.enter(P0, "Shaman of the Pack");
    t.settle();
    assert_eq!(t.stack_len(), 1);
    respond(&mut t, P1, "Flesh to Dust", "BBCCC", &[obj(shaman)]);
    t.resolve_all();
    assert_eq!(t.life(P1), 20);
}

#[test]
fn the_one_ring_exiled_in_response_draws_for_the_counters_it_had() {
    cr!("608.2h", "113.7a", "609.3");
    rulesguru!(6836, 7201);
    supported("The One Ring");
    for (spell, mana) in [("True Love's Kiss", "WWCC"), ("Utter End", "WBCC")] {
        for had in [0, 2] {
            let mut t = main_phase(2);
            let ring = t.battlefield(P0, "The One Ring");
            if had > 0 {
                t.g.objects[ring.0 as usize]
                    .counters
                    .insert("burden".into(), had);
            }
            activate_containing(&mut t, P0, ring, "burden").unwrap();
            respond(&mut t, P1, spell, mana, &[obj(ring)]);
            assert!(t.in_exile("The One Ring"));
            let hand = t.hand_size(P0);
            t.resolve_all();
            assert_eq!(t.hand_size(P0), hand + had as usize, "{spell} {had}");
        }
    }
}
