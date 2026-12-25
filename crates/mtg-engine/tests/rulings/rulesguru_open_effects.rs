//! Situations of RulesGuru's questions tagged "Unsupported answers" (docs/rulesguru/README.md), in
//! our own words: replacement and prevention effects, copies, layers, control and Auras.

use crate::r_p055_common::next_turns;
use crate::r_residue_counters_common::*;
use crate::r_s05_common::{colorless, move_to};
use crate::r_s06_common::{activate_containing, attach_new, attached_to};
use crate::r_s11_common::{can_turn_face_up, manifest_card, turn_face_up};
use crate::r_s24_common::choose_creature_type;
use crate::r_s25_common::abilities_from;
use mtg_engine::decision::Answer;
use mtg_engine::keywords::KeywordKind;
use mtg_engine::mana::ManaType;
use mtg_engine::mana_abilities::could_produce;
use mtg_engine::object::{CastMethod, ObjKind, Zone};
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::types::{Color, ColorSet, Supertype};
use mtg_engine::*;

fn game() -> TestGame {
    let mut t = TestGame::new(2);
    t.set_step(P0, Step::PrecombatMain);
    t
}

/// P0's Charmed Pendant ("{T}, Mill a card: For each colored mana symbol in the milled card's
/// mana cost, add one mana of that color"), made a land.
fn pendant_land(t: &mut TestGame, typal: &str) -> ObjectId {
    let pendant = t.battlefield(P0, "Charmed Pendant");
    t.battlefield(P0, "March of the Machines");
    choose_creature_type(t, P0, "Saproling");
    t.enter(P0, typal);
    t.battlefield(P0, "Life and Limb");
    t.g.recompute();
    assert!(t.obj_now(pendant).chars.is_land(), "{typal}");
    pendant
}

#[test]
fn charmed_pendant_could_produce_nothing_without_a_milled_card() {
    cr!("106.7");
    rulesguru!(307, 546, 780);
    interp!("could-produce-from-a-card-the-unpaid-cost-would-mill");
    supported("Charmed Pendant");
    for revealed in [false, true] {
        let typal = if revealed {
            "Arcane Adaptation"
        } else {
            "Conspiracy"
        };
        let mut t = game();
        let pendant = pendant_land(&mut t, typal);
        if revealed {
            t.battlefield(P0, "Vampire Nocturnus");
        }
        t.library_top(P0, "Absorb");
        t.g.recompute();
        // Life and Limb makes it a Forest, whose own ability makes {G}: nothing of Absorb's
        // {W}{U}{U}, face down or revealed.
        assert_eq!(could_produce(&t.g, pendant), vec![ManaType::G]);
        let orchard = t.battlefield(P1, "Exotic Orchard");
        assert_eq!(could_produce(&t.g, orchard), vec![ManaType::G]);
    }
}

#[test]
fn rubinia_untapped_in_response_takes_only_the_second_target() {
    cr!("611.2b");
    rulesguru!(567);
    ruling!(
        "Rubinia Soulsinger",
        "even if it becomes tapped again right away — you won't gain control of the targeted creature at all"
    );
    supported("Rubinia Soulsinger");
    let mut t = game();
    let rubinia = t.battlefield(P0, "Rubinia Soulsinger");
    let first = t.battlefield(P1, "Grizzly Bears");
    let second = t.battlefield(P1, "Hill Giant");
    t.activate(P0, rubinia, 0, &[obj(first)]).unwrap();
    t.g.untap(rubinia);
    t.activate(P0, rubinia, 0, &[obj(second)]).unwrap();
    t.resolve_all();
    assert_eq!(controller(&mut t, first), P1);
    assert_eq!(controller(&mut t, second), P0);
}

#[test]
fn doubling_season_doubles_entering_counters_once_wherever_its_applied() {
    cr!("616.1", "616.1e", "614.12", "614.5");
    rulesguru!(616);
    interp!("entering-counter-modifiers-after-enters-with");
    supported("Makeshift Mannequin");
    supported("Doubling Season");
    supported("Servant of the Scale");
    // The Servant is about to enter with a mannequin counter (the spell) and, once its own
    // effect is applied, a +1/+1 counter. Doubling Season doubles what's there when it's applied,
    // once. The answer to a question exactly like it: "Epochrasite will always enter the
    // battlefield with two mannequin counters, and it will enter with either three or six +1/+1
    // counters" (Callum Milne, https://apps.magicjudges.org/forum/topic/27002/, May 15, 2016).
    for (prefer, plus) in [("Doubling Season", 1), ("Servant", 2)] {
        let mut t = game();
        t.battlefield(P0, "Doubling Season");
        let servant = t.graveyard(P0, "Servant of the Scale");
        prefer_replacement(&mut t, P0, prefer);
        cast_new(&mut t, P0, "Makeshift Mannequin", &[obj(servant)]);
        t.resolve_all();
        let now = t.g.current(servant);
        assert!(t.on_battlefield(now));
        assert_eq!(t.counters(now, "mannequin"), 2, "{prefer}");
        assert_eq!(plus1(&t, now), plus, "{prefer}");
    }
}

