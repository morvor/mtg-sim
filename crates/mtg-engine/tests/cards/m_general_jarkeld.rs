//! General Jarkeld (compiled: `Effect::SwapBlocks` of two blocked attackers).

use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::*;

#[test]
fn switches_the_blockers_of_two_attackers() {
    cr!("509.1", "506.4");
    let mut t = TestGame::new(2);
    let wurm = t.battlefield(P0, "Craw Wurm");
    let bears = t.battlefield(P0, "Grizzly Bears");
    let jarkeld = t.battlefield(P1, "General Jarkeld");
    let giant = t.battlefield(P1, "Hill Giant");
    let wall = t.battlefield(P1, "Wall of Stone");
    t.answer(
        P0,
        DecisionKind::Attackers,
        Answer::Attackers(vec![
            (wurm, Entity::Player(P1)),
            (bears, Entity::Player(P1)),
        ]),
    );
    t.answer(
        P1,
        DecisionKind::Blockers,
        Answer::Blockers(vec![(giant, wurm), (wall, bears)]),
    );
    t.advance_to(P0, Step::DeclareBlockers);
    t.activate(
        P1,
        jarkeld,
        0,
        &[Entity::Object(wurm), Entity::Object(bears)],
    )
    .unwrap();
    t.resolve_all();
    t.advance_to(P0, Step::EndOfCombat);
    // The Giant now blocked the Bears (and killed them); the Wall blocked the Wurm.
    assert!(t.in_graveyard(P0, "Grizzly Bears"));
    assert!(t.on_battlefield(giant));
    assert!(t.on_battlefield(wurm));
    assert_eq!(t.obj_now(wall).damage, 6);
}

#[test]
fn nothing_changes_if_a_blocker_couldnt_block_the_other() {
    cr!("509.1b");
    let mut t = TestGame::new(2);
    let angel = t.battlefield(P0, "Serra Angel");
    let bears = t.battlefield(P0, "Grizzly Bears");
    let jarkeld = t.battlefield(P1, "General Jarkeld");
    let hawk = t.battlefield(P1, "Wind Drake");
    let giant = t.battlefield(P1, "Hill Giant");
    t.answer(
        P0,
        DecisionKind::Attackers,
        Answer::Attackers(vec![
            (angel, Entity::Player(P1)),
            (bears, Entity::Player(P1)),
        ]),
    );
    t.answer(
        P1,
        DecisionKind::Blockers,
        Answer::Blockers(vec![(hawk, angel), (giant, bears)]),
    );
    t.advance_to(P0, Step::DeclareBlockers);
    t.activate(
        P1,
        jarkeld,
        0,
        &[Entity::Object(angel), Entity::Object(bears)],
    )
    .unwrap();
    t.resolve_all();
    // The Giant can't block the flying Angel: no switch.
    let c = t.g.combat.as_ref().unwrap();
    assert_eq!(c.blocking(hawk), vec![angel]);
    assert_eq!(c.blocking(giant), vec![bears]);
    t.advance_to(P0, Step::EndOfCombat);
    assert!(t.in_graveyard(P0, "Grizzly Bears"));
    assert!(t.in_graveyard(P1, "Wind Drake"));
    // (The Angel, blocked by the Giant, would have killed it.)
    assert!(t.on_battlefield(giant));
}

#[test]
fn the_switched_blockers_dont_block_anew() {
    cr!("509.1", "509.3a");
    ruling!(
        "General Jarkeld",
        "the creatures were already blockers and the simple change of who is blocking does not trigger such abilities"
    );
    let mut t = TestGame::new(2);
    let wurm = t.battlefield(P0, "Craw Wurm");
    let bears = t.battlefield(P0, "Grizzly Bears");
    let jarkeld = t.battlefield(P1, "General Jarkeld");
    let giant = t.battlefield(P1, "Hill Giant");
    let wall = t.battlefield(P1, "Wall of Stone");
    t.answer(
        P0,
        DecisionKind::Attackers,
        Answer::Attackers(vec![
            (wurm, Entity::Player(P1)),
            (bears, Entity::Player(P1)),
        ]),
    );
    t.answer(
        P1,
        DecisionKind::Blockers,
        Answer::Blockers(vec![(giant, wurm), (wall, bears)]),
    );
    t.advance_to(P0, Step::DeclareBlockers);
    // Blockers are declared once; the switch declares none.
    let blocks_before =
        t.g.turn_events
            .iter()
            .filter(|e| matches!(e, mtg_engine::events::Event::BlockersDeclared { .. }))
            .count();
    t.activate(
        P1,
        jarkeld,
        0,
        &[Entity::Object(wurm), Entity::Object(bears)],
    )
    .unwrap();
    t.resolve_all();
    let blocks_after =
        t.g.turn_events
            .iter()
            .filter(|e| matches!(e, mtg_engine::events::Event::BlockersDeclared { .. }))
            .count();
    assert_eq!(blocks_before, blocks_after);
    let c = t.g.combat.as_ref().unwrap();
    assert_eq!(c.blocking(giant), vec![bears]);
    assert_eq!(c.blocking(wall), vec![wurm]);
}

