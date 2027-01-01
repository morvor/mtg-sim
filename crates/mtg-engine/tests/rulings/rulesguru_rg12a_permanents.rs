//! Situations of RulesGuru's questions (docs/rulesguru/README.md, batch rg-12, first part),
//! in our own words: keywords of permanents (trample and protection, umbra armor, undying,
//! soulbond, devour, equip, phasing, banding, unearth; CR 702).

use crate::r_s01_common::{attack_with, tokens, triggers_on_stack};
use crate::r_s06_common::{attach_new, attached_to};
use crate::r_s18_common::unearthed;
use crate::rulesguru_common::*;
use crate::rulesguru_rg07_common::*;
use crate::rulesguru_rg08_common::{fight, game_of, order};
use crate::rulesguru_rg12a_common::*;
use mtg_engine::decision::{Answer, Decision};
use mtg_engine::keyword_impls::phase_out;
use mtg_engine::keywords::KeywordKind;
use mtg_engine::kw::banding::{band_mates, bands_with_other};
use mtg_engine::object::Zone;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::types::*;
use mtg_engine::*;

#[test]
fn a_card_exiled_until_a_permanent_leaves_stays_exiled_if_that_left_the_game_phased_out() {
    cr!("400.11", "610.3", "610.3c", "702.26k", "800.4a");
    interp!("exiled-until-a-phased-out-permanent-leaves-the-game");
    rulesguru!(60);
    for phased in [true, false] {
        let mut t = game_of(3, &["Stasis Snare", "Expedition Envoy", "Ghostfire"]);
        let envoy = t.battlefield(P1, "Expedition Envoy");
        t.answer_targets(P0, &[o(envoy)]);
        let snare = t.enter(P0, "Stasis Snare");
        t.resolve_all();
        assert_eq!(t.zone(envoy), Zone::Exile);
        if phased {
            phase_out(&mut t.g, vec![snare]);
            t.settle();
            assert!(phased_out(&t, snare));
            // (Phasing out isn't leaving the battlefield.)
            assert_eq!(t.zone(envoy), Zone::Exile);
        }
        t.g.players[0].life = 1;
        let fire = t.hand(P2, "Ghostfire");
        cast_for(&mut t, P2, fire, "RCC", &[Entity::Player(P0)]);
        t.resolve();
        t.settle();
        assert!(t.has_lost(P0));
        assert!(!t.g.is_live(snare));
        if !phased {
            assert_eq!(t.zone(envoy), Zone::Battlefield);
            assert_eq!(t.obj_now(envoy).controller, P1);
            continue;
        }
        // It stays in exile, whatever happens later.
        assert_eq!(t.zone(envoy), Zone::Exile);
        for p in [P1, P2, P1] {
            t.library_top(p, "Wastes");
            t.advance_to(p, Step::PrecombatMain);
            let bears = t.enter(p, "Grizzly Bears");
            t.g.destroy(bears, None);
            t.settle();
            assert_eq!(t.zone(envoy), Zone::Exile);
        }
    }
}

#[test]
fn a_trampler_assigns_lethal_damage_to_a_blocker_protected_from_it() {
    cr!("702.16e", "702.19b");
    rulesguru!(78);
    // To the blocker and to the player.
    for (split, legal) in [
        ([2, 4], true),
        ([6, 0], true),
        ([1, 5], false),
        ([0, 6], false),
    ] {
        let mut t = game(&["Skaab Goliath", "Elite Inquisitor"]);
        let goliath = t.battlefield(P0, "Skaab Goliath");
        let inquisitor = t.battlefield(P1, "Elite Inquisitor");
        let from = t.asked().len();
        t.answer(P0, DecisionKind::Damage, Answer::Numbers(split.to_vec()));
        attack_with(&mut t, &[(goliath, Entity::Player(P1))]);
        crate::r_s01_common::block_and_finish(&mut t, P1, &[(inquisitor, goliath)]);
        let asked = t.asked();
        let lethal = asked[from..].iter().find_map(|(p, d)| match d {
            Decision::AssignCombatDamage {
                creature, lethal, ..
            } if *creature == goliath => Some((*p, lethal.clone())),
            _ => None,
        });
        assert_eq!(lethal, Some((P0, vec![2])));
        // Its damage to the Inquisitor is prevented, whatever it is.
        assert!(t.g.is_live(inquisitor));
        assert_eq!(t.obj_now(inquisitor).damage, 0);
        assert_eq!(t.obj_now(goliath).damage, 2);
        if legal {
            assert_eq!(t.life(P1), 20 - split[1] as i32, "{split:?}");
        } else {
            assert!(t.life(P1) >= 16, "{split:?}");
        }
    }
}

