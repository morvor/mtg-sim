//! Situations of RulesGuru's questions (docs/rulesguru/README.md, second half of batch
//! rg-13), in our own words: when state-based actions are checked and what they find (CR
//! 704), damage (120) and regeneration (701.19).

use crate::r_residue_misc_2b_common::{commander_game, make_commander};
use crate::r_s01_common::{stack_library, tokens, with_subtype};
use crate::r_s06_common::{activate_containing, damage, has_kw};
use crate::r_s24_common::tapped;
use crate::rulesguru_common::*;
use crate::rulesguru_rg07_common::*;
use crate::rulesguru_rg08_common::*;

use mtg_engine::decision::Answer;
use mtg_engine::game::GameResult;
use mtg_engine::keywords::KeywordKind;
use mtg_engine::object::Zone;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::types::counters;
use mtg_engine::*;

fn o(id: ObjectId) -> Entity {
    Entity::Object(id)
}

fn pl(p: PlayerId) -> Entity {
    Entity::Player(p)
}

/// `attacker` attacks P1 and is blocked by `blocker`, up to the first priority of the
/// first-strike combat damage step.
fn fight_first_strike(t: &mut TestGame, attacker: ObjectId, blocker: ObjectId) {
    crate::r_s01_common::attack_with(t, &[(attacker, pl(P1))]);
    t.resolve_all();
    let blocks = Answer::Blockers(vec![(blocker, attacker)]);
    t.answer(P1, DecisionKind::Blockers, blocks);
    t.advance_to_step(Step::FirstStrikeDamage);
}

#[test]
fn damage_marked_on_a_creature_without_power_kills_it_once_its_player_has_zilortha() {
    cr!("704.5g", "120.6");
    ruling!(
        "Zilortha, Strength Incarnate",
        "A creature with 0 power isn’t destroyed unless it has at least 1 damage marked on it."
    );
    rulesguru!(1916);
    for damaged in [true, false] {
        let mut t = game(&[
            "Jaddi Offshoot",
            "Portent of Betrayal",
            "Zilortha, Strength Incarnate",
            "Simoon",
        ]);
        let offshoot = t.battlefield(P0, "Jaddi Offshoot");
        let zilortha = t.battlefield(P1, "Zilortha, Strength Incarnate");
        let portent = t.hand(P0, "Portent of Betrayal");
        cast_for(&mut t, P0, portent, "RCCC", &[o(zilortha)]);
        if damaged {
            respond(&mut t, P1, "Simoon", "RG", &[pl(P0)]);
        }
        // A 0/3: one damage isn't lethal by its toughness.
        assert!(t.on_battlefield(offshoot));
        t.resolve();
        assert_eq!(t.obj_now(zilortha).controller, P0);
        assert_eq!(t.on_battlefield(offshoot), !damaged);
    }
}

#[test]
fn infect_leaves_no_damage_marked_for_zilortha_to_make_lethal() {
    cr!("702.90c", "120.3d", "704.5g");
    ruling!(
        "Zilortha, Strength Incarnate",
        "A creature with 0 power isn’t destroyed unless it has at least 1 damage marked on it."
    );
    rulesguru!(1973);
    let mut t = game(&[
        "Glistener Elf",
        "Zilortha, Strength Incarnate",
        "Border Guard",
    ]);
    let elf = t.battlefield(P0, "Glistener Elf");
    t.battlefield(P1, "Zilortha, Strength Incarnate");
    let guard = t.battlefield(P1, "Border Guard");
    fight(&mut t, &[(elf, pl(P1))], P1, &[(guard, elf)]);
    t.settle();
    // The 1/4 is a 0/3 now, with a counter and no damage on it.
    assert!(t.on_battlefield(guard));
    assert_eq!(t.pt(guard), (0, 3));
    assert_eq!(t.counters(guard, "-1/-1"), 1);
    assert_eq!(t.zone(elf), Zone::Graveyard(P0));
}

