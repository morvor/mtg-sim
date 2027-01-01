//! Situations of RulesGuru's questions (docs/rulesguru/README.md, second half of batch
//! rg-13), in our own words: copies of spells and permanents (CR 707) and merged permanents
//! (731).

use crate::r_p029_common::resolve_collecting_copies;
use crate::r_s01_common::{stack_library, tokens, triggers_on_stack, with_subtype};
use crate::r_s04_common::{is_spell_copy, next_upkeep};
use crate::r_s06_common::{activate_containing, attached_to, has_kw};
use crate::r_s07_common::cast_methods;
use crate::r_s17_common::name_of;
use crate::r_s24_common::{choose_creature_type, tapped};
use crate::r_s26_common::spell_copies;
use crate::rulesguru_common::*;
use crate::rulesguru_rg07_common::*;
use crate::rulesguru_rg08_common::*;
use crate::rulesguru_rg12a_common::choices;
use mtg_engine::decision::Answer;
use mtg_engine::keywords::KeywordKind;
use mtg_engine::object::{CastMethod, Zone};
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::*;

const MUTATE: CastMethod = CastMethod::Keyword(KeywordKind::Mutate);

fn o(id: ObjectId) -> Entity {
    Entity::Object(id)
}

fn pl(p: PlayerId) -> Entity {
    Entity::Player(p)
}

#[test]
fn a_second_otrimi_mutating_onto_the_first_is_one_legendary_permanent() {
    cr!("731.2", "704.5j", "702.140c");
    rulesguru!(1934);
    for on_top in [true, false] {
        let mut t = game(&["Otrimi, the Ever-Playful"]);
        let otrimi = t.battlefield(P0, "Otrimi, the Ever-Playful");
        let name = "Otrimi, the Ever-Playful";
        mutate_onto(&mut t, P0, name, "UBGC", otrimi, on_top);
        assert_eq!(t.named_on_battlefield(name), [otrimi]);
        assert_eq!(t.graveyard_size(P0), 0);
        let trigger = "deals combat damage to a player";
        assert_eq!(ability_count_of(&mut t, otrimi, trigger), 2);
    }
}

#[test]
fn helm_of_the_host_copies_a_gideon_who_is_only_a_planeswalker() {
    cr!("707.2", "704.5j", "306.5b");
    ruling!(
        "Helm of the Host",
        "It doesn't copy whether that creature is tapped or untapped, whether it has any counters on it or Auras and Equipment attached to it, or any non-copy effects that have changed its power, toughness, types, color, and so on."
    );
    rulesguru!(2214);
    let mut t = game(&["Gideon, Ally of Zendikar", "Helm of the Host"]);
    let gideon = t.battlefield(P0, "Gideon, Ally of Zendikar");
    let helm = t.battlefield(P0, "Helm of the Host");
    t.activate(P0, gideon, 0, &[]).unwrap();
    t.resolve();
    assert_eq!(t.pt(gideon), (5, 5));
    add_mana(&mut t, P0, "CCCCC");
    t.activate(P0, helm, 0, &[o(gideon)]).unwrap();
    t.resolve();
    assert_eq!(attached_to(&t, helm), Some(o(gideon)));
    t.advance_to(P0, Step::BeginningOfCombat);
    t.resolve_all();
    let made = tokens(&t, P0);
    assert_eq!(made.len(), 1);
    assert_eq!(types(&mut t, made[0]), "Planeswalker — Gideon");
    assert_eq!(t.counters(made[0], "loyalty"), 4);
    assert!(!t.obj_now(made[0]).chars.is_legendary());
    assert!(has_kw(&t, made[0], KeywordKind::Haste));
    assert!(t.on_battlefield(gideon));
}

