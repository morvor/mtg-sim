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
    for o in rec.items.iter().flat_map(item_objects) {
        m.observe(o);
    }
    m.infer();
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
    assert_eq!(rec.about.bad_json, 1, "the line that isn't JSON");
    assert_eq!(rec.about.seat, Some(2));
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
    assert_eq!(rec.about.seat, Some(1));
    assert_eq!(rec.about.other_json, 1);
    assert!(!rec.about.synthetic);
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
    st[0].objects.values().for_each(|o| m.observe(o));
    m.infer();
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
fn ids_are_reported_by_set() {
    // A TSV as scripts/arena_grp_map.py writes it: 900001 is the synthetic log's Bears.
    let dir = std::env::temp_dir().join(format!("arena-map-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("map.tsv");
    std::fs::write(
        &path,
        "# comment\n899000\tShock\taaa\n900001\tGrizzly Bears\tbbb\n900009\tOpt\tbbb\n900020\tDuress\n",
    )
    .unwrap();
    let mut m = CardMap::default();
    assert_eq!(m.load_extra(&path), Ok(4));
    std::fs::remove_dir_all(&dir).unwrap();
    assert_eq!(m.direct(900001), Some(("Grizzly Bears", Via::GrpMap)));
    assert_eq!(m.direct(900020), Some(("Duress", Via::GrpMap)));
    // Its own set, the set of both neighbours, or both neighbours' sets.
    assert_eq!(m.set_of(899000).as_deref(), Some("aaa"));
    assert_eq!(m.set_of(900005).as_deref(), Some("bbb"));
    assert_eq!(m.set_of(899500).as_deref(), Some("aaa..bbb"));
    assert_eq!(m.set_of(900020).as_deref(), Some("bbb.."));
    assert_eq!(CardMap::default().set_of(5), None);
    let seen = |token| SeenId {
        token,
        ..Default::default()
    };
    let ids = BTreeMap::from([
        (900001, seen(false)),
        (900004, seen(false)),
        (900006, seen(true)),
    ]);
    assert_eq!(
        set_report(&ids, &m),
        ["bbb: 1 mapped, 1 unmapped [900004], 1 unmapped tokens"]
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
    let games = replay(&rec, &m, false);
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
    let g = &replay(&rec, &m, false)[0];
    assert_eq!(g.static_checks.run + g.combat_checks.run, 0);
    assert_eq!(g.static_checks.skipped.len(), 1);
    // A record saying it's synthetic isn't checked either.
    let rec = log::parse(&format!("# a synthetic fixture\n{SYNTHETIC_LOG}"));
    assert!(rec.about.synthetic);
    let g = &replay(&rec, &m, false)[0];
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
    assert_eq!(rec.about.bad_json, 20_000);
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
    let games = replay(&rec, &learned(&rec), false);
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
        s.objects.values().for_each(|o| m.observe(o));
        m.infer();
        m
    };
    // From a permanent we don't reproduce (object 102 made unmapped), or made by a resolved
    // ability (Arena names the ability): we don't have the effect, so the P/T isn't compared.
    let mut s = with_effect(102, BTreeMap::new());
    std::sync::Arc::make_mut(s.objects.get_mut(&102).unwrap())["name"] = json!(9999);
    let m = cards_for(&s);
    let uncertain = build::classify(&s, &m).uncertain_pt;
    assert_eq!(uncertain[&100], "P/T effect from a source we don't have");
    assert!(matches!(
        checks::static_check(&s, &m),
        Outcome::Passed { .. }
    ));
    let detail = BTreeMap::from([("sourceAbilityGRPID".to_string(), vec![json!(1234)])]);
    let s = with_effect(102, detail);
    let m = cards_for(&s);
    let uncertain = build::classify(&s, &m).uncertain_pt;
    assert_eq!(uncertain[&100], "P/T effect of a resolved spell or ability");
    assert!(matches!(
        checks::static_check(&s, &m),
        Outcome::Passed { .. }
    ));
    // From a real permanent's static ability (object 102 is a Grizzly Bears by its title
    // id): the effect would be ours, so it is compared, and 4/3 diverges from our 3/3.
    let s = with_effect(102, BTreeMap::new());
    let m = cards_for(&s);
    assert!(build::classify(&s, &m).uncertain_pt.is_empty());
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
    let games = replay(&rec, &m, false);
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

/// The synthetic log's first state (object 100, Grizzly Bears with a +1/+1 counter, seat 1's)
/// with `edit` made to it, and a card map knowing `names` (id → card).
fn edited(names: &[(u32, &str)], edit: impl FnOnce(&mut ArenaState)) -> (ArenaState, CardMap) {
    let mut s = states(&log::parse(SYNTHETIC_LOG)).0.swap_remove(0);
    edit(&mut s);
    let mut m = synthetic_cards();
    for (id, name) in names {
        m.extra.insert(*id, name.to_string());
    }
    s.objects.values().for_each(|o| m.observe(o));
    m.infer();
    (s, m)
}

/// Puts an object on the battlefield.
fn add(s: &mut ArenaState, o: Value) {
    let id = o["instanceId"].as_u64().unwrap() as u32;
    let bf = s.zones.values_mut().find(|z| z.kind == "Battlefield");
    bf.unwrap().objects.push(id);
    s.objects.insert(id, std::sync::Arc::new(o));
}

/// Changes one field of an object.
fn set(s: &mut ArenaState, id: u32, field: &str, v: Value) {
    std::sync::Arc::make_mut(s.objects.get_mut(&id).unwrap())[field] = v;
}

fn annotate(
    s: &mut ArenaState,
    id: u32,
    types: &[&str],
    affector: u32,
    affected: u32,
    details: Value,
) {
    let details = details.as_object().unwrap();
    let a = Annotation {
        id,
        types: types.iter().map(|t| t.to_string()).collect(),
        affector: Some(affector),
        affected: vec![affected],
        details: details
            .iter()
            .map(|(k, v)| {
                let one = || vec![v.clone()];
                (k.clone(), v.as_array().cloned().unwrap_or_else(one))
            })
            .collect(),
    };
    s.persistent.insert(id, std::sync::Arc::new(a));
}

/// A 1/1 blue Bird creature token with the abilities Arena numbers `abilities`.
fn bird(id: u32, abilities: &[u32]) -> Value {
    let abilities: Vec<Value> = (abilities.iter().enumerate())
        .map(|(i, a)| json!({"id": i, "grpId": a}))
        .collect();
    json!({"instanceId": id, "grpId": 900050, "type": "GameObjectType_Token",
           "ownerSeatId": 1, "controllerSeatId": 1, "cardTypes": ["CardType_Creature"],
           "subtypes": ["SubType_Bird"], "color": ["CardColor_Blue"],
           "power": {"value": 1}, "toughness": {"value": 1}, "name": 7050,
           "uniqueAbilities": abilities})
}

#[test]
fn loyalty_comes_from_the_object_or_its_counters() {
    // Arena leaves `loyalty` out while a planeswalker is only a creature; its counters
    // (type 7) are still annotated.
    let kaito = |loyalty: bool| {
        let mut o = json!({"instanceId": 110, "grpId": 900030, "type": "GameObjectType_Card",
            "ownerSeatId": 1, "controllerSeatId": 1, "name": 7030,
            "superTypes": ["SuperType_Legendary"], "cardTypes": ["CardType_Creature"],
            "subtypes": ["SubType_Ninja"], "color": ["CardColor_Blue", "CardColor_Black"],
            "power": {"value": 3}, "toughness": {"value": 4}});
        if loyalty {
            o["loyalty"] = json!({"value": 5});
        }
        edited(&[(900030, "Kaito, Bane of Nightmares")], |s| {
            add(s, o);
            annotate(
                s,
                80,
                &["Counter"],
                110,
                110,
                json!({"count": 4, "counter_type": 7}),
            );
        })
    };
    for (given, want) in [(false, 4), (true, 5)] {
        let (s, m) = kaito(given);
        let b = build::build(&s, &m).unwrap();
        assert!(b.is_real(110), "{:?}", b.placed[&110]);
        let counters = &b.t.g.obj(b.ours[&110]).counters;
        assert_eq!(
            counters.get(mtg_engine::types::counters::LOYALTY),
            Some(&want)
        );
    }
}

#[test]
fn counters_of_known_kinds_are_placed() {
    // A -1/-1 counter (type 2) on object 102, a Grizzly Bears.
    let minus = |s: &mut ArenaState| {
        let types = ["ModifiedToughness", "ModifiedPower", "Counter"];
        annotate(
            s,
            80,
            &types,
            4001,
            102,
            json!({"count": 1, "counter_type": 2}),
        );
        let o = std::sync::Arc::make_mut(s.objects.get_mut(&102).unwrap());
        o["power"] = json!({"value": 1});
        o["toughness"] = json!({"value": 1});
    };
    let (s, m) = edited(&[], minus);
    assert!(build::classify(&s, &m).uncertain_pt.is_empty());
    match checks::static_check(&s, &m) {
        Outcome::Passed { compared } => assert_eq!(compared, 3),
        o => panic!("{o:?}"),
    }
    // On a proxy, whose power and toughness are Arena's, they aren't counted twice.
    let (s, m) = edited(&[], |s| {
        minus(s);
        std::sync::Arc::make_mut(s.objects.get_mut(&102).unwrap())["name"] = json!(9999);
    });
    let b = build::build(&s, &m).unwrap();
    assert!(!b.is_real(102));
    let o = b.t.g.obj(b.ours[&102]);
    assert_eq!((o.power(), o.toughness()), (1, 1));
}

#[test]
fn merged_permanents_are_proxies() {
    // Arena marks a permanent another card merged with by mutating (CR 731.2) with a bare
    // LayeredEffect, whose affector is that card as it was on the stack.
    let (s, m) = edited(&[], |s| {
        let details = json!({"effect_id": 7001, "isTop": 1});
        annotate(s, 80, &["LayeredEffect"], 320, 100, details);
    });
    match &build::classify(&s, &m).placed[&100] {
        build::Placed::Proxy { reason } => {
            assert!(reason.ends_with("affected by an effect we don't have (LayeredEffect)"))
        }
        p => panic!("{p:?}"),
    }
}

#[test]
fn a_changed_controller_is_arenas() {
    // A triggered ability of a permanent of seat 1's took control of seat 2's Bears as it
    // resolved: Arena names the permanent and the ability.
    let (s, m) = edited(&[], |s| {
        set(s, 102, "controllerSeatId", json!(1));
        let types = ["ControllerChanged", "LayeredEffect"];
        let details = json!({"effect_id": 7001, "sourceAbilityGRPID": 1234});
        annotate(s, 80, &types, 100, 102, details);
    });
    let b = build::build(&s, &m).unwrap();
    assert!(b.is_real(102), "{:?}", b.placed[&102]);
    let o = b.t.g.obj(b.ours[&102]);
    let p = mtg_engine::types::PlayerId;
    assert_eq!((o.owner, o.controller), (p(1), p(0)));
    match checks::static_check(&s, &m) {
        Outcome::Passed { compared } => assert_eq!(compared, 3),
        o => panic!("{o:?}"),
    }
}

#[test]
fn a_controller_our_own_effect_decides_is_compared() {
    use mtg_engine::types::PlayerId;
    // Seat 1's Mind Control enchants seat 2's Bears: "you control enchanted creature".
    let with = |names: &[(u32, &str)], attached: bool| {
        let (s, m) = edited(names, |s| {
            add(
                s,
                json!({"instanceId": 120, "grpId": 900060, "type": "GameObjectType_Card",
                       "ownerSeatId": 1, "controllerSeatId": 1,
                       "cardTypes": ["CardType_Enchantment"], "subtypes": ["SubType_Aura"],
                       "color": ["CardColor_Blue"], "name": 7060}),
            );
            set(s, 102, "controllerSeatId", json!(1));
            let types = ["ControllerChanged", "LayeredEffect"];
            annotate(s, 80, &types, 120, 102, json!({"effect_id": 7001}));
            if attached {
                annotate(s, 81, &["Attachment"], 120, 102, json!({}));
            }
        });
        let b = build::build(&s, &m).unwrap();
        let before = b.t.g.obj(b.ours[&102]).base_controller;
        (before, checks::static_check(&s, &m))
    };
    let known = [(900060, "Mind Control")];
    match with(&known, true) {
        (PlayerId(1), Outcome::Passed { compared }) => assert_eq!(compared, 4),
        o => panic!("{o:?}"),
    }
    // Our game would be wrong if the Aura didn't give the Bears to seat 1.
    let said = "Grizzly Bears: controller Arena Some(PlayerId(0)) ours Some(PlayerId(1))";
    assert_eq!(diffs(with(&known, false).1), vec![said]);
    // An Aura we don't know can't give them: the control is Arena's.
    match with(&[], true) {
        (PlayerId(0), Outcome::Passed { compared }) => assert_eq!(compared, 3),
        o => panic!("{o:?}"),
    }
}

#[test]
fn keywords_arena_numbers_are_carried_over() {
    use mtg_engine::keywords::KeywordKind::{Flying, Haste, Vigilance};
    // Tokens with only keywords we know the numbers of are themselves (not compared); one
    // with another ability isn't known.
    let (s, m) = edited(&[], |s| {
        add(s, bird(110, &[8, 15]));
        add(s, bird(111, &[8, 123456]));
        // Haste, given to the Bears by a resolved ability (Arena's list of its abilities
        // has it).
        let details = json!({"grpid": 9, "sourceAbilityGRPID": 1234});
        annotate(s, 80, &["AddAbility", "LayeredEffect"], 500, 100, details);
        set(s, 100, "uniqueAbilities", json!([{"id": 1, "grpId": 9}]));
        // An ability whose number isn't a keyword's, given to the other Bears with flying.
        let details = json!({"grpid": [8, 123456], "sourceAbilityGRPID": 1234});
        annotate(s, 81, &["AddAbility", "LayeredEffect"], 500, 102, details);
    });
    let b = build::build(&s, &m).unwrap();
    let has = |id: u32, k| b.t.g.obj(b.ours[&id]).has_keyword(k);
    assert!(b.is_real(110) && b.placed[&110].derived());
    assert!(has(110, Flying) && has(110, Vigilance) && !has(110, Haste));
    assert!(!b.is_real(111));
    assert!(b.is_real(100) && has(100, Haste));
    assert!(!b.is_real(102));
    match checks::static_check(&s, &m) {
        Outcome::Passed { compared } => assert_eq!(compared, 2, "the Bears and the Forest"),
        o => panic!("{o:?}"),
    }
}

/// Runs the synthetic log's combat damage step with `edit` made to the states before and
/// after it, and lists what the check used.
fn combat_with(
    names: &[(u32, &str)],
    life: i64,
    edit: impl Fn(&mut ArenaState),
) -> (Outcome, Vec<&'static str>) {
    let (mut st, anns) = states(&log::parse(SYNTHETIC_LOG));
    let mut m = synthetic_cards();
    for (id, name) in names {
        m.extra.insert(*id, name.to_string());
    }
    st.iter_mut().for_each(&edit);
    st[2].players.get_mut(&2).unwrap()["lifeTotal"] = json!(life);
    st[1].objects.values().for_each(|o| m.observe(o));
    m.infer();
    let d = DamageStep {
        pre: &st[1],
        post: &st[2],
        window: anns[2].iter().collect(),
        end: &st[2],
        life_history: Default::default(),
    };
    let mut features = Vec::new();
    let o = checks::combat_check_with(&d, &m, &mut features);
    (o, features)
}

#[test]
fn combatants_take_arenas_power_when_ours_is_uncertain() {
    // The attacking Bears got +2/+0 from a resolved ability: Arena's 5 is dealt.
    let (o, features) = combat_with(&[], 15, |s| {
        let types = ["ModifiedPower", "LayeredEffect"];
        annotate(s, 80, &types, 500, 100, json!({"sourceAbilityGRPID": 1234}));
        let o = std::sync::Arc::make_mut(s.objects.get_mut(&100).unwrap());
        o["power"] = json!({"value": 5});
    });
    assert!(matches!(o, Outcome::Passed { .. }), "{o:?}");
    assert!(features.contains(&"P/T taken from Arena"));
}

#[test]
fn combats_our_game_would_get_wrong_are_skipped() {
    let skipped = |o: Outcome| match o {
        Outcome::Skipped(r) => r,
        o => panic!("{o:?}"),
    };
    // A 1/1 token copy of a Grizzly Bears (an exception, CR 707.9b, Arena doesn't tell),
    // and one that is just a copy.
    let copy = |n: i64| {
        move |s: &mut ArenaState| {
            let mut o = (*s.objects[&102]).clone();
            o["instanceId"] = json!(110);
            o["grpId"] = json!(900001);
            o["type"] = json!("GameObjectType_Token");
            o["power"] = json!({"value": n});
            o["toughness"] = json!({"value": n});
            add(s, o);
        }
    };
    let (o, _) = combat_with(&[], 17, copy(1));
    assert_eq!(skipped(o), "a token copy with exceptions");
    let (o, _) = combat_with(&[], 17, copy(2));
    assert!(matches!(o, Outcome::Passed { .. }), "{o:?}");
    // A replacement effect left by something that isn't one of our permanents (a resolved
    // spell); one of a permanent we have is ours.
    let effect = |affector: u32| {
        move |s: &mut ArenaState| {
            annotate(s, 80, &["ReplacementEffect"], affector, 100, json!({}));
        }
    };
    let (o, _) = combat_with(&[], 17, effect(500));
    assert_eq!(skipped(o), "a replacement effect we don't have");
    let (o, _) = combat_with(&[], 17, effect(102));
    assert!(matches!(o, Outcome::Passed { .. }), "{o:?}");
}

#[test]
fn creature_types_of_older_clients_are_updated() {
    let set = |s: &str| s.split_whitespace().map(str::to_string).collect();
    let check = |theirs: &str, ours: &str, old: bool| {
        let (out, changed) = build::update_subtypes(&set(theirs), &set(ours), old);
        (out.into_iter().collect::<Vec<_>>().join(" "), changed)
    };
    // Types that no longer exist: any record having one is older than the change.
    assert_eq!(
        check("rogue viashino", "lizard rogue", false),
        ("lizard rogue".into(), true)
    );
    assert_eq!(check("hound", "dog", false), ("dog".into(), true));
    // Types that still exist: only in the 2018-19 protocol.
    assert_eq!(
        check("crab fish", "crab shark", true),
        ("crab shark".into(), true)
    );
    assert_eq!(
        check("crab fish", "crab shark", false),
        ("crab fish".into(), false)
    );
    assert_eq!(
        check("merfolk scout", "merfolk ranger scout", true).0,
        "merfolk ranger scout"
    );
    assert_eq!(
        check("merfolk scout", "merfolk ranger scout", false).0,
        "merfolk scout"
    );
    // Nothing else is changed, and a type we alone have stays a difference.
    assert_eq!(check("fish", "fish", true), ("fish".into(), false));
    assert_eq!(check("bear", "bear elf", true), ("bear".into(), false));
}

#[test]
fn a_file_is_read_like_its_text() {
    // A byte that isn't UTF-8 in a line of noise doesn't keep the messages from being read.
    let dir = std::env::temp_dir().join(format!("arena-scan-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("a.log");
    let mut bytes = b"noise \xff\n".to_vec();
    bytes.extend(SYNTHETIC_LOG.bytes());
    std::fs::write(&path, bytes).unwrap();
    let mut items = Vec::new();
    let about = log::scan(&path, &mut |i| items.push(format!("{i:?}"))).unwrap();
    std::fs::remove_dir_all(&dir).unwrap();
    let whole = log::parse(SYNTHETIC_LOG);
    let want: Vec<String> = whole.items.iter().map(|i| format!("{i:?}")).collect();
    assert_eq!(items, want);
    assert_eq!(about.bad_json, whole.about.bad_json);
    assert!(log::scan(&path, &mut |_| ()).is_err(), "the file is gone");
}

#[test]
fn the_step_after_first_strike_damage_is_checked() {
    // The regular damage step after a first-strike one (CR 510.4): object 100, a Grizzly
    // Bears, didn't deal damage in the first one, so it deals its 3 now.
    let (mut st, anns) = states(&log::parse(SYNTHETIC_LOG));
    st[1].turn.step = Some("FirstStrikeDamage".into());
    let d = DamageStep {
        pre: &st[1],
        post: &st[2],
        window: anns[2].iter().collect(),
        end: &st[2],
        life_history: Default::default(),
    };
    let m = learned(&log::parse(SYNTHETIC_LOG));
    let mut features = Vec::new();
    match checks::combat_check_with(&d, &m, &mut features) {
        Outcome::Passed { .. } => {}
        o => panic!("{o:?}"),
    }
    assert!(features.contains(&"first-strike damage step"));
}

#[test]
fn power_that_depends_on_attacking_isnt_added_twice() {
    // Grasping Scoundrel, a 1/1 with "This creature gets +1/+0 as long as it's attacking",
    // attacks with +1/+1 from a resolved ability: Arena's 3/2 deals 3, not 4.
    let names = [(900040, "Grasping Scoundrel"), (900003, "Grizzly Bears")];
    let (o, _) = combat_with(&names, 17, |s| {
        let o = std::sync::Arc::make_mut(s.objects.get_mut(&100).unwrap());
        o["grpId"] = json!(900040);
        o["name"] = json!(7040);
        o["subtypes"] = json!(["SubType_Human", "SubType_Pirate"]);
        o["color"] = json!(["CardColor_Black"]);
        o["toughness"] = json!({"value": 2});
        s.persistent.remove(&50);
        let types = ["ModifiedPower", "ModifiedToughness", "LayeredEffect"];
        annotate(s, 80, &types, 500, 100, json!({"sourceAbilityGRPID": 1234}));
    });
    assert!(matches!(o, Outcome::Passed { .. }), "{o:?}");
    // Without the pump, it's compared as attacking in the static check of that state too.
    let mut s = states(&log::parse(SYNTHETIC_LOG)).0.swap_remove(1);
    let pirate = ["SubType_Human", "SubType_Pirate"];
    becomes(&mut s, &pirate, "CardColor_Black", (2, 1), &[]);
    let mut m = CardMap::default();
    m.extra.insert(900042, "Grasping Scoundrel".into());
    assert!(diffs(checks::static_check(&s, &m)).is_empty());
}

#[test]
fn blocked_attackers_and_blockers_deal_damage_to_each_other() {
    // Object 102, a 2/2 Grizzly Bears, blocks the 3/3 one: it dies, the other has 2 damage.
    let block = |dies: bool| {
        combat_with(&[], 20, move |s| {
            if s.objects[&100].get("attackInfo").is_none() {
                return;
            }
            set(s, 100, "blockState", json!("BlockState_Blocked"));
            if s.turn.step_name() != "CombatDamage" {
                set(s, 102, "blockState", json!("BlockState_Blocking"));
                set(s, 102, "blockInfo", json!({"attackerIds": [100]}));
                return;
            }
            set(s, 100, "damage", json!(2));
            if dies {
                let bf = s.zones.values_mut().find(|z| z.kind == "Battlefield");
                bf.unwrap().objects.retain(|x| *x != 102);
                s.objects.remove(&102);
            } else {
                set(s, 102, "damage", json!(3));
            }
        })
    };
    let (o, features) = block(true);
    assert!(diffs(o).is_empty());
    assert!(features.contains(&"blocked"));
    let left = r#"left the battlefield: Arena [], ours ["Grizzly Bears"]"#;
    assert_eq!(diffs(block(false).0), [left]);
}

#[test]
fn an_attacker_whose_planeswalker_left_deals_no_damage() {
    // It stays an attacking creature, attacking nothing (CR 506.4c): seat 2 stays at 20.
    let (o, _) = combat_with(&[], 20, |s| {
        if s.objects[&100].get("attackInfo").is_some() {
            set(s, 100, "attackInfo", json!({"targetId": 130}));
        }
    });
    assert!(diffs(o).is_empty());
}

#[test]
fn permanents_are_compared_before_combat_damage() {
    // The Bears are 3/3 (a counter) and deal 3; Arena has them at toughness 4.
    let (o, _) = combat_with(&[], 17, |s| set(s, 100, "toughness", json!({"value": 4})));
    assert_eq!(
        diffs(o),
        ["before damage: Grizzly Bears: P/T Arena 3/4 ours 3/3"]
    );
}

/// A state from messages: the synthetic log's first one (without its counter), then each of
/// `then` as a diff's `gameObjects`, `annotations`, `persistentAnnotations`, ...
fn after(older: bool, then: &[Value]) -> ArenaState {
    let rec = log::parse(SYNTHETIC_LOG);
    let Some(Item::Gre(first)) = rec
        .items
        .iter()
        .find(|i| matches!(i, Item::Gre(m) if m.get("gameStateMessage").is_some()))
    else {
        panic!("the log's first state");
    };
    let mut first = first["gameStateMessage"].clone();
    first["persistentAnnotations"] = json!([]);
    let mut s = ArenaState {
        older,
        ..Default::default()
    };
    s.apply(&first);
    for (i, m) in then.iter().enumerate() {
        let mut m = m.clone();
        m["type"] = json!("GameStateType_Diff");
        m["gameStateId"] = json!(i + 2);
        m["prevGameStateId"] = json!(i + 1);
        s.apply(&m);
    }
    s
}

/// An annotation's JSON; `details` as `{key: number}`.
fn ann(id: u32, types: &[&str], affector: u32, affected: &[u32], details: Value) -> Value {
    let types: Vec<String> = types
        .iter()
        .map(|t| format!("AnnotationType_{t}"))
        .collect();
    let details: Vec<Value> = (details.as_object().unwrap().iter())
        .map(|(k, v)| json!({"key": k, "valueInt32": [v]}))
        .collect();
    json!({"id": id, "type": types, "affectorId": affector, "affectedIds": affected,
           "details": details})
}

/// The synthetic log's Bears (object 100) as `gameObjects`, with a power and toughness.
fn bears(power: i64, toughness: i64) -> Value {
    let mut o = (*after(false, &[]).objects[&100]).clone();
    o["power"] = json!({"value": power});
    o["toughness"] = json!({"value": toughness});
    o
}

fn diffs(o: Outcome) -> Vec<String> {
    match o {
        Outcome::Passed { .. } => vec![],
        Outcome::Diverged { diffs, .. } => diffs,
        Outcome::Skipped(r) => panic!("skipped: {r}"),
    }
}

#[test]
fn recorded_amounts_of_resolved_effects_are_compared() {
    let m = learned(&log::parse(SYNTHETIC_LOG));
    let change = |id: u32, x: u32, p: i64, t: i64| {
        let by = json!({"power": p, "toughness": t});
        ann(id, &["PowerToughnessModCreated"], 500, &[x], by)
    };
    // An ability gives the Bears +3/+1 and a +1/+1 counter: two changes come with the
    // message, and the counter's isn't the effect's.
    let both = ["ModifiedPower", "ModifiedToughness", "LayeredEffect"];
    let counted = ["ModifiedToughness", "ModifiedPower", "Counter"];
    let pump = |power: i64| {
        json!({
            "gameObjects": [bears(power, 4)],
            "annotations": [
                change(60, 100, 1, 1),
                ann(61, &["CounterAdded"], 500, &[100], json!({"counter_type": 1, "transaction_amount": 1})),
                ann(62, &["LayeredEffectCreated"], 500, &[7001], json!({})),
                change(63, 100, 3, 1),
            ],
            "persistentAnnotations": [
                ann(70, &counted, 4001, &[100], json!({"counter_type": 1, "count": 1})),
                ann(71, &both, 500, &[100], json!({"effect_id": 7001})),
            ],
        })
    };
    let s = after(false, &[pump(6)]);
    assert_eq!(s.pt_changes[&(7001, 100)], Some((3, 1)));
    assert!(build::classify(&s, &m).uncertain_pt.is_empty());
    assert!(diffs(checks::static_check(&s, &m)).is_empty());
    let s = after(false, &[pump(7)]);
    assert_eq!(
        diffs(checks::static_check(&s, &m)),
        ["Grizzly Bears: P/T Arena 7/4 ours 6/4"]
    );
    // It stays known while the effect lasts, and goes with it.
    let later = json!({"players": [{"systemSeatNumber": 1, "lifeTotal": 19}]});
    let s = after(false, &[pump(6), later]);
    assert_eq!(s.pt_changes[&(7001, 100)], Some((3, 1)));
    let s = after(
        false,
        &[pump(6), json!({"diffDeletedPersistentAnnotationIds": [71]})],
    );
    assert!(s.pt_changes.is_empty());
    // Two new effects with one change between them (another sets the power and toughness,
    // which has none): whose it is isn't known.
    let mut two = pump(6);
    let other = ann(
        72,
        &both,
        500,
        &[100],
        json!({"effect_id": 7002, "sourceAbilityGRPID": 5}),
    );
    two["persistentAnnotations"]
        .as_array_mut()
        .unwrap()
        .push(other);
    let s = after(false, &[two]);
    assert_eq!(s.pt_changes[&(7001, 100)], None);
    assert!(build::classify(&s, &m).uncertain_pt.contains_key(&100));
    // The older protocol: the effect is the annotation's affector, every message repeats
    // the ones in force, and one change stands for all the objects of an effect.
    let mut other_bears = (*after(true, &[]).objects[&102]).clone();
    other_bears["power"] = json!({"value": 4});
    let types = ["ModifiedPower", "ModifiedToughness"];
    let on = |x: u32| ann(80 + x, &types, 7005, &[x], json!({}));
    let first = json!({
        "gameObjects": [bears(4, 2), other_bears],
        "annotations": [change(63, 100, 2, 0), on(100), on(102)],
    });
    let next = json!({"annotations": [on(100), on(102)]});
    for then in [vec![first.clone()], vec![first, next]] {
        let s = after(true, &then);
        assert_eq!(s.pt_changes[&(7005, 100)], Some((2, 0)));
        assert_eq!(s.pt_changes[&(7005, 102)], Some((2, 0)));
        assert!(diffs(checks::static_check(&s, &m)).is_empty());
    }
}

#[test]
fn a_permanent_spells_own_effect_is_the_permanents() {
    // A characteristic-defining ability applies on the stack already (CR 604.3), and the
    // effect keeps its number as the spell resolves: it is ours to compute. A sorcery's or
    // an ability's isn't.
    let on_stack = |kind: &str, ty: &str| {
        let made = json!({
            "zones": [{"zoneId": 27, "type": "ZoneType_Stack", "objectInstanceIds": [500, 510]}],
            "gameObjects": [{"instanceId": 510, "grpId": 900060, "type": kind, "zoneId": 27,
                             "cardTypes": [ty]}],
            "annotations": [ann(60, &["LayeredEffectCreated"], 510, &[7001], json!({}))],
        });
        after(false, &[made]).effect_resolved[&7001]
    };
    assert!(!on_stack("GameObjectType_Card", "CardType_Creature"));
    assert!(on_stack("GameObjectType_Card", "CardType_Sorcery"));
    assert!(on_stack("GameObjectType_Card", "CardType_Instant"));
    assert!(on_stack("GameObjectType_Ability", "CardType_Creature"));
}

#[test]
fn keywords_are_compared() {
    // Arena's list of the Bears' abilities has flying (8), ours don't.
    let flying = |s: &mut ArenaState| {
        set(s, 100, "uniqueAbilities", json!([{"id": 1, "grpId": 8}]));
    };
    let (mut s, m) = edited(&[], flying);
    assert_eq!(
        diffs(checks::static_check(&s, &m)),
        [r#"Grizzly Bears: keywords Arena {"Flying"} ours {}"#]
    );
    // A 17lands export doesn't tell which effects give abilities: Arena's are taken.
    s.export = true;
    assert!(diffs(checks::static_check(&s, &m)).is_empty());
    let b = build::build(&s, &m).unwrap();
    let flies = mtg_engine::keywords::KeywordKind::Flying;
    assert!(b.t.g.obj(b.ours[&100]).has_keyword(flies));
    // "Loses all abilities" (its detail is named by the object that loses them): an Air
    // Elemental that a resolved ability took flying from, as Arena lists it.
    let elemental = |has: Value| {
        edited(&[(900041, "Air Elemental")], |s| {
            for (k, v) in [
                ("grpId", json!(900041)),
                ("name", json!(7041)),
                ("subtypes", json!(["SubType_Elemental"])),
                ("color", json!(["CardColor_Blue"])),
                ("power", json!({"value": 4})),
                ("toughness", json!({"value": 4})),
                ("uniqueAbilities", has),
            ] {
                set(s, 100, k, v);
            }
            s.persistent.remove(&50);
            let details = json!({"100": "all", "sourceAbilityGRPID": 1234});
            annotate(
                s,
                80,
                &["RemoveAbility", "LayeredEffect"],
                500,
                100,
                details,
            );
        })
    };
    let (s, m) = elemental(json!([]));
    assert!(diffs(checks::static_check(&s, &m)).is_empty());
    let (s, m) = elemental(json!([{"id": 1, "grpId": 8}]));
    assert_eq!(
        diffs(checks::static_check(&s, &m)),
        [r#"Air Elemental: keywords Arena {"Flying"} ours {}"#]
    );
    // Losing only some isn't reproduced.
    let (s, m) = edited(&[], |s| {
        let details = json!({"100": 8, "sourceAbilityGRPID": 1234});
        annotate(
            s,
            80,
            &["RemoveAbility", "LayeredEffect"],
            500,
            100,
            details,
        );
    });
    assert!(matches!(
        build::classify(&s, &m).placed[&100],
        build::Placed::Proxy { .. }
    ));
}

/// Makes object 100 the card `name` (id 900042) with characteristics as Arena lists them.
fn becomes(s: &mut ArenaState, subtypes: &[&str], color: &str, pt: (i64, i64), abilities: &[u32]) {
    let abilities: Vec<Value> = abilities.iter().map(|a| json!({"grpId": a})).collect();
    for (k, v) in [
        ("grpId", json!(900042)),
        ("name", json!(7042)),
        ("subtypes", json!(subtypes)),
        ("color", json!([color])),
        ("power", json!({"value": pt.0})),
        ("toughness", json!({"value": pt.1})),
        ("uniqueAbilities", json!(abilities)),
    ] {
        set(s, 100, k, v);
    }
    s.persistent.remove(&50);
}

#[test]
fn what_a_placed_card_missed_is_placed() {
    // Every creature type (CR 702.73a), one of Arena's subtypes.
    let subtypes = ["SubType_Shapeshifter", "SubType_AllCreatureTypes"];
    let card = |name: &'static str| [(900042, name)];
    let (s, m) = edited(&card("Changeling Wayfinder"), |s| {
        becomes(s, &subtypes, "CardColor_Green", (1, 2), &[74]);
        set(s, 100, "color", json!([]));
    });
    assert!(diffs(checks::static_check(&s, &m)).is_empty());
    // A proxy has them too.
    let (s, m) = edited(&[], |s| {
        becomes(s, &subtypes, "CardColor_Green", (1, 2), &[74]);
    });
    let b = build::build(&s, &m).unwrap();
    assert!(!b.is_real(100));
    assert!(b.t.g.obj(b.ours[&100]).chars.all_creature_types);
    // Riot's choice (CR 702.136a): the haste Arena says it gives itself.
    let rogue = ["SubType_Human", "SubType_Rogue"];
    let vandal = |chose: bool| {
        edited(&card("Burning-Tree Vandal"), |s| {
            let has: &[u32] = if chose { &[175, 9] } else { &[175] };
            becomes(s, &rogue, "CardColor_Red", (2, 1), has);
            if chose {
                let types = ["AddAbility", "LayeredEffect"];
                annotate(s, 80, &types, 100, 100, json!({"grpid": 9}));
            }
        })
    };
    for chose in [true, false] {
        let (s, m) = vandal(chose);
        assert!(diffs(checks::static_check(&s, &m)).is_empty(), "{chose}");
    }
    // The city's blessing (CR 702.131c), a designation of the player's.
    let vampire = ["SubType_Vampire", "SubType_Soldier"];
    let aspirant = |blessed: bool| {
        edited(&card("Skymarcher Aspirant"), |s| {
            let has: &[u32] = if blessed { &[165, 8] } else { &[165] };
            becomes(s, &vampire, "CardColor_White", (2, 1), has);
            if blessed {
                annotate(s, 80, &["Designation"], 1, 1, json!({"DesignationType": 5}));
            }
        })
    };
    for blessed in [true, false] {
        let (s, m) = aspirant(blessed);
        assert!(diffs(checks::static_check(&s, &m)).is_empty(), "{blessed}");
    }
    // The monarch and a player's speed.
    let (s, m) = edited(&[], |s| {
        annotate(s, 80, &["Designation"], 1, 2, json!({"DesignationType": 2}));
        let speed = json!({"DesignationType": 21, "value": 3});
        annotate(s, 81, &["Designation"], 1, 1, speed);
    });
    let b = build::build(&s, &m).unwrap();
    let g = &b.t.g;
    assert_eq!(g.monarch, Some(mtg_engine::types::PlayerId(1)));
    assert_eq!((g.players[0].speed, g.players[1].speed), (Some(3), None));
}

#[test]
fn permanents_know_the_turn_they_entered() {
    // Shardmage's Rescue: "As long as this Aura entered this turn, enchanted creature has
    // hexproof." It is on the Bears (3/3 with it), entered as `then` says.
    let aura = json!({"instanceId": 120, "grpId": 900043, "type": "GameObjectType_Card",
        "zoneId": 28, "ownerSeatId": 1, "controllerSeatId": 1, "name": 7043,
        "cardTypes": ["CardType_Enchantment"], "subtypes": ["SubType_Aura"],
        "color": ["CardColor_White"], "uniqueAbilities": [{"grpId": 7}]});
    let with = |hexproof: bool, then: &[Value]| {
        let mut on = bears(3, 3);
        let has = if hexproof {
            json!([{"grpId": 10}])
        } else {
            json!([])
        };
        on["uniqueAbilities"] = has;
        let ids = [100, 101, 102, 120];
        let enters = json!({
            "zones": [{"zoneId": 28, "type": "ZoneType_Battlefield", "objectInstanceIds": ids}],
            "gameObjects": [on, aura],
            "persistentAnnotations": [ann(70, &["Attachment"], 120, &[100], json!({}))],
        });
        let mut all = vec![enters];
        all.extend(then.iter().cloned());
        let s = after(false, &all);
        let mut m = learned(&log::parse(SYNTHETIC_LOG));
        m.extra.insert(900043, "Shardmage's Rescue".into());
        diffs(checks::static_check(&s, &m))
    };
    let turn = |n: u32| json!({"turnInfo": {"phase": "Phase_Beginning", "step": "Step_Upkeep", "turnNumber": n, "activePlayer": 1}});
    let gone = [r#"Grizzly Bears: keywords Arena {} ours {"Hexproof"}"#];
    let missing = [r#"Grizzly Bears: keywords Arena {"Hexproof"} ours {}"#];
    assert!(with(true, &[]).is_empty());
    assert_eq!(with(false, &[]), gone);
    assert!(with(false, &[turn(4)]).is_empty());
    assert_eq!(with(true, &[turn(4)]), missing);
    // In a state read whole, only Arena's annotation says so.
    let zone = ann(71, &["EnteredZoneThisTurn"], 28, &[120], json!({}));
    let mut s = after(false, &[]);
    s.entered.insert(120, 0);
    assert!(!s.entered_this_turn(120));
    s.persistent
        .insert(71, std::sync::Arc::new(Annotation::from_json(&zone)));
    assert!(s.entered_this_turn(120));
}

#[test]
fn tokens_are_known_from_an_unchanged_sighting() {
    // A 1/1 Bird token, then the same with a +1/+1 counter.
    let mut token = bird(110, &[8]);
    let ids = [100, 101, 102, 110];
    let made = json!({
        "zones": [{"zoneId": 28, "type": "ZoneType_Battlefield", "objectInstanceIds": ids}],
        "gameObjects": [token, bears(2, 2)],
    });
    token["power"] = json!({"value": 2});
    token["toughness"] = json!({"value": 2});
    let types = ["ModifiedToughness", "ModifiedPower", "Counter"];
    let counter = json!({
        "gameObjects": [token],
        "persistentAnnotations": [
            ann(70, &types, 4001, &[110], json!({"counter_type": 1, "count": 1}))],
    });
    let message = |m: &Value| Item::Gre(json!({"gameStateMessage": m}));
    let look_at = |then: &[Value]| {
        let mut look = Look::default();
        log::parse(SYNTHETIC_LOG).items[..2]
            .iter()
            .for_each(|i| look.at(i));
        for (i, m) in then.iter().enumerate() {
            let mut m = m.clone();
            m["type"] = json!("GameStateType_Diff");
            m["gameStateId"] = json!(i + 2);
            m["prevGameStateId"] = json!(i + 1);
            look.at(&message(&m));
        }
        look
    };
    let about = log::About::default();
    let mut m = learned(&log::parse(SYNTHETIC_LOG));
    let mut s = after(false, &[made.clone(), counter.clone()]);
    // Never seen without the counter: what it is by itself isn't known.
    look_at(&[json!({}), counter.clone()]).learn_tokens(&about, &mut m);
    assert!(m.tokens.is_empty());
    let is_real = |s: &ArenaState, m: &CardMap| {
        matches!(
            build::classify(s, m).placed[&110],
            build::Placed::Real { .. }
        )
    };
    assert!(!is_real(&s, &m));
    look_at(&[made.clone(), counter]).learn_tokens(&about, &mut m);
    assert!(is_real(&s, &m));
    match checks::static_check(&s, &m) {
        Outcome::Passed { compared } => assert_eq!(compared, 4, "the token too"),
        o => panic!("{o:?}"),
    }
    set(&mut s, 110, "power", json!({"value": 3}));
    assert_eq!(
        diffs(checks::static_check(&s, &m)),
        ["1/1 Bird token: P/T Arena 3/2 ours 2/2"]
    );
    // Two sightings that differ (a token made with a size of its own) teach nothing, and
    // neither does an export.
    let mut big = made.clone();
    big["gameObjects"][0]["power"] = json!({"value": 5});
    look_at(&[made.clone(), big]).learn_tokens(&about, &mut m);
    assert!(!is_real(&s, &m));
    let export = log::About {
        export: true,
        ..Default::default()
    };
    let mut m = CardMap::default();
    look_at(&[made]).learn_tokens(&export, &mut m);
    assert!(m.tokens.is_empty());
}

#[test]
fn the_older_protocol_is_told_by_its_annotations() {
    let older = |text: &str| {
        let rec = log::parse(text);
        let mut look = Look::default();
        rec.items.iter().for_each(|i| look.at(i));
        look.facts(&rec.about, false).older
    };
    assert!(!older(SYNTHETIC_LOG));
    // Annotations of its own that describe the state (the counter), and no persistent ones.
    let old = SYNTHETIC_LOG
        .replace("\"persistentAnnotations\"", "\"annotations\"")
        .replace(",\"diffDeletedPersistentAnnotationIds\":[51]", "");
    assert!(older(&old));
    // A record without either isn't of the older protocol.
    assert!(!older(&old.replace("AnnotationType_", "AnnotationType_X")));
    // Its game is read with the per-message annotations: the counter is placed.
    let m = learned(&log::parse(&old));
    let g = &replay(&log::parse(&old), &m, false)[0];
    assert_eq!(g.static_checks.passed, 1, "{:?}", g.divergences);
}

#[test]
fn every_state_is_checked_until_the_game_ends() {
    let rec = log::parse(SYNTHETIC_LOG);
    let m = learned(&rec);
    let run = |text: &str, every: bool| {
        let g = replay(&log::parse(text), &m, every).swap_remove(0);
        (g.static_checks.run, g.static_more.run, g.divergences)
    };
    assert_eq!(run(SYNTHETIC_LOG, false).1, 0);
    // The declare blockers step (the Bears attacking) and the combat damage step.
    let (turns, more, divergences) = run(SYNTHETIC_LOG, true);
    assert_eq!((turns, more), (1, 2));
    assert!(divergences.is_empty(), "{divergences:?}");
    // A wrong characteristic while attacking is found.
    let wrong = SYNTHETIC_LOG.replacen("\"power\":{\"value\":3}", "\"power\":{\"value\":4}", 1);
    let (_, _, divergences) = run(&wrong, true);
    let checks: Vec<&str> = divergences.iter().map(|d| d.check).collect();
    assert_eq!(checks, ["static+", "static+", "combat"]);
    assert_eq!(
        divergences[0].diffs,
        ["Grizzly Bears: P/T Arena 4/3 ours 3/3"]
    );
    // Once a player has lost, what is left of the game isn't checked.
    let over = "\"prevGameStateId\": 2,\n          \"gameInfo\": {\"matchID\": \"m-1\", \"gameNumber\": 1, \"stage\": \"GameStage_GameOver\"},";
    let ended = SYNTHETIC_LOG.replace("\"prevGameStateId\": 2,", over);
    assert_ne!(ended, SYNTHETIC_LOG);
    assert_eq!(run(&ended, true).1, 1);
}

#[test]
fn an_attacked_planeswalkers_loyalty_is_compared() {
    // The Bears attack a planeswalker with loyalty 5 instead of the player (life 20).
    let attacked = |after: i64| {
        let names = [(900044, "Kaito, Bane of Nightmares")];
        combat_with(&names, 20, move |s: &mut ArenaState| {
            let ended = s.turn.step_name() == "CombatDamage";
            let loyalty = if ended { after } else { 5 };
            if !(ended && after == 0) {
                add(
                    s,
                    json!({"instanceId": 130, "grpId": 900044, "type": "GameObjectType_Card",
                    "ownerSeatId": 2, "controllerSeatId": 2, "name": 7044,
                    "superTypes": ["SuperType_Legendary"], "cardTypes": ["CardType_Planeswalker"],
                    "subtypes": ["SubType_Kaito"], "color": ["CardColor_Blue", "CardColor_Black"],
                    "uniqueAbilities": [{"grpId": 5}], "loyalty": {"value": loyalty}}),
                );
            }
            if s.objects[&100].get("attackInfo").is_some() {
                set(s, 100, "attackInfo", json!({"targetId": 130}));
            }
        })
        .0
    };
    let damage = |o: Outcome| {
        let mut d = diffs(o);
        d.retain(|d| !d.starts_with("life"));
        d
    };
    assert!(damage(attacked(2)).is_empty());
    assert_eq!(
        damage(attacked(3)),
        ["loyalty of Kaito, Bane of Nightmares: Arena 3, ours 2"]
    );
}

#[test]
fn a_combat_our_game_never_reaches_is_reported() {
    // With seat 2 at 0 life before the damage, our game ends first (CR 704.5a).
    let (o, _) = combat_with(&[], -3, |s| {
        s.players.get_mut(&2).unwrap()["lifeTotal"] = json!(0);
    });
    assert_eq!(diffs(o), ["our game didn't reach a combat damage step"]);
}

#[test]
fn a_known_kind_of_counter_isnt_taken_for_an_unknown_one() {
    // Moonshadow's text only names -1/-1 counters, which have a number of their own.
    let def = build::real_card("Moonshadow").unwrap();
    assert_eq!(build::only_counter_kind(&def), None);
}

/// 17lands' two lists, as made-up lines.
fn lands(m: &mut CardMap) {
    use crate::lands17::ids::{self, Ids};
    let cards = "id,expansion,name,rarity,color_identity,mana_value,types,is_booster\n\
        900001,TST,Runeclaw Bear,common,G,2,Creature - Bear,True\n\
        900060,TST,Delver of Secrets,common,U,1,Creature - Human Wizard,True\n\
        900061,TST,Insectile Aberration,common,U,0,Creature - Human Insect,False\n\
        900062,TST,Stomp,rare,R,2,Instant - Adventure,False\n\
        900063,TST,A-Elvish Visionary,common,G,2,Creature - Elf Shaman,True\n\
        900064,TST,Bird,token,,0,Creature - Bird,False\n";
    let abilities = "id,text\n\
        555001,\"When CARDNAME dies, draw a card.\"\n\
        555002,Ward {o2}\n\
        555003,\"When CARDNAME enters, draw a card.\"\n\
        555004,CARDNAME does what no card does.\n\
        555005,{oT}: Add {oG}.\n";
    for text in [cards, abilities] {
        match ids::read(text.as_bytes()).unwrap() {
            Some(Ids::Cards(c)) => m.lands.extend(c),
            Some(Ids::Abilities(a)) => m.abilities.extend(a),
            None => panic!("not read"),
        }
    }
}

#[test]
fn lands17_names_what_the_other_maps_dont() {
    let mut m = synthetic_cards();
    m.extra.insert(900063, "Elvish Visionary".into());
    lands(&mut m);
    // Another card than in the map before (Grizzly Bears), or one Arena changed: taken as
    // 17lands has it, and counted.
    assert_eq!(m.direct(900001), Some(("Runeclaw Bear", Via::Lands17)));
    assert_eq!(m.direct(900063), Some(("A-Elvish Visionary", Via::Lands17)));
    let apart: Vec<u32> = m.disputed().iter().map(|d| d.0).collect();
    assert_eq!(apart, [900001, 900063]);
    // A back face, an Adventure: the card they're of. A token's name alone says nothing.
    let of = |id: u32| m.resolve(&json!({"grpId": id}));
    let double = "Delver of Secrets // Insectile Aberration".to_string();
    assert_eq!(of(900060), Some((double.clone(), Via::Lands17)));
    assert_eq!(of(900061), Some((double, Via::OtherFace)));
    let giant = "Bonecrusher Giant // Stomp".to_string();
    assert_eq!(of(900062), Some((giant, Via::Lands17)));
    assert_eq!(of(900064), None);
}

#[test]
fn abilities_are_compared_by_their_texts() {
    // The Bears given "When this dies, draw a card" by a resolved ability.
    let run = |listed: &[u32]| {
        let (s, mut m) = edited(&[], |s| {
            let details = json!({"grpid": 555001, "sourceAbilityGRPID": 1234});
            annotate(s, 80, &["AddAbility", "LayeredEffect"], 500, 100, details);
            let list: Vec<Value> = listed.iter().map(|n| json!({"grpId": n})).collect();
            set(s, 100, "uniqueAbilities", json!(list));
            set(s, 101, "uniqueAbilities", json!([{"grpId": 555005}]));
        });
        // Without the texts, they aren't known.
        assert!(!build::build(&s, &m).unwrap().is_real(100));
        lands(&mut m);
        diffs(checks::static_check(&s, &m))
    };
    assert_eq!(run(&[555001]), [""; 0]);
    let d = run(&[555002]);
    assert!(d[0].contains(r#"only Arena: ["ward {2}"]"#), "{d:?}");
    assert!(
        d[0].contains(r#"only ours: ["when ~ dies draw a card"]"#),
        "{d:?}"
    );
    assert!(run(&[])[0].contains("only ours"));
    // An ability whose id has no text may be ours.
    assert_eq!(run(&[123456]), [""; 0]);
}

#[test]
fn tokens_with_known_ability_texts_are_rebuilt() {
    use mtg_engine::keywords::KeywordKind::Ward;
    let (s, mut m) = edited(&[], |s| {
        add(s, bird(110, &[8, 555002]));
        add(s, bird(111, &[8, 555004]));
    });
    assert!(!build::build(&s, &m).unwrap().is_real(110));
    lands(&mut m);
    let b = build::build(&s, &m).unwrap();
    assert!(b.is_real(110) && b.placed[&110].derived());
    assert!(b.t.g.obj(b.ours[&110]).has_keyword(Ward));
    // One with a text our compiler doesn't read isn't.
    assert!(!b.is_real(111));
}

#[test]
fn keyword_counters_are_placed() {
    use mtg_engine::keywords::KeywordKind::Flying;
    let (s, m) = edited(&[], |s| {
        let details = json!({"grpid": 8, "count": 1, "counter_type": 999});
        annotate(s, 80, &["AddAbility", "Counter"], 4002, 100, details);
    });
    let b = build::build(&s, &m).unwrap();
    assert!(b.t.g.obj(b.ours[&100]).has_keyword(Flying));
}

#[test]
fn attached_reconfigure_equipment_is_no_creature() {
    // Rabbit Battery attached to the Bears (CR 702.151b).
    let (s, m) = edited(&[(900070, "Rabbit Battery")], |s| {
        let battery = json!({"instanceId": 110, "grpId": 900070, "type": "GameObjectType_Card",
            "ownerSeatId": 1, "controllerSeatId": 1, "cardTypes": ["CardType_Artifact"],
            "subtypes": ["SubType_Equipment"], "color": ["CardColor_Red"], "name": 7070});
        add(s, battery);
        annotate(s, 80, &["Attachment"], 110, 100, json!({}));
    });
    let b = build::build(&s, &m).unwrap();
    assert!(!b.t.g.obj(b.ours[&110]).is_creature());
}
