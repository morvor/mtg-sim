//! Situations Forge got wrong, or that a comparison of engines suspected (docs/other-engines/
//! index.tsv, source gorge-compliance).

use crate::r_p081_common::{colors, tapped};
use crate::r_p108_common::{obj, put_counters};
use crate::r_p144_common::on_top;
use crate::r_s01_common::{attack_with, creatures, supported, tokens, with_subtype};
use crate::r_s02_common::destroy;
use crate::r_s06_common::{activate_containing, attach_new, has_kw};
use crate::r_s25_common::cast_new;
use mtg_engine::decision::{Answer, Decision};
use mtg_engine::keywords::KeywordKind;
use mtg_engine::object::Zone;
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

/// The players who shuffled their library this turn.
fn shufflers(t: &TestGame) -> Vec<PlayerId> {
    t.g.turn_events
        .iter()
        .filter_map(|e| match e {
            mtg_engine::events::Event::Shuffled { player, .. } => Some(*player),
            _ => None,
        })
        .collect()
}

#[test]
fn adrenaline_jockey_damages_the_player_who_cast_the_spell() {
    cr!("603.4", "608.2h");
    supported("Adrenaline Jockey");
    let mut t = game();
    t.battlefield(P1, "Adrenaline Jockey");
    // On the caster's own turn: nothing.
    cast_new(&mut t, P0, "Opt", &[]);
    t.resolve_all();
    assert_eq!((t.life(P0), t.life(P1)), (20, 20));
    cast_new(&mut t, P1, "Opt", &[]);
    t.resolve_all();
    assert_eq!((t.life(P0), t.life(P1)), (20, 16));
    t.set_step(P1, Step::PrecombatMain);
    cast_new(&mut t, P0, "Opt", &[]);
    t.resolve_all();
    assert_eq!((t.life(P0), t.life(P1)), (16, 16));
}

#[test]
fn moving_a_card_within_the_library_doesnt_shuffle_it() {
    cr!("701.24a", "401.4");
    let rest = ["Plains", "Island", "Swamp", "Mountain"];
    for (name, needle) in [
        ("Bucolic Ranch", "Look at"),
        ("Kenessos, Priest of Thassa", "Look at"),
        ("Cabaretti Ascendancy", ""),
    ] {
        supported(name);
        for to_bottom in [false, true] {
            let mut t = game();
            let mut names = vec!["Divination"];
            names.extend(rest);
            let ids = on_top(&mut t, P0, &names);
            let src = t.battlefield(P0, name);
            t.lands(P0, "Forest", 4);
            t.answer(P0, DecisionKind::YesNo, Answer::Bool(to_bottom));
            if needle.is_empty() {
                t.set_step(P0, Step::Untap);
                t.advance_to(P0, Step::Upkeep);
            } else {
                activate_containing(&mut t, P0, src, needle).unwrap();
            }
            t.resolve_all();
            assert!(shufflers(&t).is_empty(), "{name}");
            let library = t.g.player(P0).library.clone();
            let at = |i: usize| library.iter().position(|c| *c == ids[i]).unwrap();
            // The top of the library is its last element.
            assert!((1..4).all(|i| at(i) == at(i + 1) + 1), "{name}");
            if to_bottom {
                assert_eq!(at(0), 0, "{name}: on the bottom");
            } else {
                assert_eq!(at(0), at(1) + 1, "{name}: left on top");
            }
        }
    }
}

#[test]
fn hollow_marauder_draws_for_each_who_didnt_discard_a_big_card() {
    cr!("608.2c", "202.3");
    supported("Hollow Marauder");
    for (card, draws) in [("Craw Wurm", 0), ("Grizzly Bears", 1), ("", 1)] {
        let mut t = game();
        if !card.is_empty() {
            t.hand(P1, card);
        }
        t.answer_targets(P0, &[pl(P1)]);
        t.enter(P0, "Hollow Marauder");
        t.resolve_all();
        assert_eq!(t.hand_size(P1), 0);
        assert_eq!(t.hand_size(P0), draws, "{card}");
    }
}