#[test]
fn a_steam_kin_that_spent_its_counters_died_as_a_1_1_for_anax() {
    cr!("704.3", "704.5g", "603.10a", "601.2g", "605.3b");
    ruling!(
        "Anax, Hardened in the Forge",
        "To determine whether you create two tokens, check the power of the creature that died immediately before it died."
    );
    rulesguru!(1984);
    let mut t = game(&[
        "Anax, Hardened in the Forge",
        "Runaway Steam-Kin",
        "Fearless Halberdier",
    ]);
    t.battlefield(P0, "Anax, Hardened in the Forge");
    let kin = t.battlefield(P0, "Runaway Steam-Kin");
    t.g.add_counters(o(kin), counters::PLUS1, 3, None);
    damage(&mut t, kin, 1, kin);
    assert_eq!(t.pt(kin), (4, 4));
    let halberdier = t.hand(P0, "Fearless Halberdier");
    // {2}{R}, all of it from the Steam-Kin while the spell is being cast.
    assert_eq!(t.g.player(P0).mana_pool.total(), 0);
    let spell = t.cast(P0, halberdier).go();
    assert_eq!(t.g.stack, [spell]);
    // A 1/1 with one damage, until state-based actions are checked: after the casting.
    assert!(t.on_battlefield(kin));
    assert_eq!(t.pt(kin), (1, 1));
    t.settle();
    assert_eq!(t.zone(kin), Zone::Graveyard(P0));
    t.resolve_all();
    assert_eq!(with_subtype(&t, P0, "Satyr").len(), 1);
    assert_eq!(tokens(&t, P0).len(), 1);
}

#[test]
fn a_blocker_without_power_needs_no_trample_damage_under_zilortha() {
    cr!("702.19b", "120.6");
    ruling!(
        "Zilortha, Strength Incarnate",
        "use the power of your creatures rather than their toughness to check the damage against. This includes being assigned trample damage"
    );
    rulesguru!(2079);
    let mut t = game(&[
        "Zilortha, Strength Incarnate",
        "Phyrexian Walker",
        "Thrasta, Tempest's Roar",
    ]);
    let thrasta = t.battlefield(P0, "Thrasta, Tempest's Roar");
    t.battlefield(P1, "Zilortha, Strength Incarnate");
    let walker = t.battlefield(P1, "Phyrexian Walker");
    t.answer(P0, DecisionKind::Divide, Answer::Numbers(vec![0, 7]));
    fight(&mut t, &[(thrasta, pl(P1))], P1, &[(walker, thrasta)]);
    t.settle();
    assert_eq!(t.life(P1), 13);
    // No damage was marked on the Walker, so it isn't destroyed.
    assert!(t.on_battlefield(walker));
}

#[test]
fn a_first_striker_kills_a_lifelink_blocker_before_it_deals_damage() {
    cr!("510.4", "702.7b", "510.3a", "704.5g");
    rulesguru!(2628);
    let mut t = game(&["Pikemen", "Vampire Cutthroat"]);
    let pikemen = t.battlefield(P0, "Pikemen");
    let cutthroat = t.battlefield(P1, "Vampire Cutthroat");
    fight_first_strike(&mut t, pikemen, cutthroat);
    t.settle();
    assert_eq!(t.zone(cutthroat), Zone::Graveyard(P1));
    // The second combat damage step: nothing is left to deal damage in it.
    t.advance_to(P0, Step::CombatDamage);
    t.settle();
    t.advance_to(P0, Step::EndOfCombat);
    assert!(t.on_battlefield(pikemen));
    assert_eq!((t.life(P0), t.life(P1)), (20, 20));
}

#[test]
fn a_second_sarkhan_meets_the_legend_rule_though_the_first_is_a_dragon() {
    cr!("704.5j", "702.12b");
    rulesguru!(2543);
    for keeps_the_new_one in [true, false] {
        let mut t = game(&["Sarkhan, the Dragonspeaker"]);
        let old = t.battlefield(P0, "Sarkhan, the Dragonspeaker");
        t.activate(P0, old, 0, &[]).unwrap();
        t.resolve();
        assert_eq!(types(&mut t, old), "Creature — Dragon");
        assert!(has_kw(&t, old, KeywordKind::Indestructible));
        let new = t.hand(P0, "Sarkhan, the Dragonspeaker");
        cast_for(&mut t, P0, new, "RRCCC", &[]);
        t.g.resolve_top();
        // Both are on the battlefield until state-based actions are checked.
        assert_eq!(
            t.named_on_battlefield("Sarkhan, the Dragonspeaker").len(),
            2
        );
        let new = t.g.current(new);
        let (kept, lost) = match keeps_the_new_one {
            true => (new, old),
            false => (old, new),
        };
        t.answer_choose(P0, &[o(kept)]);
        t.settle();
        assert!(t.on_battlefield(kept));
        // Indestructible doesn't matter: the rule destroys nothing.
        assert_eq!(t.zone(lost), Zone::Graveyard(P0));
    }
}

