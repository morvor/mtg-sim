//! Protocol version 1 compatibility (`docs/AGENT_PROTOCOL.md`, "Versioning"): a corpus
//! of version 1 messages, saved under `tests/protocol-v1/`, that must keep working for as
//! long as the engine speaks version 1.
//!
//! * `answers/*.json`: one answer per file, in every shape the protocol accepts; each
//!   must still parse to the value listed in [`expected_answers`].
//! * `messages/*.json`: the engine's messages shown in `docs/AGENT_PROTOCOL.md` (requests,
//!   an event, a game-over message), with the elided parts filled in; each must still
//!   deserialize and serialize back without losing a field.
//! * `requests/*.json`: a request of every decision kind as the engine sent it when the
//!   corpus was made; the engine's request for the same decision today must still carry
//!   every field (key path) the saved one has: a field removed or renamed breaks v1
//!   clients. (`MTG_PROTOCOL_FIXTURES=write` writes a missing file for a new kind; never
//!   rewrite an existing one to make this test pass: that's a breaking change.)
//!
//! The examples in the doc itself are exercised too: every JSON block must be contained
//! in one of `messages/*.json`, and every inline answer example must be in the answer
//! corpus.

use mtg_api::agent::GameOver;
use mtg_api::events::EventView;
use mtg_api::request::{PresentOptions, SUPPORTED_ANSWER_VERSIONS};
use mtg_api::{prepare, JsonAnswer, Request, PROTOCOL_VERSION};
use mtg_engine::decision::{Decision, PaymentOption};
use mtg_engine::testing::*;
use mtg_engine::*;
use serde_json::Value;
use std::collections::{BTreeMap, BTreeSet};
use std::path::PathBuf;

fn corpus(dir: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("tests/protocol-v1")
        .join(dir)
}

fn doc() -> String {
    std::fs::read_to_string(
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../docs/AGENT_PROTOCOL.md"),
    )
    .expect("docs/AGENT_PROTOCOL.md")
}

/// The `.json` files of a corpus directory, by file stem.
fn files(dir: &str) -> BTreeMap<String, String> {
    let mut out = BTreeMap::new();
    for e in std::fs::read_dir(corpus(dir)).expect("corpus directory") {
        let p = e.unwrap().path();
        if p.extension().is_some_and(|x| x == "json") {
            let stem = p.file_stem().unwrap().to_string_lossy().to_string();
            out.insert(stem, std::fs::read_to_string(&p).unwrap());
        }
    }
    out
}

fn ans(f: impl FnOnce(&mut JsonAnswer)) -> JsonAnswer {
    let mut a = JsonAnswer::default();
    f(&mut a);
    a
}

/// What each answer of the corpus parses to.
fn expected_answers() -> BTreeMap<&'static str, JsonAnswer> {
    let id = |n| Some(n);
    let answer = || Some("answer".to_string());
    BTreeMap::from([
        ("index", JsonAnswer::index(3)),
        (
            "index_with_id_and_type",
            ans(|a| {
                a.msg_type = answer();
                a.id = id(42);
                a.index = Some(0)
            }),
        ),
        ("indices", JsonAnswer::indices(vec![0, 2])),
        (
            "indices_attackers_with_id",
            ans(|a| {
                a.indices = Some(vec![0, 1]);
                a.id = id(97)
            }),
        ),
        (
            "indices_targets_with_id",
            ans(|a| {
                a.indices = Some(vec![1]);
                a.id = id(43)
            }),
        ),
        ("indices_empty", JsonAnswer::indices(vec![])),
        ("order", JsonAnswer::indices(vec![2, 0, 1])),
        ("number", JsonAnswer::number(2)),
        ("number_negative", JsonAnswer::number(-1)),
        ("numbers_divide", JsonAnswer::numbers(vec![2, 1])),
        ("numbers_damage", JsonAnswer::numbers(vec![4, 2])),
        (
            "numbers_damage_with_id",
            ans(|a| {
                a.numbers = Some(vec![4, 2]);
                a.id = id(593)
            }),
        ),
        ("bool_true", JsonAnswer::yes_no(true)),
        ("bool_false", JsonAnswer::yes_no(false)),
        ("yes_no_as_index", JsonAnswer::index(1)),
        ("split", JsonAnswer::split(vec![1], vec![0, 2])),
        ("split_empty", JsonAnswer::split(vec![], vec![])),
        ("text", JsonAnswer::text("Lightning Bolt")),
        ("default", JsonAnswer::default_choice()),
        (
            "with_version",
            ans(|a| {
                a.version = Some(1);
                a.index = Some(0)
            }),
        ),
        (
            "compact_no_spaces",
            ans(|a| {
                a.id = id(7);
                a.msg_type = answer();
                a.indices = Some(vec![0, 1])
            }),
        ),
        ("padded_whitespace", JsonAnswer::index(0)),
        ("null_optional_fields", JsonAnswer::index(0)),
        (
            "field_order_reversed",
            ans(|a| {
                a.index = Some(0);
                a.id = id(5);
                a.msg_type = answer()
            }),
        ),
    ])
}

