//! The limited range of influence option (CR 801) and the variants that use it (Emperor 809,
//! Grand Melee 807): what it changes in state-based actions (801.8 Auras, 801.9 Equipment,
//! 801.12 the world rule, 801.5a protectors, 801.10 static effects), trigger detection
//! (801.7, 801.7a, 801.11, 801.18) and the end of the game (809.5b).
mod common;
use common::*;
use mtg_data::{cr, cr_example, ruling};

const P5: PlayerId = 5;
const P6: PlayerId = 6;

/// Each player's range of influence: the players within `k` seats either way (801.2a).
fn seat_ranges(s: &mut State, k: usize) {
    let n = s.players.len();
    let ids: Vec<PlayerId> = s.players.iter().map(|p| p.id).collect();
    for i in 0..n {
        let r: Vec<PlayerId> = (0..n)
            .filter(|j| {
                let d = (i + n - j) % n;
                d.min(n - d) <= k
            })
            .map(|j| ids[j])
            .collect();
        s.players[i].range = Some(r);
    }
}

fn watcher(o: Object, label: &str, event: TriggerEvent) -> Object {
    trigger(o, label, event)
}

fn dying(mut o: Object) -> Object {
    o.damage = 99;
    o
}

#[test]
fn r801_7a_example_extractor_demons() {
    cr_example!(
        "801.7a",
        "The ability of Alex’s Extractor Demon doesn’t trigger"
    );
    cr!("801.7", "801.2d", "603.10a");
    // Six players, range 1. Alex = P1, Carissa = P4 (outside each other's range). Carissa
    // controls a Runeclaw Bear owned by Alex; each controls an Extractor Demon ("Whenever
    // another creature leaves the battlefield, ...").
    let mut s = game(6);
    seat_ranges(&mut s, 1);
    let demon = |id, c| {
        watcher(
            creature(id, "Extractor Demon", c, 5, 5),
            &format!("demon {c}"),
            TriggerEvent::LeavesBattlefield {
                filter: Filter {
                    types: vec![CardType::Creature],
                    this: Some(false),
                    ..Filter::default()
                },
            },
        )
    };
    s.objects.push(demon(1, P1));
    s.objects.push(demon(2, P4));
    let mut bear = dying(creature(3, "Runeclaw Bear", P1, 2, 2));
    bear.controller = P4;
    s.objects.push(bear);
    run(&mut s);
    assert_eq!(stack_labels(&s), vec!["demon 4"]);
}

#[test]
fn r801_8_aura_outside_its_controllers_range() {
    cr!("801.8", "704.5m");
    let mut s = game(6);
    seat_ranges(&mut s, 1);
    s.objects.push(creature(1, "Far Creature", P4, 2, 2));
    s.objects.push(creature(2, "Near Creature", P2, 2, 2));
    s.objects.push(aura(
        3,
        "Far Aura",
        P1,
        Enchant::Permanent(creatures()),
        Attachment::Object(1),
    ));
    s.objects.push(aura(
        4,
        "Near Aura",
        P1,
        Enchant::Permanent(creatures()),
        Attachment::Object(2),
    ));
    s.objects.push(aura(
        5,
        "Curse",
        P1,
        Enchant::Player(Rel::Any),
        Attachment::Player(P3),
    ));
    let r = run(&mut s);
    let mut m = moved(&checks(&r)[0]);
    m.sort();
    assert_eq!(m, vec!["Curse", "Far Aura"]);
    assert_eq!(zone(&s, "Near Aura"), Zone::Battlefield);
}

#[test]
fn r801_9_equipment_outside_its_controllers_range() {
    cr!("801.9", "704.5n");
    let mut s = game(5);
    seat_ranges(&mut s, 1);
    s.objects.push(creature(1, "Far Creature", P3, 2, 2));
    s.objects
        .push(equipment(2, "Sword", P1, Some(Attachment::Object(1))));
    let r = run(&mut s);
    assert_eq!(rules(&checks(&r)[0]), vec!["704.5n"]);
    assert_eq!(named(&s, "Sword").attached_to, None);
    assert_eq!(zone(&s, "Sword"), Zone::Battlefield);
}

