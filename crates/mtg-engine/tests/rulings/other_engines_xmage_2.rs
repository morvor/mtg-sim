//! Situations other engines got wrong (docs/other-engines/index.tsv, source
//! gorge-compliance): resolving spells and abilities, delayed triggered abilities, zones
//! and combat.

use crate::r_p015_common::attacking;
use crate::r_p081_common::{priority_steps, tapped};
use crate::r_p108_common::obj;
use crate::r_p144_common::on_top;
use crate::r_s01_common::{attack_with, creatures, supported, tokens, with_subtype};
use crate::r_s02_common::{
    can_activate, can_attack, can_cast, can_play_land, destroy, target_candidates,
};
use crate::r_s06_common::{activate_containing, attach_new, attached_to, has_kw};
use crate::r_s25_common::cast_new;
use mtg_engine::decision::Answer;
use mtg_engine::game::GameConfig;
use mtg_engine::keywords::KeywordKind;
use mtg_engine::object::{CastMethod, Zone};
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::types::*;
use mtg_engine::*;

fn pl(p: PlayerId) -> Entity {
    Entity::Player(p)
}

fn game() -> TestGame {
    let mut t = TestGame::new(2);
    t.set_step(P0, Step::PrecombatMain);
    t
}

/// The number of abilities on the stack as `p` gets priority in their `step`.
pub fn stacked_at(t: &mut TestGame, p: PlayerId, step: Step) -> usize {
    t.advance_to(p, step);
    t.settle();
    t.stack_len()
}

#[test]
fn a_delayed_ability_is_created_even_with_nothing_for_it_to_do() {
    cr!("603.7a", "608.2c");
    interp!("delayed-ability-created-with-nothing-to-do");
    // "Return that card ... at the beginning of the next end step": the spell or ability
    // creates the delayed ability as it resolves, whether or not it exiled or made
    // anything. It triggers, and does nothing.
    for name in [
        "Ghost of Illyria",
        "Skyskipper Duo",
        "S.H.I.E.L.D. Flying Car",
        "Ennis, Debate Moderator",
    ] {
        supported(name);
        let mut t = game();
        t.answer_targets(P0, &[]);
        t.enter(P0, name);
        t.resolve_all();
        assert_eq!(stacked_at(&mut t, P0, Step::End), 1, "{name}");
        let before = t.g.battlefield.clone();
        t.resolve_all();
        assert_eq!(t.g.battlefield, before, "{name}");
    }
    for name in [
        "Eerie Interlude",
        "Lae'zel's Acrobatics",
        "Mordor on the March",
        "Foggy Swamp Visions",
        "Firecat Blitz",
    ] {
        supported(name);
        let mut t = game();
        crate::r_s25_common::lands_for_cost(&mut t, P0, name);
        // Lae'zel's Acrobatics: the result 10-20.
        crate::r_s35_common::load_dice(&mut t, &[20]);
        let card = t.hand(P0, name);
        t.cast(P0, card).x(0).go();
        t.resolve_all();
        // Foggy Swamp Visions: "At the beginning of your next end step".
        assert_eq!(stacked_at(&mut t, P0, Step::End), 1, "{name}");
        t.resolve_all();
        assert!(creatures(&t, P0).is_empty());
    }
    supported("Sudden Disappearance");
    let mut t = game();
    cast_new(&mut t, P0, "Sudden Disappearance", &[pl(P1)]);
    t.resolve_all();
    assert_eq!(stacked_at(&mut t, P0, Step::End), 1);
    supported("Devastating Onslaught");
    let mut t = game();
    let bears = t.battlefield(P0, "Grizzly Bears");
    t.lands(P0, "Mountain", 1);
    let card = t.hand(P0, "Devastating Onslaught");
    t.cast(P0, card).x(0).target(bears).go();
    t.resolve_all();
    assert_eq!(creatures(&t, P0).len(), 1);
    assert_eq!(stacked_at(&mut t, P0, Step::End), 1);
    // "For each Aura and Equipment attached to Valduk": none.
    supported("Valduk, Keeper of the Flame");
    let mut t = game();
    t.battlefield(P0, "Valduk, Keeper of the Flame");
    assert_eq!(stacked_at(&mut t, P0, Step::BeginningOfCombat), 1);
    t.resolve_all();
    assert!(tokens(&t, P0).is_empty());
    assert_eq!(stacked_at(&mut t, P0, Step::End), 1);
    // "Where X is this creature's power": 0.
    supported("Elemental Mastery");
    let mut t = game();
    let hatchling = t.battlefield(P0, "Kraken Hatchling");
    attach_new(&mut t, P0, "Elemental Mastery", hatchling);
    activate_containing(&mut t, P0, hatchling, "Create X").unwrap();
    t.resolve_all();
    assert!(tokens(&t, P0).is_empty());
    assert_eq!(stacked_at(&mut t, P0, Step::End), 1);
    // "You may pay {X}{R}": paid with X = 0.
    supported("Tilonalli's Summoner");
    let mut t = game();
    let summoner = t.battlefield(P0, "Tilonalli's Summoner");
    t.lands(P0, "Mountain", 1);
    t.answer_yes(P0, true);
    t.answer(P0, DecisionKind::X, Answer::Number(0));
    attack_with(&mut t, &[(summoner, pl(P1))]);
    t.resolve_all();
    assert_eq!(crate::r_s01_common::tapped_lands(&t, P0), 1);
    assert!(tokens(&t, P0).is_empty());
    assert_eq!(stacked_at(&mut t, P0, Step::End), 1);
}

