//! CR 603.8: state triggers with general conditions — a player quantifier and a predicate
//! ("when an opponent has 10 or less life", "when your opponents control no creatures"),
//! the number of permanents on the battlefield, and predicates of the ability's own source
//! (power, counters, keywords, controller); CR 603.4 (intervening "if" as given), 810.9a.
mod common;
use common::*;
use mtg_data::{cr, ruling};

fn state_trigger(o: Object, label: &str, condition: StateCondition) -> Object {
    trigger(o, label, TriggerEvent::State { condition })
}

fn enchantment(id: ObjId, name: &str, c: PlayerId) -> Object {
    permanent(id, name, c, &[CardType::Enchantment])
}

fn life(at_least: Option<i64>, at_most: Option<i64>) -> PlayerPredicate {
    PlayerPredicate::Life { at_least, at_most }
}

/// Lurking Jackals — "When an opponent has 10 or less life, if this enchantment is an
/// enchantment, it becomes a 3/2 Jackal creature."
fn lurking_jackals(id: ObjId, c: PlayerId) -> Object {
    state_trigger(
        enchantment(id, "Lurking Jackals", c),
        "Lurking Jackals",
        StateCondition::Player {
            players: Rel::Opponent,
            all: false,
            predicate: life(None, Some(10)),
        },
    )
}

fn subtype(s: &str) -> Filter {
    Filter {
        subtypes: vec![s.into()],
        ..Filter::default()
    }
}

fn count_on_stack(s: &State, label: &str) -> usize {
    s.stack.iter().filter(|x| x.label == label).count()
}

#[test]
fn lurking_jackals_an_opponent_at_10_or_less_triggers_once() {
    cr!("603.8", "102.2", "102.3");
    // Four players; two of P1's opponents are at 10 or less: one state trigger, once.
    let mut s = game(4);
    s.objects.push(lurking_jackals(1, P1));
    s.players[1].life = 10;
    s.players[2].life = 3;
    let r = run(&mut s);
    assert_eq!(stack_labels(&s), vec!["Lurking Jackals"]);
    assert_eq!(triggered(&r).len(), 1);
    assert!(s.stack[0].state_trigger);
    // Life going back above 10 doesn't take the ability off the stack, and it doesn't
    // trigger again while it's there.
    s.players[1].life = 20;
    s.players[2].life = 20;
    let r = run(&mut s);
    assert!(triggered(&r).is_empty());
    assert_eq!(s.stack.len(), 1);
    // P1's own life doesn't count.
    let mut s = game(2);
    s.objects.push(lurking_jackals(1, P1));
    s.players[0].life = 1;
    run(&mut s);
    assert!(s.stack.is_empty());
}

#[test]
fn lurking_jackals_teammates_arent_opponents() {
    cr!("603.8", "102.3");
    // Teams P1+P2 against P3+P4 (not Two-Headed Giant: individual life totals).
    let mut s = game(4);
    for p in &mut s.players {
        p.team = Some(if p.id <= 2 { 1 } else { 2 });
    }
    s.objects.push(lurking_jackals(1, P1));
    s.players[1].life = 5;
    run(&mut s);
    assert!(s.stack.is_empty(), "a teammate at 5 life isn't an opponent");
    s.players[3].life = 5;
    run(&mut s);
    assert_eq!(stack_labels(&s), vec!["Lurking Jackals"]);
}

#[test]
fn urza_block_enchantments_intervening_if_as_given() {
    cr!("603.4", "603.8");
    ruling!(
        "Opal Avenger",
        "When it turns into a creature, it is no longer an enchantment."
    );
    // Opal Avenger — "When you have 10 or less life, if this permanent is an enchantment,
    // it becomes a 3/5 Soldier creature." Once it is a creature (no longer an enchantment),
    // the intervening "if" is false: the caller passes `intervening_if: false`.
    let mut s = game(2);
    let mut avenger = state_trigger(
        enchantment(1, "Opal Avenger", P1),
        "Opal Avenger",
        StateCondition::Player {
            players: Rel::You,
            all: false,
            predicate: life(None, Some(10)),
        },
    );
    s.players[0].life = 10;
    s.objects.push(avenger.clone());
    run(&mut s);
    assert_eq!(stack_labels(&s), vec!["Opal Avenger"]);
    let mut s = game(2);
    s.players[0].life = 10;
    avenger.card_types = vec![CardType::Creature];
    avenger.power = 3;
    avenger.toughness = 5;
    avenger.triggers[0].intervening_if = false;
    s.objects.push(avenger);
    run(&mut s);
    assert!(s.stack.is_empty());
}

