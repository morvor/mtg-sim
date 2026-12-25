//! Situations Magic Online's patch notes name as fixed (docs/other-engines/index.tsv, source
//! `mtgo`) that older tests came close to without asserting them.

use crate::other_engines_xmage_2::stacked_at;
use crate::r_p081_common::tapped;
use crate::r_p119_common::counter_spell;
use crate::r_p163_common::reveals;
use crate::r_s01_common::{attack_with, creatures, supported, tapped_lands, tokens, watch};
use crate::r_s02_common::{create_token, destroy};
use crate::r_s03_common::choice_candidates;
use crate::r_s25_common::cast_new;
use mtg_engine::decision::{Answer, Decision};
use mtg_engine::events::Event;
use mtg_engine::keywords::KeywordKind;
use mtg_engine::object::Zone;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::types::*;
use mtg_engine::*;

fn pl(p: PlayerId) -> Entity {
    Entity::Player(p)
}

fn obj(o: ObjectId) -> Entity {
    Entity::Object(o)
}

fn game_of(n: usize) -> TestGame {
    let mut t = TestGame::new(n);
    t.set_step(P0, Step::PrecombatMain);
    t
}

fn game() -> TestGame {
    game_of(2)
}

#[test]
fn nylea_takes_the_revealed_creature_card() {
    cr!("608.2c", "701.20a");
    supported("Nylea, Keen-Eyed");
    // "{2}{G}: Reveal the top card of your library. If it's a creature card, put it into your
    // hand. Otherwise, you may put it into your graveyard."
    for (name, creature) in [("Hill Giant", true), ("Shock", false)] {
        let mut t = game();
        let nylea = t.battlefield(P0, "Nylea, Keen-Eyed");
        t.lands(P0, "Forest", 3);
        let top = t.library_top(P0, name);
        t.answer_yes(P0, true);
        t.activate(P0, nylea, 0, &[]).unwrap();
        t.resolve_all();
        let to = if creature {
            Zone::Hand(P0)
        } else {
            Zone::Graveyard(P0)
        };
        assert_eq!(t.zone(top), to, "{name}");
        assert_eq!(reveals(&t, P0), [top], "{name}");
    }
}

#[test]
fn maraths_counters_leave_as_the_costs_are_paid() {
    cr!("602.2b", "601.2b", "601.2c", "601.2h");
    supported("Marath, Will of the Wild");
    let mut t = game();
    let marath = t.battlefield(P0, "Marath, Will of the Wild");
    t.g.add_counters(obj(marath), "+1/+1", 3, None);
    t.lands(P0, "Wastes", 2);
    t.g.recompute();
    let seen = watch(
        &mut t,
        P0,
        |d| {
            matches!(
                d,
                Decision::ChooseTargets { .. } | Decision::ChooseModes { .. }
            )
        },
        |g| {
            let marath = g
                .battlefield
                .iter()
                .find(|o| g.obj(**o).chars.name == "Marath, Will of the Wild");
            g.obj(*marath.unwrap()).counter("+1/+1")
        },
    );
    t.answer(P0, DecisionKind::X, Answer::Number(2));
    t.answer(P0, DecisionKind::Modes, Answer::Indices(vec![1]));
    t.answer_targets(P0, &[pl(P1)]);
    t.activate(P0, marath, 0, &[]).unwrap();
    // Asked for the mode and the target, with every counter still there.
    assert_eq!(*seen.lock().unwrap(), vec![3, 3]);
    assert_eq!(t.counters(marath, "+1/+1"), 1);
    t.resolve_all();
    assert_eq!(t.life(P1), 18);
}

#[test]
fn a_target_that_phased_out_gets_no_counter() {
    cr!("702.26b", "608.2b");
    supported("Marath, Will of the Wild");
    supported("Slip Out the Back");
    for out in [false, true] {
        let mut t = game();
        let marath = t.battlefield(P0, "Marath, Will of the Wild");
        t.g.add_counters(obj(marath), "+1/+1", 3, None);
        let bear = t.battlefield(P0, "Grizzly Bears");
        t.lands(P0, "Wastes", 2);
        t.answer(P0, DecisionKind::X, Answer::Number(2));
        t.answer(P0, DecisionKind::Modes, Answer::Indices(vec![0]));
        t.activate(P0, marath, 0, &[obj(bear)]).unwrap();
        if out {
            // "Put a +1/+1 counter on target creature. It phases out."
            cast_new(&mut t, P0, "Slip Out the Back", &[obj(bear)]);
            t.resolve();
        }
        t.resolve_all();
        assert_eq!(t.obj_now(bear).phased_out, out);
        assert_eq!(t.counters(bear, "+1/+1"), if out { 1 } else { 2 });
    }
}