#[test]
fn an_attack_trigger_that_makes_no_token_still_creates_its_delayed_ability() {
    cr!("603.7a", "702.181a");
    interp!("delayed-ability-created-with-nothing-to-do");
    // Nacatl War-Pride with no creature on the other side, mobilize X with no creature card in
    // the graveyard, Mardu Siegebreaker and Phantom Steed with nothing exiled, Shredder with
    // no other opponent.
    for (name, step) in [
        ("Nacatl War-Pride", Step::End),
        ("Avenger of the Fallen", Step::End),
        ("Mardu Siegebreaker", Step::End),
        ("Phantom Steed", Step::EndOfCombat),
        ("Shredder, Shadow Master", Step::EndOfCombat),
    ] {
        supported(name);
        let mut t = game();
        let it = t.battlefield(P0, name);
        attack_with(&mut t, &[(it, pl(P1))]);
        assert_eq!(t.stack_len(), 1, "{name}");
        t.resolve_all();
        assert_eq!(creatures(&t, P0).len(), 1, "{name}");
        assert_eq!(stacked_at(&mut t, P0, step), 1, "{name}");
        t.resolve_all();
        assert!(t.on_battlefield(it), "{name}");
    }
}

#[test]
fn myriad_creates_its_delayed_ability_only_with_a_token() {
    cr!("702.116a");
    ruling!(
        "Broodbirth Viper",
        "If the defending player is your only opponent, no tokens are put onto the battlefield."
    );
    supported("Broodbirth Viper");
    // "If one or more tokens are created this way, exile the tokens at end of combat": one
    // ability, however many tokens there are.
    for players in [2, 3, 4] {
        let mut t = TestGame::new(players);
        let viper = t.battlefield(P0, "Broodbirth Viper");
        for _ in 2..players {
            t.answer_yes(P0, true);
        }
        attack_with(&mut t, &[(viper, pl(P1))]);
        t.resolve_all();
        assert_eq!(tokens(&t, P0).len(), players - 2);
        assert_eq!(
            stacked_at(&mut t, P0, Step::EndOfCombat),
            usize::from(players > 2),
            "{players} players"
        );
        t.resolve_all();
        assert!(tokens(&t, P0).is_empty());
    }
}

#[test]
fn one_instruction_about_several_tokens_is_one_delayed_ability() {
    cr!("603.7a", "603.7b");
    // "Sacrifice them at the beginning of the next end step."
    supported("Chandra, Acolyte of Flame");
    let mut t = game();
    let chandra = t.battlefield(P0, "Chandra, Acolyte of Flame");
    activate_containing(&mut t, P0, chandra, "Create two").unwrap();
    t.resolve_all();
    assert_eq!(tokens(&t, P0).len(), 2);
    assert_eq!(stacked_at(&mut t, P0, Step::End), 1);
    t.resolve_all();
    assert!(tokens(&t, P0).is_empty());
    assert_eq!(stacked_at(&mut t, P1, Step::End), 0, "it triggers once");

    supported("Firecat Blitz");
    let mut t = game();
    t.lands(P0, "Mountain", 5);
    let card = t.hand(P0, "Firecat Blitz");
    t.cast(P0, card).x(3).go();
    t.resolve_all();
    assert_eq!(tokens(&t, P0).len(), 3);
    assert_eq!(stacked_at(&mut t, P0, Step::End), 1);
    t.resolve_all();
    assert!(tokens(&t, P0).is_empty());
}