#[test]
fn veiled_crocodile_any_player_with_no_cards_in_hand() {
    cr!("603.8");
    ruling!(
        "Veiled Crocodile",
        "When it turns into a creature, it is no longer an enchantment."
    );
    // "When a player has no cards in hand, if this permanent is an enchantment, ...":
    // any player, the controller included; once however many players have empty hands.
    let croc = |c| {
        state_trigger(
            enchantment(1, "Veiled Crocodile", c),
            "Veiled Crocodile",
            StateCondition::Player {
                players: Rel::Any,
                all: false,
                predicate: PlayerPredicate::CardsInHand {
                    at_least: None,
                    at_most: Some(0),
                },
            },
        )
    };
    let card = |id, owner| {
        let mut o = permanent(id, "Card", owner, &[CardType::Instant]);
        o.zone = Zone::Hand;
        o
    };
    let mut s = game(3);
    s.objects.push(croc(P1));
    s.objects.extend([card(2, P1), card(3, P2), card(4, P3)]);
    run(&mut s);
    assert!(s.stack.is_empty());
    // P3's last card leaves P3's hand: P1's Crocodile triggers.
    s.objects.retain(|o| o.id != 4);
    let r = run(&mut s);
    assert_eq!(stack_labels(&s), vec!["Veiled Crocodile"]);
    assert_eq!(triggered(&r)[0].controller, P1);
    // Every hand empty: still one instance.
    let mut s = game(3);
    s.objects.push(croc(P2));
    let r = run(&mut s);
    assert_eq!(triggered(&r).len(), 1);
    // A player who left the game isn't "a player": their (empty) hand doesn't count.
    let mut s = game(3);
    s.objects.push(croc(P1));
    s.objects.extend([card(2, P1), card(3, P2)]);
    s.players[2].left_game = true;
    run(&mut s);
    assert!(s.stack.is_empty());
}

#[test]
fn hidden_predators_power_counts_counters_and_static_bonuses() {
    cr!("603.8", "122.1a", "613.4c");
    ruling!(
        "Hidden Predators",
        "When it turns into a creature, it is no longer an enchantment."
    );
    // "When an opponent controls a creature with power 4 or greater, if this permanent is an
    // enchantment, it becomes a 4/4 Beast creature."
    let predators = state_trigger(
        enchantment(1, "Hidden Predators", P1),
        "Hidden Predators",
        StateCondition::Player {
            players: Rel::Opponent,
            all: false,
            predicate: PlayerPredicate::Controls {
                filter: Filter {
                    types: vec![CardType::Creature],
                    power: Some(Range::at_least(4)),
                    ..Filter::default()
                },
                at_least: None,
                at_most: None,
            },
        },
    );
    // P1's own 5/5 doesn't count; P2's 3/3 doesn't.
    let mut s = game(2);
    s.objects.push(predators.clone());
    s.objects.push(creature(2, "Mine", P1, 5, 5));
    s.objects.push(creature(3, "Bear", P2, 3, 3));
    run(&mut s);
    assert!(s.stack.is_empty());
    // A +1/+1 counter on the Bear: power 4.
    let mut s2 = s.clone();
    obj_mut(&mut s2, 3).counters.insert("+1/+1".into(), 1);
    run(&mut s2);
    assert_eq!(stack_labels(&s2), vec!["Hidden Predators"]);
    // An anthem of P2's ("creatures you control get +1/+0", layer 7c).
    let mut s3 = s.clone();
    s3.objects.push(statics(
        permanent(4, "Anthem", P2, &[CardType::Enchantment]),
        vec![StaticEffect::ModifyPt {
            power: 1,
            toughness: 0,
            affects: creatures_you_control(),
        }],
    ));
    run(&mut s3);
    assert_eq!(stack_labels(&s3), vec!["Hidden Predators"]);
    // A -1/-1 counter with the +1/+1 counter: power 3 (after 704.5q too).
    let mut s4 = s.clone();
    obj_mut(&mut s4, 3).counters.insert("+1/+1".into(), 1);
    obj_mut(&mut s4, 3).counters.insert("-1/-1".into(), 1);
    run(&mut s4);
    assert!(s4.stack.is_empty());
}