#[test]
fn mimic_vat_makes_a_plain_land_of_a_creature_land_that_died() {
    cr!("707.2", "614.1c", "603.10a", "603.7");
    ruling!(
        "Mimic Vat",
        "You may exile a noncreature card with Mimic Vat's first ability."
    );
    ruling!(
        "Mimic Vat",
        "If the token is a copy of a noncreature card, it will still have haste"
    );
    rulesguru!(2592);
    let mut t = game(&["Lumbering Falls", "Phyrexian Ghoul", "Mimic Vat"]);
    let falls = t.battlefield(P0, "Lumbering Falls");
    let ghoul = t.battlefield(P0, "Phyrexian Ghoul");
    let vat = t.battlefield(P0, "Mimic Vat");
    add_mana(&mut t, P0, "GUCC");
    activate_containing(&mut t, P0, falls, "becomes a 3/3").unwrap();
    t.resolve();
    t.answer_choose(P0, &[o(falls)]);
    t.activate(P0, ghoul, 0, &[]).unwrap();
    t.answer_yes(P0, true);
    t.resolve_all();
    assert_eq!(t.zone(falls), Zone::Exile);
    add_mana(&mut t, P0, "CCC");
    activate_containing(&mut t, P0, vat, "Create a token").unwrap();
    t.resolve_all();
    let made = tokens(&t, P0);
    assert_eq!(made.len(), 1);
    assert_eq!(name_of(&t, made[0]), "Lumbering Falls");
    assert_eq!(types(&mut t, made[0]), "Land");
    assert!(tapped(&t, made[0]));
    assert!(has_kw(&t, made[0], KeywordKind::Haste));
    t.advance_to(P0, Step::End);
    t.resolve_all();
    assert!(!t.on_battlefield(made[0]));
}

#[test]
fn narsets_reversal_returns_the_reiterate_and_not_itself() {
    cr!("608.2n", "702.27a", "707.10", "707.10c");
    ruling!(
        "Narset's Reversal",
        "effects based on any alternative or additional costs that were paid for the original spell are copied as though those same costs were paid for the copy."
    );
    rulesguru!(2768);
    for aimed_at_the_reversal in [false, true] {
        let mut t = game(&["Reiterate", "Narset's Reversal", "Shock"]);
        let shock = t.hand(P1, "Shock");
        let shock = cast_for(&mut t, P1, shock, "R", &[pl(P0)]);
        let reiterate = t.hand(P0, "Reiterate");
        t.answer(P0, DecisionKind::OptionalCost, Answer::Bool(true));
        let spell = cast_for(&mut t, P0, reiterate, "RRCCCC", &[o(shock)]);
        let reversal = t.hand(P0, "Narset's Reversal");
        let above = cast_for(&mut t, P0, reversal, "UU", &[o(spell)]);
        if aimed_at_the_reversal {
            // Still on the stack as it resolves, so the copy can have it for a target.
            t.answer_yes(P0, true);
            t.answer_targets(P0, &[o(above)]);
        }
        t.resolve();
        assert_eq!(t.zone(reiterate), Zone::Hand(P0));
        assert_eq!(t.zone(reversal), Zone::Graveyard(P0));
        assert_eq!(t.stack_len(), 2);
        let copy = *t.g.stack.last().unwrap();
        assert!(is_spell_copy(&t, copy));
        t.clear_answers();
        if !aimed_at_the_reversal {
            t.answer_yes(P0, true);
            t.answer_targets(P0, &[pl(P1)]);
        }
        t.resolve_all();
        // The copy copied Shock, or had lost its target.
        assert_eq!(t.life(P0), 18);
        assert_eq!(t.life(P1), if aimed_at_the_reversal { 20 } else { 18 });
        assert_eq!(t.zone(reversal), Zone::Graveyard(P0));
        assert_eq!(t.hand_size(P0), 1);
    }
}