#[test]
fn a_creature_saved_by_umbra_armor_wasnt_destroyed_this_way() {
    cr!("608.2c", "614.6", "702.89a");
    rulesguru!(110);
    for others in [0, 1] {
        let mut t = game(&["Lizard Warrior", "Crab Umbra", "Overwhelming Forces"]);
        let lizard = t.battlefield(P1, "Lizard Warrior");
        attach_new(&mut t, P1, "Crab Umbra", o(lizard));
        for _ in 0..others {
            t.battlefield(P1, "Gray Ogre");
        }
        let forces = t.hand(P0, "Overwhelming Forces");
        cast_for(&mut t, P0, forces, "BBCCCCCC", &[Entity::Player(P1)]);
        t.resolve_all();
        assert!(t.g.is_live(lizard) && t.in_graveyard(P1, "Crab Umbra"));
        assert_eq!(t.hand_size(P0), others);
    }
}

#[test]
fn undying_from_mikaeus_and_indestructible_from_the_protector_in_one_wrath() {
    cr!("608.2f", "702.12b", "702.93a", "704.5d");
    rulesguru!(134);
    let mut t = game(&[
        "Mikaeus, the Unhallowed",
        "Elegy Acolyte",
        "Timber Protector",
        "Battlewand Oak",
        "Mountain Yeti",
        "Kirtar's Wrath",
    ]);
    t.battlefield(P0, "Mikaeus, the Unhallowed");
    t.battlefield(P0, "Elegy Acolyte");
    let protector = t.battlefield(P0, "Timber Protector");
    let oak = t.battlefield(P0, "Battlewand Oak");
    let yeti = t.battlefield(P0, "Mountain Yeti");
    let token = saproling(&mut t, P0);
    assert!(has(&mut t, token, KeywordKind::Undying));
    sorcery(&mut t, P1, "Kirtar's Wrath", "WWCCCC", &[]);
    t.resolve_all();
    let left = ["Battlewand Oak", "Mountain Yeti", "Timber Protector"];
    assert_eq!(creature_names(&t), left);
    // Only the Oak never left.
    assert_eq!(
        [oak, protector, yeti].map(|c| t.g.is_live(c)),
        [true, false, false]
    );
    let back = [oak, protector, yeti].map(|c| t.counters(t.g.current(c), counters::PLUS1));
    assert_eq!(back, [0, 1, 1]);
    for dead in ["Mikaeus, the Unhallowed", "Elegy Acolyte"] {
        assert!(t.in_graveyard(P0, dead), "{dead}");
    }
}

#[test]
fn an_equip_ability_attaches_equipment_another_player_has_taken() {
    cr!("608.2b", "701.3a", "702.6a");
    rulesguru!(156);
    let mut t = game(&["Grappling Hook", "Grip of Phyresis"]);
    let hook = t.battlefield(P0, "Grappling Hook");
    let ogre = t.battlefield(P0, "Gray Ogre");
    add_mana(&mut t, P0, "CCCC");
    activate_containing_at(&mut t, P0, hook, "Equip", &[o(ogre)]).unwrap();
    respond(&mut t, P1, "Grip of Phyresis", "UCC", &[o(hook)]);
    // The Germ, 0/0 with double strike, is gone; the Hook is P1's.
    assert!(tokens(&t, P1).is_empty());
    assert!(t.dump_log().contains("Germ"));
    assert_eq!(attached_to(&t, hook), None);
    assert_eq!((t.obj_now(hook).controller, t.stack_len()), (P1, 1));
    t.resolve_all();
    assert_eq!(attached_to(&t, hook), Some(o(ogre)));
    assert_eq!(t.obj_now(hook).controller, P1);
    assert!(has(&mut t, ogre, KeywordKind::DoubleStrike));
    // P0 can't equip it any more.
    add_mana(&mut t, P0, "CCCC");
    assert!(activate_containing_at(&mut t, P0, hook, "Equip", &[o(ogre)]).is_err());
}

