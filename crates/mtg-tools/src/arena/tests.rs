//! Tests of the Arena record reader, the state accumulation and the checks, on a small
//! synthetic log written for these tests (invented ids, no real game).

use super::cards::{basic_land, CardMap, Via};
use super::checks::{self, DamageStep, Outcome};
use super::log::{self, Item};
use super::state::{Annotation, ArenaState, ArenaZone};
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
    let objs: Vec<&Value> = st[0].objects.values().map(|o| &**o).collect();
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
    std::sync::Arc::make_mut(s.objects.get_mut(&100).unwrap())["power"] = json!({"value": 4});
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

#[test]
fn command_line() {
    let args = |s: &str| -> Vec<String> { s.split_whitespace().map(String::from).collect() };
    let a = parse_args(&args("a.log --grp-map m.tsv b.json --every-state -v")).unwrap();
    assert_eq!(a.files.len(), 2);
    assert_eq!(a.maps, vec![std::path::PathBuf::from("m.tsv")]);
    assert!(a.every_state && a.verbose);
    // `--grp-map` without its file, an unknown option, no record: usage, not a panic.
    assert_eq!(parse_args(&args("a.log --grp-map")), None);
    assert_eq!(parse_args(&args("a.log --every_state")), None);
    assert_eq!(parse_args(&args("--every-state")), None);
}

#[test]
fn malformed_json_is_read_in_linear_time() {
    // Nesting deeper than serde_json reads, and a string across a line break, aren't JSON
    // values: the scan stops there instead of at the end of the file.
    let nested = |n: usize| format!("{}{}", "[".repeat(n), "]".repeat(n));
    assert_eq!(log::balanced_end(&nested(128), 0), Some(256));
    assert!(log::balanced_end(&nested(129), 0).is_none());
    assert!(log::balanced_end("{\"a\n\": 1}", 0).is_none());
    let s = "{\"a\n{\"b\": 1}\n";
    assert!(log::balanced_end(s, 0).is_none());
    assert_eq!(log::balanced_end(s, 4), Some(12));
    // Every line opening a value that never closes: each is unreadable, none rescans the
    // rest of the file (this took minutes on a large file).
    let rec = log::parse(&"{\n".repeat(20_000));
    assert_eq!(rec.bad_json, 20_000);
    assert!(rec.items.is_empty());
}

#[test]
fn numbers_from_a_record_are_clamped() {
    use super::state::obj;
    assert_eq!(obj::num(i64::MAX), obj::LIMIT as i32);
    assert_eq!(obj::num(i64::MIN), -(obj::LIMIT as i32));
    assert_eq!(obj::count(-5), 0);
    assert_eq!(obj::count(1 << 40), obj::LIMIT as u32);
    // Life totals swinging by more than an i64 holds, through the per-turn tally (an
    // overflow panicked here in a build with overflow checks).
    let mut text = SYNTHETIC_LOG.to_string();
    for (i, life) in [i64::MIN, i64::MAX, i64::MIN, i64::MAX].iter().enumerate() {
        text.push_str(&format!(
            "{{\"greToClientEvent\":{{\"greToClientMessages\":[{{\"type\":\"GREMessageType_GameStateMessage\",\"gameStateMessage\":{{\"type\":\"GameStateType_Diff\",\"gameStateId\":{},\"prevGameStateId\":{},\"players\":[{{\"systemSeatNumber\":1,\"lifeTotal\":{life}}}]}}}}]}}}}\n",
            4 + i,
            3 + i
        ));
    }
    let rec = log::parse(&text);
    let games = replay(&rec, &learned(&rec), None);
    assert_eq!(games[0].snapshots, 7);
}

#[test]
fn implausible_states_are_skipped_not_built() {
    let rec = log::parse(SYNTHETIC_LOG);
    let (st, _) = states(&rec);
    let m = learned(&rec);
    // A library listing more objects than any game has: building it would place each
    // one (and recompute the game each time).
    let mut s = st[0].clone();
    s.zones.get_mut(&32).unwrap().objects = (10_000..10_000 + 1_001).collect();
    match checks::static_check(&s, &m) {
        Outcome::Skipped(r) => assert_eq!(r, "a zone with more than 1000 objects"),
        o => panic!("{o:?}"),
    }
    // Arena's limbo (the ids objects left behind, which grows all game) isn't placed, so
    // it isn't limited.
    let mut s = st[0].clone();
    s.zones.insert(
        40,
        ArenaZone {
            id: 40,
            kind: "Limbo".into(),
            owner: None,
            objects: (20_000..22_000).collect(),
        },
    );
    assert!(matches!(
        checks::static_check(&s, &m),
        Outcome::Passed { .. }
    ));
    // An object attached to itself (CR 303.4d, 301.5c) isn't attached.
    let mut s = st[0].clone();
    s.persistent.insert(
        77,
        std::sync::Arc::new(Annotation {
            id: 77,
            types: vec!["Attachment".into()],
            affector: Some(100),
            affected: vec![100],
            ..Default::default()
        }),
    );
    let b = build::build(&s, &m).unwrap();
    assert_eq!(b.t.g.obj(b.ours[&100]).attached_to, None);
}