#[test]
fn twinning_staff_adds_a_copy_to_its_own_and_to_zadas() {
    cr!("707.10", "707.10c", "707.10d", "614.1a");
    ruling!(
        "Twinning Staff",
        "You may choose new targets for the additional copy, even if you can't choose new targets for the original copy or copies."
    );
    rulesguru!(3260);
    for to_the_golem_too in [false, true] {
        let mut t = game(&[
            "Zada, Hedron Grinder",
            "Obsianus Golem",
            "Twinning Staff",
            "Dark Remedy",
        ]);
        let zada = t.battlefield(P0, "Zada, Hedron Grinder");
        let golem = t.battlefield(P0, "Obsianus Golem");
        let staff = t.battlefield(P0, "Twinning Staff");
        let remedy = t.hand(P0, "Dark Remedy");
        let spell = cast_for(&mut t, P0, remedy, "BC", &[o(zada)]);
        t.settle();
        assert_eq!(waiting(&t), 1);
        add_mana(&mut t, P0, "CCCCCCC");
        t.activate(P0, staff, 0, &[o(spell)]).unwrap();
        t.resolve();
        assert_eq!(spell_copies(&t).len(), 2);
        // Those resolve, and then Zada's ability makes one for the Golem and the Staff adds one.
        t.resolve();
        t.resolve();
        assert_eq!(t.pt(zada), (5, 9));
        if to_the_golem_too {
            t.answer_yes(P0, true);
            t.answer_targets(P0, &[o(golem)]);
        }
        t.resolve();
        assert_eq!(spell_copies(&t).len(), 2);
        t.resolve_all();
        // +1/+3 five times: once from each of four copies and from the spell. The one added to
        // Zada's has the spell's target unless its controller chooses another.
        let (hers, its) = match to_the_golem_too {
            false => ((7, 15), (5, 9)),
            true => ((6, 12), (6, 12)),
        };
        assert_eq!(t.pt(zada), hers);
        assert_eq!(t.pt(golem), its);
    }
}

#[test]
fn a_copy_of_an_epic_spell_is_epic_too() {
    cr!("702.50a", "702.50b", "707.10");
    rulesguru!(3432);
    let mut t = game(&["Endless Swarm", "Reverberate", "Shock"]);
    let shock = t.hand(P0, "Shock");
    let swarm = t.hand(P0, "Endless Swarm");
    let spell = cast_for(&mut t, P0, swarm, "GGGCCCCC", &[]);
    respond(&mut t, P0, "Reverberate", "RR", &[o(spell)]);
    add_mana(&mut t, P0, "R");
    assert!(!cast_methods(&mut t, P0, shock).is_empty());
    // The copy resolves first. Its controller can't cast spells from then on.
    t.resolve();
    assert_eq!(t.g.stack, [spell]);
    assert_eq!(with_subtype(&t, P0, "Snake").len(), 1);
    assert!(cast_methods(&mut t, P0, shock).is_empty());
    t.resolve_all();
    assert_eq!(with_subtype(&t, P0, "Snake").len(), 2);
    // The same number each upkeep: the copies made then don't have epic.
    for snakes in [4, 8] {
        next_upkeep(&mut t, P0);
        assert_eq!(waiting(&t), 2);
        assert_eq!(resolve_collecting_copies(&mut t).len(), 2);
        assert_eq!(with_subtype(&t, P0, "Snake").len(), snakes);
    }
    assert_eq!(t.zone(shock), Zone::Hand(P0));
}

#[test]
fn a_copy_of_ignite_the_future_wasnt_cast_from_a_graveyard() {
    cr!("707.10", "601.2a", "118.9");
    ruling!(
        "Finale of Promise",
        "The copies that Finale of Promise creates are created on the stack, so they're not \"cast.\""
    );
    ruling!(
        "Ignite the Future",
        "If you cast Ignite the Future from a zone other than a graveyard, you must pay the mana cost or an alternative cost for each spell cast this way."
    );
    rulesguru!(3751);
    let mut t = game(&["Finale of Promise", "Ignite the Future"]);
    let ignite = t.graveyard(P0, "Ignite the Future");
    let bears = "Grizzly Bears";
    let top = stack_library(&mut t, P0, &[bears; 9]);
    let finale = t.hand(P0, "Finale of Promise");
    add_mana(&mut t, P0, "RRCCCCCCCCCC");
    t.answer_targets(P0, &[o(ignite)]);
    t.cast(P0, finale).x(10).go();
    t.answer_yes(P0, true);
    t.resolve();
    assert_eq!(t.stack_len(), 3, "{}", t.dump_log());
    t.resolve_all();
    assert_eq!(t.zone(ignite), Zone::Exile);
    add_mana(&mut t, P0, "GC");
    for (i, c) in top.iter().enumerate() {
        assert_eq!(t.zone(*c), Zone::Exile);
        let ways = cast_methods(&mut t, P0, *c);
        let costs_mana = ways.contains(&CastMethod::Normal);
        assert!(costs_mana, "{i}: {ways:?}");
        // The two copies resolved first; only the card was cast from the graveyard.
        assert_eq!(ways.len() > 1, i >= 6, "{i}: {ways:?}");
    }
}

