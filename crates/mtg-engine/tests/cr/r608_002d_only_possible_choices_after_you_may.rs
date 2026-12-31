//! CR 608.2d: a player can't choose an option that's impossible, so what a "you may" has them
//! choose first is only what the rest of the instruction can be done with; and what a player
//! has no choice about isn't asked ("discards all").

use mtg_engine::decision::{Answer, Decision};
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::*;

fn obj(id: ObjectId) -> Entity {
    Entity::Object(id)
}

/// The objects or players offered in the choices of them asked of P0 from the `from`th on.
fn chosen_from(t: &TestGame, from: usize) -> Vec<Vec<Entity>> {
    t.offered_since(from)
        .iter()
        .filter_map(|(p, d)| match d {
            Decision::ChooseEntities { candidates, .. } if *p == P0 => Some(candidates.clone()),
            _ => None,
        })
        .collect()
}

#[test]
fn gilgamesh_offers_only_equipment_some_samurai_can_have_attached() {
    // "When you put one or more Equipment onto the battlefield this way, you may attach one
    // of them to a Samurai you control." Konda's Banner "can be attached only to a legendary
    // creature", and Devoted Retainer isn't one.
    cr!("608.2d", "701.3a", "301.5b");
    ruling!(
        "Gilgamesh, Master-at-Arms",
        "You can't use the reflexive triggered ability to try to attach an Equipment to a creature if that Equipment can't legally be attached to that creature."
    );
    for gilgamesh_stays in [true, false] {
        for sword in [true, false] {
            let mut t = TestGame::new(2);
            t.set_step(P0, Step::PrecombatMain);
            let retainer = t.battlefield(P0, "Devoted Retainer");
            for _ in 0..4 {
                t.library_top(P0, "Island");
            }
            let other = if sword { "Short Sword" } else { "Island" };
            let sword_card = t.library_top(P0, other);
            let banner = t.library_top(P0, "Konda's Banner");
            let mut taken = vec![obj(banner)];
            if sword {
                taken.push(obj(sword_card));
            }
            t.answer_choose_moved(P0, &taken);
            let gil = t.enter(P0, "Gilgamesh, Master-at-Arms");
            t.settle();
            t.resolve();
            assert_eq!(t.stack_len(), 1, "the reflexive ability");
            if !gilgamesh_stays {
                t.g.destroy(gil, None);
                t.settle();
            }
            let banner = t.named_on_battlefield("Konda's Banner")[0];
            let from = t.asked().len();
            t.answer_yes(P0, true);
            if gilgamesh_stays && sword {
                t.answer_choose(P0, &[obj(banner)]);
            }
            t.resolve();
            let may = t.asked()[from..]
                .iter()
                .any(|(p, d)| *p == P0 && matches!(d, Decision::YesNo { .. }));
            // With only the Banner and the Retainer there's nothing to choose to do.
            assert_eq!(may, gilgamesh_stays || sword);
            let choices = chosen_from(&t, from);
            if gilgamesh_stays && sword {
                assert_eq!(choices[0].len(), 2, "either Equipment: {choices:?}");
                assert_eq!(t.obj_now(banner).attached_to, Some(obj(gil)));
            } else if gilgamesh_stays {
                assert_eq!(t.obj_now(banner).attached_to, Some(obj(gil)));
            } else {
                assert!(choices.iter().flatten().all(|c| *c != obj(banner)));
                assert_eq!(t.obj_now(banner).attached_to, None);
                if sword {
                    let sword = t.named_on_battlefield("Short Sword")[0];
                    assert_eq!(t.obj_now(sword).attached_to, Some(obj(retainer)));
                }
            }
        }
    }
}

#[test]
fn lynde_offers_only_opponents_a_curse_can_be_attached_to() {
    // "At the beginning of your upkeep, you may attach a Curse attached to you to one of your
    // opponents. If you do, draw two cards." P1 has protection from the Curse's name (Runed
    // Halo).
    cr!("608.2d", "701.3a", "702.11c", "702.16c");
    ruling!(
        "Lynde, Cheerful Tormentor",
        "Lynde's last ability doesn't target, so you can use it to attach a Curse to a player who has hexproof."
    );
    for (halos, opponents) in [
        (vec![P1], vec![P2]),
        (vec![], vec![P1, P2]),
        (vec![P1, P2], vec![]),
    ] {
        let mut t = TestGame::new(3);
        t.set_step(P2, Step::Cleanup);
        for p in &halos {
            t.answer(
                *p,
                DecisionKind::Any,
                Answer::Text("Curse of Exhaustion".into()),
            );
            t.enter(*p, "Runed Halo");
        }
        t.battlefield(P0, "Lynde, Cheerful Tormentor");
        // (P2 has hexproof: nothing is targeted.)
        t.battlefield(P2, "Leyline of Sanctity");
        let curse = t.battlefield(P1, "Curse of Exhaustion");
        assert!(t.g.attach(curse, Entity::Player(P0)));
        let from = t.asked().len();
        t.answer_yes(P0, true);
        if opponents.len() > 1 {
            t.answer_choose(P0, &[Entity::Player(P2)]);
        }
        let hand = t.hand_size(P0);
        t.advance_to(P0, Step::Upkeep);
        t.resolve_all();
        let mut choices = chosen_from(&t, from);
        choices.retain(|c| c.iter().any(|e| matches!(e, Entity::Player(_))));
        let players: Vec<Entity> = opponents.iter().map(|p| Entity::Player(*p)).collect();
        let offered: Vec<Vec<Entity>> = if players.is_empty() {
            vec![]
        } else {
            vec![players]
        };
        assert_eq!(choices, offered);
        let on = if opponents.is_empty() { P0 } else { P2 };
        assert_eq!(t.obj_now(curse).attached_to, Some(Entity::Player(on)));
        let drawn = if opponents.is_empty() { 0 } else { 2 };
        assert_eq!(t.hand_size(P0), hand + drawn);
    }
}