#[test]
fn the_player_platinum_angel_kept_in_the_game_wins_as_the_caster_loses_with_the_angel() {
    cr!("704.3", "704.5a", "704.5g", "104.2a", "101.2");
    rulesguru!(4827);
    let mut t = game(&["Platinum Angel", "Psionic Blast"]);
    let angel = t.battlefield(P1, "Platinum Angel");
    t.g.players[0].life = 2;
    t.g.players[1].life = -1;
    t.settle();
    assert!(!t.has_lost(P1));
    let blast = t.hand(P0, "Psionic Blast");
    cast_for(&mut t, P0, blast, "UCC", &[o(angel)]);
    t.resolve();
    // One check finds the Angel with lethal damage and P0 without life. P1 couldn't lose as it
    // was made, and has won before the next one.
    assert!(t.has_lost(P0));
    assert!(!t.has_lost(P1));
    assert_eq!(t.g.result, Some(GameResult::Win(vec![P1])));
}

#[test]
fn lichs_mirror_doesnt_cure_poison() {
    cr!("704.5c", "704.3", "702.90b", "614.1a");
    ruling!(
        "Lich's Mirror",
        "You have ten or more poison counters. Lich's Mirror doesn't remove poison counters."
    );
    rulesguru!(5706);
    let mut t = game(&["Lich's Mirror", "Contagious Nim"]);
    let nim = t.battlefield(P0, "Contagious Nim");
    let mirror = t.battlefield(P1, "Lich's Mirror");
    t.g.players[1].counters.insert(counters::POISON.into(), 8);
    t.g.players[1].life = 7;
    fight(&mut t, &[(nim, pl(P1))], P1, &[]);
    assert_eq!(t.g.player(P1).poison(), 10);
    t.g.check_sbas();
    // The first check is replaced: the Mirror is gone with the rest.
    assert!(!t.has_lost(P1));
    assert!(!t.on_battlefield(mirror));
    assert_eq!((t.life(P1), t.hand_size(P1)), (20, 7));
    assert_eq!(t.g.player(P1).poison(), 10);
    t.settle();
    assert!(t.has_lost(P1));
}

#[test]
fn angels_grace_comes_too_late_for_the_life_its_mana_cost() {
    cr!("704.3", "704.5a", "601.2h", "605.3a", "119.4");
    rulesguru!(5824, 5960);
    for (land, survives) in [
        ("Caves of Koilos", false),
        ("Mana Confluence", false),
        ("Plains", true),
    ] {
        let mut t = game(&[land, "Angel's Grace"]);
        t.g.players[0].life = 1;
        t.battlefield(P0, land);
        let grace = t.hand(P0, "Angel's Grace");
        let spell = t.cast(P0, grace).go();
        assert_eq!(t.life(P0), i32::from(survives), "{land}");
        assert_eq!(t.zone(spell), Zone::Stack);
        // Before anyone gets priority, and so before the spell can resolve.
        t.settle();
        assert_eq!(t.has_lost(P0), !survives, "{land}");
        if survives {
            t.resolve();
            t.g.players[0].life = 0;
            t.settle();
            assert!(!t.has_lost(P0));
        }
    }
}