fn obj_mut(s: &mut State, id: ObjId) -> &mut Object {
    s.objects.iter_mut().find(|o| o.id == id).unwrap()
}

#[test]
fn rune_tail_thirty_or_more_life_and_two_headed_giant_team_life() {
    cr!("603.8", "810.9a");
    // Rune-Tail, Kitsune Ascendant — "When you have 30 or more life, flip Rune-Tail."
    let rune_tail = |c| {
        state_trigger(
            legendary(creature(1, "Rune-Tail, Kitsune Ascendant", c, 2, 2)),
            "Rune-Tail",
            StateCondition::Player {
                players: Rel::You,
                all: false,
                predicate: life(Some(30), None),
            },
        )
    };
    let mut s = game(2);
    s.objects.push(rune_tail(P1));
    s.players[0].life = 29;
    run(&mut s);
    assert!(s.stack.is_empty());
    s.players[0].life = 30;
    run(&mut s);
    assert_eq!(stack_labels(&s), vec!["Rune-Tail"]);
    // Two-Headed Giant: "you have 30 or more life" reads the team's life (810.9a), even if
    // the player's own field says otherwise.
    let mut s = two_headed_giant();
    s.objects.push(rune_tail(P1));
    s.players[0].life = 0;
    run(&mut s);
    assert_eq!(stack_labels(&s), vec!["Rune-Tail"]);
    // ... and "an opponent has 10 or less life" the opposing team's.
    let mut s = two_headed_giant();
    s.objects.push(lurking_jackals(1, P1));
    s.players[2].life = 5; // individual fields aren't read in 2HG
    run(&mut s);
    assert!(s.stack.is_empty());
    s.teams[1].life = 10;
    run(&mut s);
    assert_eq!(stack_labels(&s), vec!["Lurking Jackals"]);
}

#[test]
fn penregon_besieged_your_opponents_control_no_creatures() {
    cr!("603.8", "102.3");
    // "When your opponents control no creatures, sacrifice Penregon Besieged": every
    // opponent controls none.
    let mut s = game(3);
    s.objects.push(state_trigger(
        enchantment(1, "Penregon Besieged", P1),
        "Penregon Besieged",
        StateCondition::Player {
            players: Rel::Opponent,
            all: true,
            predicate: PlayerPredicate::Controls {
                filter: creatures(),
                at_least: None,
                at_most: Some(0),
            },
        },
    ));
    s.objects.push(creature(2, "Mine", P1, 2, 2));
    s.objects.push(creature(3, "P3's", P3, 2, 2));
    let mut dying = creature(4, "P2's", P2, 2, 2);
    dying.damage = 2;
    s.objects.push(dying);
    let r = run(&mut s);
    assert!(s.stack.is_empty(), "P3 still controls a creature");
    assert_eq!(checks(&r).len(), 1);
    // P3's creature dies too: now it triggers (after the check, CR 603.8 / 117.5).
    obj_mut(&mut s, 3).damage = 5;
    let r = run(&mut s);
    assert_eq!(stack_labels(&s), vec!["Penregon Besieged"]);
    assert_eq!(moved(&checks(&r)[0]), vec!["P3's"]);
}

