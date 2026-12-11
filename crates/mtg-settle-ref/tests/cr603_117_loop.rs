//! CR 117.5, 704.3, 603.3b and 101.4: the loop and putting triggered abilities on the stack;
//! CR 603.2, 603.4, 603.6c, 603.8, 603.10: which abilities trigger.
mod common;
use common::*;
use mtg_data::{cr, cr_example};

fn waiting(source: ObjId, controller: PlayerId, label: &str) -> PendingTrigger {
    PendingTrigger {
        source,
        controller,
        label: label.into(),
        ..PendingTrigger::default()
    }
}

#[test]
fn r603_3b_apnap_order_each_player_orders_their_own() {
    cr!("603.3b", "101.4", "117.5");
    let mut s = game(3);
    s.active_player = P2;
    s.pending_triggers = vec![
        waiting(1, P1, "p1-a"),
        waiting(2, P2, "p2-a"),
        waiting(3, P3, "p3-a"),
        waiting(4, P2, "p2-b"),
        waiting(5, P1, "p1-b"),
    ];
    // P2 (active) orders first: p2-b then p2-a. P1 last: default listed order.
    let r = settle_with(&mut s, vec![Answer::Order { order: vec![1, 0] }]);
    assert_eq!(
        stack_labels(&s),
        vec!["p2-b", "p2-a", "p3-a", "p1-a", "p1-b"]
    );
    let asked: Vec<PlayerId> = r.decisions.iter().map(|d| d.decision.player()).collect();
    assert_eq!(
        asked,
        vec![P2, P1],
        "only players with two or more abilities choose"
    );
    assert!(s.pending_triggers.is_empty());
    assert_eq!(r.priority, Some(P2));
}

#[test]
fn r603_3b_abilities_triggering_on_an_ability_triggering_go_on_top() {
    cr!("603.3b", "714.2b", "714.2e");
    let mut s = game(2);
    let mut saga = with_counters(
        permanent(1, "Saga", P1, &[CardType::Enchantment]),
        "lore",
        3,
    );
    saga.subtypes.push("Saga".into());
    for n in 1..=3 {
        saga = trigger(
            saga,
            &format!("chapter {n}"),
            TriggerEvent::Chapter { chapter: n },
        );
    }
    s.objects.push(saga);
    s.objects.push(trigger(
        permanent(2, "Historian's Boon", P1, &[CardType::Enchantment]),
        "boon",
        TriggerEvent::FinalChapterTriggers {
            controller: Rel::You,
        },
    ));
    // An opponent's ability is waiting too.
    s.pending_triggers.push(waiting(9, P2, "opponent's"));
    s.events.push(Event::LoreCountersAdded {
        object: 1,
        before: 2,
        after: 3,
    });
    let r = run(&mut s);
    // Part one: P1's chapter III, then P2's; part two: P1's Historian's Boon on top.
    assert_eq!(stack_labels(&s), vec!["chapter 3", "opponent's", "boon"]);
    let t = triggered(&r);
    assert!(t[1].on_ability_triggering);
    // The Saga stays: its chapter ability hasn't left the stack (704.5s).
    assert_eq!(zone(&s, "Saga"), Zone::Battlefield);
    // Historian's Boon — "Whenever the final chapter ability of a Saga you control
    // triggers": an opponent's Saga doesn't trigger it.
    let mut s = game(2);
    let mut saga = with_counters(
        permanent(1, "Saga", P2, &[CardType::Enchantment]),
        "lore",
        3,
    );
    saga.subtypes.push("Saga".into());
    for n in 1..=3 {
        saga = trigger(
            saga,
            &format!("chapter {n}"),
            TriggerEvent::Chapter { chapter: n },
        );
    }
    s.objects.push(saga);
    s.objects.push(trigger(
        permanent(2, "Historian's Boon", P1, &[CardType::Enchantment]),
        "boon",
        TriggerEvent::FinalChapterTriggers {
            controller: Rel::You,
        },
    ));
    s.events.push(Event::LoreCountersAdded {
        object: 1,
        before: 1,
        after: 3,
    });
    run(&mut s);
    // A lore count going from 1 to 3 triggers chapters II and III (714.2b).
    assert_eq!(stack_labels(&s), vec!["chapter 2", "chapter 3"]);
}

