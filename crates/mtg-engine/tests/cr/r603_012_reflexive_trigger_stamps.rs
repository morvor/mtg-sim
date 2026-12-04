//! CR 603.12, 611.2b: a reflexive triggered ability triggers during the resolution or
//! action that creates it, and is stamped with that moment (`Game::stamped_now`): its
//! "for as long as" period starts then, and "this turn" questions about its trigger event
//! see the events up to then. The keyword-built ones ("When you do" of exert and enlist,
//! miracle's "When you reveal this card this way", and mana's "When that mana is spent")
//! are stamped as the compiled ones are (GI22's first part).

use mtg_engine::decision::Answer;
use mtg_engine::object::StackKind;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::*;

/// The trigger-time stamps of the triggered abilities on the stack.
fn assert_stamped(t: &TestGame) {
    let stamps: Vec<Option<usize>> = t
        .g
        .stack
        .iter()
        .filter_map(|id| {
            let s = t.g.obj(*id).stack.as_ref()?;
            matches!(s.kind, StackKind::Triggered { .. })
                .then(|| s.event.as_ref().and_then(|e| e.turn_events_seen))
        })
        .collect();
    assert!(!stamps.is_empty(), "no triggered ability on the stack: {}", t.dump_log());
    for seen in stamps {
        assert!(seen.is_some_and(|n| n <= t.g.turn_events.len()), "{seen:?}");
    }
}

/// Declares `attacker` attacking P1 and stops in the declare attackers step with the
/// attack triggers on the stack.
fn declare_attacker(t: &mut TestGame, attacker: ObjectId) {
    t.set_step(P0, Step::BeginningOfCombat);
    t.answer(
        P0,
        DecisionKind::Attackers,
        Answer::Attackers(vec![(attacker, Entity::Player(P1))]),
    );
    let ok = t.g.run_until(10_000, |g| {
        g.turn.step == Step::DeclareAttackers
            && g.turn.stage == mtg_engine::turn::Stage::Priority
            && g.turn.priority == Some(P0)
    });
    assert!(ok, "attackers not declared");
    t.settle();
}

fn supported(name: &str) {
    let c = mtg_engine::card::card(name);
    assert!(c.is_fully_supported(), "{name}: {:?}", c.unsupported_text());
}

#[test]
fn exerts_when_you_do_ability_is_stamped() {
    cr!("603.12", "611.2b", "701.43a");
    // Watchful Naga: "You may exert this creature as it attacks. When you do, draw a card."
    supported("Watchful Naga");
    let mut t = TestGame::new(2);
    let naga = t.battlefield(P0, "Watchful Naga");
    t.answer_yes(P0, true);
    declare_attacker(&mut t, naga);
    assert!(t.obj_now(naga).exerted);
    assert_stamped(&t);
}

#[test]
fn enlists_when_you_do_ability_is_stamped() {
    cr!("603.12", "611.2b", "702.154a");
    // Coalition Warbrute: 3/4 enlist, trample.
    supported("Coalition Warbrute");
    let mut t = TestGame::new(2);
    let brute = t.battlefield(P0, "Coalition Warbrute");
    let bears = t.battlefield(P0, "Grizzly Bears");
    t.answer_choose(P0, &[Entity::Object(bears)]);
    declare_attacker(&mut t, brute);
    assert!(t.obj_now(bears).tapped);
    assert_stamped(&t);
}

#[test]
fn miracles_reveal_trigger_is_stamped() {
    cr!("603.12", "611.2b", "702.94a");
    supported("Temporal Mastery");
    let mut t = TestGame::new(2);
    t.library_top(P0, "Temporal Mastery");
    t.answer_yes(P0, true); // reveal
    t.g.draw_cards(P0, 1);
    t.settle();
    assert_stamped(&t);
}

#[test]
fn mana_spent_trigger_is_stamped() {
    cr!("603.12", "611.2b", "106.6");
    // Pyromancer's Goggles: "{T}: Add {R}. When that mana is spent to cast a red instant
    // or sorcery spell, copy that spell and you may choose new targets for the copy."
    supported("Pyromancer's Goggles");
    let mut t = TestGame::new(2);
    let goggles = t.battlefield(P0, "Pyromancer's Goggles");
    t.activate(P0, goggles, 0, &[]).unwrap();
    let bolt = t.hand(P0, "Lightning Bolt");
    t.cast(P0, bolt).target(P1).go();
    t.settle();
    assert_eq!(t.stack_len(), 2);
    assert_stamped(&t);
}
