//! CR 103.2a: the number of cards in a player's starting deck, for the ability of Whtz, the
//! Bibliophile: "{3}, {T}: You draw a card and gain 1 life. This ability costs {3} less to
//! activate if you had 200 or more cards in your starting deck."

use crate::r100_common::*;
use mtg_engine::card::{card, CardDef};
use mtg_engine::decision::{Action, SpecialAction};
use mtg_engine::game::GameConfig;
use mtg_engine::object::Zone;
use mtg_engine::subgame::{self, Subgame};
use mtg_engine::testing::*;
use mtg_engine::turn::{Stage, Step};
use mtg_engine::types::*;
use mtg_engine::*;
use std::sync::Arc;

const WHTZ: &str = "Whtz, the Bibliophile";

fn to_main(t: &mut TestGame, active: PlayerId) {
    let ok = t.g.run_until(2000, |g| {
        g.turn.active == active
            && g.turn.step == Step::PrecombatMain
            && g.turn.stage == Stage::Priority
    });
    assert!(ok, "did not reach {active}'s main phase");
}

/// A game started with decks of `sizes` cards (and `sideboard` cards beside P0's), in P0's
/// first main phase.
fn started(config: GameConfig, sizes: &[usize], sideboard: usize) -> TestGame {
    let config = GameConfig {
        starting_player: Some(P0),
        skip_mulligans: true,
        ..config
    };
    let decks = sizes.iter().map(|n| fillers(*n)).collect();
    let mut t = pregame(config, decks);
    t.g.add_to_sideboard(P0, fillers(sideboard));
    t.g.start();
    to_main(&mut t, P0);
    t
}

/// How much mana `p` has to pay for the ability of `whtz`: the fewest Wastes with which they
/// can activate it. It's untapped again afterwards, and the ability has resolved.
fn cost(t: &mut TestGame, p: PlayerId, whtz: ObjectId) -> usize {
    for n in 0..10 {
        let (cards, life) = (t.hand_size(p), t.life(p));
        if t.activate(p, whtz, 0, &[]).is_ok() {
            assert!(t.obj_now(whtz).tapped);
            t.resolve_all();
            assert_eq!((t.hand_size(p), t.life(p)), (cards + 1, life + 1));
            let mine: Vec<ObjectId> = t.g.battlefield.clone();
            for id in mine {
                t.g.objects[id.0 as usize].tapped = false;
                if t.obj(id).chars.name == "Wastes" {
                    t.g.move_object(id, Zone::Exile, events::MoveCause::Other, None);
                }
            }
            t.g.recompute();
            return n;
        }
        t.lands(p, "Wastes", 1);
    }
    panic!("can't activate it");
}

#[test]
fn two_hundred_cards_in_the_starting_deck() {
    cr!("103.2a", "118.7", "601.2f");
    for (deck, sideboard, mana) in [(200, 0, 0), (201, 0, 0), (199, 0, 3), (199, 15, 3)] {
        let mut t = started(GameConfig::default(), &[deck, 60], sideboard);
        let whtz = t.battlefield(P0, WHTZ);
        assert_eq!(cost(&mut t, P0, whtz), mana, "{deck} + {sideboard} cards");
        // What costs more is added first: {5} less {3}.
        t.battlefield(P1, "Suppression Field");
        let more = if deck >= 200 { 2 } else { 5 };
        assert_eq!(cost(&mut t, P0, whtz), more);
    }
}

#[test]
fn a_commander_is_a_card_of_the_starting_deck() {
    cr!("103.2a", "103.2c");
    for (others, mana) in [(199, 0), (198, 3)] {
        let mut deck = fillers(others);
        deck.push(card(WHTZ));
        let config = GameConfig {
            starting_player: Some(P0),
            skip_mulligans: true,
            ..GameConfig::commander_game()
        };
        let mut t = pregame(config, vec![deck, fillers(100)]);
        assert!(t.g.designate_commander(P0, WHTZ));
        t.g.start();
        to_main(&mut t, P0);
        let whtz = t.g.command[0];
        t.lands(P0, "Tundra", 3);
        t.cast(P0, whtz).go();
        t.resolve_all();
        let whtz = t.named_on_battlefield(WHTZ)[0];
        t.g.objects[whtz.0 as usize].summoning_sick = false;
        for land in t.named_on_battlefield("Tundra") {
            assert!(t.obj(land).tapped);
        }
        assert_eq!(cost(&mut t, P0, whtz), mana, "{others} other cards");
    }
}

#[test]
fn a_companion_and_the_size_of_the_deck() {
    // Yorion, Sky Nomad: "Companion — Your starting deck contains at least twenty cards more
    // than the minimum deck size", which is still 100 in Commander, though Whtz's deck has no
    // maximum. The companion isn't a card of the starting deck, not even once it's in the game.
    cr!("702.139a", "702.139b", "903.5a", "903.5e", "103.2a");
    for (size, companion) in [(119, false), (120, true), (199, true)] {
        let mut deck = fillers(size - 1);
        deck.push(card(WHTZ));
        let config = GameConfig {
            starting_player: Some(P0),
            skip_mulligans: true,
            ..GameConfig::commander_game()
        };
        let mut t = pregame(config, vec![deck, fillers(100)]);
        assert!(t.g.designate_commander(P0, WHTZ));
        let yorion = t.g.add_to_sideboard(P0, vec![card("Yorion, Sky Nomad")])[0];
        t.answer_choose(P0, &[Entity::Object(yorion)]);
        t.g.start();
        assert_eq!(
            t.g.companion_of(P0),
            companion.then_some(yorion),
            "{size} cards"
        );
        if size == 199 {
            to_main(&mut t, P0);
            t.lands(P0, "Plains", 3);
            t.g.turn.priority = Some(P0);
            let to_hand = SpecialAction::CompanionToHand { card: yorion };
            t.g.perform_action(P0, Action::Special(to_hand)).unwrap();
            assert!(t.in_hand(P0, "Yorion, Sky Nomad"));
            let whtz = t.battlefield(P0, WHTZ);
            assert_eq!(cost(&mut t, P0, whtz), 3);
        }
    }
}