#[test]
fn time_vault_can_be_untapped_with_the_turn_ugins_nexus_would_skip() {
    cr!("616.1", "614.10");
    rulesguru!(729);
    supported("Time Vault");
    supported("Ugin's Nexus");
    // P1 would begin the extra turn with Time Vault tapped (it was tapped for that turn): P1
    // chooses which effect skips it. With Time Vault's, it untaps; either way P1's own turn
    // follows.
    for vault_first in [true, false] {
        let mut t = game();
        let vault = t.battlefield(P1, "Time Vault");
        activate_containing(&mut t, P1, vault, "extra turn").expect("activated");
        t.resolve_all();
        t.battlefield(P0, "Ugin's Nexus");
        prefer_replacement(
            &mut t,
            P1,
            if vault_first {
                "Time Vault"
            } else {
                "Ugin's Nexus"
            },
        );
        // Whether to use Time Vault's effect: for the extra turn, or for P1's own turn after it.
        t.answer_yes(P1, vault_first);
        let turn = t.g.turn.number;
        assert_eq!(next_turns(&mut t, 1), vec![P1]);
        assert_eq!(t.g.turn.number, turn + 1);
        // The extra turn was skipped: this is the usual one, and P0's comes next. Time Vault
        // untaps "before anything else happens" in it (its ruling, CR 614.10b).
        t.advance_to(P1, Step::Upkeep);
        assert_eq!(t.obj_now(vault).tapped, !vault_first);
        t.answer_yes(P1, false);
        assert_eq!(next_turns(&mut t, 1), vec![P0]);
    }
}

#[test]
fn worship_does_nothing_to_a_life_total_already_below_1() {
    cr!("120.3a", "614.1a");
    rulesguru!(744);
    ruling!(
        "Angel's Grace",
        "If you have less than 1 life, damage dealt to you reduces your life total further below 0 (as normal)."
    );
    ruling!(
        "Fortune Thief",
        "If your life total is less than 1 but you've somehow avoided losing the game, Fortune Thief's effect won't apply at all if you're dealt damage."
    );
    supported("Worship");
    supported("Volt Charge");
    let mut t = game();
    t.battlefield(P0, "Platinum Angel");
    t.battlefield(P0, "Worship");
    t.g.players[0].life = -5;
    cast_new(&mut t, P1, "Volt Charge", &[Entity::Player(P0)]);
    t.resolve_all();
    assert_eq!(t.life(P0), -8);
    assert!(!t.has_lost(P0));
}

#[test]
fn a_regeneration_shield_ends_before_priority_in_the_cleanup_step() {
    cr!("514.1", "514.2", "514.3a", "701.19a", "702.35a");
    rulesguru!(770);
    supported("Lord of Tresserhorn");
    supported("Arrogant Wurm");
    // "The next time this creature would be destroyed this turn": this-turn effects end once the
    // hand is discarded down, before the madness trigger gives anyone priority.
    let mut t = game();
    let lord = t.battlefield(P0, "Lord of Tresserhorn");
    t.lands(P0, "Swamp", 1);
    let wurm = t.hand(P0, "Arrogant Wurm");
    for _ in 0..7 {
        t.hand(P0, "Plains");
    }
    activate_containing(&mut t, P0, lord, "Regenerate").expect("regenerate");
    t.resolve_all();
    t.answer_choose(P0, &[obj(wurm)]);
    t.answer_yes(P0, true);
    t.advance_to(P0, Step::Cleanup);
    t.settle();
    assert!(t.stack_len() > 0, "the madness trigger");
    assert_eq!(t.g.turn.step, Step::Cleanup);
    cast_new(&mut t, P1, "Murder", &[obj(lord)]);
    t.resolve();
    assert!(t.in_graveyard(P0, "Lord of Tresserhorn"));
}