#[test]
fn a_blocker_tapped_since_it_blocked_isnt_switched() {
    cr!("509.1a", "506.4b");
    // Judged as Sorrow's Path's rulings judge its own exchange (its 2009-10-01 ruling "Take
    // into account whether those creatures are tapped", tested in m_sorrows_path.rs).
    interp!("could-block-judged-as-the-exchange-happens");
    let mut t = TestGame::new(2);
    let wurm = t.battlefield(P0, "Craw Wurm");
    let bears = t.battlefield(P0, "Grizzly Bears");
    let jarkeld = t.battlefield(P1, "General Jarkeld");
    let giant = t.battlefield(P1, "Hill Giant");
    let wall = t.battlefield(P1, "Wall of Stone");
    t.answer(
        P0,
        DecisionKind::Attackers,
        Answer::Attackers(vec![
            (wurm, Entity::Player(P1)),
            (bears, Entity::Player(P1)),
        ]),
    );
    t.answer(
        P1,
        DecisionKind::Blockers,
        Answer::Blockers(vec![(giant, wurm), (wall, bears)]),
    );
    t.advance_to(P0, Step::DeclareBlockers);
    // The Giant becomes tapped: it still blocks the Wurm (CR 506.4b) but couldn't block the
    // Bears, so nothing is switched.
    t.g.tap(giant);
    t.activate(
        P1,
        jarkeld,
        0,
        &[Entity::Object(wurm), Entity::Object(bears)],
    )
    .unwrap();
    t.resolve_all();
    let c = t.g.combat.as_ref().unwrap();
    assert_eq!(c.blocking(giant), vec![wurm]);
    assert_eq!(c.blocking(wall), vec![bears]);
}

#[test]
fn a_creature_with_menace_couldnt_be_blocked_by_the_others_single_blocker() {
    cr!("509.1b", "702.111b");
    interp!("could-block-judged-as-the-exchange-happens");
    let mut t = TestGame::new(2);
    // "Menace (This creature can't be blocked except by two or more creatures.)"
    let brute = t.battlefield(P0, "Boggart Brute");
    let bears = t.battlefield(P0, "Grizzly Bears");
    let jarkeld = t.battlefield(P1, "General Jarkeld");
    let w1 = t.battlefield(P1, "Wall of Stone");
    let w2 = t.battlefield(P1, "Wall of Wood");
    let giant = t.battlefield(P1, "Hill Giant");
    t.answer(
        P0,
        DecisionKind::Attackers,
        Answer::Attackers(vec![
            (brute, Entity::Player(P1)),
            (bears, Entity::Player(P1)),
        ]),
    );
    t.answer(
        P1,
        DecisionKind::Blockers,
        Answer::Blockers(vec![(w1, brute), (w2, brute), (giant, bears)]),
    );
    t.advance_to(P0, Step::DeclareBlockers);
    t.activate(
        P1,
        jarkeld,
        0,
        &[Entity::Object(brute), Entity::Object(bears)],
    )
    .unwrap();
    t.resolve_all();
    // The Giant alone couldn't block the Brute, so nothing is switched.
    let c = t.g.combat.as_ref().unwrap();
    assert_eq!(c.blocking(giant), vec![bears]);
    assert_eq!(c.blocking(w1), vec![brute]);
    assert_eq!(c.blocking(w2), vec![brute]);
}

#[test]
fn two_blockers_each_switch_with_a_creature_with_menace() {
    cr!("509.1b", "702.111b");
    interp!("could-block-judged-as-the-exchange-happens");
    let mut t = TestGame::new(2);
    let brute = t.battlefield(P0, "Boggart Brute");
    let bears = t.battlefield(P0, "Grizzly Bears");
    let jarkeld = t.battlefield(P1, "General Jarkeld");
    let b =
        ["Wall of Stone", "Wall of Wood", "Hill Giant", "Gray Ogre"].map(|n| t.battlefield(P1, n));
    t.answer(
        P0,
        DecisionKind::Attackers,
        Answer::Attackers(vec![
            (brute, Entity::Player(P1)),
            (bears, Entity::Player(P1)),
        ]),
    );
    t.answer(
        P1,
        DecisionKind::Blockers,
        Answer::Blockers(vec![
            (b[0], brute),
            (b[1], brute),
            (b[2], bears),
            (b[3], bears),
        ]),
    );
    t.advance_to(P0, Step::DeclareBlockers);
    t.activate(
        P1,
        jarkeld,
        0,
        &[Entity::Object(brute), Entity::Object(bears)],
    )
    .unwrap();
    t.resolve_all();
    let c = t.g.combat.as_ref().unwrap();
    assert_eq!(c.blocking(b[0]), vec![bears]);
    assert_eq!(c.blocking(b[1]), vec![bears]);
    assert_eq!(c.blocking(b[2]), vec![brute]);
    assert_eq!(c.blocking(b[3]), vec![brute]);
}