#[test]
fn r117_5_state_based_actions_before_triggers_then_repeat() {
    cr!("117.5", "704.3", "603.3b");
    // A waiting ability of P1; P2's creature with lethal damage and P2's "whenever a creature
    // dies" ability. The check comes first; then both abilities go on the stack together,
    // in APNAP order.
    let mut s = game(2);
    s.pending_triggers.push(waiting(50, P1, "earlier"));
    let mut doomed = creature(1, "Doomed", P2, 1, 1);
    doomed.damage = 1;
    s.objects.push(doomed);
    s.objects.push(trigger(
        permanent(2, "Watcher", P2, &[CardType::Enchantment]),
        "watcher",
        TriggerEvent::Dies {
            filter: creatures(),
        },
    ));
    let r = run(&mut s);
    let kinds: Vec<&str> = r
        .log
        .iter()
        .map(|e| match e {
            LogEntry::Check { .. } => "check",
            LogEntry::Triggered { .. } => "triggered",
            LogEntry::PutOnStack { .. } => "put",
            LogEntry::NotPut { .. } => "notput",
        })
        .collect();
    assert_eq!(kinds, vec!["check", "triggered", "put", "put"]);
    assert_eq!(stack_labels(&s), vec!["earlier", "watcher"]);
    // The check that performed, the empty one before the abilities went on the stack, and
    // the repeated one after (704.3).
    assert_eq!(r.checks, 3);
}

#[test]
fn r603_2c_example_one_trigger_per_land() {
    cr_example!(
        "603.2c",
        "trigger once for each land put into the graveyard"
    );
    let mut s = game(2);
    s.objects.push(trigger(
        permanent(1, "Land Watcher", P1, &[CardType::Enchantment]),
        "land died",
        TriggerEvent::PutIntoGraveyardFromBattlefield {
            filter: Filter {
                types: vec![CardType::Land],
                ..Filter::default()
            },
        },
    ));
    for (id, p) in [(2, P1), (3, P2), (4, P2)] {
        s.objects
            .push(permanent(id, &format!("Land {id}"), p, &[CardType::Land]));
    }
    // A spell destroyed all lands.
    let mut events = Vec::new();
    for n in ["Land 2", "Land 3", "Land 4"] {
        events.push(left_battlefield(&mut s, n, Zone::Graveyard, false));
    }
    s.events = events;
    run(&mut s);
    assert_eq!(stack_labels(&s), vec!["land died"; 3]);
}

#[test]
fn r603_10a_example_artifact_sees_creatures_dying_with_it() {
    cr_example!("603.10a", "the artifact goes to its owner");
    let mut s = game(2);
    s.objects.push(trigger(
        permanent(1, "Soul Artifact", P1, &[CardType::Artifact]),
        "gain 1",
        TriggerEvent::Dies {
            filter: creatures(),
        },
    ));
    s.objects.push(creature(2, "Bear", P1, 2, 2));
    s.objects.push(creature(3, "Wolf", P2, 2, 2));
    let mut events = Vec::new();
    for n in ["Soul Artifact", "Bear", "Wolf"] {
        events.push(left_battlefield(&mut s, n, Zone::Graveyard, false));
    }
    s.events = events;
    run(&mut s);
    assert_eq!(stack_labels(&s), vec!["gain 1", "gain 1"]);
    assert!(s.stack.iter().all(|t| t.controller == P1));
}

#[test]
fn r603_8_example_state_trigger_doesnt_retrigger_until_it_left_the_stack() {
    cr_example!("603.8", "won’t trigger again until it has left the stack");
    let mut s = game(2);
    s.objects.push(trigger(
        permanent(1, "Hand Watcher", P1, &[CardType::Enchantment]),
        "empty hand",
        TriggerEvent::State {
            condition: StateCondition::NoCardsInHand,
        },
    ));
    let mut card = permanent(2, "Card In Hand", P1, &[CardType::Instant]);
    card.zone = Zone::Hand;
    s.objects.push(card);
    run(&mut s);
    assert!(s.stack.is_empty());
    // The last card left the hand: triggers once, and not again while on the stack.
    s.objects.retain(|o| o.name != "Card In Hand");
    let r = run(&mut s);
    assert_eq!(stack_labels(&s), vec!["empty hand"]);
    assert_eq!(triggered(&r).len(), 1);
    let r = run(&mut s);
    assert!(triggered(&r).is_empty());
    assert_eq!(s.stack.len(), 1);
    // It resolved; the hand is still empty: it triggers again.
    s.stack.clear();
    run(&mut s);
    assert_eq!(stack_labels(&s), vec!["empty hand"]);
}