#[test]
fn tokens_created_for_each_opponent_are_one_delayed_ability() {
    cr!("603.7a", "508.4");
    // "for each [other] opponent, create a ... token ... . [Sacrifice] those tokens [later]":
    // the last sentence is one instruction about all the tokens.
    for (name, step, players, made) in [
        ("Shredder, Shadow Master", Step::EndOfCombat, 3, 1),
        ("Shredder, Shadow Master", Step::EndOfCombat, 4, 2),
        ("Mardu Siegebreaker", Step::End, 2, 1),
        ("Mardu Siegebreaker", Step::End, 4, 3),
    ] {
        supported(name);
        let mut t = TestGame::new(players);
        let it = if name == "Mardu Siegebreaker" {
            let giant = t.battlefield(P0, "Hill Giant");
            t.answer_targets(P0, &[obj(giant)]);
            let it = t.enter(P0, name);
            t.resolve_all();
            it
        } else {
            t.battlefield(P0, name)
        };
        attack_with(&mut t, &[(it, pl(P1))]);
        t.resolve_all();
        // Each token attacks the opponent it was created for: with Shredder every one but
        // P1, whom Shredder itself attacks.
        let first = players - made;
        let attacked: Vec<_> = tokens(&t, P0).iter().map(|c| attacking(&t, *c)).collect();
        let expected: Vec<_> = (first..players)
            .map(|p| Some(pl(PlayerId(p as u8))))
            .collect();
        assert_eq!(attacked, expected, "{name}, {players} players");
        assert_eq!(stacked_at(&mut t, P0, step), 1, "{name}, {players} players");
        t.resolve_all();
        assert!(tokens(&t, P0).is_empty(), "{name}, {players} players");
        assert!(t.on_battlefield(it), "{name}");
    }
}

#[test]
fn everything_after_if_you_do_needs_the_payment() {
    cr!("608.2c", "118.12");
    supported("Necromaster Dragon");
    for pays in [false, true] {
        let mut t = game();
        let dragon = t.battlefield(P0, "Necromaster Dragon");
        t.lands(P0, "Swamp", 2);
        t.answer(P0, DecisionKind::YesNo, Answer::Bool(pays));
        t.attack(&[(dragon, pl(P1))], &[]);
        t.resolve_all();
        assert_eq!(t.life(P1), 16);
        assert_eq!(with_subtype(&t, P0, "Zombie").len(), usize::from(pays));
        assert_eq!(
            t.g.player(P1).graveyard.len(),
            if pays { 2 } else { 0 },
            "paid: {pays}"
        );
    }
}

#[test]
fn a_permanent_enters_untapped_unless_the_effect_says_tapped() {
    cr!("110.5b");
    supported("Avatar Destiny");
    let mut t = game();
    let bears = t.battlefield(P0, "Grizzly Bears");
    attach_new(&mut t, P0, "Avatar Destiny", bears);
    let ids = on_top(&mut t, P0, &["Hill Giant", "Forest"]);
    t.answer_choose_moved(P0, &[obj(ids[0])]);
    assert_eq!(t.pt(bears), (2, 2));
    destroy(&mut t, bears);
    t.resolve_all();
    assert!(t.in_hand(P0, "Avatar Destiny"));
    assert!(t.on_battlefield(ids[0]), "{}", t.dump_log());
    assert!(!tapped(&t, ids[0]));
    assert!(t.in_graveyard(P0, "Forest"));
}

#[test]
fn return_x_target_cards_can_be_cast_with_x_0() {
    cr!("601.2b", "601.2c", "601.2h", "115.6", "602.2b");
    supported("Death Denied");
    let mut t = game();
    t.lands(P0, "Swamp", 5);
    let denied = t.hand(P0, "Death Denied");
    assert!(can_cast(&mut t, P0, denied, CastMethod::Normal));
    t.cast(P0, denied).x(0).go();
    t.resolve_all();
    assert!(t.in_graveyard(P0, "Death Denied"));
    // Not with X = 1, though it could be paid: there's no target.
    let denied = t.hand(P0, "Death Denied");
    assert!(t.cast(P0, denied).x(1).try_go().is_err());
    let bears = t.graveyard(P0, "Grizzly Bears");
    t.cast(P0, denied).x(1).target(bears).go();
    t.resolve_all();
    assert!(t.in_hand(P0, "Grizzly Bears"));
    // "Sacrifice X other creatures: Return X target creature cards ...", without any.
    supported("Champion of Stray Souls");
    let mut t = game();
    let champion = t.battlefield(P0, "Champion of Stray Souls");
    t.lands(P0, "Swamp", 5);
    assert!(can_activate(&mut t, P0, champion));
    t.answer(P0, DecisionKind::X, Answer::Number(0));
    t.activate(P0, champion, 0, &[]).unwrap();
    assert_eq!(t.stack_len(), 1);
    t.resolve_all();
    assert!(t.on_battlefield(champion) && tapped(&t, champion));
    // It isn't one of the "other creatures": without any, X can't be 1, though there's a card to
    // return.
    for other in [false, true] {
        let mut t = game();
        let champion = t.battlefield(P0, "Champion of Stray Souls");
        t.lands(P0, "Swamp", 5);
        let bears = t.graveyard(P0, "Grizzly Bears");
        if other {
            t.battlefield(P0, "Memnite");
        }
        t.answer(P0, DecisionKind::X, Answer::Number(1));
        assert_eq!(t.activate(P0, champion, 0, &[obj(bears)]).is_ok(), other);
        t.resolve_all();
        assert_eq!(t.on_battlefield(t.g.current(bears)), other);
        assert!(t.on_battlefield(champion));
    }
}

