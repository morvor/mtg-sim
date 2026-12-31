//! Situations of RulesGuru's questions (docs/rulesguru/README.md, batch rg-11), in our own
//! words: modes, durations and keyword actions (CR 700, 701).

use crate::r_s01_common::{stack_library, tokens};
use crate::r_s02_common::{can_activate, can_play_land};
use crate::r_s04_common::crew;
use crate::r_s06_common::{activate_containing, attach_new, attached_to, give_control};
use crate::rulesguru_common::*;
use crate::rulesguru_rg07_common::*;
use crate::rulesguru_rg11a_common::*;
use mtg_engine::decision::Answer;
use mtg_engine::keywords::KeywordKind;
use mtg_engine::object::Zone;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::*;

fn o(id: ObjectId) -> Entity {
    Entity::Object(id)
}

#[test]
fn phyrexian_portals_empty_pile_is_still_shuffled_in() {
    cr!("701.24d", "700.3d");
    ruling!("Phyrexian Portal", "One of the piles may have zero cards");
    rulesguru!(25);
    // P1 leaves the first pile empty, and P0 exiles the other one: all ten cards.
    let mut t = game(&["Phyrexian Portal"]);
    let portal = t.battlefield(P0, "Phyrexian Portal");
    stack_library(&mut t, P0, &["Gray Ogre"; 10]);
    let size = t.library_size(P0);
    add_mana(&mut t, P0, "CCC");
    t.answer(P0, DecisionKind::Option, Answer::Index(1));
    t.activate(P0, portal, 0, &[Entity::Player(P1)]).unwrap();
    t.resolve();
    assert_eq!(count_in(&t, Zone::Exile, "Gray Ogre"), 10);
    assert_eq!(t.hand_size(P0), 0);
    assert_eq!(t.library_size(P0), size - 10);
    assert_eq!(shuffles(&t, P0), 1);
}

#[test]
fn a_land_exiled_with_act_on_impulse_can_be_played_as_the_turns_land() {
    cr!("701.18b", "116.2a", "305.2");
    ruling!(
        "Act on Impulse",
        "you can play a land card exiled with Act on Impulse only if you haven't played a land yet that turn"
    );
    rulesguru!(28);
    for played in [false, true] {
        let mut t = game(&["Act on Impulse", "Throne of the High City"]);
        let throne = t.library_top(P0, "Throne of the High City");
        if played {
            let forest = t.hand(P0, "Forest");
            t.play_land(P0, forest).unwrap();
        }
        sorcery(&mut t, P0, "Act on Impulse", "RCC", &[]);
        let throne = t.g.current(throne);
        assert_eq!(t.zone(throne), Zone::Exile);
        assert_eq!(can_play_land(&mut t, P0, throne), !played);
        assert_eq!(t.play_land(P0, throne).is_ok(), !played);
        assert_eq!(t.on_battlefield(throne), !played);
    }
}

#[test]
fn prey_upon_with_one_creature_gone_deals_no_damage() {
    cr!("608.2b", "701.14b");
    ruling!(
        "Prey Upon",
        "If either target is an illegal target as Prey Upon resolves, no creature will deal or be dealt damage."
    );
    rulesguru!(77);
    let mut t = game(&["Prey Upon", "Resounding Thunder", "Cylian Elf"]);
    let elf = t.battlefield(P0, "Cylian Elf");
    let noble = t.battlefield(P1, "Vampire Noble");
    let prey = t.hand(P0, "Prey Upon");
    cast_for(&mut t, P0, prey, "G", &[o(elf), o(noble)]);
    respond(&mut t, P1, "Resounding Thunder", "RCC", &[o(elf)]);
    assert_eq!(t.zone(elf), Zone::Graveyard(P0));
    t.resolve_all();
    assert_eq!(t.zone(prey), Zone::Graveyard(P0));
    assert!(t.on_battlefield(noble));
    assert_eq!(t.obj_now(noble).damage, 0);
}

#[test]
fn a_crewed_vehicle_made_a_copy_of_a_bear_stays_a_bear() {
    cr!("613.1a", "613.1d", "707.2", "704.5m");
    rulesguru!(214);
    let mut t = game(&["Metamorphic Alteration", "Shadowed Caravel"]);
    let caravel = t.battlefield(P0, "Shadowed Caravel");
    let ogre = t.battlefield(P0, "Gray Ogre");
    let bear = t.battlefield(P0, "Runeclaw Bear");
    assert!(crew(&mut t, P0, caravel, &[ogre]));
    t.resolve_all();
    t.answer_choose(P0, &[o(bear)]);
    let aura = cast_out(&mut t, P0, "Metamorphic Alteration", "UC", &[o(caravel)]);
    assert_eq!(t.obj_now(caravel).chars.name, "Runeclaw Bear");
    // The crew ability's effect is over, but the copy is a creature of its own.
    t.advance_to(P1, Step::Upkeep);
    t.settle();
    assert_eq!(types(&mut t, caravel), "Creature — Bear");
    assert_eq!(t.pt(caravel), (2, 2));
    assert_eq!(attached_to(&t, aura), Some(o(caravel)));
}

