//! Tolarian Contempt: "At the beginning of your end step, for each opponent, choose up to
//! one target creature they control with a rejection counter on it. That creature's owner
//! puts it on their choice of the top or bottom of their library." Each chosen creature's
//! owner chooses for that creature, and the creatures are put there at the same time
//! (CR 608.2f), so an owner arranges those going to the same position (CR 401.4). Until the
//! review of gaps-fixes-1, the first owner's one choice moved every chosen creature.

use crate::r_s01_common::supported;
use mtg_engine::decision::{Answer, Decision};
use mtg_engine::object::Zone;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::*;

/// The names in `p`'s library, top first.
fn library(t: &TestGame, p: PlayerId) -> Vec<String> {
    t.g.players[p.idx()]
        .library
        .iter()
        .rev()
        .map(|o| t.g.obj(*o).chars.name.to_string())
        .collect()
}

/// The players asked to choose the top or the bottom since `from`.
fn top_or_bottom_choosers(t: &TestGame, from: usize) -> Vec<PlayerId> {
    t.asked()[from..]
        .iter()
        .filter(|(_, d)| {
            matches!(d, Decision::ChooseOption { options, .. }
                if options.iter().any(|o| o.contains("Top of library")))
        })
        .map(|(p, _)| *p)
        .collect()
}

/// P0 controls Tolarian Contempt; `creatures` (each controlled by the player given, with
/// its owner) have rejection counters; P0 targets one for each opponent.
fn setup(creatures: &[(&str, PlayerId, PlayerId)]) -> (TestGame, Vec<ObjectId>) {
    let mut t = TestGame::new(3);
    t.battlefield(P0, "Tolarian Contempt");
    let mut ids = Vec::new();
    for (name, controller, owner) in creatures {
        let c = t.battlefield(*controller, name);
        t.g.obj_mut(c).owner = *owner;
        t.g.obj_mut(c).counters.insert("rejection".into(), 1);
        ids.push(c);
    }
    t.g.dirty = true;
    for p in [P1, P2] {
        t.library_top(p, "Island");
    }
    t.set_step(P0, Step::PostcombatMain);
    for c in &ids {
        t.answer_targets(P0, &[Entity::Object(*c)]);
    }
    (t, ids)
}

#[test]
fn each_rejected_creatures_owner_chooses_top_or_bottom_for_it() {
    cr!("101.4", "608.2c", "608.2e");
    ruling!(
        "Tolarian Contempt",
        "Each affected creature's owner chooses whether to put it on the top or bottom of their library."
    );
    supported("Tolarian Contempt");
    // P1's Grizzly Bears and P2's Hill Giant: P1 chooses the bottom, P2 the top.
    let (mut t, _) = setup(&[("Grizzly Bears", P1, P1), ("Hill Giant", P2, P2)]);
    t.answer(P1, DecisionKind::Option, Answer::Index(1));
    t.answer(P2, DecisionKind::Option, Answer::Index(0));
    let from = t.asked().len();
    t.advance_to(P0, Step::End);
    t.resolve_all();
    assert_eq!(top_or_bottom_choosers(&t, from), vec![P1, P2]);
    let p1 = library(&t, P1);
    let p2 = library(&t, P2);
    assert_eq!(
        p1.last().map(String::as_str),
        Some("Grizzly Bears"),
        "{p1:?}"
    );
    assert_eq!(p2.first().map(String::as_str), Some("Hill Giant"), "{p2:?}");
}

#[test]
fn an_owner_of_two_rejected_creatures_chooses_for_each() {
    cr!("608.2f", "608.2c");
    ruling!(
        "Tolarian Contempt",
        "Each affected creature's owner chooses whether to put it on the top or bottom of their library."
    );
    // P1 owns the Grizzly Bears it controls and the Hill Giant P2 controls: P1 chooses the
    // bottom for the first one it's asked about and the top for the other.
    let (mut t, ids) = setup(&[("Grizzly Bears", P1, P1), ("Hill Giant", P2, P1)]);
    t.answer(P1, DecisionKind::Option, Answer::Index(1));
    t.answer(P1, DecisionKind::Option, Answer::Index(0));
    let from = t.asked().len();
    t.advance_to(P0, Step::End);
    t.resolve_all();
    assert_eq!(top_or_bottom_choosers(&t, from), vec![P1, P1]);
    for c in ids {
        assert!(matches!(t.zone(t.g.current(c)), Zone::Library(p) if p == P1));
    }
    // One on top, the other on the bottom.
    let lib = library(&t, P1);
    let ends = [lib.first().cloned(), lib.last().cloned()];
    let mut ends: Vec<String> = ends.into_iter().flatten().collect();
    ends.sort();
    assert_eq!(ends, vec!["Grizzly Bears", "Hill Giant"], "{lib:?}");
}