#[test]
fn primos_token_is_green_and_blue() {
    cr!("111.3", "105.2b");
    supported("Primo, the Unbounded");
    let mut t = game();
    let primo = t.battlefield(P0, "Primo, the Unbounded");
    put_counters(&mut t, primo, "+1/+1", 4);
    t.attack(&[(primo, pl(P1))], &[]);
    t.resolve_all();
    assert_eq!(t.life(P1), 16);
    let made = tokens(&t, P0);
    assert_eq!(made.len(), 1);
    let mut c = colors(&t, made[0]);
    c.sort_by_key(|c| *c as u8);
    assert_eq!(c.len(), 2);
    assert!(c.contains(&Color::Green) && c.contains(&Color::Blue));
    assert_eq!(t.pt(made[0]), (4, 4));
}

#[test]
fn the_objects_controller_puts_the_counters_it_enters_with() {
    cr!("122.6a");
    supported("Parting Gust");
    // P0 exiles P1's creature without a gift; it returns under P1's control, so P1 puts the
    // counter on it. Vorinclex: "If you would put one or more counters on a permanent or
    // player, put twice that many ... If an opponent would put ..., they put half that many
    // ..., rounded down."
    supported("Vorinclex, Monstrous Raider");
    for (vorinclex, counters) in [(None, 1), (Some(P0), 0), (Some(P1), 2)] {
        let mut t = game();
        let bears = t.battlefield(P1, "Grizzly Bears");
        if let Some(p) = vorinclex {
            t.battlefield(p, "Vorinclex, Monstrous Raider");
        }
        cast_new(&mut t, P0, "Parting Gust", &[obj(bears)]);
        t.resolve_all();
        assert_eq!(t.zone(bears), Zone::Exile);
        t.advance_to(P0, Step::End);
        t.resolve_all();
        assert!(t.on_battlefield(bears));
        assert_eq!(t.obj_now(bears).controller, P1);
        assert_eq!(t.counters(bears, "+1/+1"), counters, "{vorinclex:?}");
    }
}

#[test]
fn state_based_actions_of_one_check_happen_together_with_a_player_losing() {
    cr!("704.3", "704.5a", "704.5g", "614.1a");
    supported("The Darkness Crystal");
    // One Earthquake brings P1 to 0 life and deals lethal damage to P2's creature: P2's
    // creature is exiled, and P0 gains 2 life, in the check in which P1 loses.
    let mut t = TestGame::new(3);
    t.set_step(P0, Step::PrecombatMain);
    t.battlefield(P0, "The Darkness Crystal");
    t.g.players[1].life = 3;
    let other = t.battlefield(P2, "Hill Giant");
    t.lands(P0, "Mountain", 4);
    let quake = t.hand(P0, "Earthquake");
    t.cast(P0, quake).x(3).go();
    t.resolve_all();
    assert!(t.g.player(P1).has_lost);
    assert_eq!(t.zone(other), Zone::Exile);
    assert_eq!(t.life(P0), 20 - 3 + 2);
}

#[test]
fn exiling_a_graveyard_shuffles_nothing() {
    cr!("701.24a", "701.13a");
    supported("Nihil Spellbomb");
    let mut t = game();
    let bomb = t.battlefield(P0, "Nihil Spellbomb");
    t.graveyard(P1, "Shock");
    let before = t.g.player(P1).library.clone();
    t.activate(P0, bomb, 0, &[pl(P1)]).unwrap();
    t.resolve_all();
    assert!(t.g.player(P1).graveyard.is_empty());
    assert!(shufflers(&t).is_empty());
    assert_eq!(t.g.player(P1).library, before);
}