#[test]
fn r801_12_world_rule_within_range() {
    cr!("801.12", "704.5k");
    let world = |id, c, since: u64| {
        let mut o = permanent(id, &format!("World {c}"), c, &[CardType::Enchantment]);
        o.supertypes.push(Supertype::World);
        o.world_since = since;
        o
    };
    // Six players, range 1: P1's and P4's world enchantments don't see each other.
    let mut s = game(6);
    seat_ranges(&mut s, 1);
    s.objects.push(world(1, P1, 1));
    s.objects.push(world(2, P4, 2));
    let r = run(&mut s);
    assert!(checks(&r).is_empty());
    // P1 has range 2, P3 range 1: P3's newer world is within P1's range, so P1's older one
    // goes; P1's isn't within P3's range, so P3's is compared with nothing.
    let mut s = game(6);
    seat_ranges(&mut s, 1);
    s.players[0].range = Some(vec![P5, P6, P1, P2, P3]);
    s.objects.push(world(1, P1, 1));
    s.objects.push(world(2, P3, 2));
    let r = run(&mut s);
    assert_eq!(moved(&checks(&r)[0]), vec!["World 1"]);
    // Reversed ages: P3's world is older but P1's isn't within P3's range: both stay.
    let mut s = game(6);
    seat_ranges(&mut s, 1);
    s.players[0].range = Some(vec![P5, P6, P1, P2, P3]);
    s.objects.push(world(1, P1, 2));
    s.objects.push(world(2, P3, 1));
    let r = run(&mut s);
    assert!(checks(&r).is_empty());
}

#[test]
fn r801_10_static_effects_affect_only_objects_within_range() {
    cr!("801.10", "704.5f", "613.4c");
    cr_example!("801.10", "No other creatures are dealt damage");
    // P1's "Creatures get -1/-1": P2's 1/1 dies, P4's doesn't.
    let mut s = game(6);
    seat_ranges(&mut s, 1);
    s.objects.push(statics(
        permanent(1, "Shrink", P1, &[CardType::Enchantment]),
        vec![StaticEffect::ModifyPt {
            power: -1,
            toughness: -1,
            affects: creatures(),
        }],
    ));
    s.objects.push(creature(2, "Near", P2, 1, 1));
    s.objects.push(creature(3, "Far", P4, 1, 1));
    run(&mut s);
    assert_eq!(zone(&s, "Near"), Zone::Graveyard);
    assert_eq!(zone(&s, "Far"), Zone::Battlefield);
}

#[test]
fn r801_11_state_triggers_see_only_within_range() {
    cr!("801.11", "603.8");
    // Lurking Jackals ("When an opponent has 10 or less life"): only opponents within range.
    let jackals = || {
        watcher(
            permanent(1, "Lurking Jackals", P1, &[CardType::Enchantment]),
            "jackals",
            TriggerEvent::State {
                condition: StateCondition::Player {
                    players: Rel::Opponent,
                    all: false,
                    predicate: PlayerPredicate::Life {
                        at_least: None,
                        at_most: Some(10),
                    },
                },
            },
        )
    };
    let mut s = game(6);
    seat_ranges(&mut s, 1);
    s.objects.push(jackals());
    s.players[3].life = 5;
    run(&mut s);
    assert!(s.stack.is_empty());
    s.players[5].life = 5;
    run(&mut s);
    assert_eq!(stack_labels(&s), vec!["jackals"]);
    // Drop of Honey ("When there are no creatures on the battlefield"): a creature far away
    // isn't seen.
    let mut s = game(6);
    seat_ranges(&mut s, 1);
    s.objects.push(watcher(
        permanent(1, "Drop of Honey", P1, &[CardType::Enchantment]),
        "honey",
        TriggerEvent::State {
            condition: StateCondition::Battlefield {
                filter: creatures(),
                at_least: None,
                at_most: Some(0),
            },
        },
    ));
    s.objects.push(creature(2, "Far", P4, 2, 2));
    run(&mut s);
    assert_eq!(stack_labels(&s), vec!["honey"]);
}

#[test]
fn r801_7_a_player_losing_outside_range() {
    cr!("801.7", "603.10f", "800.4a");
    let mut s = game(6);
    seat_ranges(&mut s, 1);
    s.objects.push(watcher(
        permanent(1, "Loss Watcher", P1, &[CardType::Enchantment]),
        "loss",
        TriggerEvent::PlayerLosesGame { player: Rel::Any },
    ));
    s.players[3].life = 0;
    run(&mut s);
    assert!(s.stack.is_empty());
    s.players[1].life = 0;
    run(&mut s);
    assert_eq!(stack_labels(&s), vec!["loss"]);
}

#[test]
fn r801_18_planes_are_exempt_except_in_grand_melee() {
    cr!("801.18", "807.2a", "113.6p");
    for (grand_melee, n) in [(false, 1), (true, 0)] {
        let mut s = game(6);
        seat_ranges(&mut s, 1);
        s.variant.grand_melee = grand_melee;
        let mut plane = watcher(
            permanent(1, "Plane", P1, &[CardType::Plane]),
            "plane",
            TriggerEvent::Dies {
                filter: creatures(),
            },
        );
        plane.zone = Zone::Command;
        s.objects.push(plane);
        s.objects.push(dying(creature(2, "Far", P4, 2, 2)));
        run(&mut s);
        assert_eq!(s.stack.len(), n, "grand melee: {grand_melee}");
    }
}