#[test]
fn the_version_constant_is_the_documented_one() {
    let doc = doc();
    let line = doc
        .lines()
        .find(|l| l.starts_with("Current version:"))
        .expect("a \"Current version: **N**\" line in docs/AGENT_PROTOCOL.md");
    let n: u32 = line
        .trim_start_matches("Current version:")
        .trim()
        .trim_matches(|c: char| c == '*' || c == '.')
        .parse()
        .expect("a version number");
    assert_eq!(
        n, PROTOCOL_VERSION,
        "docs/AGENT_PROTOCOL.md and PROTOCOL_VERSION"
    );
    assert!(SUPPORTED_ANSWER_VERSIONS.contains(&PROTOCOL_VERSION));
    // The changelog has an entry for the current version.
    assert!(
        doc.contains(&format!("| {PROTOCOL_VERSION} |")),
        "a changelog row for version {PROTOCOL_VERSION}"
    );
}

#[test]
fn every_v1_answer_still_parses_to_the_same_value() {
    let expected = expected_answers();
    let got = files("answers");
    let names: BTreeSet<&str> = got.keys().map(String::as_str).collect();
    let want: BTreeSet<&str> = expected.keys().copied().collect();
    assert_eq!(names, want, "answer corpus files and expected values");
    for (name, text) in &got {
        let a = JsonAnswer::parse(text).unwrap_or_else(|e| panic!("{name}: {e}"));
        assert_eq!(&a, &expected[name.as_str()], "{name}");
    }
}

/// The documented answer forms are accepted by a decision of their kind.
#[test]
fn v1_answers_are_accepted_by_their_decisions() {
    let mut t = TestGame::new(2);
    let a = t.battlefield(P1, "Hill Giant");
    let b = t.battlefield(P1, "Grizzly Bears");
    let c = t.library_top(P0, "Forest");
    let opts = PresentOptions::default();
    let p = |d: &Decision| prepare(&t.g, P0, P0, d, 1, &opts);
    let get = |n: &str| JsonAnswer::parse(&files("answers")[n]).unwrap();
    let three = Decision::ChooseOption {
        source: None,
        prompt: "p".into(),
        options: vec!["a".into(), "b".into(), "c".into(), "d".into()],
    };
    let yn = Decision::YesNo {
        source: None,
        prompt: "p".into(),
    };
    let order = Decision::Order {
        prompt: "p".into(),
        items: vec!["a".into(), "b".into(), "c".into()],
    };
    let many = Decision::ChooseEntities {
        source: None,
        prompt: "p".into(),
        candidates: vec![Entity::Object(a), Entity::Object(b), Entity::Player(P1)],
        min: 0,
        max: 3,
    };
    let num = Decision::ChooseNumber {
        source: None,
        prompt: "p".into(),
        min: -3,
        max: 3,
    };
    let divide = Decision::Divide {
        source: c,
        total: 3,
        recipients: vec![Entity::Player(P0), Entity::Player(P1)],
        min_each: 1,
    };
    let scry = Decision::Scry {
        cards: vec![a, b, c],
    };
    let name = Decision::NameCard {
        source: None,
        prompt: "p".into(),
    };
    for (d, names) in [
        (
            &three,
            &["index", "index_with_id_and_type", "with_version"][..],
        ),
        (
            &yn,
            &["bool_true", "bool_false", "yes_no_as_index", "default"],
        ),
        (&order, &["order"]),
        (&many, &["indices", "indices_empty"]),
        (&num, &["number", "number_negative"]),
        (&divide, &["numbers_divide"]),
        (&scry, &["split"]),
        (&name, &["text"]),
    ] {
        let prepared = p(d);
        for n in names {
            let mut ans = get(n);
            if ans.id.is_some() {
                ans.id = Some(1);
            }
            prepared
                .convert(&t.g, &ans)
                .unwrap_or_else(|e| panic!("{n} for {}: {e}", prepared.request.kind));
        }
    }
}