#[test]
fn a_copy_of_phlage_is_sacrificed_like_any_that_didnt_escape() {
    cr!("707.10f", "702.138b", "608.3f", "603.6a");
    ruling!(
        "Phlage, Titan of Fire's Fury",
        "Phlage's first ability causes you to sacrifice it if you didn't cast it, or if it was cast using any permission other than an escape ability."
    );
    rulesguru!(4110);
    let mut t = game(&["Phlage, Titan of Fire's Fury", "Double Major"]);
    let phlage = t.hand(P0, "Phlage, Titan of Fire's Fury");
    let spell = cast_for(&mut t, P0, phlage, "RWC", &[]);
    respond(&mut t, P0, "Double Major", "GU", &[o(spell)]);
    for _ in 0..2 {
        t.answer_targets(P0, &[pl(P1)]);
    }
    t.resolve();
    let token = tokens(&t, P0)[0];
    assert_eq!(name_of(&t, token), "Phlage, Titan of Fire's Fury");
    assert_eq!(waiting(&t), 2);
    t.resolve();
    t.resolve();
    assert!(!t.on_battlefield(token));
    assert_eq!((t.life(P0), t.life(P1)), (23, 17));
    assert_eq!(t.g.stack, [spell]);
    t.resolve_all();
    assert_eq!(t.zone(phlage), Zone::Graveyard(P0));
    assert_eq!((t.life(P0), t.life(P1)), (26, 14));
}

#[test]
fn estrids_invocation_copying_another_has_the_upkeep_ability_twice() {
    cr!("707.9a", "707.3", "113.2c");
    interp!("copy-exception-ability-stacks");
    ruling!(
        "Estrid's Invocation",
        "If the chosen enchantment is copying something else (for example, if the chosen enchantment is another Estrid's Invocation), then Estrid's Invocation enters the battlefield as whatever the chosen enchantment copied."
    );
    rulesguru!(5425);
    let mut t = game(&["Estrid's Invocation", "Summon: Esper Ramuh"]);
    let ramuh = t.battlefield(P0, "Summon: Esper Ramuh");
    let mut enters_as = |of: ObjectId| {
        t.answer_yes(P0, true);
        t.answer_choose(P0, &[o(of)]);
        let id = t.enter(P0, "Estrid's Invocation");
        t.resolve_all();
        assert_eq!(name_of(&t, id), "Summon: Esper Ramuh");
        id
    };
    let first = enters_as(ramuh);
    let second = enters_as(first);
    let text = "you may exile ~";
    assert_eq!(ability_count_of(&mut t, first, text), 1);
    assert_eq!(ability_count_of(&mut t, second, text), 2);
    assert_eq!(ability_count_of(&mut t, ramuh, text), 0);
    next_upkeep(&mut t, P0);
    assert_eq!(triggers_on_stack(&t, text), 3);
}