#[test]
fn goblins_of_the_flarg_and_endrek_sahr_counts() {
    cr!("603.8");
    ruling!(
        "Endrek Sahr, Master Breeder",
        "The second ability is a state trigger. Once it triggers, it won't trigger again as long as the ability is on the stack."
    );
    // Goblins of the Flarg — "When you control a Dwarf, sacrifice this creature."
    let mut s = game(2);
    s.objects.push(state_trigger(
        creature(1, "Goblins of the Flarg", P1, 1, 1),
        "Flarg",
        StateCondition::Player {
            players: Rel::You,
            all: false,
            predicate: PlayerPredicate::Controls {
                filter: subtype("Dwarf"),
                at_least: None,
                at_most: None,
            },
        },
    ));
    let mut dwarf = creature(2, "Dwarf", P2, 1, 1);
    dwarf.subtypes.push("Dwarf".into());
    s.objects.push(dwarf);
    run(&mut s);
    assert!(s.stack.is_empty(), "an opponent's Dwarf doesn't count");
    obj_mut(&mut s, 2).controller = P1;
    run(&mut s);
    assert_eq!(stack_labels(&s), vec!["Flarg"]);

    // Endrek Sahr — "When you control seven or more Thrulls, sacrifice Endrek Sahr."
    let mut s = game(2);
    s.objects.push(state_trigger(
        legendary(creature(1, "Endrek Sahr, Master Breeder", P1, 2, 2)),
        "Endrek Sahr",
        StateCondition::Player {
            players: Rel::You,
            all: false,
            predicate: PlayerPredicate::Controls {
                filter: subtype("Thrull"),
                at_least: Some(7),
                at_most: None,
            },
        },
    ));
    for i in 0..6 {
        let mut t = creature(10 + i, "Thrull", P1, 1, 1);
        t.token = true;
        t.subtypes.push("Thrull".into());
        s.objects.push(t);
    }
    run(&mut s);
    assert!(s.stack.is_empty());
    let mut t = creature(20, "Thrull", P1, 1, 1);
    t.subtypes.push("Thrull".into());
    s.objects.push(t);
    run(&mut s);
    assert_eq!(count_on_stack(&s, "Endrek Sahr"), 1);
    // More Thrulls: no second instance while the first is on the stack.
    let mut t = creature(21, "Thrull", P1, 1, 1);
    t.subtypes.push("Thrull".into());
    s.objects.push(t);
    run(&mut s);
    assert_eq!(count_on_stack(&s, "Endrek Sahr"), 1);
    // Countered: still seven or more, it triggers again.
    s.stack.clear();
    run(&mut s);
    assert_eq!(count_on_stack(&s, "Endrek Sahr"), 1);
}

#[test]
fn emperor_crocodile_no_other_creatures() {
    cr!("603.8", "704.5g", "117.5");
    // "When you control no other creatures, sacrifice this creature." The other creature
    // dies to a state-based action; the Crocodile itself doesn't count as "other".
    let mut s = game(2);
    s.objects.push(state_trigger(
        creature(1, "Emperor Crocodile", P1, 5, 5),
        "Emperor Crocodile",
        StateCondition::Player {
            players: Rel::You,
            all: false,
            predicate: PlayerPredicate::Controls {
                filter: Filter {
                    types: vec![CardType::Creature],
                    this: Some(false),
                    ..Filter::default()
                },
                at_least: None,
                at_most: Some(0),
            },
        },
    ));
    let mut other = creature(2, "Other", P1, 1, 1);
    other.damage = 1;
    s.objects.push(other);
    s.objects.push(creature(3, "Opponent's", P2, 1, 1));
    let r = run(&mut s);
    assert_eq!(moved(&checks(&r)[0]), vec!["Other"]);
    assert_eq!(stack_labels(&s), vec!["Emperor Crocodile"]);
}

#[test]
fn drop_of_honey_no_creatures_on_the_battlefield() {
    cr!("603.8", "702.26b", "704.5f");
    // "When there are no creatures on the battlefield, sacrifice this enchantment."
    let honey = state_trigger(
        enchantment(1, "Drop of Honey", P1),
        "Drop of Honey",
        StateCondition::Battlefield {
            filter: creatures(),
            at_least: None,
            at_most: Some(0),
        },
    );
    let mut s = game(2);
    s.objects.push(honey.clone());
    let mut phased = creature(2, "Phased Out", P2, 2, 2);
    phased.phased_out = true;
    s.objects.push(phased);
    s.objects.push(creature(3, "Zero Toughness", P2, 1, 0));
    let r = run(&mut s);
    // The 1/0 goes (704.5f); the phased-out creature is treated as though it doesn't
    // exist (702.26b): no creatures.
    assert_eq!(moved(&checks(&r)[0]), vec!["Zero Toughness"]);
    assert_eq!(stack_labels(&s), vec!["Drop of Honey"]);
    // A noncreature permanent doesn't keep it from triggering; any creature does, whoever
    // controls it.
    let mut s = game(2);
    s.objects.push(honey);
    s.objects.push(creature(3, "Bear", P2, 2, 2));
    run(&mut s);
    assert!(s.stack.is_empty());
}