#[test]
fn shuffling_no_cards_shuffles_only_a_library_the_effect_names() {
    cr!("701.24d", "115.6");
    // "The owners of those cards shuffle them into their libraries": no card, no owner.
    supported("Turn the Earth");
    let mut t = game();
    t.answer_targets(P0, &[]);
    cast_new(&mut t, P0, "Turn the Earth", &[]);
    t.resolve_all();
    assert_eq!(t.life(P0), 22);
    assert!(shufflers(&t).is_empty());
    let mut t = game();
    let card = t.graveyard(P1, "Shock");
    cast_new(&mut t, P0, "Turn the Earth", &[obj(card)]);
    t.resolve_all();
    assert_eq!(shufflers(&t), [P1]);
    // "Target player shuffles up to two target cards ... into their library".
    supported("Krosan Reclamation");
    let mut t = game();
    cast_new(&mut t, P0, "Krosan Reclamation", &[pl(P1)]);
    t.resolve_all();
    assert_eq!(shufflers(&t), [P1]);
}

#[test]
fn losing_all_abilities_leaves_devoid_and_changeling_their_effect() {
    cr!("613.1d", "613.1e", "613.1f", "613.6", "702.114a", "702.73a");
    supported("Curious Colossus");
    supported("Azure Beastbinder");
    // Emrakul's Messenger's color is defined in layer 5, a changeling's types in layer 4,
    // before the abilities are lost in layer 6.
    for by in ["Humble", "Curious Colossus", "Azure Beastbinder"] {
        for name in [
            "Emrakul's Messenger",
            "Chomping Changeling",
            "Barkform Harvester",
        ] {
            supported(name);
            let mut t = game();
            let it = t.battlefield(P1, name);
            match by {
                "Humble" => {
                    cast_new(&mut t, P0, by, &[obj(it)]);
                }
                "Curious Colossus" => {
                    t.answer_targets(P0, &[pl(P1)]);
                    t.enter(P0, by);
                }
                _ => {
                    let rat = t.battlefield(P0, by);
                    t.answer_targets(P0, &[obj(it)]);
                    attack_with(&mut t, &[(rat, pl(P1))]);
                }
            }
            t.resolve_all();
            let pt = match by {
                "Humble" => (0, 1),
                "Curious Colossus" => (1, 1),
                _ => (2, 2),
            };
            assert_eq!(t.pt(it), pt, "{by}, {name}");
            let o = t.obj_now(it);
            assert!(o.chars.abilities.is_empty(), "{by}, {name}");
            if name == "Emrakul's Messenger" {
                assert!(colors(&t, it).is_empty(), "{by}");
            } else {
                for ty in ["Goblin", "Coward", "Merfolk"] {
                    assert!(o.chars.has_subtype(ty), "{by}, {name}: {ty}");
                }
            }
        }
    }
}

#[test]
fn putting_the_rest_into_your_graveyard_shuffles_nothing() {
    cr!("701.24a", "401.4");
    supported("Wakanda Forever!");
    let mut t = game();
    let ids = on_top(
        &mut t,
        P0,
        &[
            "Hill Giant",
            "Forest",
            "Shock",
            "Opt",
            "Plains",
            "Island",
            "Craw Wurm",
            "Swamp",
        ],
    );
    t.answer_choose(P0, &[obj(ids[0])]);
    t.answer_choose(P0, &[obj(ids[1])]);
    cast_new(&mut t, P0, "Wakanda Forever!", &[]);
    t.resolve_all();
    assert!(t.on_battlefield(ids[0]));
    assert_eq!(t.counters(ids[0], "indestructible"), 1);
    assert_eq!(t.zone(ids[1]), Zone::Hand(P0));
    assert!(ids[2..6].iter().all(|c| t.zone(*c) == Zone::Graveyard(P0)));
    assert!(shufflers(&t).is_empty());
    let library = &t.g.player(P0).library;
    assert_eq!(library[library.len() - 1], ids[6]);
    assert_eq!(library[library.len() - 2], ids[7]);
}

#[test]
fn permanents_dying_in_one_check_are_arranged_by_their_owner() {
    cr!("704.3", "404.3");
    supported("Volcanic Salvo");
    // A creature with lethal damage and a planeswalker with loyalty 0 go to the graveyard at
    // the same time.
    let mut t = game();
    let giant = t.battlefield(P1, "Hill Giant");
    let chandra = t.battlefield(P1, "Chandra, Acolyte of Flame");
    let from = t.asked().len();
    t.answer_targets(P0, &[obj(giant), obj(chandra)]);
    cast_new(&mut t, P0, "Volcanic Salvo", &[]);
    t.resolve_all();
    assert_eq!(t.g.player(P1).graveyard.len(), 2);
    let ordered = t.asked()[from..]
        .iter()
        .filter(|(p, d)| *p == P1 && matches!(d, Decision::Order { .. }))
        .count();
    assert_eq!(ordered, 1);
}