#[test]
fn r801_5a_protector_chosen_within_range() {
    cr!("801.5a", "704.5x", "310.11");
    // A Siege of P1's with no protector: P1's only opponents in range are P2 and P6 (range 1
    // of six). With P2 and P6 teammates of P1, no opponent can be chosen: graveyard.
    let siege = || {
        let mut b = with_counters(permanent(1, "Siege", P1, &[CardType::Battle]), "defense", 3);
        b.subtypes.push("Siege".into());
        b
    };
    let mut s = game(6);
    seat_ranges(&mut s, 1);
    s.objects.push(siege());
    let r = run(&mut s);
    match &r.decisions[0].decision {
        Decision::Protector { options, .. } => assert_eq!(options, &vec![P2, P6]),
        d => panic!("{d:?}"),
    }
    let mut s = game(6);
    seat_ranges(&mut s, 1);
    for p in &mut s.players {
        p.team = Some(if [1, 2, 6].contains(&p.id) { 1 } else { 2 });
    }
    s.objects.push(siege());
    let r = run(&mut s);
    assert_eq!(rules(&checks(&r)[0]), vec!["704.5x"]);
    assert_eq!(zone(&s, "Siege"), Zone::Graveyard);
}

/// An Emperor game: team 1 = P1 (general), P2 (emperor), P3 (general); team 2 = P4, P5
/// (emperor), P6. Ranges: 2 for emperors, 1 for generals (809.3a).
fn emperor_game() -> State {
    let mut s = game(6);
    s.variant.emperor = true;
    seat_ranges(&mut s, 1);
    for p in &mut s.players {
        p.team = Some(if p.id <= 3 { 1 } else { 2 });
        p.emperor = p.id == 2 || p.id == 5;
    }
    s.players[1].range = Some(vec![P6, P1, P2, P3, P4]);
    s.players[4].range = Some(vec![P3, P4, P5, P6, P1]);
    s
}

#[test]
fn r809_5b_a_team_loses_if_its_emperor_loses() {
    cr!("809.5b", "809.3a", "104.3i", "704.5a", "104.2a");
    // Team 2's emperor at 0 life: the whole team loses, team 1 wins.
    let mut s = emperor_game();
    s.players[4].life = 0;
    let r = run(&mut s);
    let mut l = lost(&r);
    l.sort();
    assert_eq!(l, vec![P4, P5, P6]);
    assert_eq!(r.game_over.unwrap().winners, vec![P1, P2, P3]);
    // A general at 0 life: only that general.
    let mut s = emperor_game();
    s.players[3].life = 0;
    let r = run(&mut s);
    assert_eq!(lost(&r), vec![P4]);
    assert!(r.game_over.is_none());
}

#[test]
fn r809_5b_emperor_loss_replaced_or_a_general_who_cant_lose() {
    cr!("809.5b", "704.7");
    ruling!("Platinum Angel", "matter whether you have 0 or less life");
    // The emperor's loss replaced (The Golden Throne): the team doesn't lose.
    let mut s = emperor_game();
    s.players[4].life = 0;
    s.objects.push(statics(
        permanent(1, "The Golden Throne", P5, &[CardType::Artifact]),
        vec![StaticEffect::LossReplacement {
            instructions: vec![
                LossInstruction::ExileSource,
                LossInstruction::LifeBecomes { life: 1 },
            ],
        }],
    ));
    let r = run(&mut s);
    assert!(lost(&r).is_empty());
    // A general who can't lose the game stays when the emperor loses.
    let mut s = emperor_game();
    s.players[4].life = 0;
    let mut angel = statics(
        permanent(
            2,
            "Platinum Angel",
            P6,
            &[CardType::Artifact, CardType::Creature],
        ),
        vec![StaticEffect::CantLose],
    );
    angel.toughness = 4;
    s.objects.push(angel);
    let r = run(&mut s);
    let mut l = lost(&r);
    l.sort();
    assert_eq!(l, vec![P4, P5]);
    assert!(r.game_over.is_none());
}

#[test]
fn range_json() {
    cr!("801.2", "801.8");
    let input = r#"{ "state": {
      "players": [ { "id": 1, "range": [2, 4] }, { "id": 2 }, { "id": 3 }, { "id": 4 } ],
      "active_player": 1,
      "objects": [
        { "id": 1, "name": "Far", "owner": 3, "controller": 3, "card_types": ["creature"],
          "power": 1, "toughness": 1 },
        { "id": 2, "name": "Aura", "owner": 1, "controller": 1, "card_types": ["enchantment"],
          "subtypes": ["Aura"], "attached_to": { "object": 1 },
          "enchant": { "permanent": { "types": ["creature"] } } } ] } }"#;
    let out: Output = serde_json::from_str(&settle_json(input).unwrap()).unwrap();
    assert_eq!(out.state.objects[1].zone, Zone::Graveyard);
}
