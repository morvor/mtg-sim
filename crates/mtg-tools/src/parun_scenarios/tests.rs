//! The reader on small scenarios of our own in Parun's format: what it makes of each construct,
//! and that what it can't say is refused by name.

use super::read::read;
use crate::scenario::exact::play;
use crate::scenario::timeline::*;
use crate::scenario::Step;

/// A scenario of Ann (these cards) and Bob in Ann's first main phase.
fn scenario(ann: &str, timeline: &str) -> String {
    format!(
        r#"{{"board": {{"active": "ann", "step": "PrecombatMain", "seats": [
            {{"name": "ann", {ann}}}, {{"name": "bob", "life": 9}}]}},
            "timeline": [{timeline}]}}"#
    )
}

fn entry(what: &str) -> String {
    format!(r#"{{"turn": 1, "step": "PrecombatMain", "player": "ann", {what}}}"#)
}

fn entries(v: &[&str]) -> String {
    let v: Vec<String> = v.iter().map(|e| entry(e)).collect();
    v.join(",")
}

const SHOCK: &str = r#""manaPool": "R", "hand": [{"card": "Shock", "label": "s"}]"#;

fn outcome(json: &str) -> Vec<String> {
    let t = read(json).unwrap_or_else(|e| panic!("{e}: {json}"));
    let o = play(&t, Default::default()).expect("a scenario that can be played");
    o.failures
}

#[test]
fn a_spell_with_its_checks() {
    let line = |life: i32| {
        let life = format!(r#""check": {{"Life": {{"player": "bob", "life": {life}}}}}"#);
        entries(&[
            r#""do": {"Cast": {"object": "$s", "targets": ["$bob"]}}"#,
            r#""check": {"View": {"of": "Stack", "is": ["Shock"]}}"#,
            r#""do": "Pass""#,
            &life,
        ])
    };
    assert_eq!(outcome(&scenario(SHOCK, &line(7))), Vec::<String>::new());
    let wrong = outcome(&scenario(SHOCK, &line(8)));
    assert!(wrong[0].contains("expected 8, got 7"), "{wrong:?}");
}

#[test]
fn a_refusal() {
    let line = |target: &str| {
        entry(&format!(
            r#""refuse": {{"Cast": {{"object": "$s", "targets": ["{target}"]}}}}"#
        ))
    };
    let land = format!(r#"{SHOCK}, "battlefield": [{{"card": "Forest", "label": "f"}}]"#);
    assert_eq!(outcome(&scenario(&land, &line("$f"))), Vec::<String>::new());
    let allowed = outcome(&scenario(&land, &line("$bob")));
    assert!(allowed[0].contains("isn't refused"), "{allowed:?}");
}

#[test]
fn what_it_makes_of_an_entry() {
    let line = entries(&[
        r#""do": {"Answer": {"prompt": "ChooseScry", "with": [["$a"], ["$b"]]}}"#,
        r#""do": {"Answer": {"prompt": "RollDie", "with": 4}}"#,
        r#""check": {"Tapped": {"object": "Forest#2", "tapped": true}}"#,
    ]);
    let t = read(&scenario(SHOCK, &line)).expect("a scenario it can read");
    let label = |l: &str| Ref::Label(l.into());
    let look = Said::Split(vec![label("a")], vec![label("b")]);
    let want = [
        What::Do(Move::Say(Topic::Look, look)),
        What::Do(Move::Say(Topic::Die, Said::Number(4))),
        What::Check(Fact::Tapped(Ref::Named("Forest".into(), 2), true)),
    ];
    let got: Vec<What> = t.entries.iter().map(|e| e.what.clone()).collect();
    assert_eq!(got, want);
    assert!(t
        .entries
        .iter()
        .all(|e| (e.turn, e.step, e.player) == (1, Step::PrecombatMain, 0)));
    assert_eq!((t.board.players[0].life, t.board.players[1].life), (20, 9));
}

#[test]
fn what_it_cant_say_is_named() {
    let err = |ann: &str, line: &str| match read(&scenario(ann, line)) {
        Ok(_) => "read".to_string(),
        Err(e) => e,
    };
    let view = entry(r#""check": {"View": {"of": "Horoscope", "is": []}}"#);
    assert_eq!(err(SHOCK, &view), "view Horoscope");
    assert_eq!(err(r#""stickerSheets": ["A"]"#, ""), "seat: stickerSheets");
    assert_eq!(
        read(r#"{"game": {}}"#).err().as_deref(),
        Some("starts with a game's setup")
    );
}

/// An answer it can't read stops a scenario only if the game asks for it.
#[test]
fn an_unread_answer_nobody_needs() {
    let odd = r#""do": {"Answer": {"prompt": "ChooseHat", "with": 1}}"#;
    let check = r#""check": {"Life": {"player": "bob", "life": 9}}"#;
    assert_eq!(
        outcome(&scenario(SHOCK, &entries(&[odd, check]))),
        Vec::<String>::new()
    );
    let t = read(&scenario(SHOCK, &entries(&[odd]))).expect("a scenario it can read");
    let o = play(&t, Default::default()).expect("a scenario that can be played");
    assert!(!o.loose.is_empty());
}

#[test]
fn a_question_a_blessing_and_a_trigger_without_a_source() {
    let line = entries(&[
        r#""check": {"View": {"of": "Prompt", "is": {"kind": "ChooseDiscard",
            "offer": {"from": ["$s", "Forest"], "count": 1}}}}"#,
        r#""check": {"View": {"of": "Designations", "player": "ann", "is": ["CitysBlessing"]}}"#,
        r#""do": {"OrderTriggers": [null, "$s"]}"#,
    ]);
    let t = read(&scenario(SHOCK, &line)).expect("a scenario it can read");
    let s = Ref::Label("s".into());
    let want = [
        What::Check(Fact::Question(Asked::Among {
            of: vec![s.clone(), Ref::Named("Forest".into(), 1)],
            least: Some(1),
            most: Some(1),
        })),
        What::Check(Fact::PlayerDesignations(0, vec!["CitysBlessing".into()])),
        What::Do(Move::Say(
            Topic::OrderTriggers,
            Said::Ordered(vec![Ref::NoSource, s]),
        )),
    ];
    let got: Vec<What> = t.entries.into_iter().map(|e| e.what).collect();
    assert_eq!(got, want);
}