#[test]
fn the_crocodile_doesnt_notice_its_last_companion_being_devoured() {
    cr!("603.6d", "603.8", "702.82a");
    interp!("done-as-a-permanent-enters-is-part-of-its-entering");
    rulesguru!(227);
    let mut t = game(&["Gorger Wurm", "Emperor Crocodile", "Curio Vendor"]);
    let crocodile = t.battlefield(P0, "Emperor Crocodile");
    let vendor = t.battlefield(P0, "Curio Vendor");
    let wurm = t.hand(P0, "Gorger Wurm");
    cast_for(&mut t, P0, wurm, "RGCCC", &[]);
    t.answer_choose(P0, &[o(vendor)]);
    t.resolve();
    t.settle();
    let wurm = t.g.current(wurm);
    assert!(t.in_graveyard(P0, "Curio Vendor"));
    assert_eq!(t.counters(wurm, counters::PLUS1), 1);
    assert_eq!(t.stack_len(), 0);
    assert!(t.g.is_live(crocodile));
    // It does notice the Wurm dying.
    t.g.destroy(wurm, None);
    t.settle();
    assert_eq!(triggers_on_stack(&t, "no other creatures"), 1);
}

#[test]
fn a_returning_aura_cant_enchant_what_returns_with_it() {
    cr!("303.4f", "702.11b", "702.16c");
    rulesguru!(241);
    let mut t = game(&[
        "Plated Crusher",
        "Minion of Leshrac",
        "Felhide Minotaur",
        "Gift of Doom",
        "Sudden Disappearance",
    ]);
    let crusher = t.battlefield(P0, "Plated Crusher");
    t.battlefield(P0, "Minion of Leshrac");
    let minotaur = t.battlefield(P1, "Felhide Minotaur");
    let gift = attach_new(&mut t, P1, "Gift of Doom", o(minotaur));
    let sudden = t.hand(P0, "Sudden Disappearance");
    cast_for(&mut t, P0, sudden, "WCCCCC", &[Entity::Player(P1)]);
    t.resolve_all();
    assert_eq!(
        [minotaur, gift].map(|c| t.zone(c)),
        [Zone::Exile, Zone::Exile]
    );
    t.advance_to(P0, Step::End);
    t.settle();
    let from = t.asked().len();
    t.resolve_all();
    assert_eq!(choices(&t, P1, from), [[o(crusher)]]);
    assert!(t.on_battlefield(t.g.current(minotaur)));
    assert_eq!(attached_to(&t, gift), Some(o(crusher)));
}

fn partner(t: &TestGame, id: ObjectId) -> Option<ObjectId> {
    t.obj_now(id).paired_with
}

#[test]
fn a_creature_unpaired_later_doesnt_pair_with_the_one_that_entered() {
    cr!("603.4", "702.95a", "702.95e");
    rulesguru!(248);
    for (bounce_first, pair) in [(true, true), (true, false), (false, true), (false, false)] {
        let mut t = game(&["Galvanic Alchemist", "Lightning Mauler", "Aether Adept"]);
        let sable = t.battlefield(P0, "Bronze Sable");
        t.answer_choose(P0, &[o(sable)]);
        t.answer_yes(P0, true);
        let alchemist = t.enter(P0, "Galvanic Alchemist");
        t.resolve_all();
        t.clear_answers();
        assert_eq!(partner(&t, alchemist), Some(sable));
        let mauler = t.battlefield(P0, "Lightning Mauler");
        t.answer_targets(P0, &[o(sable)]);
        order(&mut t, P0, &[0, 1]);
        let adept = t.hand(P0, "Aether Adept");
        cast_for(&mut t, P0, adept, "UUC", &[]);
        t.resolve();
        t.settle();
        let adept = t.g.current(adept);
        // The Adept's ability, and the Mauler's alone.
        assert_eq!((t.stack_len(), triggers_on_stack(&t, "Soulbond")), (2, 1));
        let top = t.g.ability_source_of(*t.g.stack.last().unwrap());
        if (top == adept) != bounce_first {
            t.g.stack.swap(0, 1);
        }
        t.answer_yes(P0, pair);
        let from = t.asked().len();
        t.resolve_all();
        assert_eq!(t.zone(sable), Zone::Hand(P0));
        assert!(
            choices(&t, P0, from).is_empty(),
            "no other creature offered"
        );
        assert_eq!(partner(&t, alchemist), None);
        let expected = pair.then_some((mauler, adept));
        assert_eq!(partner(&t, mauler), expected.map(|e| e.1));
        assert_eq!(partner(&t, adept), expected.map(|e| e.0));
    }
}