/// Every JSON key path of `v` ("a.b[].c"), arrays collapsed.
fn key_paths(v: &Value, path: &str, out: &mut BTreeSet<String>) {
    match v {
        Value::Object(m) => {
            for (k, x) in m {
                let p = format!("{path}.{k}");
                out.insert(p.clone());
                key_paths(x, &p, out);
            }
        }
        Value::Array(a) => {
            for x in a {
                key_paths(x, &format!("{path}[]"), out);
            }
        }
        _ => {}
    }
}

fn paths(v: &Value) -> BTreeSet<String> {
    let mut s = BTreeSet::new();
    key_paths(v, "", &mut s);
    s
}

/// Deserializes an engine message by its shape and serializes it back.
fn round_trip(v: &Value) -> Result<Value, String> {
    let e = |e: serde_json::Error| e.to_string();
    match v.get("type").and_then(Value::as_str) {
        Some("decision") => {
            serde_json::to_value(serde_json::from_value::<Request>(v.clone()).map_err(e)?)
                .map_err(e)
        }
        Some("game_over") => {
            serde_json::to_value(serde_json::from_value::<GameOver>(v.clone()).map_err(e)?)
                .map_err(e)
        }
        _ => serde_json::to_value(serde_json::from_value::<EventView>(v.clone()).map_err(e)?)
            .map_err(e),
    }
}

#[test]
fn every_v1_message_still_deserializes_without_losing_a_field() {
    let msgs = files("messages");
    assert!(msgs.len() >= 7);
    for (name, text) in &msgs {
        let v: Value = serde_json::from_str(text).unwrap_or_else(|e| panic!("{name}: {e}"));
        if let Some(ver) = v.get("version") {
            assert_eq!(ver, &Value::from(1), "{name}: a version 1 message");
        }
        let back = round_trip(&v).unwrap_or_else(|e| panic!("{name}: {e}"));
        let lost: Vec<String> = paths(&v).difference(&paths(&back)).cloned().collect();
        assert!(lost.is_empty(), "{name}: fields lost: {lost:?}");
    }
}

/// The doc's examples with their elisions (`…`) removed.
fn doc_json_blocks() -> Vec<Value> {
    let doc = doc();
    let mut out = Vec::new();
    let mut rest = doc.as_str();
    while let Some(i) = rest.find("```json\n") {
        let body = &rest[i + 8..];
        let end = body.find("```").expect("closed block");
        let mut t = body[..end].replace("{…}", "{}");
        // ", …" elides list items or fields.
        while let Some(j) = t.find('…') {
            let before = t[..j].trim_end();
            let k = if before.ends_with(',') {
                before.len() - 1
            } else {
                j
            };
            t.replace_range(k..j + '…'.len_utf8(), "");
        }
        out.push(serde_json::from_str(&t).unwrap_or_else(|e| panic!("doc block: {e}\n{t}")));
        rest = &body[end + 3..];
    }
    out
}

/// Whether `small` is contained in `big`: objects by key, arrays element by element (a
/// shorter array is a prefix: the doc elides the rest).
fn contained(small: &Value, big: &Value) -> bool {
    match (small, big) {
        (Value::Object(a), Value::Object(b)) => a
            .iter()
            .all(|(k, v)| b.get(k).is_some_and(|w| contained(v, w))),
        (Value::Array(a), Value::Array(b)) => {
            a.len() <= b.len() && a.iter().zip(b).all(|(x, y)| contained(x, y))
        }
        _ => small == big,
    }
}

#[test]
fn the_docs_message_examples_are_in_the_corpus() {
    let msgs: Vec<Value> = files("messages")
        .values()
        .map(|t| serde_json::from_str(t).unwrap())
        .collect();
    let blocks = doc_json_blocks();
    assert!(blocks.len() >= 7, "the doc's JSON examples");
    for b in &blocks {
        assert!(
            msgs.iter().any(|m| contained(b, m)),
            "a JSON example of docs/AGENT_PROTOCOL.md isn't in tests/protocol-v1/messages: {b}"
        );
    }
}