#[test]
fn thespians_stage_as_dark_depths_without_counters_makes_marit_lage() {
    cr!("603.8", "704.3", "704.5j", "707.2", "603.3b");
    ruling!(
        "Thespian's Stage",
        "no \"as this land enters the battlefield\" or \"this land enters the battlefield with\" effects, such as that of Dark Depths, will apply."
    );
    rulesguru!(6461);
    // Whose Dark Depths it is, and whether its player keeps the Stage by the "legend rule".
    for (owner, keeps_the_stage) in [(P0, true), (P0, false), (P1, true)] {
        let mut t = game(&["Thespian's Stage", "Dark Depths"]);
        let stage = t.battlefield(P0, "Thespian's Stage");
        let depths = t.enter(owner, "Dark Depths");
        assert_eq!(t.counters(depths, "ice"), 10);
        add_mana(&mut t, P0, "CC");
        if owner == P0 {
            let kept = if keeps_the_stage { stage } else { depths };
            t.answer_choose(P0, &[o(kept)]);
        }
        activate_containing_at(&mut t, P0, stage, "becomes a copy", &[o(depths)]).unwrap();
        t.resolve();
        // State-based actions come first; then the trigger is put on the stack.
        assert_eq!(t.on_battlefield(stage), keeps_the_stage);
        assert_eq!(t.on_battlefield(depths), owner == P1 || !keeps_the_stage);
        assert_eq!(waiting(&t), 1);
        t.resolve_all();
        assert!(!t.on_battlefield(stage));
        let made = tokens(&t, P0);
        assert_eq!(made.len(), usize::from(keeps_the_stage));
        if keeps_the_stage {
            assert_eq!(name_of(&t, made[0]), "Marit Lage");
            assert_eq!(t.pt(made[0]), (20, 20));
        }
    }
}

#[test]
fn chalice_of_the_void_counters_only_the_spree_that_was_cast() {
    cr!("702.56a", "707.10", "113.7a", "603.3b");
    ruling!(
        "Shattering Spree",
        "The copies that replicate creates are created on the stack, so they're not \"cast.\""
    );
    rulesguru!(6667);
    let mut t = game(&["Shattering Spree", "Chalice of the Void", "Ornithopter"]);
    let chalice = t.battlefield(P1, "Chalice of the Void");
    t.g.obj_mut(chalice).counters.insert("charge".into(), 1);
    let birds: Vec<ObjectId> = (0..3).map(|_| t.battlefield(P1, "Ornithopter")).collect();
    let card = t.hand(P0, "Shattering Spree");
    t.answer(P0, DecisionKind::OptionalCost, Answer::Number(2));
    cast_for(&mut t, P0, card, "RRR", &[o(birds[0])]);
    t.settle();
    // Replicate is the active player's trigger, so the Chalice's is above it.
    assert_eq!(waiting(&t), 2);
    assert_eq!(top_source(&t), chalice);
    t.resolve();
    assert_eq!(t.zone(card), Zone::Graveyard(P0));
    for target in [birds[1], chalice] {
        t.answer_yes(P0, true);
        t.answer_targets(P0, &[o(target)]);
    }
    t.resolve();
    assert_eq!(t.stack_len(), 2);
    t.resolve_all();
    let left: Vec<bool> = birds.iter().map(|b| t.on_battlefield(*b)).collect();
    assert_eq!(left, [true, false, true]);
    assert!(!t.on_battlefield(chalice));
}

#[test]
fn metamorphic_alteration_cant_target_the_back_of_a_creature_card() {
    cr!("303.4a", "115.2", "712.6e", "704.5j", "707.2");
    rulesguru!(6965);
    let mut t = game(&[
        "Metamorphic Alteration",
        "The Prismatic Bridge",
        "Wasitora, Nekoru Queen",
    ]);
    let bridge = t.hand(P1, "The Prismatic Bridge");
    t.set_step(P1, Step::PrecombatMain);
    add_mana(&mut t, P1, "WUBRG");
    t.cast(P1, bridge).method(CastMethod::Half(1)).go();
    t.resolve_all();
    assert_eq!(name_of(&t, bridge), "The Prismatic Bridge");
    let wasitora = t.battlefield(P1, "Wasitora, Nekoru Queen");
    let esika = t.battlefield(P1, "Esika, God of the Tree");
    t.set_step(P0, Step::PrecombatMain);
    let card = t.hand(P0, "Metamorphic Alteration");
    let from = t.asked().len();
    cast_for(&mut t, P0, card, "UC", &[o(esika)]);
    assert_eq!(targets_offered(&t, from), [o(wasitora), o(esika)]);
    // With the front face up it can, and the creature becomes a second legendary Wasitora.
    t.answer_choose(P0, &[o(wasitora)]);
    t.answer_choose(P1, &[o(wasitora)]);
    t.resolve_all();
    assert!(t.on_battlefield(wasitora) && t.on_battlefield(bridge));
    assert_eq!(t.zone(esika), Zone::Graveyard(P1));
    assert_eq!(t.zone(card), Zone::Graveyard(P0));
}