#[test]
fn a_soulbond_creature_entering_with_only_pairs_there_doesnt_trigger() {
    cr!("603.4", "702.95a", "702.95d");
    rulesguru!(561);
    let mut t = game(&["Nearheath Pilgrim", "Stern Mentor"]);
    let abomination = t.battlefield(P0, "Minotaur Abomination");
    t.answer_choose(P0, &[o(abomination)]);
    t.answer_yes(P0, true);
    let pilgrim = t.enter(P0, "Nearheath Pilgrim");
    t.resolve_all();
    t.clear_answers();
    assert_eq!(partner(&t, pilgrim), Some(abomination));
    let mentor = t.hand(P0, "Stern Mentor");
    cast_for(&mut t, P0, mentor, "UCCC", &[]);
    t.resolve();
    t.settle();
    assert_eq!(t.stack_len(), 0);
    assert_eq!(partner(&t, mentor), None);
    assert_eq!(partner(&t, pilgrim), Some(abomination));
}

#[test]
fn damage_divided_by_a_red_and_white_spell_gains_life_once() {
    cr!("601.2d", "702.15b");
    ruling!(
        "Firesong and Sunspeaker",
        "If a red and white spell you control deals damage to multiple things using the word \"deals\" only once, Firesong and Sunspeaker's last ability triggers only once."
    );
    rulesguru!(418);
    let mut t = game(&["Firesong and Sunspeaker", "Aurelia's Fury"]);
    t.battlefield(P0, "Firesong and Sunspeaker");
    let elementals = [0; 4].map(|_| t.battlefield(P1, "Water Elemental"));
    let fury = t.hand(P0, "Aurelia's Fury");
    add_mana(&mut t, P0, "RWCCCC");
    t.answer(P0, DecisionKind::Divide, Answer::Numbers(vec![1; 4]));
    t.cast(P0, fury).x(4).targets(&elementals.map(o)).go();
    t.answer_targets(P0, &[Entity::Player(P1)]);
    t.resolve();
    t.settle();
    assert_eq!(elementals.map(|e| t.obj_now(e).damage), [1; 4]);
    assert!(elementals.iter().all(|e| t.obj_now(*e).tapped));
    assert_eq!(t.life(P0), 24);
    assert_eq!(triggers_on_stack(&t, "causes you to gain life"), 1);
    t.resolve_all();
    assert_eq!((t.life(P0), t.life(P1)), (24, 17));
}

#[test]
fn alpha_brawl_with_a_deathtouch_creature_kills_them_all() {
    cr!("608.2c", "702.2b", "704.3");
    rulesguru!(499);
    let mut t = game(&["Gnarlwood Dryad", "Vorstclaw", "Alpha Brawl"]);
    let dryad = t.battlefield(P1, "Gnarlwood Dryad");
    let claws = [0; 3].map(|_| t.battlefield(P1, "Vorstclaw"));
    let brawl = t.hand(P0, "Alpha Brawl");
    cast_for(&mut t, P0, brawl, "RRCCCCCC", &[o(dryad)]);
    t.resolve_all();
    // The Vorstclaws dealt theirs too, before any creature died.
    assert!(!t.g.is_live(dryad));
    assert!(claws.iter().all(|c| !t.g.is_live(*c)));
    assert!(creature_names(&t).is_empty());
}