#[test]
fn every_siegebreakers_tokens_are_sacrificed() {
    cr!("603.7a", "701.21a");
    supported("Mardu Siegebreaker");
    let mut t = game_of(3);
    let mut attackers = vec![];
    for name in ["Hill Giant", "Grizzly Bears"] {
        let exiled = t.battlefield(P0, name);
        t.answer_targets(P0, &[obj(exiled)]);
        attackers.push((t.enter(P0, "Mardu Siegebreaker"), pl(P1)));
        t.resolve_all();
        assert_eq!(t.zone(exiled), Zone::Exile);
    }
    attack_with(&mut t, &attackers);
    t.resolve_all();
    assert_eq!(tokens(&t, P0).len(), 4);
    // One delayed ability of each.
    assert_eq!(stacked_at(&mut t, P0, Step::End), 2);
    let made = tokens(&t, P0);
    t.resolve_all();
    assert!(tokens(&t, P0).is_empty());
    let sacrificed =
        |e: &&Event| matches!(e, Event::Sacrificed { obj, player: P0 } if made.contains(obj));
    assert_eq!(t.g.turn_events.iter().filter(sacrificed).count(), 4);
}

#[test]
fn commanders_plate_gives_no_protection_without_commanders() {
    cr!("903.4f", "301.5f");
    ruling!(
        "Commander's Plate",
        "If you have no commander, Commander's Plate grants no protection abilities."
    );
    supported("Commander's Plate");
    let mut t = game();
    let bear = t.battlefield(P0, "Grizzly Bears");
    let plate = t.battlefield(P0, "Commander's Plate");
    assert!(t.g.attach(plate, obj(bear)));
    t.g.recompute();
    assert_eq!(t.pt(bear), (5, 5));
    for name in [
        "Shock",
        "Swords to Plowshares",
        "Doom Blade",
        "Unsummon",
        "Giant Growth",
    ] {
        let spell = t.hand(P1, name);
        assert!(!t.g.protected_from(bear, spell), "{name}");
    }
}

#[test]
fn ral_transforms_though_the_spell_was_countered() {
    cr!("603.3", "705.3");
    supported("Ral, Monsoon Mage");
    let mut t = game();
    let ral = t.battlefield(P0, "Ral, Monsoon Mage");
    // The first coin its controller flips each turn is won.
    t.battlefield(P0, "Edgar, King of Figaro");
    let shock = cast_new(&mut t, P0, "Shock", &[pl(P1)]);
    t.settle();
    assert_eq!(t.stack_len(), 2);
    counter_spell(&mut t, shock);
    t.settle();
    assert_eq!(t.stack_len(), 1, "Ral's ability");
    t.answer_yes(P0, true);
    t.resolve_all();
    assert_eq!(t.life(P1), 20);
    assert_eq!(t.obj_now(ral).chars.name, "Ral, Leyline Prodigy");
}

#[test]
fn experiment_one_regenerates() {
    cr!("701.19a", "602.2b");
    supported("Experiment One");
    for regenerate in [false, true] {
        let mut t = game();
        let one = t.battlefield(P0, "Experiment One");
        t.g.add_counters(obj(one), "+1/+1", 3, None);
        if regenerate {
            t.activate(P0, one, 0, &[]).unwrap();
            t.resolve_all();
            assert_eq!(t.pt(one), (2, 2));
        }
        destroy(&mut t, one);
        t.settle();
        assert_eq!(t.on_battlefield(one), regenerate);
        assert_eq!(tapped(&t, one), regenerate);
    }
}