#[test]
fn a_shapeshifter_with_a_licids_text_steals_nothing() {
    cr!("613.1b", "613.1c", "613.8a");
    rulesguru!(785);
    supported("Volrath's Shapeshifter");
    supported("Dominating Licid");
    // Volrath's Shapeshifter has Dominating Licid's text in layer 3: "You control enchanted
    // creature" would apply in layer 2, before the Shapeshifter has it.
    let mut t = game();
    let shifter = t.battlefield(P0, "Volrath's Shapeshifter");
    t.graveyard(P0, "Dominating Licid");
    let wurm = t.battlefield(P1, "Craw Wurm");
    t.g.recompute();
    assert_eq!(t.obj_now(shifter).chars.name, "Dominating Licid");
    t.lands(P0, "Island", 3);
    t.answer_targets(P0, &[obj(wurm)]);
    activate_containing(&mut t, P0, shifter, "becomes an Aura").expect("the Licid's ability");
    t.resolve_all();
    assert_eq!(attached_to(&t, shifter), Some(obj(wurm)));
    assert_eq!(controller(&mut t, wurm), P1);
    // A real Dominating Licid does take it.
    let licid = t.battlefield(P0, "Dominating Licid");
    t.lands(P0, "Island", 3);
    t.answer_targets(P0, &[obj(wurm)]);
    activate_containing(&mut t, P0, licid, "becomes an Aura").expect("the Licid's ability");
    t.resolve_all();
    assert_eq!(controller(&mut t, wurm), P0);
}

#[test]
fn forks_copy_of_one_half_of_a_split_card_is_only_red() {
    cr!("707.10", "709.3b", "105.3");
    rulesguru!(866);
    ruling!(
        "Fork",
        "The copy will have the same mana cost as the original spell, but will be red rather than whatever color that mana cost would have made it."
    );
    supported("Fork");
    supported("Give // Take");
    let mut t = game();
    let bears = t.battlefield(P0, "Grizzly Bears");
    t.lands(P0, "Forest", 3);
    let give = t.hand(P0, "Give // Take");
    let spell = t
        .cast(P0, give)
        .method(CastMethod::Half(0))
        .target(bears)
        .go();
    cast_new(&mut t, P0, "Fork", &[obj(spell)]);
    t.resolve();
    let copies = crate::r_s25_common::spell_copies(&t);
    assert_eq!(copies.len(), 1);
    t.g.recompute();
    let copy = t.obj(copies[0]);
    assert_eq!(copy.chars.name, "Give");
    assert_eq!(copy.chars.colors, ColorSet::single(Color::Red));
}

#[test]
fn altered_egos_x_isnt_the_x_of_an_ability_it_copies() {
    cr!("107.3j", "707.2");
    rulesguru!(1025);
    interp!("x-of-a-copiers-spell-isnt-a-copied-abilitys-x");
    ruling!(
        "Altered Ego",
        "If the chosen creature has {X} in its mana cost, that X is considered to be 0."
    );
    supported("Altered Ego");
    supported("Gadwick, the Wizened");
    supported("Walking Ballista");
    // "The Ego Ballista will enter the battlefield with X counters on it (where X is determined
    // by the X you selected when you cast the Ego), not twice X" (Nathan Long, Rules NetRep,
    // https://apps.magicjudges.org/forum/topic/34884/, April 18, 2017).
    for (name, x) in [("Gadwick, the Wizened", 4), ("Walking Ballista", 3)] {
        let mut t = game();
        let original = t.battlefield(P1, name);
        t.g.add_counters(obj(original), "+1/+1", 1, None);
        t.lands(P0, "Forest", 5);
        t.lands(P0, "Island", 4);
        let ego = t.hand(P0, "Altered Ego");
        t.answer_yes(P0, true);
        t.answer_choose(P0, &[obj(original)]);
        t.cast(P0, ego).x(x).go();
        let hand = t.hand_size(P0);
        t.resolve();
        let copy = t.g.current(ego);
        let on = plus1(&t, copy);
        t.resolve_all();
        assert_eq!(on, x as u32, "{name}");
        assert_eq!(t.hand_size(P0), hand, "{name}");
    }
}

#[test]
fn yawgmoths_will_and_a_pump_end_together_before_the_creature_dies() {
    cr!("514.2", "704.5f", "514.3a");
    rulesguru!(1038);
    supported("Yawgmoth's Will");
    // A 2/1 with a -1/-1 counter survives the turn as a 4/3. "This turn" and "until end of turn"
    // effects end simultaneously in the cleanup step; it dies in the state-based actions check
    // that follows, when Yawgmoth's Will exiles nothing any more.
    let mut t = game();
    let scorpion = t.battlefield(P0, "Dakmor Scorpion");
    cast_new(&mut t, P0, "Awaken the Bear", &[obj(scorpion)]);
    t.resolve_all();
    t.g.add_counters(obj(scorpion), "-1/-1", 1, None);
    t.settle();
    assert_eq!(t.pt(scorpion), (4, 3));
    cast_new(&mut t, P0, "Yawgmoth's Will", &[]);
    t.resolve_all();
    assert!(t.in_exile("Yawgmoth's Will"));
    t.advance_to(P1, Step::Upkeep);
    assert!(t.in_graveyard(P0, "Dakmor Scorpion"));
    assert!(!t.in_exile("Dakmor Scorpion"));
}