#[test]
fn one_regeneration_outlasts_a_spell_that_damages_then_destroys() {
    cr!("701.19a", "704.4", "704.3", "608.2c");
    rulesguru!(5873, 6475);
    // Fiery Confluence: one damage twice, then the destruction. The 6/2 has lethal damage on
    // it meanwhile, which nobody checks.
    let mut t = game(&[
        "Fiery Confluence",
        "Prizefighter Construct",
        "Vigilant Martyr",
    ]);
    let construct = t.battlefield(P0, "Prizefighter Construct");
    let martyr = t.battlefield(P1, "Vigilant Martyr");
    let card = t.hand(P0, "Fiery Confluence");
    add_mana(&mut t, P0, "RRCC");
    t.cast(P0, card).modes(&[0, 0, 2]).target(construct).go();
    activate_containing_at(&mut t, P1, martyr, "Regenerate", &[o(construct)]).unwrap();
    t.resolve_all();
    assert!(t.in_graveyard(P0, "Fiery Confluence"));
    assert_eq!(t.zone(martyr), Zone::Graveyard(P1));
    assert!(t.on_battlefield(construct));
    assert_eq!(t.obj_now(construct).damage, 0);
    assert!(tapped(&t, construct));
    // Prismari Command: two damage, then the destruction, both to a 3/2.
    for regenerates in [true, false] {
        let mut t = game(&["Prismari Command", "Surge Conductor", "Welding Jar"]);
        let conductor = t.battlefield(P1, "Surge Conductor");
        let jar = t.battlefield(P1, "Welding Jar");
        let card = t.hand(P0, "Prismari Command");
        add_mana(&mut t, P0, "URC");
        t.cast(P0, card)
            .modes(&[0, 3])
            .target(conductor)
            .target(conductor)
            .go();
        if regenerates {
            activate_containing_at(&mut t, P1, jar, "Regenerate", &[o(conductor)]).unwrap();
        }
        t.resolve_all();
        assert_eq!(t.on_battlefield(conductor), regenerates);
        if regenerates {
            assert_eq!(t.obj_now(conductor).damage, 0);
            assert!(tapped(&t, conductor));
        }
    }
}

#[test]
fn a_creature_kaldra_compleat_killed_isnt_there_to_be_exiled() {
    cr!("704.3", "510.3a", "400.7", "603.3b");
    rulesguru!(6372);
    let mut t = game(&["Kaldra Compleat", "Thancred Waters"]);
    let kaldra = t.enter(P0, "Kaldra Compleat");
    t.resolve_all();
    let germ = tokens(&t, P0)[0];
    assert_eq!(t.pt(germ), (5, 5));
    let thancred = t.battlefield(P1, "Thancred Waters");
    fight_first_strike(&mut t, germ, thancred);
    t.settle();
    // State-based actions first, and only then the trigger goes on the stack.
    assert_eq!(t.zone(thancred), Zone::Graveyard(P1));
    assert_eq!(waiting(&t), 1);
    t.resolve_all();
    assert_eq!(t.zone(thancred), Zone::Graveyard(P1));
    assert!(t.on_battlefield(germ) && t.on_battlefield(kaldra));
}

#[test]
fn the_mites_outlive_geth_who_would_have_shrunk_them_to_nothing() {
    cr!("704.4", "704.3", "608.2c", "611.3a");
    rulesguru!(6501);
    let mut t = game(&[
        "Geth, Thane of Contracts",
        "White Sun's Twilight",
        "Hill Giant",
    ]);
    let geth = t.battlefield(P0, "Geth, Thane of Contracts");
    let giant = t.battlefield(P1, "Hill Giant");
    let card = t.hand(P0, "White Sun's Twilight");
    add_mana(&mut t, P0, "WWCCCCC");
    t.cast(P0, card).x(5).go();
    t.resolve_all();
    assert_eq!(t.life(P0), 25);
    assert_eq!(t.zone(geth), Zone::Graveyard(P0));
    assert_eq!(t.zone(giant), Zone::Graveyard(P1));
    let mites = with_subtype(&t, P0, "Mite");
    assert_eq!(mites.len(), 5);
    assert!(mites.iter().all(|m| t.pt(*m) == (1, 1)));
}

#[test]
fn the_life_for_an_exiled_deaths_shadow_kills_the_other_one() {
    cr!("608.2h", "704.5f", "611.3a");
    ruling!(
        "Ajani Unyielding",
        "The amount of life gained from Ajani's second ability is equal to power of the creature as it last existed on the battlefield."
    );
    rulesguru!(6907);
    let mut t = game(&["Death's Shadow", "Ajani Unyielding"]);
    t.g.players[0].life = 7;
    let exiled = t.battlefield(P0, "Death's Shadow");
    let other = t.battlefield(P0, "Death's Shadow");
    assert_eq!(t.pt(exiled), (6, 6));
    let ajani = t.battlefield(P1, "Ajani Unyielding");
    t.set_step(P1, Step::PrecombatMain);
    t.activate(P1, ajani, 1, &[o(exiled)]).unwrap();
    t.resolve();
    assert_eq!(t.zone(exiled), Zone::Exile);
    // 6, its power on the battlefield, not the 13 it has in exile.
    assert_eq!((t.life(P0), t.life(P1)), (13, 20));
    assert_eq!(t.zone(other), Zone::Graveyard(P0));
}