#[test]
fn secret_tunnel_hides_tokens_too() {
    cr!("509.1b", "111.6");
    supported("Secret Tunnel");
    // Two tokens, and a token with a card that shares its creature type.
    for (hidden, card) in [(false, false), (true, false), (true, true)] {
        let mut t = game();
        let tunnel = t.battlefield(P0, "Secret Tunnel");
        let a = create_token(&mut t, P0, "Soldier");
        let b = if card {
            t.battlefield(P0, "Elite Vanguard")
        } else {
            create_token(&mut t, P0, "Soldier")
        };
        for c in [a, b] {
            t.g.objects[c.0 as usize].summoning_sick = false;
        }
        t.lands(P0, "Wastes", 4);
        let giant = t.battlefield(P1, "Hill Giant");
        if hidden {
            t.answer_targets(P0, &[obj(a), obj(b)]);
            t.activate(P0, tunnel, 1, &[]).unwrap();
            t.resolve_all();
        }
        attack_with(&mut t, &[(a, pl(P1)), (b, pl(P1))]);
        assert_eq!([a, b].map(|c| t.g.can_block(giant, c)), [!hidden; 2]);
    }
}

#[test]
fn zimone_reduces_a_prepared_spell_with_x() {
    cr!("601.2f", "723.3a", "107.3a");
    supported("Zimone, Infinite Analyst");
    supported("Infirmary Healer // Stream of Life");
    // "{X}{G}: Target player gains X life." for X = 3.
    for (counters, paid) in [(0, 4), (2, 2)] {
        let mut t = game();
        let zimone = t.battlefield(P0, "Zimone, Infinite Analyst");
        t.g.add_counters(obj(zimone), "+1/+1", counters, None);
        t.lands(P0, "Forest", 4);
        let healer = t.enter(P0, "Infirmary Healer // Stream of Life");
        t.resolve_all();
        let copy = t.obj_now(healer).prepared.expect("prepared");
        t.cast(P0, copy).x(3).target(P0).go();
        assert_eq!(tapped_lands(&t, P0), paid);
        t.resolve_all();
        assert_eq!(t.life(P0), 23);
    }
}

#[test]
fn mana_of_other_artifacts_isnt_from_a_treasure() {
    cr!("106.3");
    supported("Rain of Riches");
    supported("Alchemist's Talent");
    for (source, treasure) in [("Mind Stone", false), ("Treasure", true)] {
        let put = |t: &mut TestGame| {
            if treasure {
                create_token(t, P0, "Treasure");
            } else {
                t.battlefield(P0, source);
            }
        };
        let mut t = game();
        t.battlefield(P0, "Rain of Riches");
        t.lands(P0, "Forest", 1);
        put(&mut t);
        let bear = t.hand(P0, "Grizzly Bears");
        let spell = t.cast(P0, bear).go();
        t.g.recompute();
        let cascade = t.obj(spell).chars.has_keyword(KeywordKind::Cascade);
        assert_eq!(cascade, treasure, "{source}");
        // Level 3: "Whenever you cast a spell, if mana from a Treasure was spent to cast it,
        // this Class deals damage equal to that spell's mana value to each opponent."
        let mut t = game();
        let talent = t.battlefield(P0, "Alchemist's Talent");
        t.lands(P0, "Mountain", 7);
        for level in 0..2 {
            t.activate(P0, talent, level, &[]).unwrap();
            t.resolve_all();
        }
        assert_eq!(tapped_lands(&t, P0), 7);
        t.lands(P0, "Forest", 1);
        put(&mut t);
        cast_new_with_what_there_is(&mut t, "Grizzly Bears");
        t.resolve_all();
        assert_eq!(t.life(P1), if treasure { 18 } else { 20 }, "{source}");
    }
}

/// Casts the card with the mana sources there are.
fn cast_new_with_what_there_is(t: &mut TestGame, name: &str) {
    let card = t.hand(P0, name);
    t.cast(P0, card).go();
}

#[test]
fn butcher_orgg_attacks_a_player_without_creatures() {
    cr!("510.1b");
    supported("Butcher Orgg");
    let mut t = game();
    let orgg = t.battlefield(P0, "Butcher Orgg");
    t.answer_yes(P0, true);
    t.attack(&[(orgg, pl(P1))], &[]);
    assert_eq!(t.life(P1), 14);
}