#[test]
fn mystic_confluence_counters_a_spell_once() {
    cr!("700.2d", "701.6a", "608.2c");
    ruling!(
        "Mystic Confluence",
        "Any abilities that trigger won't be put onto the stack until Mystic Confluence is done resolving."
    );
    rulesguru!(218);
    let mut t = game(&["Mystic Confluence", "Baral, Chief of Compliance"]);
    t.battlefield(P1, "Baral, Chief of Compliance");
    let warbeard = t.hand(P0, "Barktooth Warbeard");
    let spell = cast_for(&mut t, P0, warbeard, "BRRCCCC", &[]);
    let confluence = t.hand(P1, "Mystic Confluence");
    add_mana(&mut t, P1, "UUCC");
    t.cast(P1, confluence)
        .modes(&[0, 0, 0])
        .target(spell)
        .target(spell)
        .target(spell)
        .go();
    t.resolve();
    assert_eq!(t.zone(warbeard), Zone::Graveyard(P0));
    assert_eq!(waiting(&t), 1);
    assert_eq!(t.stack_len(), 1);
}

#[test]
fn attaching_an_aura_to_the_creature_its_on_isnt_becoming_attached() {
    cr!("701.3b");
    ruling!(
        "Aura Finesse",
        "Aura Finesse won’t cause the Aura to move, but you’ll still draw a card when it resolves."
    );
    rulesguru!(305);
    // Lignify, which also takes the ability away, and Rancor, which doesn't.
    for name in ["Lignify", "Rancor"] {
        let mut t = game(&["Bramble Elemental", "Lignify", "Aura Finesse"]);
        let elemental = t.battlefield(P0, "Bramble Elemental");
        let aura = attach_new(&mut t, P0, name, elemental);
        t.resolve_all();
        let before = tokens(&t, P0).len();
        cast_out(&mut t, P0, "Aura Finesse", "U", &[o(aura), o(elemental)]);
        assert_eq!(attached_to(&t, aura), Some(o(elemental)));
        assert_eq!(tokens(&t, P0).len(), before, "{name}");
        assert_eq!(t.hand_size(P0), 1);
    }
}

#[test]
fn golden_guardian_sacrificed_for_dralnu_during_the_fight_doesnt_return() {
    cr!("603.7a", "608.2c", "701.14a", "614.6");
    ruling!(
        "Golden Guardian // Gold-Forge Garrison",
        "Once Golden Guardian's activated ability has resolved, it will return to the battlefield transformed if it dies for any reason in that turn."
    );
    rulesguru!(509);
    let guardian_name = "Golden Guardian // Gold-Forge Garrison";
    for sacrificed in [true, false] {
        let mut t = game(&[guardian_name, "Dralnu, Lich Lord"]);
        let guardian = t.battlefield(P0, guardian_name);
        let dralnu = t.battlefield(P0, "Dralnu, Lich Lord");
        let lands = t.lands(P0, "Swamp", 5);
        add_mana(&mut t, P0, "CC");
        let first = if sacrificed { guardian } else { lands[3] };
        t.answer_choose(P0, &[o(first), o(lands[0]), o(lands[1]), o(lands[2])]);
        t.activate(P0, guardian, 0, &[o(dralnu)]).unwrap();
        t.resolve_all();
        assert!(t.on_battlefield(dralnu));
        assert!(lands[..3].iter().all(|l| !t.on_battlefield(*l)));
        assert_eq!(t.on_battlefield(guardian), !sacrificed);
        // Alive as the ability finished, it does return when it dies later in the turn.
        if !sacrificed {
            assert_eq!(t.obj_now(guardian).damage, 3);
            respond(&mut t, P0, "Murder", "BBC", &[o(guardian)]);
            t.resolve_all();
        }
        let back = t.named_on_battlefield("Gold-Forge Garrison").len();
        assert_eq!(back, usize::from(!sacrificed));
    }
}

#[test]
fn skinshifters_ability_is_one_ability_whatever_the_mode() {
    cr!("602.5b", "700.2");
    ruling!(
        "Skinshifter",
        "You can activate Skinshifter's ability during any player's turn, but only once on each turn."
    );
    rulesguru!(515);
    let mut t = game(&["Skinshifter"]);
    let shifter = t.battlefield(P0, "Skinshifter");
    add_mana(&mut t, P0, "G");
    t.answer(P0, DecisionKind::Modes, Answer::Indices(vec![0]));
    t.activate(P0, shifter, 0, &[]).unwrap();
    t.resolve_all();
    assert_eq!(t.pt(shifter), (4, 4));
    assert!(has(&mut t, shifter, KeywordKind::Trample));
    add_mana(&mut t, P0, "G");
    assert!(!can_activate(&mut t, P0, shifter));
    t.answer(P0, DecisionKind::Modes, Answer::Indices(vec![1]));
    assert!(activate_containing(&mut t, P0, shifter, "Choose one").is_err());
    assert_eq!(t.pt(shifter), (4, 4));
    t.clear_answers();
    // Nor by another player who takes it, until the next turn, and then with any mode.
    give_control(&mut t, shifter, P1);
    add_mana(&mut t, P1, "G");
    assert!(!can_activate(&mut t, P1, shifter));
    t.advance_to(P1, Step::Upkeep);
    add_mana(&mut t, P1, "G");
    t.answer(P1, DecisionKind::Modes, Answer::Indices(vec![1]));
    activate_containing(&mut t, P1, shifter, "Choose one").unwrap();
    t.resolve_all();
    assert_eq!(t.pt(shifter), (2, 2));
}