#[test]
fn a_copied_mutating_spell_merges_before_the_spell_does() {
    cr!("707.10", "702.140c", "731.2", "731.2d", "702.140e", "608.3f");
    ruling!(
        "Reflections of Littjara",
        "The triggered ability and the copy it creates will resolve before the spell that caused the ability to trigger."
    );
    rulesguru!(7306);
    // Where the copy and the card go: on top (0) or underneath (1).
    for (copy_at, card_at) in [(0, 0), (0, 1), (1, 0), (1, 1)] {
        let mut t = game(&[
            "Reflections of Littjara",
            "Otrimi, the Ever-Playful",
            "Daggermaw Megalodon",
        ]);
        choose_creature_type(&mut t, P0, "Beast");
        t.enter(P0, "Reflections of Littjara");
        t.settle();
        let shark = t.battlefield(P0, "Daggermaw Megalodon");
        let card = t.hand(P0, "Otrimi, the Ever-Playful");
        add_mana(&mut t, P0, "UBGC");
        let spell = t.cast(P0, card).method(MUTATE).target(shark).go();
        t.settle();
        assert_eq!(waiting(&t), 1);
        t.resolve();
        assert_eq!(t.stack_len(), 2);
        let trigger = "deals combat damage to a player";
        for (resolved, at) in [(1, copy_at), (2, card_at)] {
            t.answer(P0, DecisionKind::Option, Answer::Index(at));
            t.resolve();
            assert_eq!(t.stack_len(), 2 - resolved);
            assert_eq!(ability_count_of(&mut t, shark, trigger), resolved);
        }
        assert_ne!(t.zone(spell), Zone::Stack);
        // One permanent, which is a token if the copy is on top.
        let creatures = t.g.permanents().filter(|x| x.is_creature()).count();
        assert_eq!(creatures, 1);
        assert_eq!(t.obj_now(shark).is_token(), (copy_at, card_at) == (0, 1));
        let underneath = (copy_at, card_at) == (1, 1);
        assert_eq!(t.pt(shark), if underneath { (5, 7) } else { (6, 6) });
        for k in [KeywordKind::Vigilance, KeywordKind::Trample] {
            assert!(has_kw(&t, shark, k));
        }
        fight(&mut t, &[(shark, pl(P1))], P1, &[]);
        let back = t.graveyard(P0, "Gemrazer");
        t.answer_targets(P0, &[o(back)]);
        t.settle();
        assert_eq!(waiting(&t), 2);
    }
}