#[test]
fn it_is_the_starting_deck_of_the_player_who_activates_the_ability() {
    // "You" is the ability's controller (CR 109.5), not the card's owner.
    cr!("109.5");
    for (sizes, mana) in [([200, 60], 3), ([60, 200], 0)] {
        let mut t = started(GameConfig::default(), &sizes, 0);
        // P0's Whtz, of which P1 gains control.
        let whtz = t.battlefield(P0, WHTZ);
        t.set_step(P1, Step::PrecombatMain);
        t.lands(P1, "Mountain", 3);
        let treason = t.hand(P1, "Act of Treason");
        t.cast(P1, treason).target(whtz).go();
        t.resolve_all();
        assert_eq!(t.obj_now(whtz).controller, P1);
        assert_eq!(cost(&mut t, P1, whtz), mana, "{sizes:?}");
    }
}

#[test]
fn the_number_does_not_change_during_the_game() {
    cr!("103.2a");
    // The deck had 200 cards: it doesn't matter where they go.
    let mut t = started(GameConfig::default(), &[200, 60], 0);
    let whtz = t.battlefield(P0, WHTZ);
    for id in t.g.players[0].library.clone().into_iter().skip(5) {
        t.g.move_object(id, Zone::Exile, events::MoveCause::Other, None);
    }
    assert_eq!(t.library_size(P0), 5);
    assert_eq!(cost(&mut t, P0, whtz), 0);
    // It had 199, and one card more is brought into the game.
    let mut t = started(GameConfig::default(), &[199, 60], 1);
    let whtz = t.battlefield(P0, WHTZ);
    let side = t.g.players[0].sideboard[0];
    t.g.move_object(side, Zone::Library(P0), events::MoveCause::Other, None);
    assert_eq!(cost(&mut t, P0, whtz), 3);
}

/// Restarts the game with Karn Liberated, controlled by P0.
fn restart(t: &mut TestGame) {
    let karn = t.battlefield(P0, "Karn Liberated");
    t.g.objects[karn.0 as usize]
        .counters
        .insert("loyalty".into(), 14);
    t.activate(P0, karn, 2, &[]).unwrap();
    t.g.resolve_top();
}

#[test]
fn a_restarted_game_has_starting_decks_of_its_own() {
    // Every card involved in the old game is in its owner's new deck (CR 728.2): with Karn and
    // Whtz, 198 cards become 200.
    cr!("728.1", "728.2", "103.2a");
    for (deck, before, after) in [(198, 3, 0), (197, 3, 3)] {
        let mut t = started(GameConfig::default(), &[deck, 60], 0);
        let whtz = t.battlefield(P0, WHTZ);
        assert_eq!(cost(&mut t, P0, whtz), before);
        // (The Wastes of `cost` cease to exist.)
        for o in t.g.objects.iter_mut() {
            if o.base.name == "Wastes" {
                o.zone = Zone::Nowhere;
            }
        }
        t.g.exile.clear();
        restart(&mut t);
        to_main(&mut t, P0);
        let whtz = t.battlefield(P0, WHTZ);
        assert_eq!(cost(&mut t, P0, whtz), after, "{deck} cards");
    }
}

#[test]
fn a_subgame_has_starting_decks_of_its_own() {
    // The deck of a subgame is the library of the main game (CR 730.2).
    cr!("730.2", "730.1b", "103.2a");
    let mut t = started(GameConfig::default(), &[204, 60], 0);
    let main = t.battlefield(P0, WHTZ);
    // Seven cards in hand: 197 in the library. (P0 skipped the first draw.)
    assert_eq!(t.library_size(P0), 197);
    let sub = |t: &mut TestGame| -> usize {
        let Subgame { mut game, outside } = subgame::begin(&mut t.g);
        game.start();
        let mut s = TestGame {
            g: game,
            script: t.script.clone(),
        };
        let first = s.g.turn.active;
        to_main(&mut s, first);
        let whtz = s.battlefield(P0, WHTZ);
        let paid = cost(&mut s, P0, whtz);
        let game = s.g.clone();
        subgame::finish(&mut t.g, Subgame { game, outside });
        paid
    };
    assert_eq!(sub(&mut t), 3);
    // Back in the main game, it's the main game's deck that counts.
    assert_eq!(cost(&mut t, P0, main), 0);
}

#[test]
fn only_the_generic_part_of_the_cost_is_reduced() {
    cr!("118.7a");
    let def: CardDef = crate::r703_common::oracle_card(
        "Test Bibliophile",
        "Creature — Homunculus",
        "{U}",
        Some((1, 1)),
        "{1}{U}{U}, {T}: You draw a card and gain 1 life. This ability costs {3} less to activate if you had 60 or fewer cards in your starting deck.",
    );
    let def = Arc::new(def);
    assert!(def.is_fully_supported(), "{:?}", def.unsupported_text());
    for (size, islands) in [(60, 2), (61, 3)] {
        let mut t = started(GameConfig::default(), &[size, 60], 0);
        let c = t.place_def(P0, def.clone(), Zone::Battlefield);
        t.lands(P0, "Island", islands - 1);
        assert!(t.activate(P0, c, 0, &[]).is_err(), "{size} cards");
        t.lands(P0, "Island", 1);
        t.activate(P0, c, 0, &[]).unwrap();
    }
}