/// P0's Thran Lens ("All permanents are colorless.") and P0's Grizzly Bears with protection from
/// colorless.
fn lens_and_protected_bears(t: &mut TestGame) -> ObjectId {
    t.battlefield(P0, "Thran Lens");
    let giver = t.battlefield(P0, "Giver of Runes");
    let bears = t.battlefield(P0, "Grizzly Bears");
    t.answer_targets(P0, &[obj(bears)]);
    t.answer(P0, DecisionKind::Option, Answer::Index(0));
    activate_containing(t, P0, giver, "protection from colorless").expect("Giver of Runes");
    t.resolve_all();
    let lens = t.named_on_battlefield("Thran Lens")[0];
    assert!(crate::r_p100_common::protected_from(t, bears, lens));
    bears
}

#[test]
fn an_aura_that_would_be_colorless_there_cant_be_put_onto_a_creature_protected_from_it() {
    cr!("303.4f", "303.4g", "611.3c", "702.16c");
    rulesguru!(1131);
    interp!("aura-judged-as-it-would-be-on-the-battlefield");
    supported("Thran Lens");
    supported("Giver of Runes");
    supported("World-Weary");
    // World-Weary (black in the graveyard) would be a colorless permanent under Thran Lens: the
    // creature with protection from colorless isn't legal for it. Its player must choose the
    // other creature, the 1/2 Giver of Runes, which dies with -4/-2; with no other creature the
    // Aura stays in the graveyard.
    for alone in [false, true] {
        let mut t = game();
        let bears = lens_and_protected_bears(&mut t);
        let giver = t.named_on_battlefield("Giver of Runes")[0];
        if alone {
            move_to(&mut t, giver, Zone::Exile);
        }
        let ww = t.graveyard(P0, "World-Weary");
        t.answer_choose(P0, &[obj(bears)]);
        cast_new(&mut t, P0, "Redress Fate", &[]);
        t.resolve_all();
        assert_eq!(t.g.current(ww) == ww, alone, "it moved unless alone");
        assert_eq!(t.zone(t.g.current(ww)), Zone::Graveyard(P0));
        assert_eq!(t.in_graveyard(P0, "Giver of Runes"), !alone);
        assert_eq!(t.pt(bears), (2, 2));
    }
}

#[test]
fn an_aura_spell_that_cant_enchant_its_target_once_there_never_enters() {
    cr!("303.4i", "608.3e", "702.16b", "702.16c");
    rulesguru!(1132);
    interp!("aura-judged-as-it-would-be-on-the-battlefield");
    supported("Thran Lens");
    // Pacifism is a white spell, so it can target the creature with protection from colorless.
    // As a permanent it would be colorless and can't enchant it: it goes from the stack to the
    // graveyard, whether or not there's another creature it could enchant.
    for alone in [false, true] {
        let mut t = game();
        let bears = lens_and_protected_bears(&mut t);
        if alone {
            let giver = t.named_on_battlefield("Giver of Runes")[0];
            move_to(&mut t, giver, Zone::Exile);
        }
        t.set_step(P1, Step::PrecombatMain);
        let pacifism = cast_new(&mut t, P1, "Pacifism", &[obj(bears)]);
        t.g.settle();
        t.g.resolve_top();
        assert!(t.in_graveyard(P1, "Pacifism"), "{alone}");
        // One zone change from the stack: it was never a permanent.
        assert!(t.named_on_battlefield("Pacifism").is_empty());
        let now = t.g.current(pacifism);
        let before = t.g.obj(now).prev.expect("it moved");
        assert_eq!(t.g.obj(before).zone, Zone::Stack, "{alone}");
    }
}

#[test]
fn an_aura_spell_that_would_be_a_creature_once_there_never_enters() {
    cr!("303.4d", "303.4i", "608.3e");
    rulesguru!(851);
    interp!("aura-judged-as-it-would-be-on-the-battlefield");
    supported("Metamorphic Alteration");
    // Under Mycosynth Lattice and March of the Machines every noncreature permanent is an
    // artifact creature, and an Aura that's a creature can't enchant anything.
    let mut t = game();
    t.battlefield(P0, "March of the Machines");
    t.battlefield(P0, "Mycosynth Lattice");
    let wurm = t.battlefield(P0, "Craw Wurm");
    t.g.settle();
    t.set_step(P0, Step::PrecombatMain);
    let alteration = cast_new(&mut t, P0, "Metamorphic Alteration", &[obj(wurm)]);
    t.g.settle();
    t.g.resolve_top();
    assert!(t.in_graveyard(P0, "Metamorphic Alteration"));
    let now = t.g.current(alteration);
    let before = t.g.obj(now).prev.expect("it moved");
    assert_eq!(t.g.obj(before).zone, Zone::Stack);
}