#[test]
fn artifact_ward_isnt_protection_from_artifacts() {
    cr!("509.1b", "615.1", "115.1b");
    supported("Artifact Ward");
    let mut t = game();
    let bears = t.battlefield(P0, "Grizzly Bears");
    let axe = attach_new(&mut t, P0, "Bonesplitter", bears);
    attach_new(&mut t, P0, "Artifact Ward", bears);
    // Equipment stays attached, though its equip ability can't target the creature again.
    t.settle();
    assert_eq!(attached_to(&t, axe), Some(obj(bears)));
    assert_eq!(t.pt(bears), (4, 2));
    let hammer = t.battlefield(P0, "Leonin Scimitar");
    t.lands(P0, "Wastes", 6);
    assert!(t.activate(P0, hammer, 0, &[obj(bears)]).is_err());
    // Damage from an artifact source is prevented.
    let golem = t.battlefield(P1, "Obsianus Golem");
    crate::r_s06_common::damage(&mut t, golem, 4, bears);
    assert!(t.on_battlefield(bears));
    assert_eq!(t.obj_now(bears).damage, 0);
    // An artifact creature can't block it; another creature can.
    for (blocker, life) in [("Obsianus Golem", 18), ("Wall of Stone", 20)] {
        let mut t = game();
        let bears = t.battlefield(P0, "Grizzly Bears");
        attach_new(&mut t, P0, "Artifact Ward", bears);
        let blocker = t.battlefield(P1, blocker);
        t.attack(&[(bears, pl(P1))], &[(blocker, bears)]);
        assert_eq!(t.life(P1), life);
    }
    // An artifact spell can target it: Encroaching Mycosynth makes the Aura spell one.
    supported("Encroaching Mycosynth");
    let mut t = game();
    let bears = t.battlefield(P0, "Grizzly Bears");
    attach_new(&mut t, P0, "Artifact Ward", bears);
    t.battlefield(P0, "Encroaching Mycosynth");
    let strength = cast_new(&mut t, P0, "Holy Strength", &[obj(bears)]);
    t.settle();
    assert!(t.obj_now(strength).is(CardType::Artifact));
    t.resolve_all();
    assert_eq!(attached_to(&t, strength), Some(obj(bears)));
    assert_eq!(t.pt(bears), (3, 4));
}

#[test]
fn an_enters_ability_with_up_to_x_targets_resolves_with_x_0() {
    cr!("115.6", "603.3d", "107.3m");
    supported("Extraordinary Journey");
    // "When this enchantment enters, exile up to X target creatures." ({X}{X}{U}{U})
    for x in [0, 1] {
        let mut t = game();
        let bears = t.battlefield(P1, "Grizzly Bears");
        t.lands(P0, "Island", 4);
        let card = t.hand(P0, "Extraordinary Journey");
        t.cast(P0, card).x(x).go();
        if x == 1 {
            t.answer_targets(P0, &[obj(bears)]);
        }
        let from = t.asked().len();
        t.resolve();
        t.settle();
        assert_eq!(t.stack_len(), 1, "it triggers, X = {x}");
        // With X = 0 there's no creature to choose.
        let offered = target_candidates(&t, P0, from);
        assert_eq!(offered.iter().any(|c| c.contains(&obj(bears))), x == 1);
        t.resolve_all();
        assert!(t.on_battlefield(card));
        assert_eq!(t.on_battlefield(bears), x == 0);
    }
}

#[test]
fn a_countered_spell_is_in_the_graveyard_before_the_cards_milled_after_it() {
    cr!("608.2c", "701.6a", "404.1");
    for counter in ["Thought Collapse", "Didn't Say Please"] {
        supported(counter);
        let mut t = game();
        let milled = on_top(&mut t, P1, &["Plains", "Island", "Swamp"]);
        let spell = cast_new(&mut t, P1, "Dark Ritual", &[]);
        cast_new(&mut t, P0, counter, &[obj(spell)]);
        t.resolve_all();
        let yard = &t.g.player(P1).graveyard;
        assert_eq!(yard.len(), 4);
        assert_eq!(t.g.obj(yard[0]).chars.name, "Dark Ritual", "{counter}");
        assert!(milled.iter().all(|m| yard.contains(&t.g.current(*m))));
    }
}

#[test]
fn casting_from_the_top_of_the_library_isnt_playing_a_land() {
    cr!("305.1", "601.3");
    supported("Madame Web, Clairvoyant");
    // "You may cast Spider spells and noncreature spells from the top of your library."
    let mut t = game();
    t.battlefield(P0, "Madame Web, Clairvoyant");
    t.lands(P0, "Island", 6);
    t.lands(P0, "Forest", 6);
    let land = t.library_top(P0, "Forest");
    assert!(!can_play_land(&mut t, P0, land));
    let bears = t.library_top(P0, "Grizzly Bears");
    assert!(!can_cast(&mut t, P0, bears, CastMethod::Normal));
    for name in ["Opt", "Giant Spider"] {
        let card = t.library_top(P0, name);
        assert!(can_cast(&mut t, P0, card, CastMethod::Normal), "{name}");
    }
}