#[test]
fn null_rod_stops_equipping() {
    cr!("602.5", "702.6a");
    ruling!(
        "Null Rod",
        "Some keywords are activated abilities and will have colons in their reminder text."
    );
    rulesguru!(501);
    for rod in [true, false] {
        let mut t = game(&["Diviner's Wand", "Copper Myr", "Null Rod"]);
        let wand = t.battlefield(P0, "Diviner's Wand");
        let myr = t.battlefield(P0, "Copper Myr");
        if rod {
            t.battlefield(P1, "Null Rod");
        }
        add_mana(&mut t, P0, "CCC");
        let equip = activate_containing_at(&mut t, P0, wand, "Equip", &[o(myr)]);
        assert_eq!(equip.is_ok(), !rod);
        t.resolve_all();
        assert_eq!(attached_to(&t, wand), (!rod).then_some(o(myr)));
    }
}

#[test]
fn withengar_returns_with_undying_as_elbrus() {
    cr!("702.93a", "712.11");
    rulesguru!(507);
    let name = "Elbrus, the Binding Blade // Withengar Unbound";
    let mut t = game(&[name, "Go for the Throat", "Undying Evil"]);
    let withengar = t.battlefield(P0, name);
    mtg_engine::dfc::transform(&mut t.g, withengar);
    t.g.recompute();
    assert!(t.obj_now(withengar).is_creature());
    let throat = t.hand(P1, "Go for the Throat");
    cast_for(&mut t, P1, throat, "BC", &[o(withengar)]);
    respond(&mut t, P0, "Undying Evil", "B", &[o(withengar)]);
    t.resolve_all();
    let back = t.g.current(withengar);
    assert_ne!(back, withengar);
    assert!(t.on_battlefield(back));
    assert_eq!(
        t.obj_now(back).chars.name.as_str(),
        "Elbrus, the Binding Blade"
    );
    assert_eq!(types(&mut t, back), "Artifact — Equipment");
    assert_eq!(t.counters(back, counters::PLUS1), 1);
}

#[test]
fn a_wolf_copy_with_another_name_is_in_no_band_with_the_wolf() {
    cr!("702.22c", "707.2", "707.9b");
    rulesguru!(620);
    let mut t = game(&[
        "Mirror Gallery",
        "Sakashima the Impostor",
        "Master of the Hunt",
    ]);
    t.battlefield(P0, "Mirror Gallery");
    let master = t.battlefield(P0, "Master of the Hunt");
    add_mana(&mut t, P0, "GGCC");
    activate_containing_at(&mut t, P0, master, "Create", &[]).unwrap();
    t.resolve_all();
    let wolf = tokens(&t, P0)[0];
    let copies = [master, wolf].map(|c| {
        t.answer_yes(P0, true);
        t.answer_choose(P0, &[o(c)]);
        let s = t.enter(P0, "Sakashima the Impostor");
        t.resolve_all();
        assert_eq!(t.obj_now(s).chars.name.as_str(), "Sakashima the Impostor");
        s
    });
    t.g.recompute();
    assert!(has_text(&mut t, copies[0], "Create a 1/1 green Wolf"));
    assert_eq!(bands_with_other(&t.g, copies[1]).len(), 1);
    fresh(&mut t);
    let all: Vec<ObjectId> = vec![master, wolf, copies[0], copies[1]];
    let attack: Vec<(ObjectId, Entity)> = all.iter().map(|c| (*c, Entity::Player(P1))).collect();
    let from = t.asked().len();
    attack_with(&mut t, &attack);
    assert!(all.iter().all(|c| t.g.is_attacking(*c)));
    assert!(choices(&t, P0, from).is_empty(), "no band to declare");
    assert!(all.iter().all(|c| band_mates(&t.g, *c).is_empty()));
    // A second token of Master of the Hunt's can attack in a band with the first.
    let mut t = game(&[]);
    let master = t.battlefield(P0, "Master of the Hunt");
    for _ in 0..2 {
        add_mana(&mut t, P0, "GGCC");
        activate_containing_at(&mut t, P0, master, "Create", &[]).unwrap();
        t.resolve_all();
    }
    fresh(&mut t);
    let wolves = tokens(&t, P0);
    let attack = [master, wolves[0], wolves[1]].map(|c| (c, Entity::Player(P1)));
    let from = t.asked().len();
    t.answer_choose(P0, &[o(wolves[1])]);
    attack_with(&mut t, &attack);
    assert_eq!(choices(&t, P0, from), [[o(wolves[1])]]);
    assert_eq!(band_mates(&t.g, wolves[0]), [wolves[1]]);
}