#[test]
fn afiya_grove_no_counters_after_704_5q() {
    cr!("603.8", "704.5q");
    // "When this enchantment has no +1/+1 counters on it, sacrifice it." A +1/+1 and a
    // -1/-1 counter on it are removed by 704.5q (any permanent): then it triggers.
    let mut s = game(2);
    let mut grove = state_trigger(
        enchantment(1, "Afiya Grove", P1),
        "Afiya Grove",
        StateCondition::This {
            filter: Filter {
                without_counter: Some("+1/+1".into()),
                ..Filter::default()
            },
        },
    );
    grove.counters.insert("+1/+1".into(), 1);
    grove.counters.insert("-1/-1".into(), 1);
    s.objects.push(grove);
    let r = run(&mut s);
    assert_eq!(rules(&checks(&r)[0]), vec!["704.5q", "704.5q"]);
    assert_eq!(stack_labels(&s), vec!["Afiya Grove"]);
}

#[test]
fn nine_lives_nine_or_more_counters() {
    cr!("603.8");
    ruling!(
        "Nine Lives",
        "Once the first triggered ability is on the stack, it won't trigger again"
    );
    ruling!(
        "Nine Lives",
        "it will just trigger again immediately if Nine Lives still has nine or more incarnation counters"
    );
    // "When there are nine or more incarnation counters on this enchantment, exile it."
    let mut s = game(2);
    let mut nine = state_trigger(
        enchantment(1, "Nine Lives", P1),
        "Nine Lives",
        StateCondition::This {
            filter: Filter {
                counter_count: Some(CounterCount {
                    kind: "incarnation".into(),
                    at_least: Some(9),
                    at_most: None,
                }),
                ..Filter::default()
            },
        },
    );
    nine.counters.insert("incarnation".into(), 8);
    s.objects.push(nine);
    run(&mut s);
    assert!(s.stack.is_empty());
    obj_mut(&mut s, 1).counters.insert("incarnation".into(), 9);
    run(&mut s);
    assert_eq!(stack_labels(&s), vec!["Nine Lives"]);
    obj_mut(&mut s, 1).counters.insert("incarnation".into(), 12);
    run(&mut s);
    assert_eq!(stack_labels(&s), vec!["Nine Lives"]);
    // Removed from the stack: it triggers again.
    s.stack.clear();
    run(&mut s);
    assert_eq!(stack_labels(&s), vec!["Nine Lives"]);
}

#[test]
fn phyrexian_devourer_power_seven_or_greater() {
    cr!("603.8", "122.1a");
    ruling!(
        "Phyrexian Devourer",
        "continually checks its power as a state trigger"
    );
    // "When this creature's power is 7 or greater, sacrifice it."
    let mut s = game(2);
    s.objects.push(with_counters(
        state_trigger(
            creature(1, "Phyrexian Devourer", P1, 1, 1),
            "Phyrexian Devourer",
            StateCondition::This {
                filter: Filter {
                    power: Some(Range::at_least(7)),
                    ..Filter::default()
                },
            },
        ),
        "+1/+1",
        5,
    ));
    run(&mut s);
    assert!(s.stack.is_empty(), "power 6");
    obj_mut(&mut s, 1).counters.insert("+1/+1".into(), 6);
    run(&mut s);
    assert_eq!(stack_labels(&s), vec!["Phyrexian Devourer"]);
    // Once it has triggered, it doesn't trigger again while on the stack.
    obj_mut(&mut s, 1).counters.insert("+1/+1".into(), 9);
    run(&mut s);
    assert_eq!(s.stack.len(), 1);
}

#[test]
fn student_of_elements_has_flying() {
    cr!("603.8");
    // "When this creature has flying, flip it." Keywords are the caller's.
    let mut s = game(2);
    s.objects.push(state_trigger(
        creature(1, "Student of Elements", P1, 1, 1),
        "Student of Elements",
        StateCondition::This {
            filter: Filter {
                keywords: vec!["flying".into()],
                ..Filter::default()
            },
        },
    ));
    run(&mut s);
    assert!(s.stack.is_empty());
    obj_mut(&mut s, 1).keywords.push("Flying".into());
    run(&mut s);
    assert_eq!(stack_labels(&s), vec!["Student of Elements"]);
}

