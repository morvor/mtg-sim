//! Situations Forge got wrong, or that a comparison of engines suspected (docs/other-engines/
//! index.tsv, source gorge-compliance).

use crate::other_engines_xmage_2::stacked_at;
use crate::r_p081_common::{casts_targeting, colors, tapped};
use crate::r_p108_common::{obj, put_counters};
use crate::r_p144_common::on_top;
use crate::r_s01_common::{attack_with, supported, tokens, with_subtype};
use crate::r_s02_common::destroy;
use crate::r_s04_common::graveyard_names;
use crate::r_s06_common::{activate_containing, attach_new, has_kw};
use crate::r_s25_common::{cast_new, name_now};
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

/// The subtypes of the permanent now, in alphabetical order.
fn subtypes(t: &TestGame, id: ObjectId) -> Vec<String> {
    let chars = &t.obj_now(id).chars;
    let mut v: Vec<String> = chars.subtypes.iter().map(|s| s.to_string()).collect();
    v.sort();
    v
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
    cr!("603.2", "603.4");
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
    cr!("701.24a", "401.2");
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
fn zimones_token_is_green_and_blue() {
    cr!("111.3", "105.2b");
    supported("Zimone, All-Questioning");
    // "... create Primo, the Indivisible, a legendary 0/0 green and blue Fractal creature
    // token, then put that many +1/+1 counters on it."
    let mut t = game();
    t.battlefield(P0, "Zimone, All-Questioning");
    t.lands(P0, "Forest", 2);
    t.enter(P0, "Island");
    assert_eq!(stacked_at(&mut t, P0, Step::End), 1);
    t.resolve_all();
    let made = tokens(&t, P0);
    assert_eq!(made.len(), 1);
    assert_eq!(name_now(&t, made[0]), "Primo, the Indivisible");
    let c = colors(&t, made[0]);
    assert_eq!(c.len(), 2, "{c:?}");
    assert!(c.contains(&Color::Green) && c.contains(&Color::Blue));
    assert_eq!(t.pt(made[0]), (3, 3));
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
    cr!("704.3", "704.5a", "704.5g", "614.1a", "104.2a");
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
    // Nor is the rest of the check left out if the game ends in it: here P1, the only
    // opponent, controls the creature.
    let mut t = game();
    t.battlefield(P0, "The Darkness Crystal");
    t.g.players[1].life = 3;
    let giant = t.battlefield(P1, "Hill Giant");
    t.lands(P0, "Mountain", 4);
    let quake = t.hand(P0, "Earthquake");
    t.cast(P0, quake).x(3).go();
    t.resolve_all();
    assert_eq!(t.g.result, Some(game::GameResult::Win(vec![P0])));
    assert_eq!(t.zone(giant), Zone::Exile);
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
    assert!(t.in_exile("Shock"));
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
    cr!("701.24a", "401.2");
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
    let before = [P0, P1].map(|p| t.g.player(p).library.clone());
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
    // Both libraries are in their old order, P0's without its top six cards.
    assert_eq!(library[..], before[0][..before[0].len() - 6]);
    assert_eq!(t.g.player(P1).library, before[1]);
    // "Shuffle this artifact and your graveyard into their owner's library": only that one.
    supported("Elixir of Immortality");
    let mut t = game();
    let elixir = t.battlefield(P0, "Elixir of Immortality");
    let shock = t.graveyard(P0, "Shock");
    t.lands(P0, "Wastes", 2);
    let theirs = t.g.player(P1).library.clone();
    activate_containing(&mut t, P0, elixir, "gain 5 life").unwrap();
    t.resolve_all();
    assert!([elixir, shock]
        .iter()
        .all(|c| t.zone(*c) == Zone::Library(P0)));
    assert_eq!(shufflers(&t), [P0]);
    assert_eq!(t.g.player(P1).library, theirs);
}

#[test]
fn permanents_dying_in_one_check_are_arranged_by_their_owner() {
    cr!("704.3", "404.3");
    supported("Volcanic Salvo");
    // A creature with lethal damage and a planeswalker with loyalty 0 go to the graveyard at
    // the same time: their owner puts either one on top.
    let names = ["Hill Giant", "Chandra, Acolyte of Flame"];
    for order in [[0, 1], [1, 0]] {
        let mut t = game();
        let [giant, chandra] = names.map(|n| t.battlefield(P1, n));
        let from = t.asked().len();
        t.answer_targets(P0, &[obj(giant), obj(chandra)]);
        cast_new(&mut t, P0, "Volcanic Salvo", &[]);
        t.answer(P1, DecisionKind::Order, Answer::Indices(order.to_vec()));
        t.resolve_all();
        let asked: Vec<_> = t.asked()[from..]
            .iter()
            .filter_map(|(p, d)| match d {
                Decision::Order { items, .. } => Some((*p, items.clone())),
                _ => None,
            })
            .collect();
        assert_eq!(asked.len(), 1);
        let (player, items) = &asked[0];
        assert_eq!((*player, items.len()), (P1, 2));
        let yard = graveyard_names(&t, P1);
        assert_eq!(yard.len(), 2);
        for (i, name) in order.into_iter().zip(&yard) {
            assert!(items[i].starts_with(name.as_str()), "{items:?}: {yard:?}");
        }
    }
}

#[test]
fn an_entering_aura_that_takes_the_ability_away_doesnt_trigger_it() {
    cr!("603.6a", "603.10", "611.3b", "613.1f");
    // Unable to Scream: "Enchanted creature loses all abilities ...". Right after it entered
    // the battlefield attached, when abilities are checked, the creature has no eerie ability
    // any more.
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
    // "As long as this Spacecraft isn't a creature, it has hexproof."
    let mut t = game();
    let ship = t.battlefield(P0, "Romulan Bird-of-Prey");
    assert!(has_kw(&t, ship, KeywordKind::Hexproof));
    assert!(!casts_targeting(&mut t, P1, "Shatter", obj(ship)));
    assert!(casts_targeting(&mut t, P0, "Shatter", obj(ship)));
    put_counters(&mut t, ship, "charge", 8);
    assert!(t.obj_now(ship).is(CardType::Creature));
    assert!(!has_kw(&t, ship, KeywordKind::Hexproof));
    assert!(casts_targeting(&mut t, P1, "Shatter", obj(ship)));
    // As a creature it doesn't get charge counters either.
    cast_new(&mut t, P0, "Opt", &[]);
    t.resolve_all();
    assert_eq!(t.counters(ship, "charge"), 8);
}

#[test]
fn enters_abilities_of_new_cards_do_all_they_say() {
    cr!("603.6a", "608.2c", "603.7a", "603.12");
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

    // Seven of Nine, Tertiary Adjunct: "When you discard a nonland card this way, ...".
    supported("Seven of Nine, Tertiary Adjunct");
    for (card, charge) in [("Shock", 2), ("Plains", 0)] {
        let mut t = game();
        let seven = t.battlefield(P0, "Seven of Nine, Tertiary Adjunct");
        let stone = t.battlefield(P0, "Mind Stone");
        let discarded = t.hand(P0, card);
        t.answer_choose(P0, &[obj(discarded)]);
        t.answer_targets(P0, &[obj(stone)]);
        t.activate(P0, seven, 0, &[]).unwrap();
        t.resolve();
        assert_eq!(t.stack_len(), usize::from(charge > 0), "{card}");
        t.resolve_all();
        assert!(t.in_graveyard(P0, card));
        assert_eq!(t.counters(stone, "charge"), charge, "{card}");
    }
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
fn only_an_effect_that_sets_the_creature_types_leaves_a_mutant_ninja_turtle_just_a_turtle() {
    cr!("205.3b", "205.3m", "205.1a");
    supported("Donatello, Way with Machines");
    let mut t = game();
    let don = t.battlefield(P0, "Donatello, Way with Machines");
    assert_eq!(subtypes(&t, don), ["Mutant", "Ninja", "Turtle"]);
    assert_eq!(with_subtype(&t, P0, "Ninja"), [don]);
    // Retro-Mutation: "Enchanted creature is a Turtle with base power and toughness 0/1. ...
    // (It also loses all other creature types.)"
    supported("Retro-Mutation");
    cast_new(&mut t, P1, "Retro-Mutation", &[obj(don)]);
    t.resolve_all();
    assert_eq!(subtypes(&t, don), ["Turtle"]);
    assert!(t.obj_now(don).is(CardType::Creature));
    assert_eq!(t.pt(don), (0, 1));
}

#[test]
fn a_creature_made_a_citizen_has_no_other_creature_type() {
    cr!("205.1a", "613.1d");
    // Honest Work and Witness Protection: "Enchanted creature loses all abilities and is a
    // ... Citizen ... (It loses all other ... creature types ...)".
    for aura in ["Honest Work", "Witness Protection"] {
        supported(aura);
        for (name, printed) in [
            ("Grizzly Bears", vec!["Bear"]),
            ("Elite Vanguard", vec!["Human", "Soldier"]),
            ("Mysterio's Phantasm", vec!["Illusion", "Villain"]),
        ] {
            let mut t = game();
            let it = t.battlefield(P1, name);
            assert_eq!(subtypes(&t, it), printed);
            cast_new(&mut t, P0, aura, &[obj(it)]);
            t.resolve_all();
            assert!(t.obj_now(it).is(CardType::Creature));
            assert_eq!(subtypes(&t, it), ["Citizen"], "{aura}, {name}");
        }
    }
}

#[test]
fn only_the_tapped_creature_gets_the_stun_counter() {
    cr!("608.2c", "115.1");
    // Homesickness: "Target player draws two cards. Tap up to two target creatures. Put a
    // stun counter on each of them." Mind Spiral and Sygg's Command: "tap target creature ...
    // put a stun counter on it". The player is a target too, but no stun counter is for them.
    for (name, cards) in [
        ("Homesickness", 2),
        ("Mind Spiral", 3),
        ("Sygg's Command", 1),
    ] {
        supported(name);
        let mut t = game();
        let giant = t.battlefield(P1, "Hill Giant");
        let hand = t.hand_size(P1);
        match name {
            "Sygg's Command" => {
                crate::r_s25_common::lands_for_cost(&mut t, P0, name);
                let card = t.hand(P0, name);
                t.cast(P0, card)
                    .modes(&[2, 3])
                    .target(P1)
                    .target(giant)
                    .go();
            }
            _ => {
                // Mind Spiral has the second target only if its gift is promised.
                t.answer(P0, DecisionKind::OptionalCost, Answer::Bool(true));
                cast_new(&mut t, P0, name, &[pl(P1), obj(giant)]);
            }
        }
        t.resolve_all();
        assert_eq!(t.hand_size(P1), hand + cards, "{name}");
        assert!(tapped(&t, giant), "{name}");
        assert_eq!(t.counters(giant, "stun"), 1, "{name}");
        for p in [P0, P1] {
            assert!(t.g.player(p).counters.is_empty(), "{name}, {p:?}");
        }
    }
}

#[test]
fn a_solved_case_triggers_once_each_combat_and_isnt_solved_again() {
    cr!("720.3a", "720.3c", "702.169c", "603.2b", "603.6a");
    supported("Case of the Shattered Pact");
    // "To solve — There are five colors among permanents you control. Solved — At the
    // beginning of combat on your turn, target creature you control gains flying, double
    // strike, and vigilance until end of turn."
    let mut t = game();
    let case = t.enter(P0, "Case of the Shattered Pact");
    t.settle();
    assert_eq!(t.stack_len(), 1, "it entered");
    t.resolve_all();
    let [knight, ..] = [
        "White Knight",
        "Fugitive Wizard",
        "Scathe Zombies",
        "Hill Giant",
    ]
    .map(|n| t.battlefield(P0, n));
    assert_eq!(stacked_at(&mut t, P0, Step::BeginningOfCombat), 0);
    assert_eq!(stacked_at(&mut t, P0, Step::End), 0, "four colors");
    t.battlefield(P0, "Grizzly Bears");
    assert_eq!(stacked_at(&mut t, P1, Step::End), 0, "not your end step");
    assert_eq!(stacked_at(&mut t, P0, Step::BeginningOfCombat), 0);
    assert_eq!(stacked_at(&mut t, P0, Step::End), 1, "five colors");
    t.resolve_all();
    assert!(cases::is_solved(&t.g, case));
    assert_eq!(stacked_at(&mut t, P1, Step::BeginningOfCombat), 0);
    t.answer_targets(P0, &[obj(knight)]);
    assert_eq!(stacked_at(&mut t, P0, Step::BeginningOfCombat), 1);
    t.resolve_all();
    assert!(has_kw(&t, knight, KeywordKind::DoubleStrike));
    assert_eq!(stacked_at(&mut t, P0, Step::End), 0, "already solved");
}

#[test]
fn an_ability_can_be_the_crime_that_triggers_its_own_source() {
    cr!("700.13", "603.2");
    ruling!(
        "Blood Hustler",
        "As soon as you’re finished casting the spell, activating the ability, or putting the triggered ability on the stack, you’ve committed a crime."
    );
    supported("Blood Hustler");
    // "Whenever you commit a crime, put a +1/+1 counter on this creature. This ability
    // triggers only once each turn. {3}{B}: Target opponent loses 1 life and you gain 1 life."
    let mut t = game();
    let hustler = t.battlefield(P0, "Blood Hustler");
    t.lands(P0, "Swamp", 12);
    let crime = |t: &mut TestGame| {
        t.activate(P0, hustler, 0, &[pl(P1)]).unwrap();
        t.settle();
        t.stack_len()
    };
    assert_eq!(crime(&mut t), 2, "the ability, and the trigger above it");
    t.resolve();
    assert_eq!(t.counters(hustler, "+1/+1"), 1);
    assert_eq!(t.life(P1), 20);
    t.resolve_all();
    assert_eq!(t.life(P1), 19);
    assert_eq!(crime(&mut t), 1, "once each turn");
    t.resolve_all();
    t.advance_to(P1, Step::PrecombatMain);
    assert_eq!(crime(&mut t), 2, "another turn");
    t.resolve_all();
    assert_eq!(t.counters(hustler, "+1/+1"), 2);
}

#[test]
fn hurkyl_puts_the_rest_on_the_bottom_without_shuffling() {
    cr!("701.24a", "401.2");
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