#[test]
fn each_player_in_range_keeps_creatures_and_sacrifices_the_others() {
    cr!("801.10", "701.21a");
    supported("Destined Confrontation");
    let mut t = TestGame::with_config(
        5,
        GameConfig {
            range_of_influence: Some(1),
            ..GameConfig::free_for_all()
        },
    );
    t.set_step(P0, Step::PrecombatMain);
    let ps: Vec<PlayerId> = (0..5).map(PlayerId).collect();
    let giants: Vec<_> = ps.iter().map(|p| t.battlefield(*p, "Craw Wurm")).collect();
    let bears: Vec<_> = ps
        .iter()
        .map(|p| t.battlefield(*p, "Grizzly Bears"))
        .collect();
    for i in [0, 1, 4] {
        t.answer_choose(ps[i], &[obj(bears[i])]);
    }
    cast_new(&mut t, P0, "Destined Confrontation", &[]);
    t.resolve_all();
    for i in 0..5 {
        // P2 and P3 are two seats away.
        let out = i == 2 || i == 3;
        assert_eq!(t.on_battlefield(giants[i]), out, "player {i}");
        assert!(t.on_battlefield(bears[i]));
    }
}

#[test]
fn a_card_with_another_half_or_face_enters_with_the_counter() {
    cr!("122.6", "122.1b");
    supported("Unbreakable Bond");
    for name in [
        "Delver of Secrets // Insectile Aberration",
        "Kazandu Mammoth // Kazandu Valley",
        "Bonecrusher Giant",
    ] {
        // Doubling Season: a counter it's given as it enters is "put" on it too.
        for doubled in [false, true] {
            let mut t = game();
            if doubled {
                t.battlefield(P0, "Doubling Season");
            }
            let card = t.graveyard(P0, name);
            cast_new(&mut t, P0, "Unbreakable Bond", &[obj(card)]);
            t.resolve_all();
            assert!(t.on_battlefield(card));
            let counters = 1 + u32::from(doubled);
            assert_eq!(t.counters(card, "lifelink"), counters, "{name}");
            assert!(has_kw(&t, card, KeywordKind::Lifelink));
        }
    }
}

#[test]
fn a_fighting_creature_deals_damage_equal_to_its_whole_power() {
    cr!("701.14a", "702.15b", "120.4a");
    supported("Plow Through");
    // Lifelink counts all the damage, not only the damage up to lethal.
    let mut t = game();
    let mine = t.battlefield(P0, "Craw Wurm");
    attach_new(&mut t, P0, "Lifelink", mine);
    let theirs = t.battlefield(P1, "Grizzly Bears");
    t.lands(P0, "Forest", 1);
    let card = t.hand(P0, "Plow Through");
    t.cast(P0, card)
        .modes(&[0])
        .target(mine)
        .target(theirs)
        .go();
    t.resolve_all();
    assert!(!t.on_battlefield(theirs));
    assert_eq!(t.life(P0), 26);
    assert_eq!(t.obj_now(mine).damage, 2);
    // With deathtouch too, and in every card's fight, with the power it has then.
    for (name, fighter, power) in [
        ("Plow Through", "Vampire Nighthawk", 2),
        ("Plow Through", "Baneslayer Angel", 5),
        ("Kapow!", "Baneslayer Angel", 5 + 1),
        ("Chelonian Tackle", "Baneslayer Angel", 5),
        ("Pitiless Fists", "Baneslayer Angel", 5 + 2),
    ] {
        supported(name);
        let mut t = game();
        let mine = t.battlefield(P0, fighter);
        let elves = t.battlefield(P1, "Llanowar Elves");
        t.answer(P0, DecisionKind::Modes, Answer::Indices(vec![0]));
        cast_new(&mut t, P0, name, &[obj(mine), obj(elves)]);
        t.resolve_all();
        assert!(!t.on_battlefield(elves), "{name}");
        assert_eq!(t.life(P0), 20 + power, "{name}, {fighter}");
    }
    // "Excess damage is dealt to that creature's controller instead."
    supported("Flame Spill");
    let mut t = game();
    let bears = t.battlefield(P1, "Grizzly Bears");
    cast_new(&mut t, P0, "Flame Spill", &[obj(bears)]);
    t.resolve_all();
    assert_eq!(t.life(P1), 18);
}