#[test]
fn a_bestowed_aura_spell_that_cant_enchant_its_target_once_there_never_enters() {
    cr!("303.4i", "608.3e", "702.103e", "702.16c");
    interp!("aura-judged-as-it-would-be-on-the-battlefield");
    // Nyxborn Rollicker, a red Aura spell, may target the creature with protection from
    // colorless, so it's still bestowed as it resolves; the permanent would be colorless.
    let mut t = game();
    let bears = lens_and_protected_bears(&mut t);
    t.lands(P0, "Mountain", 2);
    let c = t.hand(P0, "Nyxborn Rollicker");
    t.cast(P0, c)
        .method(CastMethod::Keyword(KeywordKind::Bestow))
        .target(bears)
        .go();
    t.resolve_all();
    assert!(t.in_graveyard(P0, "Nyxborn Rollicker"));
    assert_eq!(t.pt(bears), (2, 2));
}

#[test]
fn animate_deads_second_trigger_finds_the_creature_already_returned() {
    cr!("101.3", "400.7", "701.3b");
    rulesguru!(1213);
    interp!("already-on-the-battlefield-isnt-put-onto-it");
    supported("Yarok, the Desecrated");
    supported("Animate Dead");
    // Yarok makes Animate Dead's own ability trigger twice. The first returns the creature; the
    // second finds the "enchanted creature card" no longer a card in a graveyard: nothing
    // is returned, and the creature isn't a new object.
    let mut t = game();
    t.battlefield(P0, "Yarok, the Desecrated");
    let bears = t.graveyard(P0, "Elvish Visionary");
    let ad = cast_new(&mut t, P0, "Animate Dead", &[obj(bears)]);
    t.resolve();
    let ad = t.g.current(ad);
    assert_eq!(abilities_from(&t, ad).len(), 2);
    let hand = t.hand_size(P0);
    t.resolve();
    let now = t.g.current(bears);
    assert!(t.on_battlefield(now));
    t.resolve_all();
    assert_eq!(t.g.current(bears), now, "not returned again");
    assert!(t.is_live(now) && t.on_battlefield(now));
    assert!(t.on_battlefield(ad));
    assert_eq!(attached_to(&t, ad), Some(obj(now)));
    // Yarok doubled its enters trigger too: two cards, from the one entry.
    assert_eq!(t.hand_size(P0), hand + 2);
}

#[test]
fn umbra_armor_chains_through_auras_that_are_destroyed_with_the_creature() {
    cr!("702.89a", "614.6", "616.1f", "701.8b");
    rulesguru!(1222);
    ruling!(
        "Umbra Mystic",
        "If the permanent would be destroyed, instead the first Aura is destroyed"
    );
    supported("Umbra Mystic");
    supported("Hour of Revelation");
    // Everything is destroyed at once: Umbra Mystic, the Aura on it and the Aura on that Aura.
    // Each of the first two is saved by the Aura on it, and only the last is destroyed.
    let mut t = game();
    let mystic = t.battlefield(P0, "Umbra Mystic");
    let holy = attach_new(&mut t, P0, "Holy Strength", mystic);
    let possession = attach_new(&mut t, P0, "Take Possession", holy);
    let other = t.battlefield(P1, "Grizzly Bears");
    t.set_step(P1, Step::PrecombatMain);
    cast_new(&mut t, P1, "Hour of Revelation", &[]);
    t.resolve_all();
    assert!(!t.on_battlefield(other));
    assert!(t.in_graveyard(P0, "Take Possession"));
    assert!(!t.on_battlefield(possession));
    assert!(t.on_battlefield(mystic) && t.on_battlefield(holy));
}