#[test]
fn the_docs_answer_examples_are_in_the_corpus() {
    const ANSWER_KEYS: &[&str] = &[
        "id", "type", "version", "index", "indices", "number", "numbers", "bool", "text", "split",
        "default",
    ];
    let corpus: Vec<JsonAnswer> = files("answers")
        .values()
        .map(|t| JsonAnswer::parse(t).unwrap())
        .collect();
    let doc = doc();
    let mut n = 0;
    for span in doc.split('`').skip(1).step_by(2) {
        let Ok(Value::Object(m)) = serde_json::from_str::<Value>(span) else {
            continue;
        };
        if m.is_empty() || !m.keys().all(|k| ANSWER_KEYS.contains(&k.as_str())) {
            continue;
        }
        // `{"type": "answer"}` alone is a field, not an answer.
        if m.keys().all(|k| k == "type" || k == "id" || k == "version") {
            continue;
        }
        n += 1;
        let a = JsonAnswer::parse(span).unwrap_or_else(|e| panic!("doc answer {span}: {e}"));
        assert!(
            corpus.contains(&a),
            "the doc's answer example {span} isn't in tests/protocol-v1/answers"
        );
    }
    assert!(n >= 12, "found {n} answer examples in the doc");
}

/// A decision of every kind, as a test game asks it.
fn decisions(t: &mut TestGame) -> Vec<(&'static str, Decision)> {
    let bolt = t.hand(P0, "Lightning Bolt");
    t.lands(P0, "Mountain", 2);
    let elf = t.battlefield(P0, "Llanowar Elves");
    let wurm = t.battlefield(P0, "Craw Wurm");
    let giant = t.battlefield(P1, "Hill Giant");
    let bears = t.battlefield(P1, "Grizzly Bears");
    let top = t.library_top(P0, "Forest");
    let hand2 = t.hand(P0, "Grizzly Bears");
    let actions = t.g.legal_actions(P0);
    vec![
        ("priority", Decision::Priority { actions }),
        ("mulligan", Decision::Mulligan { mulligans_taken: 1 }),
        (
            "put_on_bottom",
            Decision::PutOnBottom {
                cards: vec![bolt, hand2],
                n: 1,
            },
        ),
        (
            "choose_modes",
            Decision::ChooseModes {
                source: bolt,
                modes: vec!["{P} Gain 1 life.".into(), "{P}{P} Draw a card.".into()],
                min: 1,
                max: 2,
                allow_repeat: false,
                available: vec![0, 1],
                pawprint_budget: Some(3),
                combinations: None,
            },
        ),
        (
            "choose_x",
            Decision::ChooseX {
                source: bolt,
                min: 0,
                max: 5,
            },
        ),
        (
            "casting_method",
            Decision::ChooseCastingMethod {
                card: bolt,
                options: vec!["normal".into(), "flashback".into()],
            },
        ),
        (
            "optional_cost",
            Decision::OptionalCost {
                source: bolt,
                name: "kicker".into(),
                repeatable: false,
                min: 0,
                max: None,
            },
        ),
        (
            "optional_cost_repeatable",
            Decision::OptionalCost {
                source: bolt,
                name: "multikicker".into(),
                repeatable: true,
                min: 0,
                max: None,
            },
        ),
        (
            "targets",
            Decision::ChooseTargets {
                source: bolt,
                text: "any target".into(),
                candidates: vec![Entity::Object(giant), Entity::Player(P1)],
                min: 1,
                max: 1,
            },
        ),
        (
            "divide",
            Decision::Divide {
                source: bolt,
                total: 3,
                recipients: vec![Entity::Object(giant), Entity::Object(bears)],
                min_each: 1,
            },
        ),
        (
            "yes_no",
            Decision::YesNo {
                source: Some(elf),
                prompt: "Draw a card?".into(),
            },
        ),
        (
            "choose",
            Decision::ChooseEntities {
                source: Some(elf),
                prompt: "Sacrifice a creature".into(),
                candidates: vec![Entity::Object(elf), Entity::Object(wurm)],
                min: 1,
                max: 1,
            },
        ),
        (
            "order",
            Decision::Order {
                prompt: "Order the triggers".into(),
                items: vec!["first".into(), "second".into()],
            },
        ),
        (
            "choose_option",
            Decision::ChooseOption {
                source: Some(elf),
                prompt: "Choose a color".into(),
                options: vec!["white".into(), "blue".into()],
            },
        ),
        (
            "choose_number",
            Decision::ChooseNumber {
                source: None,
                prompt: "Choose a number".into(),
                min: 0,
                max: 9,
            },
        ),
        (
            "name_card",
            Decision::NameCard {
                source: Some(elf),
                prompt: "Name a card".into(),
            },
        ),
        (
            "declare_attackers",
            Decision::DeclareAttackers {
                options: vec![
                    (elf, vec![Entity::Player(P1)]),
                    (wurm, vec![Entity::Player(P1)]),
                ],
            },
        ),
        (
            "declare_blockers",
            Decision::DeclareBlockers {
                options: vec![(giant, vec![elf, wurm]), (bears, vec![wurm])],
            },
        ),
        (
            "assign_combat_damage",
            Decision::AssignCombatDamage {
                creature: wurm,
                amount: 6,
                recipients: vec![
                    Entity::Object(giant),
                    Entity::Object(bears),
                    Entity::Player(P1),
                ],
                lethal: vec![3, 2],
                trample: true,
                lethal_counting_later: Some(vec![1, 1]),
            },
        ),
        ("scry", Decision::Scry { cards: vec![top] }),
        ("surveil", Decision::Surveil { cards: vec![top] }),
        (
            "replacement",
            Decision::ChooseReplacement {
                options: vec!["first effect".into(), "second effect".into()],
            },
        ),
        (
            "payment",
            Decision::ChoosePayment {
                source: Some(elf),
                prompt: "Choose how to pay {B} for Disfigure".into(),
                options: vec![
                    PaymentOption {
                        text: "1 damage from Caves of Koilos".into(),
                        life: 1,
                        takes: vec![],
                    },
                    PaymentOption {
                        text: "sacrifice Craw Wurm".into(),
                        life: 0,
                        takes: vec![wurm],
                    },
                ],
            },
        ),
    ]
}