#[test]
fn r603_4_intervening_if_false_doesnt_trigger() {
    cr!("603.4");
    let mut s = game(2);
    let mut watcher = trigger(
        permanent(1, "Conditional", P1, &[CardType::Enchantment]),
        "if",
        TriggerEvent::Dies {
            filter: creatures(),
        },
    );
    watcher.triggers[0].intervening_if = false;
    s.objects.push(watcher);
    s.objects.push(creature(2, "Bear", P1, 2, 0));
    let r = run(&mut s);
    assert!(triggered(&r).is_empty());
}

#[test]
fn r603_3a_controller_is_the_sources_controller_when_it_triggered() {
    cr!("603.3a", "603.10a");
    // P2 controls P1's Watcher (stolen); Watcher dies with the creature: P2 controls the
    // ability.
    let mut s = game(2);
    let mut w = trigger(
        creature(1, "Stolen Watcher", P1, 1, 0),
        "watcher",
        TriggerEvent::Dies {
            filter: creatures(),
        },
    );
    w.controller = P2;
    s.objects.push(w);
    run(&mut s);
    assert_eq!(s.stack.len(), 1);
    assert_eq!(s.stack[0].controller, P2);
}

#[test]
fn r603_6c_phased_in_permanent_leaving_with_its_owner_triggers_leaves_abilities() {
    cr!("603.6c", "800.4a");
    // P3 loses; P1 controls P3's creature (stolen) with "when this leaves the battlefield".
    let mut s = game(3);
    s.players[2].life = 0;
    let mut stolen = trigger(
        creature(1, "Borrowed", P3, 2, 2),
        "left",
        TriggerEvent::LeavesBattlefield { filter: this() },
    );
    stolen.controller = P1;
    s.objects.push(stolen);
    // A phased-out one doesn't trigger.
    let mut phased = trigger(
        creature(2, "Phased Borrowed", P3, 2, 2),
        "phased left",
        TriggerEvent::LeavesBattlefield { filter: this() },
    );
    phased.controller = P1;
    phased.phased_out = true;
    s.objects.push(phased);
    run(&mut s);
    assert!(!exists(&s, "Borrowed"));
    assert_eq!(stack_labels(&s), vec!["left"]);
}

#[test]
fn r800_4d_example_ability_of_a_player_who_left_isnt_put_on_the_stack() {
    cr_example!(
        "800.4d",
        "Hypnotic Specter never returns to the battlefield"
    );
    let mut s = game(3);
    s.players[1].left_game = true;
    s.players[1].lost = true;
    s.pending_triggers
        .push(waiting(7, P2, "Astral Slide return"));
    s.pending_triggers.push(waiting(8, P1, "kept"));
    let r = run(&mut s);
    assert_eq!(stack_labels(&s), vec!["kept"]);
    assert!(r.log.iter().any(|e| matches!(e, LogEntry::NotPut { .. })));
}

#[test]
fn r704_3_cleanup_step_without_actions_gives_no_priority() {
    cr!("704.3", "514.3a");
    let mut s = game(2);
    s.cleanup_step = true;
    let r = run(&mut s);
    assert_eq!((r.priority, r.cleanup_repeats), (None, false));
    let mut s = game(2);
    s.cleanup_step = true;
    s.objects.push(creature(1, "Dying", P1, 1, 0));
    let r = run(&mut s);
    assert_eq!((r.priority, r.cleanup_repeats), (Some(P1), true));
}

#[test]
fn r101_4_apnap_starts_after_an_active_player_who_left() {
    cr!("101.4", "800.4j");
    let mut s = game(4);
    s.active_player = P2;
    s.players[1].left_game = true;
    s.pending_triggers = vec![
        waiting(1, P1, "p1"),
        waiting(3, P3, "p3"),
        waiting(4, P4, "p4"),
    ];
    let r = run(&mut s);
    assert_eq!(stack_labels(&s), vec!["p3", "p4", "p1"]);
    assert_eq!(r.priority, Some(P3));
}

#[test]
fn r603_8_state_trigger_holds_in_the_state_the_loop_starts_from() {
    cr!("603.8", "800.4a");
    // Dandân — "When you control no Islands, sacrifice this creature." P2 has gained control
    // of P1's only Island and is at 0 life: P1 controls no Islands, so the ability has
    // triggered, even though the Island returns to P1 when P2 leaves the game in the
    // first check.
    let mut s = game(3);
    s.objects.push(trigger(
        creature(1, "Dandân", P1, 4, 1),
        "Dandân",
        TriggerEvent::State {
            condition: StateCondition::YouControlNo {
                filter: Filter {
                    subtypes: vec!["Island".into()],
                    ..Filter::default()
                },
            },
        },
    ));
    let mut island = permanent(2, "Island", P1, &[CardType::Land]);
    island.subtypes.push("Island".into());
    island.supertypes.push(Supertype::Basic);
    island.controller = P2;
    s.objects.push(island);
    s.players[1].life = 0;
    let r = run(&mut s);
    assert_eq!(named(&s, "Island").controller, P1);
    assert_eq!(stack_labels(&s), vec!["Dandân"]);
    assert_eq!(triggered(&r).len(), 1);
}