#[test]
fn a_bestowed_aura_moved_to_another_creature_never_becomes_a_creature() {
    cr!("701.3a", "701.3d", "702.103f");
    rulesguru!(1743);
    supported("Enchantment Alteration");
    supported("Erebos's Emissary");
    let mut t = game();
    let kobolds = t.battlefield(P0, "Kobolds of Kher Keep");
    let bears = t.battlefield(P0, "Grizzly Bears");
    t.lands(P0, "Swamp", 6);
    let em = t.hand(P0, "Erebos's Emissary");
    t.cast(P0, em)
        .method(CastMethod::Keyword(KeywordKind::Bestow))
        .target(kobolds)
        .go();
    t.resolve_all();
    let em = t.g.current(em);
    assert_eq!(attached_to(&t, em), Some(obj(kobolds)));
    t.answer_choose(P0, &[obj(bears)]);
    cast_new(&mut t, P0, "Enchantment Alteration", &[obj(em)]);
    t.resolve_all();
    assert_eq!(attached_to(&t, em), Some(obj(bears)));
    assert!(!t.obj_now(em).is_creature());
    assert!(t.obj_now(em).chars.has_subtype("Aura"));
    assert_eq!((t.pt(bears), t.pt(kobolds)), ((5, 5), (0, 1)));
}

#[test]
fn an_earlier_text_change_doesnt_depend_on_the_later_one_that_makes_its_word() {
    cr!("613.7", "613.8a", "612.1");
    rulesguru!(1998);
    interp!("text-changes-dont-depend-on-each-other");
    supported("Trait Doctoring");
    supported("Cemetery Gate");
    // Protection from black. First every "blue" becomes "green": nothing to change yet. Then
    // every "black" becomes "blue". What the earlier effect does (blue to green) is the same
    // whatever the text says, so it doesn't depend on the later one: they apply in timestamp
    // order, and the later one's "blue" stays. ("Remember that changing how much work an effect
    // performs does not change what it does, so there is no dependency here": Eli Shiffrin on
    // two Mind Bends, https://www.cranial-insertion.com/article/177, May 26, 2008.)
    const BLUE: usize = 1;
    const BLACK: usize = 2;
    let mut t = game();
    let gate = t.battlefield(P0, "Cemetery Gate");
    let doctor = |t: &mut TestGame, from: usize, to: usize| {
        t.answer(P0, DecisionKind::Option, Answer::Index(from));
        t.answer(P0, DecisionKind::Option, Answer::Index(to));
        cast_new(t, P0, "Trait Doctoring", &[obj(gate)]);
        t.resolve_all();
    };
    // Of the four words left: white, black, red, green.
    doctor(&mut t, BLUE, 3);
    assert!(ability_texts(&mut t, gate).concat().contains("from black"));
    // Of white, blue, red, green.
    doctor(&mut t, BLACK, 1);
    let texts = ability_texts(&mut t, gate).concat();
    assert!(texts.contains("from blue"), "{texts}");
    assert!(!texts.contains("from green") && !texts.contains("from black"));
}

#[test]
fn unpreventable_damage_still_removes_ugins_conjurants_counters() {
    cr!("615.12", "609.3", "704.5g");
    rulesguru!(2045);
    ruling!(
        "Gloom Surgeon",
        "If damage that can’t be prevented (such as the damage Malignus deals) is dealt to Gloom Surgeon, you’ll still exile cards from your library."
    );
    supported("Malignus");
    supported("Ugin's Conjurant");
    let mut t = game();
    t.battlefield(P1, "Glorious Anthem");
    t.battlefield(P1, "Glorious Anthem");
    let malignus = t.battlefield(P0, "Malignus");
    let conjurant = with_counters(&mut t, P0, "Ugin's Conjurant", 4);
    crate::r_s06_common::give_control(&mut t, conjurant, P1);
    assert_eq!((t.pt(malignus), t.pt(conjurant)), ((10, 10), (6, 6)));
    t.g.deal_damage(malignus, obj(conjurant), 10, true);
    t.g.recompute();
    assert_eq!(marked(&t, conjurant), 10);
    assert_eq!(plus1(&t, conjurant), 0);
    t.settle();
    assert!(t.in_graveyard(P0, "Ugin's Conjurant"));
}