#[test]
fn metamorph_cant_enter_as_an_aura_that_would_be_a_creature() {
    cr!("303.4d", "303.4f", "303.4g", "614.12", "616.2", "707.2");
    interp!("aura-judged-as-it-would-be-on-the-battlefield");
    ruling!(
        "Estrid's Invocation",
        "If the chosen enchantment is an Aura but Estrid's Invocation won't be able to legally enchant anything, Estrid's Invocation remains in its current zone and doesn't enter the battlefield."
    );
    rulesguru!(4238);
    for march in [true, false] {
        let mut t = game(&[
            "Mycosynth Lattice",
            "Dance of the Dead",
            "Mizzium Transreliquat",
            "Sakashima of a Thousand Faces",
            "Hypergenesis",
            "March of the Machines",
            "Phyrexian Metamorph",
        ]);
        t.battlefield(P0, "Mycosynth Lattice");
        t.battlefield(P0, "Omniscience");
        let wurm = t.graveyard(P0, "Broodhunter Wurm");
        let dance = cast_out(&mut t, P0, "Dance of the Dead", "BC", &[o(wurm)]);
        assert_eq!(attached_to(&t, dance), Some(o(t.g.current(wurm))));
        let relic = t.battlefield(P0, "Mizzium Transreliquat");
        let sakashima = t.battlefield(P0, "Sakashima of a Thousand Faces");
        add_mana(&mut t, P0, "URC");
        activate_containing_at(&mut t, P0, relic, "has this ability", &[o(sakashima)]).unwrap();
        t.resolve_all();
        t.g.sacrifice(sakashima, P0);
        t.settle();
        assert_eq!(name_of(&t, relic), "Sakashima of a Thousand Faces");
        let goblins = t.graveyard(P0, "Scarwood Goblins");
        let machines = t.hand(P0, "March of the Machines");
        let metamorph = t.hand(P0, "Phyrexian Metamorph");
        let hyper = t.hand(P0, "Hypergenesis");
        t.cast(P0, hyper).method(CastMethod::Free).go();
        if march {
            t.answer_choose(P0, &[o(machines)]);
        }
        // As the Transreliquat, and so as Sakashima, who enters as a copy of a creature.
        let from = t.asked().len();
        t.answer_choose(P0, &[o(metamorph)]);
        t.answer_yes(P0, true);
        t.answer_choose(P0, &[o(relic)]);
        t.answer_yes(P0, true);
        t.answer_choose(P0, &[o(dance)]);
        t.answer_choose(P0, &[o(goblins)]);
        t.resolve();
        // March of the Machines makes the Dance a creature that Sakashima can copy, but it would
        // make the new one a creature too, and an Aura that's a creature can't enchant anything.
        let copied = choices(&t, P0, from);
        // (Without March of the Machines the Dance is no creature for Sakashima to copy.)
        let last = copied.iter().filter(|c| !c.contains(&o(metamorph)));
        assert_eq!(last.last().unwrap().contains(&o(dance)), march);
        assert!(copied.iter().all(|c| !c.contains(&o(goblins))));
        if march {
            assert_eq!(t.zone(metamorph), Zone::Hand(P0));
            assert!(t.in_graveyard(P0, "Scarwood Goblins"));
        } else {
            assert_eq!(name_of(&t, metamorph), "Sakashima of a Thousand Faces");
        }
    }
}

#[test]
fn dance_of_the_dead_made_a_copy_of_a_creature_lets_go_of_what_it_raised() {
    cr!("704.5p", "704.5m", "303.4c", "613.1a", "603.7");
    rulesguru!(4238);
    // The end of the same story, with an Aura that did enter as one: Saheeli makes the Dance
    // (an artifact, by the Lattice) a copy of a creature for the turn.
    let mut t = game(&[
        "Mycosynth Lattice",
        "Dance of the Dead",
        "Saheeli, Sublime Artificer",
    ]);
    t.battlefield(P0, "Mycosynth Lattice");
    let wurm = t.battlefield(P0, "Broodhunter Wurm");
    let saheeli = t.battlefield(P0, "Saheeli, Sublime Artificer");
    let goblins = t.graveyard(P0, "Scarwood Goblins");
    let dance = cast_out(&mut t, P0, "Dance of the Dead", "BC", &[o(goblins)]);
    assert_eq!(attached_to(&t, dance), Some(o(t.g.current(goblins))));
    assert_eq!(t.pt(goblins), (3, 3));
    t.activate(P0, saheeli, 0, &[o(dance), o(wurm)]).unwrap();
    t.resolve_all();
    // A creature can't stay attached; it's no Aura, so it isn't put into the graveyard for it.
    assert_eq!(name_of(&t, dance), "Broodhunter Wurm");
    assert_eq!(attached_to(&t, dance), None);
    assert!(t.on_battlefield(dance) && t.on_battlefield(goblins));
    assert_eq!(t.pt(goblins), (2, 2));
    // The sacrifice waits for it to leave, whatever it is by then.
    crate::r_s02_common::destroy(&mut t, dance);
    t.resolve_all();
    assert_eq!(t.zone(goblins), Zone::Graveyard(P0));
    assert!(t.on_battlefield(wurm));
}