#[test]
fn a_land_turned_into_a_frog_phases_in_as_a_frog() {
    cr!("303.4m", "514.2", "702.26f", "702.26g");
    ruling!(
        "Frogify",
        "Frogify may enchant a permanent that is only temporarily a creature, such as a Vehicle. If this happens, Frogify's effect causes the enchanted permanent to remain a 1/1 blue Frog creature even after the temporary effect expires."
    );
    rulesguru!(621);
    let mut t = game(&["Mobilized District", "Frogify", "Reality Ripple"]);
    let district = t.battlefield(P0, "Mobilized District");
    add_mana(&mut t, P0, "CCCC");
    activate_containing_at(&mut t, P0, district, "becomes a 3/3", &[]).unwrap();
    t.resolve_all();
    assert_eq!(types(&mut t, district), "Creature Land — Citizen");
    let frogify = cast_out(&mut t, P0, "Frogify", "UC", &[o(district)]);
    cast_out(&mut t, P0, "Reality Ripple", "UC", &[o(district)]);
    assert!(phased_out(&t, district) && phased_out(&t, frogify));
    t.advance_to(P1, Step::Upkeep);
    assert!(phased_out(&t, district) && phased_out(&t, frogify));
    next_upkeep(&mut t, P0);
    assert!(!phased_out(&t, district) && !phased_out(&t, frogify));
    assert_eq!(attached_to(&t, frogify), Some(o(district)));
    assert_eq!(types(&mut t, district), "Creature — Frog");
    assert_eq!(colors(&mut t, district), "U");
    assert_eq!(
        (t.pt(district), ability_count(&mut t, district)),
        ((1, 1), 0)
    );
}

#[test]
fn a_token_and_all_attached_to_it_phase_out_and_in_together() {
    cr!("702.26a", "702.26d", "702.26g", "702.26h");
    rulesguru!(622);
    let mut t = game(&["Ultima Weapon", "Teferi's Curse"]);
    t.set_step(P1, Step::End);
    let germ = saproling(&mut t, P0);
    let weapon = attach_new(&mut t, P0, "Ultima Weapon", o(germ));
    let curses = [germ, weapon].map(|c| attach_new(&mut t, P1, "Teferi's Curse", o(c)));
    let all = [germ, weapon, curses[0], curses[1]];
    assert_eq!(t.pt(germ), (8, 8));
    for out in [true, false, true] {
        t.advance_to(P0, Step::Upkeep);
        t.settle();
        assert_eq!(all.map(|c| phased_out(&t, c)), [out; 4]);
        assert!(all.iter().all(|c| t.g.is_live(*c)));
        // Nothing changes in P1's untap step.
        t.advance_to(P1, Step::Upkeep);
        t.settle();
        assert_eq!(all.map(|c| phased_out(&t, c)), [out; 4]);
        let on = [weapon, curses[0], curses[1]].map(|c| attached_to(&t, c));
        assert_eq!(on, [o(germ), o(germ), o(weapon)].map(Some));
    }
}

#[test]
fn an_unearthed_creature_that_phased_out_outlasts_the_end_step() {
    cr!("603.7b", "702.26b", "702.84a");
    rulesguru!(809);
    for phased in [true, false] {
        let mut t = game(&["Undead Leotau", "Reality Ripple"]);
        let leotau = unearthed(&mut t, P0, "Undead Leotau", "{2}{B}");
        if phased {
            cast_out(&mut t, P0, "Reality Ripple", "UC", &[o(leotau)]);
            assert!(phased_out(&t, leotau));
        }
        t.advance_to(P0, Step::End);
        t.settle();
        assert_eq!(triggers_on_stack(&t, ""), 1);
        t.resolve_all();
        if !phased {
            assert_eq!(t.zone(leotau), Zone::Exile);
            continue;
        }
        assert!(t.g.is_live(leotau) && phased_out(&t, leotau));
        next_upkeep(&mut t, P0);
        assert!(!phased_out(&t, leotau));
        t.advance_to(P0, Step::End);
        t.settle();
        assert_eq!(t.stack_len(), 0);
        assert!(t.g.is_live(leotau));
        // It's still exiled if it would leave the battlefield.
        t.g.destroy(leotau, None);
        t.settle();
        assert_eq!(t.zone(leotau), Zone::Exile);
    }
}
