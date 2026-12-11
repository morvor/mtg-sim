//! Tests of the Arena record reader, the state accumulation and the checks, on a small
//! synthetic log written for these tests (invented ids, no real game).

use super::cards::{basic_land, CardMap, Via};
use super::checks::{self, DamageStep, Outcome};
use super::log::{self, Item};
use super::state::{Annotation, ArenaState};
use super::*;
use serde_json::{json, Value};

/// Three state messages (a full state, a one-line diff, a pretty-printed diff), a client
/// message, a header with its JSON on the same line, and noise.
const SYNTHETIC_LOG: &str = r#"Initialize engine version: test
[UnityCrossThreadLogger]2030-01-01 10:00:00: Match to PLAYER: GreToClientEvent
{ "greToClientEvent": { "greToClientMessages": [ { "type": "GREMessageType_ConnectResp", "systemSeatIds": [ 2 ] }, { "type": "GREMessageType_GameStateMessage", "systemSeatIds": [ 2 ], "gameStateMessage": { "type": "GameStateType_Full", "gameStateId": 1, "gameInfo": { "matchID": "m-1", "gameNumber": 1, "stage": "GameStage_Play", "type": "GameType_Duel" }, "players": [ { "systemSeatNumber": 1, "lifeTotal": 20 }, { "systemSeatNumber": 2, "lifeTotal": 20 } ], "turnInfo": { "phase": "Phase_Beginning", "step": "Step_Upkeep", "turnNumber": 3, "activePlayer": 1, "priorityPlayer": 1 }, "zones": [ { "zoneId": 28, "type": "ZoneType_Battlefield", "objectInstanceIds": [ 100, 101, 102 ] }, { "zoneId": 31, "type": "ZoneType_Hand", "ownerSeatId": 1, "objectInstanceIds": [ 200, 201 ] }, { "zoneId": 32, "type": "ZoneType_Library", "ownerSeatId": 1, "objectInstanceIds": [ 300, 301, 302 ] }, { "zoneId": 35, "type": "ZoneType_Hand", "ownerSeatId": 2, "objectInstanceIds": [] }, { "zoneId": 36, "type": "ZoneType_Library", "ownerSeatId": 2, "objectInstanceIds": [ 400, 401 ] }, { "zoneId": 27, "type": "ZoneType_Stack", "objectInstanceIds": [ 500 ] } ], "gameObjects": [ { "instanceId": 500, "grpId": 900099, "type": "GameObjectType_Ability", "zoneId": 27, "ownerSeatId": 1, "controllerSeatId": 1, "parentId": 100 }, { "instanceId": 100, "grpId": 900001, "type": "GameObjectType_Card", "zoneId": 28, "ownerSeatId": 1, "controllerSeatId": 1, "cardTypes": [ "CardType_Creature" ], "subtypes": [ "SubType_Bear" ], "color": [ "CardColor_Green" ], "power": { "value": 3 }, "toughness": { "value": 3 }, "name": 7001, "uniqueAbilities": [ { "id": 1, "grpId": 900100 } ] }, { "instanceId": 101, "grpId": 900002, "type": "GameObjectType_Card", "zoneId": 28, "ownerSeatId": 2, "controllerSeatId": 2, "superTypes": [ "SuperType_Basic" ], "cardTypes": [ "CardType_Land" ], "subtypes": [ "SubType_Forest" ], "name": 7002 }, { "instanceId": 102, "grpId": 900003, "type": "GameObjectType_Card", "zoneId": 28, "ownerSeatId": 2, "controllerSeatId": 2, "cardTypes": [ "CardType_Creature" ], "subtypes": [ "SubType_Bear" ], "color": [ "CardColor_Green" ], "power": { "value": 2 }, "toughness": { "value": 2 }, "name": 7001 } ], "persistentAnnotations": [ { "id": 50, "affectorId": 4001, "affectedIds": [ 100 ], "type": [ "AnnotationType_ModifiedToughness", "AnnotationType_ModifiedPower", "AnnotationType_Counter" ], "details": [ { "key": "count", "type": "KeyValuePairValueType_int32", "valueInt32": [ 1 ] }, { "key": "counter_type", "type": "KeyValuePairValueType_int32", "valueInt32": [ 1 ] } ] }, { "id": 51, "affectorId": 101, "affectedIds": [ 101 ], "type": [ "AnnotationType_ColorProduction" ] } ] } } ] } }
OnSceneLoaded for TestScene
{ this line is not JSON
[UnityCrossThreadLogger]2030-01-01 10:00:05: PLAYER to Match: ClientToGremessage
{
  "requestId": 7,
  "payload": {
    "type": "ClientMessageType_PerformActionResp",
    "gameStateId": 1
  }
}
[UnityCrossThreadLogger]2030-01-01 10:00:06 {"greToClientEvent":{"greToClientMessages":[{"type":"GREMessageType_GameStateMessage","systemSeatIds":[2],"gameStateMessage":{"type":"GameStateType_Diff","gameStateId":2,"prevGameStateId":1,"turnInfo":{"phase":"Phase_Combat","step":"Step_DeclareBlock","turnNumber":3,"activePlayer":1,"priorityPlayer":1},"gameObjects":[{"instanceId":100,"grpId":900001,"type":"GameObjectType_Card","zoneId":28,"ownerSeatId":1,"controllerSeatId":1,"cardTypes":["CardType_Creature"],"subtypes":["SubType_Bear"],"color":["CardColor_Green"],"power":{"value":3},"toughness":{"value":3},"isTapped":true,"attackState":"AttackState_Attacking","attackInfo":{"targetId":2},"blockState":"BlockState_Unblocked","name":7001}],"diffDeletedPersistentAnnotationIds":[51]}}]}}
[UnityCrossThreadLogger]2030-01-01 10:00:07: Match to PLAYER: GreToClientEvent
{
  "greToClientEvent": {
    "greToClientMessages": [
      {
        "type": "GREMessageType_GameStateMessage",
        "systemSeatIds": [ 2 ],
        "gameStateMessage": {
          "type": "GameStateType_Diff",
          "gameStateId": 3,
          "prevGameStateId": 2,
          "players": [ { "systemSeatNumber": 2, "lifeTotal": 17 } ],
          "turnInfo": { "phase": "Phase_Combat", "step": "Step_CombatDamage", "turnNumber": 3, "activePlayer": 1, "priorityPlayer": 1 },
          "zones": [ { "zoneId": 27, "type": "ZoneType_Stack", "objectInstanceIds": [] } ],
          "annotations": [
            { "id": 60, "affectorId": 100, "affectedIds": [ 2 ], "type": [ "AnnotationType_DamageDealt" ],
              "details": [ { "key": "damage", "type": "KeyValuePairValueType_int32", "valueInt32": [ 3 ] } ] }
          ],
          "diffDeletedInstanceIds": [ 500 ]
        }
      }
    ]
  }
}
"#;

fn synthetic_cards() -> CardMap {
    let mut m = CardMap::default();
    m.extra.insert(900001, "Grizzly Bears".into());
    m
}

fn states(rec: &log::Record) -> (Vec<ArenaState>, Vec<Vec<Annotation>>) {
    let mut s = ArenaState::default();
    let mut out = Vec::new();
    let mut anns = Vec::new();
    for it in &rec.items {
        if let Item::Gre(m) = it {
            if let Some(g) = m.get("gameStateMessage") {
                s.apply(g);
                out.push(s.clone());
                anns.push(
                    g["annotations"]
                        .as_array()
                        .into_iter()
                        .flatten()
                        .map(Annotation::from_json)
                        .collect(),
                );
            }
        }
    }
    (out, anns)
}

fn learned(rec: &log::Record) -> CardMap {
    let mut m = synthetic_cards();
    let objs = record_objects(rec);
    m.learn(&objs);
    m
}

#[test]
fn reads_messages_in_every_layout() {
    let rec = log::parse(SYNTHETIC_LOG);
    let gre: Vec<&Value> = rec
        .items
        .iter()
        .filter_map(|i| match i {
            Item::Gre(v) => Some(v),
            _ => None,
        })
        .collect();
    // The connect response and three state messages.
    assert_eq!(gre.len(), 4);
    assert_eq!(
        gre.iter()
            .filter(|m| m.get("gameStateMessage").is_some())
            .count(),
        3
    );
    let clients: Vec<&Value> = rec
        .items
        .iter()
        .filter_map(|i| match i {
            Item::Client(v) => Some(v),
            _ => None,
        })
        .collect();
    assert_eq!(clients.len(), 1);
    assert_eq!(clients[0]["type"], "ClientMessageType_PerformActionResp");
    assert_eq!(rec.bad_json, 1, "the line that isn't JSON");
    assert_eq!(rec.seat, Some(2));
}

#[test]
fn balanced_json_minds_strings() {
    let s = r#"x {"a": "}{", "b": [1, {"c": "\"}"}]} tail"#;
    let start = s.find('{').unwrap();
    let end = log::balanced_end(s, start).unwrap();
    assert_eq!(&s[end..], " tail");
    assert!(log::balanced_end("{\"a\": 1", 0).is_none());
}

#[test]
fn diffs_accumulate_onto_the_full_state() {
    let rec = log::parse(SYNTHETIC_LOG);
    let (st, _) = states(&rec);
    assert_eq!(st.len(), 3);
    let first = &st[0];
    assert_eq!(first.battlefield(), vec![100, 101, 102]);
    assert_eq!(first.life(2), Some(20));
    assert_eq!(first.persistent.len(), 2);
    assert_eq!(first.turn.step_name(), "Upkeep");
    // The one-line diff: object 100 replaced (tapped, attacking), an annotation deleted,
    // players and zones kept.
    let second = &st[1];
    assert_eq!(second.objects[&100]["isTapped"], true);
    assert!(!second.persistent.contains_key(&51));
    assert!(second.persistent.contains_key(&50));
    assert_eq!(second.life(2), Some(20));
    assert_eq!(second.turn.step_name(), "DeclareBlock");
    assert_eq!(second.ids_in("Library").len(), 5);
    // The pretty-printed diff: one player replaced, the stack zone replaced, an object
    // deleted.
    let third = &st[2];
    assert_eq!(third.life(2), Some(17));
    assert_eq!(third.life(1), Some(20));
    assert_eq!(third.battlefield(), vec![100, 101, 102]);
    assert!(third.ids_in("Stack").is_empty());
    assert!(first.objects.contains_key(&500));
    assert!(!third.objects.contains_key(&500));
    assert_eq!(third.game_state_id, 3);
}

#[test]
fn gaps_and_new_games_are_noticed() {
    let mut s = ArenaState::default();
    let full = json!({"type": "GameStateType_Full", "gameStateId": 1,
                      "gameInfo": {"matchID": "m", "gameNumber": 1},
                      "gameObjects": [{"instanceId": 5, "grpId": 1}]});
    assert!(!s.apply(&full).new_game);
    let a = s.apply(&json!({"type": "GameStateType_Diff", "gameStateId": 4, "prevGameStateId": 3}));
    assert!(a.gap);
    let a = s.apply(&json!({"type": "GameStateType_Diff", "gameStateId": 5, "prevGameStateId": 4}));
    assert!(!a.gap);
    let a = s.apply(&json!({"type": "GameStateType_Diff", "gameStateId": 1,
                            "gameInfo": {"matchID": "m", "gameNumber": 2}}));
    assert!(a.new_game);
    assert!(s.objects.is_empty(), "a new game starts from nothing");
    assert_eq!(s.game_number, 2);
}

#[test]
fn reads_replay_exports() {
    let v = json!({
        "seat_id": 1, "opponent_seat_id": 2,
        "events": [
            {"type": "GREMessageType_GameStateMessage", "gameStateMessage": {"type": "GameStateType_Full"}},
            {"type": "ClientMessageType_SelectNResp", "selectNResp": {}},
            {"type": "Something_Else"}
        ]
    });
    let rec = log::parse(&v.to_string());
    assert_eq!(rec.items.len(), 2);
    assert_eq!(rec.seat, Some(1));
    assert_eq!(rec.other_json, 1);
    assert!(!rec.synthetic);
}

#[test]
fn grp_maps_and_inferred_ids() {
    let mut m = synthetic_cards();
    m.load_json(&json!({
        "grpId_to_card": {"900010": {"card_name": "Shock"}, "900011": {"card_name": "X", "synthetic": true}},
        "tokens": {"900012": {"kind": "copy", "name": "Grizzly Bears"}, "900013": {"kind": "generic", "label": "1/1"}},
        "arena_only_cards": {"900014": {"resolves_to": "Llanowar Elves"}}
    }));
    assert_eq!(m.direct(900010), Some(("Shock", Via::GrpMap)));
    assert_eq!(m.direct(900011), None);
    assert_eq!(m.direct(900012).map(|x| x.0), Some("Grizzly Bears"));
    assert_eq!(m.direct(900013), None);
    assert_eq!(m.direct(900014).map(|x| x.0), Some("Llanowar Elves"));
    // Object 102's id isn't mapped, but its title id is the mapped object 100's.
    let rec = log::parse(SYNTHETIC_LOG);
    let (st, _) = states(&rec);
    let objs: Vec<&Value> = st[0].objects.values().collect();
    m.learn(&objs);
    assert_eq!(
        m.resolve(&st[0].objects[&102]),
        Some(("Grizzly Bears".to_string(), Via::TitleId))
    );
    assert_eq!(basic_land(&st[0].objects[&101]), Some("Forest"));
    assert_eq!(
        m.resolve(&st[0].objects[&101]),
        Some(("Forest".to_string(), Via::BasicLand))
    );
}

#[test]
fn static_check_compares_characteristics() {
    let rec = log::parse(SYNTHETIC_LOG);
    let (st, _) = states(&rec);
    let m = learned(&rec);
    // A Grizzly Bears with a +1/+1 counter is 3/3, as Arena says.
    match checks::static_check(&st[0], &m) {
        Outcome::Passed { compared } => assert_eq!(compared, 3),
        o => panic!("{o:?}"),
    }
    // Arena saying 4/3 is a divergence.
    let mut s = st[0].clone();
    s.objects.get_mut(&100).unwrap()["power"] = json!({"value": 4});
    match checks::static_check(&s, &m) {
        Outcome::Diverged { diffs, .. } => {
            assert_eq!(diffs, vec!["Grizzly Bears: P/T Arena 4/3 ours 3/3"])
        }
        o => panic!("{o:?}"),
    }
}

#[test]
fn combat_check_runs_the_damage_step() {
    let rec = log::parse(SYNTHETIC_LOG);
    let (st, anns) = states(&rec);
    let m = learned(&rec);
    assert!(checks::enters_damage_step(&st[1], &st[2]));
    let d = DamageStep {
        pre: &st[1],
        post: &st[2],
        window: anns[2].iter().collect(),
        end: &st[2],
        life_history: Default::default(),
    };
    match checks::combat_check(&d, &m) {
        Outcome::Passed { .. } => {}
        o => panic!("{o:?}"),
    }
    // Arena's life total off by one is a divergence.
    let mut post = st[2].clone();
    post.players.get_mut(&2).unwrap()["lifeTotal"] = json!(18);
    let d = DamageStep {
        pre: &st[1],
        post: &post,
        window: anns[2].iter().collect(),
        end: &post,
        life_history: Default::default(),
    };
    match checks::combat_check(&d, &m) {
        Outcome::Diverged { diffs, .. } => {
            assert_eq!(diffs, vec!["life of seat 2: Arena 18, ours 17"])
        }
        o => panic!("{o:?}"),
    }
}

#[test]
fn replay_reports_per_game() {
    let rec = log::parse(SYNTHETIC_LOG);
    let m = learned(&rec);
    let games = replay(&rec, &m, None);
    assert_eq!(games.len(), 1);
    let g = &games[0];
    assert_eq!(g.snapshots, 3);
    assert_eq!(g.client_messages, 1);
    assert_eq!(g.static_checks.passed, 1, "{:?}", g.static_checks);
    assert_eq!(g.combat_checks.passed, 1);
    assert_eq!(g.coverage.ids, 3);
    assert_eq!(g.coverage.mapped_total(), 3);
    // A record cut down to no abilities or colors isn't checked.
    let cut = SYNTHETIC_LOG.replace("\"uniqueAbilities\"", "\"x\"");
    let rec = log::parse(&cut);
    let g = &replay(&rec, &m, None)[0];
    assert_eq!(g.static_checks.run + g.combat_checks.run, 0);
    assert_eq!(g.static_checks.skipped.len(), 1);
    // A record saying it's synthetic isn't checked either.
    let rec = log::parse(&format!("# a synthetic fixture\n{SYNTHETIC_LOG}"));
    assert!(rec.synthetic);
    let g = &replay(&rec, &m, None)[0];
    assert_eq!(g.static_checks.run + g.combat_checks.run, 0);
}