#[test]
fn a_player_who_discards_all_of_some_cards_isnt_asked_which() {
    cr!("701.9a", "608.2c", "608.2d");
    interp!("questions-only-for-a-choice");
    // Amnesia: "Target player reveals their hand and discards all nonland cards."
    // Trapfinder's Trick: "Target player reveals their hand and discards all Trap cards."
    for (name, land, n, discarded) in [
        ("Amnesia", "Island", 6, 3),
        ("Trapfinder's Trick", "Island", 2, 2),
    ] {
        assert!(card(name).is_fully_supported());
        let mut t = TestGame::new(2);
        t.set_step(P0, Step::PrecombatMain);
        t.lands(P0, land, n);
        for c in ["Forest", "Ricochet Trap", "Ricochet Trap", "Grizzly Bears"] {
            t.hand(P1, c);
        }
        let c = t.hand(P0, name);
        t.cast(P0, c).target(P1).go();
        t.resolve();
        assert_eq!(t.graveyard_size(P1), discarded, "{name}");
        // (The order cards go to the graveyard in is another choice, CR 404.3.)
        let which = |d: &Decision| matches!(d, Decision::ChooseEntities { .. });
        let asked = t.asked().iter().any(|(_, d)| which(d));
        assert!(!asked, "{name}: {:?}", t.asked());
    }
}

#[test]
fn how_many_times_a_cost_is_paid_is_one_choice_of_what_can_be_paid() {
    // "When this creature enters, you may pay {1}{G} any number of times. When you pay this
    // cost one or more times, put that many +1/+1 counters on this creature, then up to that
    // many target lands you control become 3/3 Wolf creatures with haste that are still lands."
    cr!("608.2d", "118.3", "603.12");
    for (forests, times) in [(5, 2), (5, 1), (5, 0), (1, 0)] {
        let mut t = TestGame::new(2);
        let lands = t.lands(P0, "Forest", forests);
        t.answer(P0, DecisionKind::Number, Answer::Number(times));
        let a = t.enter(P0, "Primal Adversary");
        t.settle();
        t.resolve();
        let asked: Vec<Decision> = t.asked().into_iter().map(|(_, d)| d).collect();
        let numbers: Vec<(i64, i64)> = asked
            .iter()
            .filter_map(|d| match d {
                Decision::ChooseNumber { min, max, .. } => Some((*min, *max)),
                _ => None,
            })
            .collect();
        let expected = if forests == 5 { vec![(0, 2)] } else { vec![] };
        assert_eq!(numbers, expected);
        assert!(!asked.iter().any(|d| matches!(d, Decision::YesNo { .. })));
        let tapped = lands.iter().filter(|l| t.obj_now(**l).tapped).count();
        assert_eq!(tapped as i64, 2 * times);
        t.settle();
        assert_eq!(t.stack_len(), usize::from(times > 0));
        t.resolve_all();
        assert_eq!(i64::from(t.counters(a, "+1/+1")), times);
    }
}

#[test]
fn whiskervale_forerunner_asks_to_put_a_card_onto_the_battlefield_only_if_one_was_revealed() {
    // "You may reveal a creature card with mana value 3 or less from among them. You may put it
    // onto the battlefield if it's your turn. If you don't put it onto the battlefield, put it
    // into your hand."
    cr!("608.2d");
    for (bears_there, reveal) in [(true, true), (true, false), (false, false)] {
        let mut t = TestGame::new(2);
        t.set_step(P0, Step::PrecombatMain);
        let mouse = t.battlefield(P0, "Whiskervale Forerunner");
        let top = if bears_there {
            "Grizzly Bears"
        } else {
            "Shock"
        };
        for _ in 0..5 {
            t.library_top(P0, "Island");
        }
        let card = t.library_top(P0, top);
        t.lands(P0, "Forest", 1);
        let growth = t.hand(P0, "Giant Growth");
        t.cast(P0, growth).target(mouse).go();
        t.settle();
        assert_eq!(t.stack_len(), 2, "the valiant ability");
        let chosen = if reveal { vec![obj(card)] } else { vec![] };
        t.answer_choose(P0, &chosen);
        let from = t.asked().len();
        t.resolve();
        let asked = t.asked();
        let questions = asked[from..]
            .iter()
            .filter(|(_, d)| matches!(d, Decision::YesNo { .. }))
            .count();
        assert_eq!(questions, reveal as usize, "{:?}", &asked[from..]);
        assert_eq!(t.on_battlefield(card), reveal, "put there by default");
    }
}
