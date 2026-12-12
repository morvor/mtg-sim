//! CR 510.1b, 506.4c: Thorn Elemental ("You may have this creature assign its combat damage
//! as though it weren't blocked.") attacking a planeswalker that has left the battlefield
//! still has the choice: as though unblocked it isn't attacking anything, so it assigns no
//! combat damage (510.1b); otherwise it assigns its damage to its blockers (510.1c). With
//! its blockers gone too, both answers assign nothing, and the player is still asked.

use crate::r506_common::{block, declare, go_to};
use mtg_engine::decision::Decision;
use mtg_engine::object::Zone;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::*;

/// Thorn Elemental attacks Jace Beleren, Grizzly Bears blocks it, Jace leaves (and the
/// Bears too, with `bears_leave`); P0 answers `unblocked` at combat damage. Returns the
/// game, the Bears and whether P0 was asked.
fn thorn_attacking_a_planeswalker_that_left_with(
    unblocked: bool,
    bears_leave: bool,
) -> (TestGame, ObjectId, bool) {
    let mut t = TestGame::new(2);
    let thorn = t.battlefield(P0, "Thorn Elemental");
    let jace = t.battlefield(P1, "Jace Beleren");
    let bears = t.battlefield(P1, "Grizzly Bears");
    t.set_step(P0, Step::BeginningOfCombat);
    declare(&mut t, &[(thorn, Entity::Object(jace))]);
    block(&mut t, P1, &[(bears, thorn)]);
    go_to(&mut t, Step::DeclareBlockers);
    let leaving = if bears_leave {
        vec![jace, bears]
    } else {
        vec![jace]
    };
    for o in leaving {
        t.g.move_object(
            o,
            Zone::Graveyard(P1),
            mtg_engine::events::MoveCause::Effect,
            None,
        );
    }
    t.g.recompute();
    t.g.flush_events();
    assert!(t.g.is_attacking(thorn));
    t.answer_yes(P0, unblocked);
    let from = t.asked().len();
    go_to(&mut t, Step::CombatDamage);
    t.settle();
    let asked = t.asked()[from..].iter().any(|(p, d)| {
        *p == P0
            && matches!(d, Decision::YesNo { prompt, .. } if prompt.contains("weren't blocked"))
    });
    (t, bears, asked)
}

fn thorn_attacking_a_planeswalker_that_left(unblocked: bool) -> (TestGame, ObjectId, bool) {
    thorn_attacking_a_planeswalker_that_left_with(unblocked, false)
}

#[test]
fn thorn_elemental_attacking_a_planeswalker_that_left_may_assign_no_damage() {
    cr!("510.1b", "506.4c");
    ruling!(
        "Thorn Elemental",
        "When assigning combat damage, you choose whether you want to assign all damage to blocking creatures, or if you want to assign all of it to the player or planeswalker this creature is attacking."
    );
    let (t, bears, asked) = thorn_attacking_a_planeswalker_that_left(true);
    assert!(asked, "the choice is offered");
    assert!(t.on_battlefield(bears), "{}", t.dump_log());
    assert_eq!(t.obj_now(bears).damage, 0);
    assert_eq!(t.life(P1), 20);
}

#[test]
fn thorn_elemental_attacking_a_planeswalker_that_left_may_damage_its_blocker() {
    cr!("510.1c", "506.4c");
    let (t, _, asked) = thorn_attacking_a_planeswalker_that_left(false);
    assert!(asked);
    assert!(t.in_graveyard(P1, "Grizzly Bears"), "{}", t.dump_log());
    assert_eq!(t.life(P1), 20);
}

#[test]
fn thorn_elemental_blocked_by_nothing_and_attacking_nothing_is_still_asked() {
    cr!("510.1b", "510.1c", "506.4c");
    interp!("questions-only-for-a-choice");
    // Jace and the Bears both left: either answer assigns no combat damage, and the
    // choice is still the player's.
    for unblocked in [true, false] {
        let (t, _, asked) = thorn_attacking_a_planeswalker_that_left_with(unblocked, true);
        assert!(asked, "unblocked={unblocked}");
        assert_eq!(t.life(P1), 20);
        assert!(
            !t.g.turn_events
                .iter()
                .any(|e| matches!(e, mtg_engine::events::Event::Damage { .. })),
            "{}",
            t.dump_log()
        );
    }
}
