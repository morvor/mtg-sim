//! The JSON input format (README): the example file, and round trips.
mod common;
use common::*;
use mtg_data::cr;

#[test]
fn example_file_settles() {
    cr!("704.3", "704.5a", "704.5j", "704.5g", "800.4a", "603.3b");
    let text = include_str!("fixtures/example.json");
    let out: Output = serde_json::from_str(&settle_json(text).unwrap()).unwrap();
    let r = &out.result;
    // First check: player 2 loses (0 life), Grizzly Bears is destroyed, the legend rule
    // (player 3 keeps 11); then player 2 leaves the game, taking the Bears' new object.
    let c = checks(r);
    let mut first = rules(&c[0]);
    first.sort();
    assert_eq!(
        first,
        vec!["704.5a", "704.5g", "704.5j", "800.4a", "800.4a"]
    );
    // Second check: the Isamaru token in the graveyard ceases to exist.
    assert_eq!(rules(&c[1]), vec!["704.5d"]);
    // Blood Artist triggered for the Bears and for the Isamaru token; with the earlier
    // trigger, player 1 ordered them [1, 0, 2].
    assert_eq!(
        stack_labels(&out.state),
        vec!["Blood Artist", "earlier trigger", "Blood Artist"]
    );
    assert_eq!(r.priority, Some(1));
    assert!(r.decisions.iter().all(|d| !d.fallback));
    assert!(r.game_over.is_none());
}

#[test]
fn state_round_trips_through_json() {
    let mut s = game(3);
    s.variant.commander = true;
    s.objects.push(statics(
        trigger(
            legendary(creature(1, "Thing", P1, 2, 2)),
            "t",
            TriggerEvent::State {
                condition: StateCondition::YouControlNo {
                    filter: creatures(),
                },
            },
        ),
        vec![
            StaticEffect::CantLose,
            StaticEffect::LegendRuleDoesntApply { affects: filter() },
        ],
    ));
    s.objects.push(aura(
        2,
        "Curse",
        P2,
        Enchant::Player(Rel::Opponent),
        Attachment::Player(P1),
    ));
    s.pending_triggers.push(PendingTrigger {
        source: 1,
        controller: P1,
        label: "x".into(),
        kind: AbilityKind::Chapter {
            chapter: 2,
            final_chapter: false,
        },
        ..PendingTrigger::default()
    });
    let json = serde_json::to_string(&s).unwrap();
    let back: State = serde_json::from_str(&json).unwrap();
    assert_eq!(back, s);
    // And a settled result serializes too.
    let out = run_input(Input {
        mode: Mode::Settle,
        state: s,
        answers: vec![],
    });
    let text = serde_json::to_string(&out).unwrap();
    let back: Output = serde_json::from_str(&text).unwrap();
    assert_eq!(back, out);
}

#[test]
fn check_mode_performs_one_check() {
    cr!("704.3");
    let mut s = game(2);
    let mut tok = creature(1, "Token", P1, 1, 0);
    tok.token = true;
    s.objects.push(tok);
    let out = run_input(Input {
        mode: Mode::Check,
        state: s,
        answers: vec![],
    });
    // One check: the token died; it still exists in the graveyard until the next check.
    assert_eq!(out.result.checks, 1);
    assert_eq!(zone(&out.state, "Token"), Zone::Graveyard);
}

fn run_input(i: Input) -> Output {
    mtg_settle_ref::run(i)
}