#[test]
fn an_entering_aura_that_takes_the_ability_away_doesnt_trigger_it() {
    cr!("603.6a", "613.1f", "611.3c");
    // Unable to Scream: "Enchanted creature loses all abilities ...". As it has entered the
    // battlefield attached, the creature has no eerie ability any more.
    for name in ["Erratic Apparition", "Unwilling Vessel"] {
        supported(name);
        for (aura, triggers) in [("Unable to Scream", 0), ("Pacifism", 1)] {
            let mut t = game();
            let it = t.battlefield(P0, name);
            cast_new(&mut t, P0, aura, &[obj(it)]);
            t.resolve();
            assert_eq!(t.stack_len(), triggers, "{name}, {aura}");
        }
    }
}

#[test]
fn a_spacecraft_with_a_cloaking_device() {
    cr!("702.11b", "722.2b");
    supported("Romulan Bird-of-Prey");
    let mut t = game();
    let ship = t.battlefield(P0, "Romulan Bird-of-Prey");
    assert!(has_kw(&t, ship, KeywordKind::Hexproof));
    put_counters(&mut t, ship, "charge", 8);
    assert!(t.obj_now(ship).is(CardType::Creature));
    assert!(!has_kw(&t, ship, KeywordKind::Hexproof));
    // As a creature it doesn't get charge counters either.
    cast_new(&mut t, P0, "Opt", &[]);
    t.resolve_all();
    assert_eq!(t.counters(ship, "charge"), 8);
}

#[test]
fn enters_abilities_of_new_cards_do_all_they_say() {
    cr!("603.6a", "608.2c", "603.7a");
    // Enterprise NX-01: "tap target creature an opponent controls and put a stun counter on it".
    supported("Enterprise NX-01");
    let mut t = game();
    let giant = t.battlefield(P1, "Hill Giant");
    t.answer_targets(P0, &[obj(giant)]);
    t.enter(P0, "Enterprise NX-01");
    t.resolve_all();
    assert!(tapped(&t, giant));
    assert_eq!(t.counters(giant, "stun"), 1);

    // Erica Ortegas: the land put onto the battlefield, and the return at the end step.
    supported("Erica Ortegas, Plucky Pilot");
    for puts in [true, false] {
        let mut t = game();
        let erica = t.battlefield(P0, "Erica Ortegas, Plucky Pilot");
        let forest = t.battlefield(P0, "Forest");
        let island = t.hand(P0, "Island");
        t.answer(P0, DecisionKind::YesNo, Answer::Bool(puts));
        if puts {
            t.answer_choose(P0, &[obj(island)]);
        }
        attack_with(&mut t, &[(erica, pl(P1))]);
        t.resolve_all();
        assert_eq!(t.on_battlefield(island), puts, "{}", t.dump_log());
        t.advance_to(P0, Step::End);
        t.settle();
        assert_eq!(t.stack_len(), usize::from(puts));
        if puts {
            t.answer_choose(P0, &[obj(forest)]);
        }
        t.resolve_all();
        assert_eq!(t.zone(forest) == Zone::Hand(P0), puts);
    }

    // U.S.S. Enterprise-C: "enters or dies".
    supported("U.S.S. Enterprise-C, Time-Tossed");
    let mut t = game();
    for name in ["Shock", "Opt", "Plains"] {
        t.hand(P0, name);
    }
    t.answer_yes(P0, true);
    let ship = t.enter(P0, "U.S.S. Enterprise-C, Time-Tossed");
    t.resolve_all();
    assert_eq!(t.g.player(P0).graveyard.len(), 3);
    assert_eq!(t.hand_size(P0), 3);
    put_counters(&mut t, ship, "charge", 3);
    t.answer_yes(P0, true);
    destroy(&mut t, ship);
    t.resolve_all();
    assert_eq!(t.g.player(P0).graveyard.len(), 7);
    assert_eq!(t.hand_size(P0), 3);
}