#[test]
fn a_manifested_card_made_a_copy_of_a_morph_is_turned_up_for_either_cost() {
    cr!("701.40b", "702.37e", "708.10", "613.2b");
    rulesguru!(2810);
    supported("Metamorphic Alteration");
    supported("Woodcloaker");
    // Still a face-down 2/2. Turned face up for the mana cost of the card representing it, or for
    // the morph cost it would have face up: Callum Milne's answers 2 and 4 in
    // https://apps.magicjudges.org/forum/topic/24426/ (Feb. 3, 2016).
    for (lands, up) in [
        (vec![("Island", 1), ("Wastes", 1)], true), // {1}{U}: Vodalian Soldiers' mana cost
        (vec![("Forest", 2), ("Wastes", 2)], true), // {2}{G}{G}: Woodcloaker's morph cost
        (vec![("Forest", 1), ("Wastes", 2)], false),
        // {5}{G}, the mana cost of the card it copies, isn't one.
        (vec![("Forest", 1), ("Wastes", 5)], false),
    ] {
        let mut t = game();
        let cloaker = t.battlefield(P1, "Woodcloaker");
        let m = manifest_card(&mut t, P0, "Vodalian Soldiers");
        t.answer_choose(P0, &[obj(cloaker)]);
        cast_new(&mut t, P0, "Metamorphic Alteration", &[obj(m)]);
        t.resolve_all();
        t.g.recompute();
        assert_eq!(t.pt(m), (2, 2));
        assert!(t.obj_now(m).chars.name.is_empty());
        assert!(t.obj_now(m).chars.colors.is_colorless());
        for l in t.g.battlefield.clone() {
            if t.obj_now(l).chars.is_land() {
                t.g.tap(l);
            }
        }
        for (land, n) in &lands {
            t.lands(P0, land, *n);
        }

        assert_eq!(can_turn_face_up(&mut t, P0, m), up, "{lands:?}");
        if up {
            assert!(turn_face_up(&mut t, P0, m));
            t.g.recompute();
            assert_eq!(t.obj_now(m).chars.name, "Woodcloaker");
            assert_eq!(t.pt(m), (3, 3));
            t.settle();
            assert_eq!(abilities_from(&t, m).len(), 1);
        }
    }
}

#[test]
fn a_vesuva_cant_be_played_while_a_nontoken_vesuva_is_on_the_battlefield() {
    cr!("101.2", "305.1", "614.12");
    rulesguru!(2984);
    interp!("cornered-market-names-the-card-played");
    supported("Cornered Market");
    supported("Vesuva");
    // The card played is named Vesuva, whatever it would enter as: a token Escape Tunnel's name
    // doesn't help it, and a nontoken one's doesn't stop it.
    for (vesuva, token) in [(true, true), (false, true), (false, false)] {
        let mut t = game();
        t.battlefield(P0, "Cornered Market");
        let tunnel = t.battlefield(P0, "Escape Tunnel");
        if token {
            t.g.objects[tunnel.0 as usize].kind = ObjKind::Token;
        }
        if vesuva {
            t.battlefield(P0, "Vesuva");
        }
        let card = t.hand(P0, "Vesuva");
        t.answer_yes(P0, true);
        t.answer_choose(P0, &[obj(tunnel)]);
        assert_eq!(t.play_land(P0, card).is_ok(), !vesuva);
        if !vesuva {
            let now = t.g.current(card);
            assert_eq!(t.obj_now(now).chars.name, "Escape Tunnel");
        }
    }
}

#[test]
fn a_shapeshifter_reading_another_shapeshifter_is_one_with_two_discard_abilities() {
    cr!("613.1c", "612.6");
    rulesguru!(3137);
    interp!("volraths-shapeshifter-over-volraths-shapeshifter");
    ruling!(
        "Volrath's Shapeshifter",
        "But, this card keeps the granted ability in addition to those from the card being copied."
    );
    supported("Volrath's Shapeshifter");
    let mut t = game();
    let s = t.battlefield(P0, "Volrath's Shapeshifter");
    t.graveyard(P0, "Volrath's Shapeshifter");
    t.settle();
    t.g.recompute();
    assert!(t.g.result.is_none());
    assert_eq!(t.obj_now(s).chars.name, "Volrath's Shapeshifter");
    assert_eq!(t.pt(s), (0, 1));
    let discards = ability_texts(&mut t, s)
        .iter()
        .filter(|x| x.starts_with("{2}: Discard a card"))
        .count();
    assert_eq!(discards, 2);
}

#[test]
fn spark_double_copying_arixmethes_gets_both_kinds_of_counters() {
    cr!("707.9f", "614.12", "616.1f");
    rulesguru!(3240);
    ruling!(
        "Spark Double",
        "Any “as [this permanent] enters the battlefield” or “[this permanent] enters the battlefield with” abilities of the chosen permanent will also work."
    );
    supported("Spark Double");
    supported("Arixmethes, Slumbering Isle");
    let mut t = game();
    let ari = t.battlefield(P0, "Arixmethes, Slumbering Isle");
    t.answer_yes(P0, true);
    t.answer_choose(P0, &[obj(ari)]);
    let double = t.enter(P0, "Spark Double");
    t.resolve_all();
    t.g.recompute();
    let o = t.obj_now(double);
    assert_eq!(o.chars.name, "Arixmethes, Slumbering Isle");
    assert!(o.tapped);
    assert_eq!(t.counters(double, "slumber"), 5);
    assert_eq!(plus1(&t, double), 1);
    assert!(!o.chars.supertypes.contains(Supertype::Legendary));
    assert!(o.chars.is_land() && !o.is_creature());
    assert!(t.on_battlefield(ari), "no legend rule");
}