#[test]
fn a_panicking_check_is_reported() {
    let o = guarded(|| panic!("boom"));
    match o {
        Outcome::Diverged { diffs, .. } => assert_eq!(diffs, vec!["the check panicked: boom"]),
        o => panic!("{o:?}"),
    }
}

#[test]
fn choices_made_as_a_card_enters() {
    use build::choice_as_it_enters as choice;
    assert!(choice("As this artifact enters, choose a color.\nCreatures you control of the chosen color get +1/+0."));
    assert!(choice(
        "Flying\nAs this creature enters, an opponent chooses a creature type."
    ));
    assert!(choice(
        "You may have this creature enter as a copy of any creature on the battlefield."
    ));
    // Not a lasting choice, or not one made as it enters.
    assert!(!choice(
        "As this land enters, you may pay 2 life. If you don't, it enters tapped."
    ));
    assert!(!choice(
        "This creature has haste.\nWhen this creature enters, choose one —\n• Draw a card."
    ));
    assert!(!choice("Whenever this creature enters or attacks, it deals 3 damage divided as you choose among one, two, or three targets."));
    assert!(!choice(
        "(As this Saga enters and after your draw step, add a lore counter.)"
    ));
}

#[test]
fn power_toughness_from_effects_we_lack_isnt_compared() {
    let rec = log::parse(SYNTHETIC_LOG);
    let (st, _) = states(&rec);
    // Arena says the Grizzly Bears (object 100, a +1/+1 counter) is 4/3, because of a
    // +1/+0 effect from `affector`.
    let with_effect = |affector: u32, details: BTreeMap<String, Vec<Value>>| {
        let mut s = st[0].clone();
        std::sync::Arc::make_mut(s.objects.get_mut(&100).unwrap())["power"] = json!({"value": 4});
        s.persistent.insert(
            78,
            std::sync::Arc::new(Annotation {
                id: 78,
                types: vec!["ModifiedPower".into(), "LayeredEffect".into()],
                affector: Some(affector),
                affected: vec![100],
                details,
            }),
        );
        s
    };
    let cards_for = |s: &ArenaState| {
        let mut m = synthetic_cards();
        let objs: Vec<&Value> = s.objects.values().map(|o| &**o).collect();
        m.learn(&objs);
        m
    };
    // From a permanent we don't reproduce (object 102 made unmapped), or made by a resolved
    // ability (Arena names the ability): we don't have the effect, so the P/T isn't compared.
    let mut s = with_effect(102, BTreeMap::new());
    std::sync::Arc::make_mut(s.objects.get_mut(&102).unwrap())["name"] = json!(9999);
    let m = cards_for(&s);
    let (_, uncertain) = build::classify(&s, &m);
    assert_eq!(uncertain[&100], "P/T effect from a source we don't have");
    assert!(matches!(
        checks::static_check(&s, &m),
        Outcome::Passed { .. }
    ));
    let detail = BTreeMap::from([("sourceAbilityGRPID".to_string(), vec![json!(1234)])]);
    let s = with_effect(102, detail);
    let m = cards_for(&s);
    let (_, uncertain) = build::classify(&s, &m);
    assert_eq!(uncertain[&100], "P/T effect of a resolved spell or ability");
    assert!(matches!(
        checks::static_check(&s, &m),
        Outcome::Passed { .. }
    ));
    // From a real permanent's static ability (object 102 is a Grizzly Bears by its title
    // id): the effect would be ours, so it is compared, and 4/3 diverges from our 3/3.
    let s = with_effect(102, BTreeMap::new());
    let m = cards_for(&s);
    assert!(build::classify(&s, &m).1.is_empty());
    match checks::static_check(&s, &m) {
        Outcome::Diverged { diffs, .. } => {
            assert_eq!(diffs, vec!["Grizzly Bears: P/T Arena 4/3 ours 3/3"])
        }
        o => panic!("{o:?}"),
    }
}

#[test]
fn games_are_replayed_one_at_a_time() {
    // The synthetic game, then a second game of another match.
    let second = SYNTHETIC_LOG
        .replace("\"m-1\"", "\"m-2\"")
        .replace("\"turnNumber\": 3", "\"turnNumber\": 5")
        .replace("\"turnNumber\":3", "\"turnNumber\":5");
    let text = format!("{SYNTHETIC_LOG}{}", second.split_once('\n').unwrap().1);
    let rec = log::parse(&text);
    let m = learned(&rec);
    let games = replay(&rec, &m, None);
    assert_eq!(games.len(), 2);
    assert_eq!(games[0].label, "match 1 game 1");
    assert_eq!(games[1].label, "match 2 game 1");
    for g in &games {
        assert_eq!(g.snapshots, 3);
        assert_eq!(g.static_checks.passed, 1, "{:?}", g.static_checks);
        assert_eq!(g.combat_checks.passed, 1, "{:?}", g.combat_checks);
    }
    assert_eq!(games[1].turns, 5);
}