#[test]
fn an_intervening_if_counts_what_entered_this_turn() {
    cr!("603.4", "603.2b");
    // Spider-UK: "At the beginning of your end step, if two or more creatures entered the
    // battlefield under your control this turn, you draw a card and gain 2 life."
    supported("Spider-UK");
    supported("Pests of Honor");
    for n in 0..=2 {
        let mut t = game();
        t.battlefield(P0, "Spider-UK");
        for _ in 0..n {
            t.enter(P0, "Grizzly Bears");
        }
        t.advance_to(P0, Step::End);
        t.settle();
        assert_eq!(t.stack_len(), usize::from(n >= 2), "{n} creatures");
        t.resolve_all();
        assert_eq!(t.life(P0), if n >= 2 { 22 } else { 20 });
        // Celebration: nonland permanents.
        let mut t = game();
        let pests = t.battlefield(P0, "Pests of Honor");
        t.enter(P0, "Forest");
        for _ in 0..n {
            t.enter(P0, "Sol Ring");
        }
        t.advance_to(P0, Step::BeginningOfCombat);
        t.settle();
        assert_eq!(t.stack_len(), usize::from(n >= 2), "{n} artifacts");
        t.resolve_all();
        assert_eq!(t.counters(pests, "+1/+1"), u32::from(n >= 2));
    }
}

#[test]
fn a_printed_type_line_with_three_creature_types_has_all_three() {
    cr!("205.3b", "205.3m");
    supported("Donatello, Way with Machines");
    let mut t = game();
    let don = t.battlefield(P0, "Donatello, Way with Machines");
    for ty in ["Mutant", "Ninja", "Turtle"] {
        assert!(t.obj_now(don).chars.has_subtype(ty), "{ty}");
    }
    assert_eq!(with_subtype(&t, P0, "Turtle"), [don]);
    assert_eq!(creatures(&t, P0), [don]);
}

#[test]
fn hurkyl_puts_the_rest_on_the_bottom_without_shuffling() {
    cr!("701.24a", "401.4");
    supported("Hurkyl, Master Wizard");
    let mut t = game();
    t.battlefield(P0, "Hurkyl, Master Wizard");
    cast_new(&mut t, P0, "Shock", &[pl(P1)]);
    t.resolve_all();
    let ids = on_top(
        &mut t,
        P0,
        &[
            "Opt",
            "Forest",
            "Plains",
            "Island",
            "Swamp",
            "Hill Giant",
            "Craw Wurm",
        ],
    );
    t.answer_choose(P0, &[obj(ids[0])]);
    t.advance_to(P0, Step::End);
    t.resolve_all();
    assert_eq!(t.zone(ids[0]), Zone::Hand(P0));
    assert!(shufflers(&t).is_empty());
    let library = t.g.player(P0).library.clone();
    let n = library.len();
    assert_eq!((library[n - 1], library[n - 2]), (ids[5], ids[6]));
    assert!(ids[1..5]
        .iter()
        .all(|c| library[..4].contains(&t.g.current(*c))));
}

#[test]
fn a_stun_counter_is_removed_instead_of_untapping() {
    cr!("122.1d", "502.3");
    supported("Jessica Jones, Private Eye");
    let mut t = game();
    let jones = t.battlefield(P0, "Jessica Jones, Private Eye");
    activate_containing(&mut t, P0, jones, "stun").unwrap();
    t.resolve_all();
    assert_eq!((tapped(&t, jones), t.counters(jones, "stun")), (true, 1));
    t.advance_to(P0, Step::End);
    t.advance_to(P1, Step::PrecombatMain);
    t.advance_to(P0, Step::Upkeep);
    assert_eq!((tapped(&t, jones), t.counters(jones, "stun")), (true, 0));
    t.advance_to(P1, Step::PrecombatMain);
    t.advance_to(P0, Step::Upkeep);
    assert!(!tapped(&t, jones));
}