#[test]
fn a_controlled_players_karn_finds_nothing_outside_the_game() {
    cr!("724.4", "724.5");
    ruling!(
        "Mindslaver",
        "Controlling a player doesn't allow you to look at that player's sideboard."
    );
    supported("Karn, the Great Creator");
    for controlled in [false, true] {
        let mut t = game();
        if controlled {
            let slaver = t.battlefield(P0, "Mindslaver");
            t.lands(P0, "Island", 4);
            t.activate(P0, slaver, 0, &[pl(P1)]).unwrap();
            t.resolve_all();
        }
        let karn = t.battlefield(P1, "Karn, the Great Creator");
        let ring = t.custom(P1, (*card("Sol Ring")).clone(), Zone::Outside(P1));
        t.advance_to(P1, Step::PrecombatMain);
        let decider = if controlled { P0 } else { P1 };
        t.answer_yes(decider, true);
        t.answer_choose(decider, &[obj(ring)]);
        t.activate(P1, karn, 1, &[]).unwrap();
        t.resolve_all();
        assert_eq!(t.counters(karn, "loyalty"), 3);
        let at = if controlled {
            Zone::Outside(P1)
        } else {
            Zone::Hand(P1)
        };
        assert_eq!(t.zone(ring), at);
        // Burning Wish: "You may reveal a sorcery card you own from outside the game and ..."
        let spike = t.custom(P1, (*card("Lava Spike")).clone(), Zone::Outside(P1));
        t.clear_answers();
        t.answer_yes(decider, true);
        t.answer_choose(decider, &[obj(spike)]);
        cast_new(&mut t, P1, "Burning Wish", &[]);
        t.resolve_all();
        assert_eq!(t.zone(spike), at);
    }
}

#[test]
fn venom_counts_the_exiled_cards_toughness_not_its_power() {
    cr!("603.12", "208.1");
    supported("Venom, Deadly Devourer");
    let mut t = game();
    let venom = t.battlefield(P0, "Venom, Deadly Devourer");
    let wurm = t.graveyard(P1, "Craw Wurm");
    t.lands(P0, "Swamp", 3);
    t.answer_targets(P0, &[obj(venom)]);
    t.activate(P0, venom, 0, &[obj(wurm)]).unwrap();
    t.resolve_all();
    assert_eq!(t.zone(wurm), Zone::Exile);
    assert_eq!(t.counters(venom, "+1/+1"), 4);
}

#[test]
fn sothera_exiles_the_opponents_creatures_and_returns_one() {
    cr!("607.2a", "608.2c");
    supported("Sothera, the Supervoid");
    let mut t = game_of(3);
    let sothera = t.battlefield(P0, "Sothera, the Supervoid");
    let bear = t.battlefield(P0, "Grizzly Bears");
    let giant = t.battlefield(P1, "Hill Giant");
    let wurm = t.battlefield(P1, "Craw Wurm");
    let elves = t.battlefield(P2, "Llanowar Elves");
    destroy(&mut t, bear);
    t.settle();
    t.answer_choose(P1, &[obj(giant)]);
    t.resolve_all();
    assert_eq!((t.zone(giant), t.zone(elves)), (Zone::Exile, Zone::Exile));
    assert!(t.on_battlefield(wurm));
    // P0 and P2 control no creature.
    assert_eq!(stacked_at(&mut t, P0, Step::End), 1);
    let back = t.g.current(giant);
    // A creature card in exile that Sothera didn't exile can't be chosen.
    let angel = t.exile(P1, "Serra Angel");
    let from = t.asked().len();
    t.answer_choose_moved(P0, &[obj(back)]);
    t.resolve_all();
    let offered = choice_candidates(&t, from, "").concat();
    assert!(offered.contains(&obj(back)) && !offered.contains(&obj(angel)));
    assert!(!t.on_battlefield(sothera));
    assert_eq!(creatures(&t, P0).len(), 1);
    let back = t.named_on_battlefield("Hill Giant")[0];
    assert_eq!(t.obj_now(back).controller, P0);
    assert_eq!((t.pt(back), t.counters(back, "+1/+1")), ((5, 5), 2));
    assert_eq!(t.zone(elves), Zone::Exile);
}