#[test]
fn r805_7_shared_team_turns_each_team_orders_all_its_abilities() {
    cr!("805.7", "805.6", "603.3b");
    // Two-Headed Giant (shared team turns): team 1 = P1, P2, team 2 = P3, P4; P2 is the
    // active player named, P1 is on the active team too.
    let mut s = two_headed_giant();
    s.active_player = P2;
    s.pending_triggers = vec![
        waiting(1, P1, "p1-a"),
        waiting(3, P3, "p3-a"),
        waiting(2, P2, "p2-a"),
        waiting(4, P1, "p1-b"),
        waiting(5, P4, "p4-a"),
    ];
    // Team 1 puts its three abilities in one order, P2's between P1's; then team 2.
    let r = settle_with(
        &mut s,
        vec![
            Answer::Order {
                order: vec![2, 1, 0],
            },
            Answer::Order { order: vec![1, 0] },
        ],
    );
    assert_eq!(
        stack_labels(&s),
        vec!["p1-b", "p2-a", "p1-a", "p4-a", "p3-a"]
    );
    let asked: Vec<(PlayerId, usize)> = r
        .decisions
        .iter()
        .map(|d| match &d.decision {
            Decision::TriggerOrder {
                player, triggers, ..
            } => (*player, triggers.len()),
            _ => panic!(),
        })
        .collect();
    assert_eq!(asked, vec![(P2, 3), (P3, 2)]);
    assert!(r.decisions.iter().all(|d| !d.fallback));
}

#[test]
fn r805_6_shared_team_turns_choices_go_team_by_team() {
    cr!("805.6", "101.4", "704.5j");
    let twins = |s: &mut State| {
        for (id, p) in [
            (1, P1),
            (2, P1),
            (3, P2),
            (4, P2),
            (5, P3),
            (6, P3),
            (7, P4),
            (8, P4),
        ] {
            s.objects.push(legendary(creature(id, "Twin", p, 1, 1)));
        }
    };
    // Two-Headed Giant, P2 active: the active team (P2, then P1), then team 2.
    let mut s = two_headed_giant();
    s.active_player = P2;
    twins(&mut s);
    let r = run(&mut s);
    let order: Vec<PlayerId> = r.decisions.iter().map(|d| d.decision.player()).collect();
    assert_eq!(order, vec![P2, P1, P3, P4]);
    // The same teams without shared team turns: plain APNAP order.
    let mut s = game(4);
    for p in &mut s.players {
        p.team = Some(if p.id <= 2 { 1 } else { 2 });
    }
    s.active_player = P2;
    twins(&mut s);
    let r = run(&mut s);
    let order: Vec<PlayerId> = r.decisions.iter().map(|d| d.decision.player()).collect();
    assert_eq!(order, vec![P2, P3, P4, P1]);
}

#[test]
fn r700_4_a_noncreature_permanent_dies_when_put_into_a_graveyard_from_the_battlefield() {
    // nversion-settle-2 found the reference counting only creatures as dying.
    cr!("700.4", "704.5m");
    let mut s = game(2);
    let watcher = trigger(
        permanent(1, "Rat Watcher", P1, &[CardType::Enchantment]),
        "Whenever a Rat dies",
        TriggerEvent::Dies {
            filter: Filter {
                subtypes: vec!["Rat".into()],
                ..Filter::default()
            },
        },
    );
    s.objects.push(watcher);
    // A Kindred Rat Aura attached to nothing is put into its owner's graveyard (704.5m):
    // it dies, though it isn't a creature.
    let mut rat_aura = permanent(
        2,
        "Rat Mantle",
        P2,
        &[CardType::Kindred, CardType::Enchantment],
    );
    rat_aura.subtypes = vec!["Rat".into(), "Aura".into()];
    rat_aura.enchant = Some(Enchant::Permanent(creatures()));
    s.objects.push(rat_aura);
    let r = run(&mut s);
    let labels: Vec<String> = triggered(&r).iter().map(|t| t.label.clone()).collect();
    assert_eq!(labels, vec!["Whenever a Rat dies".to_string()]);
}