#[test]
fn old_man_of_the_sea_keeps_nothing_his_own_anthem_makes_too_big() {
    cr!("611.2b", "302.6");
    rulesguru!(3388);
    interp!("duration-ended-by-its-own-effect");
    supported("Old Man of the Sea");
    supported("Anthem of Champions");
    // Old Man is a 3/4 with his controller's Anthem of Champions; Redwood Treefolk has power 3. Once
    // controlled by the same player it has power 4, and "that creature's power remains less than
    // or equal to" ends the effect for good. It came under its owner's control anew: it can't
    // attack this turn (without the activation it could).
    for activated in [true, false] {
        let mut t = game();
        t.battlefield(P1, "Anthem of Champions");
        let old = t.battlefield(P1, "Old Man of the Sea");
        let treefolk = t.battlefield(P0, "Redwood Treefolk");
        t.g.recompute();
        assert_eq!((t.pt(old), t.pt(treefolk)), ((3, 4), (3, 6)));
        if activated {
            t.activate(P1, old, 0, &[obj(treefolk)]).unwrap();
            t.resolve_all();
        }
        assert_eq!(controller(&mut t, treefolk), P0);
        assert_eq!(t.pt(treefolk), (3, 6));
        t.set_step(P0, Step::BeginningOfCombat);
        let attack = [(treefolk, Entity::Player(P1))];
        assert_eq!(
            crate::r_s09_common::legal_attack(&mut t, &attack),
            !activated
        );
    }
}

#[test]
fn five_damage_from_one_spell_at_once_loses_one_to_urzas_armor() {
    cr!("120.4b", "615.1a", "608.2c");
    rulesguru!(3630);
    interp!("one-source-one-recipient-at-once-is-one-damage-event");
    supported("Urza's Armor");
    supported("Culmination of Studies");
    let mut t = game();
    t.battlefield(P1, "Urza's Armor");
    stack_library(&mut t, P0, &["Shock"; 5]);
    t.lands(P0, "Island", 1);
    t.lands(P0, "Mountain", 6);
    let c = t.hand(P0, "Culmination of Studies");
    t.cast(P0, c).x(5).go();
    t.resolve_all();
    assert_eq!(t.life(P1), 16);
}

#[test]
fn lightning_coils_destroyed_in_response_has_no_counters_to_remove() {
    cr!("608.2h", "603.4", "122.2");
    rulesguru!(3657);
    // The same instruction on another permanent that left: its counters can't be removed.
    ruling!(
        "Bounty of the Luxa",
        "you can't remove any flood counters from it, even if it had one before it left the battlefield"
    );
    supported("Lightning Coils");
    for destroyed in [false, true] {
        let mut t = TestGame::new(2);
        let coils = t.battlefield(P0, "Lightning Coils");
        t.g.add_counters(obj(coils), "charge", 5, None);
        t.advance_to(P0, Step::Upkeep);
        t.settle();
        assert_eq!(abilities_from(&t, coils).len(), 1);
        if destroyed {
            cast_new(&mut t, P1, "Shatter", &[obj(coils)]);
            t.resolve();
        }
        t.resolve_all();
        let elementals = tokens_named(&t, P0, "Elemental");
        assert_eq!(elementals, if destroyed { 0 } else { 5 });
    }
}

#[test]
fn two_prevention_shields_on_one_attack_trigger_selfless_squire_twice() {
    cr!("615.13", "615.7", "603.2");
    rulesguru!(2772);
    supported("Selfless Squire");
    supported("Aven Redeemer");
    // Two "prevent the next 2 damage" shields against 4 combat damage: two prevention effects,
    // two triggers of 2 counters each.
    let mut t = game();
    let squire = t.battlefield(P0, "Selfless Squire");
    let birds = [
        t.battlefield(P0, "Aven Redeemer"),
        t.battlefield(P0, "Aven Redeemer"),
    ];
    let attacker = t.battlefield(P1, "Serra Angel");
    t.set_step(P1, Step::DeclareAttackers);
    for b in birds {
        t.activate(P0, b, 0, &[Entity::Player(P0)]).unwrap();
        t.resolve_all();
    }
    t.g.deal_damage(attacker, Entity::Player(P0), 4, true);
    t.settle();
    assert_eq!(t.life(P0), 20);
    assert_eq!(abilities_from(&t, squire).len(), 2);
    t.resolve_all();
    assert_eq!(plus1(&t, squire), 4);
}