#[test]
fn bronze_bombshell_controlled_by_a_player_other_than_its_owner() {
    cr!("603.8", "603.3a");
    ruling!(
        "Bronze Bombshell",
        "If the triggered ability leaves the stack and the creature is still on the battlefield under the control of a player other than its owner, the ability will immediately trigger again."
    );
    // "When a player other than this creature's owner controls it, that player sacrifices
    // it."
    let mut s = game(2);
    let mut bomb = state_trigger(
        permanent(
            1,
            "Bronze Bombshell",
            P1,
            &[CardType::Artifact, CardType::Creature],
        ),
        "Bronze Bombshell",
        StateCondition::This {
            filter: Filter {
                controlled_by_owner: Some(false),
                ..Filter::default()
            },
        },
    );
    bomb.power = 4;
    bomb.toughness = 1;
    s.objects.push(bomb);
    run(&mut s);
    assert!(s.stack.is_empty());
    obj_mut(&mut s, 1).controller = P2;
    run(&mut s);
    assert_eq!(stack_labels(&s), vec!["Bronze Bombshell"]);
    assert_eq!(
        s.stack[0].controller, P2,
        "controlled by its controller (603.3a)"
    );
    run(&mut s);
    assert_eq!(s.stack.len(), 1);
    s.stack.clear();
    run(&mut s);
    assert_eq!(s.stack.len(), 1);
}

#[test]
fn phylactery_lich_any_permanent_with_a_phylactery_counter() {
    cr!("603.8", "603.10a");
    ruling!(
        "Phylactery Lich",
        "checks your permanents for any phylactery counters, not just the specific one"
    );
    // "When you control no permanents with phylactery counters on them, sacrifice this
    // creature." Two Liches, two artifacts with phylactery counters; one artifact leaves:
    // neither Lich triggers.
    let lich = |id| {
        state_trigger(
            creature(id, "Phylactery Lich", P1, 5, 5),
            "Phylactery Lich",
            StateCondition::Player {
                players: Rel::You,
                all: false,
                predicate: PlayerPredicate::Controls {
                    filter: Filter {
                        with_counter: Some("phylactery".into()),
                        ..Filter::default()
                    },
                    at_least: None,
                    at_most: Some(0),
                },
            },
        )
    };
    let artifact = |id, n: &str| {
        with_counters(
            permanent(id, n, P1, &[CardType::Artifact, CardType::Creature]),
            "phylactery",
            1,
        )
    };
    let mut s = game(2);
    s.objects.extend([lich(1), lich(2)]);
    let mut a = artifact(3, "Dying Artifact");
    a.toughness = 1;
    a.damage = 1;
    let mut b = artifact(4, "Other Artifact");
    b.toughness = 1;
    s.objects.extend([a, b]);
    run(&mut s);
    assert_eq!(zone(&s, "Dying Artifact"), Zone::Graveyard);
    assert!(s.stack.is_empty());
    // The other artifact goes too: both Liches trigger.
    obj_mut(&mut s, 4).damage = 1;
    let r = run(&mut s);
    assert_eq!(stack_labels(&s), vec!["Phylactery Lich", "Phylactery Lich"]);
    assert_eq!(triggered(&r).len(), 2);
}

#[test]
fn state_trigger_json_shapes() {
    cr!("603.8");
    // The JSON vocabulary: player quantifier and predicate; battlefield counts; this.
    let input = r#"{
      "state": {
        "players": [ { "id": 1 }, { "id": 2, "life": 7 } ],
        "active_player": 1,
        "objects": [
          { "id": 1, "name": "Lurking Jackals", "owner": 1, "controller": 1,
            "card_types": ["enchantment"],
            "triggers": [ { "label": "jackals", "intervening_if": true, "event": { "kind": "state",
              "condition": { "kind": "player", "players": "opponent",
                             "predicate": { "kind": "life", "at_most": 10 } } } } ] },
          { "id": 2, "name": "Devourer", "owner": 1, "controller": 1,
            "card_types": ["creature"], "power": 7, "toughness": 1,
            "triggers": [ { "label": "devourer", "intervening_if": true, "event": { "kind": "state",
              "condition": { "kind": "this", "filter": { "power": { "at_least": 7 } } } } } ] },
          { "id": 3, "name": "Honey", "owner": 2, "controller": 2,
            "card_types": ["enchantment"],
            "triggers": [ { "label": "honey", "intervening_if": true, "event": { "kind": "state",
              "condition": { "kind": "battlefield", "filter": { "types": ["land"] },
                             "at_most": 0 } } } ] }
        ]
      }
    }"#;
    let out: Output = serde_json::from_str(&settle_json(input).unwrap()).unwrap();
    let labels: Vec<String> = out.state.stack.iter().map(|s| s.label.clone()).collect();
    assert_eq!(labels, vec!["jackals", "devourer", "honey"]);
}
