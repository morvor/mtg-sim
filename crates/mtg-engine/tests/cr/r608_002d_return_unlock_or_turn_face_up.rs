//! CR 608.2d: of the instructions an ability has a player choose between, one that can't be
//! carried out can't be chosen: returning a card when there is none to return and unlocking a
//! locked door when no door is locked (Ghostly Dancers), turning a face-up creature face up (Staff
//! Room). Found by the review of item rulings-notes-1, which looked for the siblings of Cloak and
//! Dagger's options (`tests/rulings/r_notes1_targets.rs`).

use crate::r603_audit_common::supported;
use mtg_engine::object::Zone;
use mtg_engine::testing::*;
use mtg_engine::types::counters;
use mtg_engine::*;

/// The option choices P0 was asked since decision `from`: how many options each had.
fn options_asked(t: &TestGame, from: usize) -> Vec<usize> {
    (t.asked()[from..].iter())
        .filter_map(|(p, d)| match d {
            Decision::ChooseOption { options, .. } if *p == P0 => Some(options.len()),
            _ => None,
        })
        .collect()
}

#[test]
fn ghostly_dancers_do_the_one_thing_there_is_to_do() {
    cr!("608.2d", "709.5f");
    interp!("impossible-choice-options-not-offered");
    ruling!(
        "Experimental Lab // Staff Room",
        "You can't choose to unlock a door that's already unlocked with such an ability."
    );
    // "When this creature enters, return an enchantment card from your graveyard to your hand or
    // unlock a locked door of a Room you control."
    const DANCERS: &str = "Ghostly Dancers";
    const ROOM: &str = "Dazzling Theater // Prop Room";
    supported(DANCERS);
    supported(ROOM);
    // Whether there is an enchantment card in the graveyard, and how many of the Room's doors are
    // locked (none: it isn't there).
    for card in [true, false] {
        for (room, locked) in [(true, 1), (true, 0), (false, 0)] {
            for choice in [0, 1] {
                let mut t = TestGame::new(2);
                let anthem = card.then(|| t.graveyard(P0, "Glorious Anthem"));
                // Not an enchantment card; another player's; another player's Room.
                t.graveyard(P0, "Grizzly Bears");
                t.graveyard(P1, "Glorious Anthem");
                t.battlefield(P1, ROOM);
                let room = room.then(|| {
                    let room = t.battlefield(P0, ROOM);
                    for door in 0..2 - locked {
                        mtg_engine::rooms::unlock(&mut t.g, room, door, P0);
                    }
                    t.resolve_all();
                    let doors = mtg_engine::rooms::unlocked(&t.g, room);
                    assert_eq!(doors, [true, locked == 0]);
                    room
                });
                t.enter(P0, DANCERS);
                t.settle();
                assert_eq!(t.stack_len(), 1);
                let from = t.asked().len();
                let can = [card, locked > 0];
                if can == [true, true] {
                    t.answer(P0, DecisionKind::Option, Answer::Index(choice));
                }
                t.resolve_all();
                let asked = options_asked(&t, from);
                let returned = anthem.is_some_and(|c| t.zone(t.g.current(c)) == Zone::Hand(P0));
                let unlocked =
                    locked > 0 && mtg_engine::rooms::unlocked(&t.g, room.unwrap()) == [true, true];
                let case = format!("{card} {locked} {choice}: {}", t.dump_log());
                match can {
                    [true, true] => {
                        assert_eq!(asked, [2], "{case}");
                        assert_eq!([returned, unlocked], [choice == 0, choice == 1], "{case}");
                    }
                    _ => {
                        assert_eq!([returned, unlocked], can, "{case}");
                        // With neither possible the choice makes no difference.
                        assert!(can == [false, false] || asked.is_empty(), "{case}");
                    }
                }
            }
        }
    }
}

#[test]
fn a_face_up_creature_cant_be_turned_face_up() {
    cr!("608.2d", "708.8");
    interp!("impossible-choice-options-not-offered");
    // Staff Room: "Whenever a creature you control deals combat damage to a player, turn that
    // creature face up or put a +1/+1 counter on it."
    const LAB: &str = "Experimental Lab // Staff Room";
    supported(LAB);
    for face_down in [false, true] {
        for choice in [0, 1] {
            let mut t = TestGame::new(2);
            let room = t.battlefield(P0, LAB);
            mtg_engine::rooms::unlock(&mut t.g, room, 1, P0);
            t.settle();
            let bears = t.battlefield(P0, "Grizzly Bears");
            if face_down {
                mtg_engine::facedown::turn_face_down(&mut t.g, bears);
                t.settle();
            }
            assert_eq!(t.obj_now(bears).face_down, face_down);
            if face_down {
                t.answer(P0, DecisionKind::Option, Answer::Index(choice));
            }
            let from = t.asked().len();
            t.attack(&[(bears, P1.into())], &[]);
            assert_eq!(t.life(P1), 18);
            let asked = options_asked(&t, from);
            assert_eq!(asked, if face_down { vec![2] } else { vec![] });
            let counter = !face_down || choice == 1;
            assert_eq!(t.counters(bears, counters::PLUS1), u32::from(counter));
            assert_eq!(t.obj_now(bears).face_down, face_down && choice == 1);
        }
    }
}