#[test]
fn bowmasters_trigger_on_the_draws_of_the_spell_that_kills_them() {
    cr!("603.2", "603.10", "704.3", "113.7a", "121.2");
    rulesguru!(7390);
    let mut t = game(&["Flame of Anor", "Orcish Bowmasters", "Fugitive Wizard"]);
    t.battlefield(P0, "Fugitive Wizard");
    let bowmasters = t.battlefield(P1, "Orcish Bowmasters");
    let card = t.hand(P0, "Flame of Anor");
    add_mana(&mut t, P0, "URC");
    t.cast(P0, card)
        .modes(&[0, 2])
        .target(P0)
        .target(bowmasters)
        .go();
    for _ in 0..2 {
        t.answer_targets(P1, &[pl(P0)]);
    }
    t.resolve();
    assert_eq!(t.hand_size(P0), 2);
    assert_eq!(t.zone(bowmasters), Zone::Graveyard(P1));
    // Two cards drawn in a main phase while it was on the battlefield.
    assert_eq!(waiting(&t), 2);
    t.resolve_all();
    assert_eq!(t.life(P0), 18);
    let army = with_subtype(&t, P1, "Army");
    assert_eq!(army.len(), 1);
    assert_eq!(t.counters(army[0], counters::PLUS1), 2);
}

#[test]
fn a_stolen_commander_can_go_to_the_command_zone_before_undying_returns_it() {
    cr!("903.9a", "704.3", "704.6d", "702.93a", "400.7");
    rulesguru!(3586);
    for moves_it in [true, false] {
        for name in [
            "Mikaeus, the Unhallowed",
            "Dimir House Guard",
            "Mikey & Mona, Mutant Sitters",
            "Price of Loyalty",
        ] {
            crate::r_s01_common::supported(name);
        }
        let mut t = commander_game(2);
        t.set_step(P0, Step::PrecombatMain);
        t.battlefield(P0, "Mikaeus, the Unhallowed");
        let guard = t.battlefield(P0, "Dimir House Guard");
        let mikey = t.battlefield(P1, "Mikey & Mona, Mutant Sitters");
        make_commander(&mut t, mikey);
        sorcery(&mut t, P0, "Price of Loyalty", "RCC", &[o(mikey)]);
        assert_eq!(t.obj_now(mikey).controller, P0);
        t.answer_choose(P0, &[o(mikey)]);
        t.answer_yes(P1, moves_it);
        activate_containing(&mut t, P0, guard, "Regenerate").unwrap();
        t.settle();
        // Its owner has decided by the time undying is on the stack.
        assert_eq!(waiting(&t), 1);
        let zone = match moves_it {
            true => Zone::Command,
            false => Zone::Graveyard(P1),
        };
        assert_eq!(t.zone(mikey), zone);
        t.resolve();
        if moves_it {
            assert_eq!(t.zone(mikey), Zone::Command);
        } else {
            // Undying is P0's trigger and returns it under its owner's control.
            assert!(t.on_battlefield(mikey));
            assert_eq!(t.obj_now(mikey).controller, P1);
            assert_eq!(t.counters(mikey, counters::PLUS1), 1);
        }
    }
}

#[test]
fn dryad_militant_exiles_the_spell_whose_damage_kills_it() {
    cr!("608.2n", "704.3", "704.4", "614.1a");
    ruling!(
        "Dryad Militant",
        "if an instant or sorcery card deals lethal damage to Dryad Militant, Dryad Militant will remain on the battlefield until the next time state-based actions are checked, which is after the instant or sorcery finishes resolving."
    );
    rulesguru!(3224, 3896);
    for (spell, mana) in [
        ("Command the Storm", "RCCCC"),
        ("Bituminous Blast", "BRCCC"),
    ] {
        let mut t = game(&["Dryad Militant", spell]);
        let militant = t.battlefield(P1, "Dryad Militant");
        // For the cascade of the Blast, which doesn't cast it.
        stack_library(&mut t, P0, &["Grizzly Bears"]);
        t.answer_yes(P0, false);
        let card = t.hand(P0, spell);
        cast_for(&mut t, P0, card, mana, &[o(militant)]);
        t.resolve_all();
        assert_eq!(t.zone(militant), Zone::Graveyard(P1), "{spell}");
        assert_eq!(t.zone(card), Zone::Exile, "{spell}");
    }
}