#[test]
fn an_until_end_of_turn_effect_doesnt_follow_the_card_to_its_next_object() {
    cr!("400.7", "611.2c");
    // Pain 101: the creature it returns doesn't have the ability any more.
    supported("Pain 101");
    let mut t = game();
    let bears = t.battlefield(P0, "Grizzly Bears");
    cast_new(&mut t, P0, "Pain 101", &[obj(bears)]);
    t.resolve_all();
    assert!(has_kw(&t, bears, KeywordKind::Deathtouch));
    destroy(&mut t, bears);
    t.resolve_all();
    assert!(t.on_battlefield(bears) && tapped(&t, bears));
    assert!(!has_kw(&t, bears, KeywordKind::Deathtouch));
    destroy(&mut t, bears);
    t.resolve_all();
    assert!(!t.on_battlefield(bears));
    // Stomped by the Foot, and the creature is blinked.
    supported("Stomped by the Foot");
    let mut t = game();
    let giant = t.battlefield(P0, "Hill Giant");
    cast_new(&mut t, P0, "Stomped by the Foot", &[obj(giant)]);
    t.resolve_all();
    assert_eq!(t.pt(giant), (1, 1));
    cast_new(&mut t, P0, "Cloudshift", &[obj(giant)]);
    t.resolve_all();
    assert_eq!(t.pt(giant), (3, 3));
}

#[test]
fn each_reveals_does_what_it_can_with_an_empty_library() {
    cr!("609.3", "101.3", "107.2");
    supported("Parker Luck");
    // P1's library is empty: P0 still reveals, P1 loses life for P0's card, P0 loses none.
    let mut t = game();
    t.battlefield(P0, "Parker Luck");
    let top = t.library_top(P0, "Craw Wurm");
    t.g.players[1].library.clear();
    t.answer_targets(P0, &[pl(P0)]);
    t.answer_targets(P0, &[pl(P1)]);
    t.advance_to(P0, Step::End);
    t.resolve_all();
    assert_eq!(t.life(P1), 14);
    assert_eq!(t.life(P0), 20);
    assert_eq!(t.zone(top), Zone::Hand(P0));
    // The same with the library of P0, who comes first, empty: P1 still reveals.
    let mut t = game();
    t.battlefield(P0, "Parker Luck");
    let top = t.library_top(P1, "Craw Wurm");
    t.g.players[0].library.clear();
    t.answer_targets(P0, &[pl(P0)]);
    t.answer_targets(P0, &[pl(P1)]);
    t.advance_to(P0, Step::End);
    t.resolve_all();
    assert_eq!((t.life(P0), t.life(P1)), (14, 20));
    assert_eq!(t.zone(top), Zone::Hand(P1));
}

#[test]
fn that_creature_is_the_spider_that_was_dealt_damage() {
    cr!("603.2", "608.2k");
    supported("Spider-Slayer, Hatred Honed");
    let mut t = game();
    let slayer = t.battlefield(P0, "Spider-Slayer, Hatred Honed");
    let spider = t.battlefield(P1, "Giant Spider");
    let wall = t.battlefield(P1, "Wall of Stone");
    crate::r_s06_common::damage(&mut t, slayer, 1, wall);
    t.resolve_all();
    assert!(t.on_battlefield(wall));
    crate::r_s06_common::damage(&mut t, slayer, 1, spider);
    t.resolve_all();
    assert!(!t.on_battlefield(spider));
    assert!(t.on_battlefield(slayer));
}

#[test]
fn a_declared_attacker_leaving_doesnt_skip_the_rest_of_combat() {
    cr!("508.8", "506.1", "506.4", "117.3a");
    // The only attacker is sacrificed to its own attack trigger, is sacrificed for the cost
    // of its own ability, or is exiled.
    for (name, by) in [
        ("Daemogoth Titan", ""),
        ("Duergar Assailant", "Sacrifice"),
        ("Grizzly Bears", "Settle the Wreckage"),
    ] {
        supported(name);
        let mut t = game();
        let attacker = t.battlefield(P0, name);
        let seen = priority_steps(&mut t, P0);
        attack_with(&mut t, &[(attacker, pl(P1))]);
        match by {
            "" => {}
            "Sacrifice" => {
                t.activate(P0, attacker, 0, &[obj(attacker)]).unwrap();
            }
            _ => {
                supported(by);
                cast_new(&mut t, P1, by, &[pl(P0)]);
            }
        }
        t.resolve_all();
        assert!(!t.on_battlefield(attacker), "{name}");
        assert!(t.g.combat.as_ref().unwrap().attackers.is_empty(), "{name}");
        t.advance_to(P0, Step::PostcombatMain);
        let seen = seen.lock().unwrap().clone();
        for step in [Step::DeclareBlockers, Step::CombatDamage, Step::EndOfCombat] {
            assert!(seen.contains(&step), "{name}, {step:?}: {seen:?}");
        }
        assert_eq!(t.life(P1), 20, "{name}");
    }
    // With no attacker declared those two steps are skipped, though not the declare
    // attackers step, even if nothing could attack.
    let mut t = game();
    let sick = t.battlefield_sick(P0, "Grizzly Bears");
    assert!(!can_attack(&mut t, sick));
    let seen = priority_steps(&mut t, P0);
    t.advance_to(P0, Step::PostcombatMain);
    let seen = seen.lock().unwrap().clone();
    assert!(seen.contains(&Step::DeclareAttackers), "{seen:?}");
    assert!(!seen.contains(&Step::DeclareBlockers));
    assert!(!seen.contains(&Step::CombatDamage));
    assert!(seen.contains(&Step::EndOfCombat));
}