#[test]
fn the_engine_still_sends_every_field_of_v1_requests() {
    let mut t = TestGame::new(2);
    let cases = decisions(&mut t);
    let write = std::env::var("MTG_PROTOCOL_FIXTURES").is_ok_and(|v| v == "write");
    let saved = files("requests");
    let mut missing = Vec::new();
    for (name, d) in &cases {
        let req = prepare(&t.g, P0, P0, d, 1, &PresentOptions::default()).request;
        assert_eq!(req.version, PROTOCOL_VERSION);
        let now = serde_json::to_value(&req).unwrap();
        let Some(text) = saved.get(*name) else {
            if write {
                let path = corpus("requests").join(format!("{name}.json"));
                std::fs::write(path, serde_json::to_string_pretty(&now).unwrap() + "\n").unwrap();
            } else {
                missing.push(*name);
            }
            continue;
        };
        let old: Value = serde_json::from_str(text).unwrap();
        // The saved request still deserializes, losing nothing.
        let back = round_trip(&old).unwrap_or_else(|e| panic!("{name}: {e}"));
        let lost: Vec<String> = paths(&old).difference(&paths(&back)).cloned().collect();
        assert!(lost.is_empty(), "{name}: fields lost: {lost:?}");
        // The engine's request has every field the saved one has, and the same kind and
        // answer shape.
        let gone: Vec<String> = paths(&old).difference(&paths(&now)).cloned().collect();
        assert!(
            gone.is_empty(),
            "{name}: the engine no longer sends {gone:?} (a breaking change: see the Versioning section of docs/AGENT_PROTOCOL.md)"
        );
        assert_eq!(old["kind"], now["kind"], "{name}");
        assert_eq!(old["answer"], now["answer"], "{name}");
    }
    assert!(
        missing.is_empty(),
        "no saved request for {missing:?}: run with MTG_PROTOCOL_FIXTURES=write"
    );
    // Every documented decision kind has a saved request.
    let kinds: BTreeSet<String> = saved
        .values()
        .map(|t| {
            serde_json::from_str::<Value>(t).unwrap()["kind"]
                .as_str()
                .unwrap()
                .to_string()
        })
        .collect();
    for k in [
        "priority",
        "mulligan",
        "put_on_bottom",
        "choose_modes",
        "choose_x",
        "casting_method",
        "optional_cost",
        "targets",
        "divide",
        "yes_no",
        "choose",
        "order",
        "choose_option",
        "choose_number",
        "name_card",
        "declare_attackers",
        "declare_blockers",
        "assign_combat_damage",
        "scry",
        "surveil",
        "replacement",
        "payment",
    ] {
        assert!(kinds.contains(k) || write, "no saved request of kind {k}");
    }
}