#[test]
fn both_combat_damage_steps_give_priority_with_no_damage_to_deal() {
    cr!("510.3", "510.4", "117.3a");
    // A lone first striker deals its damage in the first of two steps.
    let mut t = game();
    let knight = t.battlefield(P0, "White Knight");
    let seen = priority_steps(&mut t, P0);
    attack_with(&mut t, &[(knight, pl(P1))]);
    t.advance_to(P0, Step::PostcombatMain);
    assert_eq!(t.life(P1), 18);
    let steps = seen.lock().unwrap().clone();
    assert!(steps.contains(&Step::FirstStrikeDamage), "{steps:?}");
    assert!(steps.contains(&Step::CombatDamage), "{steps:?}");
    // An attacker with 0 power.
    let mut t = game();
    let bird = t.battlefield(P0, "Birds of Paradise");
    let seen = priority_steps(&mut t, P0);
    attack_with(&mut t, &[(bird, pl(P1))]);
    t.advance_to(P0, Step::PostcombatMain);
    assert!(seen.lock().unwrap().contains(&Step::CombatDamage));
}

#[test]
fn a_waterbend_x_ability_can_be_paid_for_by_tapping_alone() {
    cr!("701.67a", "107.3a", "302.6");
    ruling!(
        "Katara, Water Tribe's Hope",
        "You can tap any untapped creature or artifact you control to pay a waterbend cost, even one you haven't controlled continuously since the beginning of your most recent turn."
    );
    supported("Katara, Water Tribe's Hope");
    // No mana anywhere: X = 2 is paid by tapping an artifact and a creature.
    let mut t = game();
    let katara = t.battlefield(P0, "Katara, Water Tribe's Hope");
    let ring = t.battlefield(P0, "Bonesplitter");
    let bears = t.battlefield(P0, "Hill Giant");
    t.answer(P0, DecisionKind::X, Answer::Number(2));
    t.answer_choose(P0, &[obj(ring), obj(bears)]);
    activate_containing(&mut t, P0, katara, "Waterbend").unwrap();
    assert!(tapped(&t, ring) && tapped(&t, bears));
    t.resolve_all();
    assert_eq!(t.pt(katara), (2, 2));
    assert_eq!(t.pt(bears), (2, 2));
    // "X can't be 0": with nothing to tap (Katara herself is tapped too) it can't be paid.
    t.g.objects[katara.0 as usize].tapped = true;
    assert!(activate_containing(&mut t, P0, katara, "Waterbend").is_err());
    // Alone, and on the turn she came, she pays for X = 1 herself: that's no {T} cost.
    let mut t = game();
    let katara = t.battlefield_sick(P0, "Katara, Water Tribe's Hope");
    t.answer(P0, DecisionKind::X, Answer::Number(1));
    t.answer_choose(P0, &[obj(katara)]);
    activate_containing(&mut t, P0, katara, "Waterbend").unwrap();
    assert!(tapped(&t, katara));
    t.resolve_all();
    assert_eq!(t.pt(katara), (1, 1));
}

#[test]
fn each_chosen_target_of_several_kinds_is_dealt_damage() {
    cr!("601.2c", "603.3d", "115.6");
    let name = "Volatile Arsonist // Dire-Strain Anarchist";
    supported(name);
    // Only the player is chosen: "up to one target creature" has none.
    let mut t = game();
    let it = t.battlefield(P0, name);
    let walker = t.battlefield(P1, "Chandra, Acolyte of Flame");
    t.battlefield(P1, "Hill Giant");
    t.answer_targets(P0, &[]);
    t.answer_targets(P0, &[pl(P1)]);
    t.answer_targets(P0, &[obj(walker)]);
    attack_with(&mut t, &[(it, pl(P1))]);
    t.resolve_all();
    assert_eq!(t.life(P1), 19);
    assert_eq!(t.counters(walker, "loyalty"), 3);
    // All three are chosen; at night Dire-Strain Anarchist deals 2 damage to each.
    for (night, n) in [(false, 1u32), (true, 2)] {
        let mut t = game();
        let it = t.battlefield(P0, name);
        let walker = t.battlefield(P1, "Chandra, Acolyte of Flame");
        let giant = t.battlefield(P1, "Hill Giant");
        t.settle();
        if night {
            t.g.set_day(false);
        }
        t.answer_targets(P0, &[obj(giant)]);
        t.answer_targets(P0, &[pl(P1)]);
        t.answer_targets(P0, &[obj(walker)]);
        attack_with(&mut t, &[(it, pl(P1))]);
        t.resolve_all();
        assert_eq!(t.obj_now(giant).damage, n);
        assert_eq!(t.life(P1), 20 - n as i32);
        assert_eq!(t.counters(walker, "loyalty"), 4 - n);
    }
}

#[test]
fn a_spell_isnt_a_target_for_itself() {
    cr!("115.5", "115.6");
    supported("Katara's Reversal");
    // On an otherwise empty stack it can only untap.
    let mut t = game();
    let ring = t.battlefield(P0, "Sol Ring");
    t.g.objects[ring.0 as usize].tapped = true;
    t.lands(P0, "Island", 4);
    let card = t.hand(P0, "Katara's Reversal");
    let from = t.asked().len();
    t.answer_targets(P0, &[obj(ring)]);
    let spell = t.cast(P0, card).go();
    let offered = target_candidates(&t, P0, from);
    assert!(offered.iter().flatten().all(|e| *e != obj(spell)));
    assert_eq!(t.stack_len(), 1);
    t.resolve_all();
    assert!(!tapped(&t, ring));
    // With another spell on the stack, that one is offered, and only that one.
    let mut t = game();
    let shock = cast_new(&mut t, P1, "Shock", &[pl(P0)]);
    t.lands(P0, "Island", 4);
    let card = t.hand(P0, "Katara's Reversal");
    let from = t.asked().len();
    t.answer_targets(P0, &[obj(shock)]);
    t.cast(P0, card).go();
    assert_eq!(target_candidates(&t, P0, from)[0], [obj(shock)]);
    t.resolve_all();
    assert_eq!(t.life(P0), 20);
    assert!(t.in_graveyard(P1, "Shock"));
}

#[test]
fn a_player_with_no_creatures_doesnt_control_the_most() {
    cr!("608.2c", "701.16a");
    interp!("controls-the-most-with-none");
    // "Each player who controls the most creatures investigates. Then destroy all creatures."
    // Tied players all investigate, but nobody does when no player controls a creature.
    supported("No Witnesses");
    for (mine, theirs, clues) in [
        (0, 0, (0, 0)),
        (1, 0, (1, 0)),
        (1, 1, (1, 1)),
        (1, 2, (0, 1)),
    ] {
        let mut t = game();
        for _ in 0..mine {
            t.battlefield(P0, "Grizzly Bears");
        }
        for _ in 0..theirs {
            t.battlefield(P1, "Grizzly Bears");
        }
        cast_new(&mut t, P0, "No Witnesses", &[]);
        t.resolve_all();
        let got = (
            with_subtype(&t, P0, "Clue").len(),
            with_subtype(&t, P1, "Clue").len(),
        );
        assert_eq!(got, clues, "{mine} and {theirs} creatures");
        assert!(creatures(&t, P0).is_empty() && creatures(&t, P1).is_empty());
    }
}

#[test]
fn every_player_tied_for_the_most_lands_sacrifices() {
    cr!("608.2c", "701.21a");
    ruling!(
        "Tectonic Hellion",
        "If more than one player controls the most lands, each of those players sacrifices two lands. If everyone controls the same number of lands, everyone sacrifices two lands."
    );
    supported("Tectonic Hellion");
    // "Whenever this creature attacks, each player who controls the most lands sacrifices two
    // lands of their choice."
    for (lands, left) in [([3, 3, 3], [1, 1, 1]), ([3, 2, 3], [1, 2, 1])] {
        let mut t = TestGame::new(3);
        let hellion = t.battlefield(P0, "Tectonic Hellion");
        for (p, n) in lands.into_iter().enumerate() {
            t.lands(PlayerId(p as u8), "Mountain", n);
        }
        attack_with(&mut t, &[(hellion, pl(P1))]);
        t.resolve_all();
        let now = [P0, P1, P2].map(|p| {
            t.g.permanents()
                .filter(|o| o.controller == p && o.is(CardType::Land))
                .count()
        });
        assert_eq!(now, left, "{lands:?}");
    }
}

#[test]
fn choreographed_sparks_cant_be_copied() {
    cr!("113.6g", "707.10");
    supported("Choreographed Sparks");
    let mut t = game();
    let bolt = cast_new(&mut t, P0, "Shock", &[pl(P1)]);
    t.lands(P0, "Mountain", 2);
    let card = t.hand(P0, "Choreographed Sparks");
    let sparks = t.cast(P0, card).modes(&[0]).target(bolt).go();
    cast_new(&mut t, P0, "Twincast", &[obj(sparks)]);
    t.resolve();
    assert_eq!(t.stack_len(), 2, "no copy of the Sparks");
    t.resolve_all();
    assert_eq!(t.life(P1), 16);
}
