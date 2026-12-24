//! CR 613.8a: an effect also depends on one that would change "what it does to any of the things
//! it applies to": whom "You control enchanted creature" gives the creature to, and which
//! creature types Duplicant has from the card exiled with it.

use crate::r613_audit_common::*;
use mtg_engine::testing::*;
use mtg_engine::*;

/// `name` on the battlefield under `p`'s control, attached to `to`.
fn aura_on(t: &mut TestGame, p: PlayerId, name: &str, to: ObjectId) -> ObjectId {
    let aura = t.battlefield(p, name);
    assert!(t.g.attach(aura, Entity::Object(to)));
    t.g.recompute();
    aura
}

#[test]
fn a_control_aura_waits_for_the_one_enchanting_it() {
    // Control Magic on the Bears, Confiscate on Control Magic, Confiscate on that Confiscate:
    // each gives what it enchants to its own controller, so it depends on the younger one that
    // enchants it.
    cr!("613.8a", "613.8b", "613.1b");
    let mut t = TestGame::new(3);
    let bears = t.battlefield(P1, "Grizzly Bears");
    let first = aura_on(&mut t, P0, "Control Magic", bears);
    assert_eq!(controller(&t, bears), P0);
    let second = aura_on(&mut t, P1, "Confiscate", first);
    assert_eq!([first, bears].map(|o| controller(&t, o)), [P1; 2]);
    let third = aura_on(&mut t, P2, "Confiscate", second);
    assert_eq!([second, first, bears].map(|o| controller(&t, o)), [P2; 3]);
    assert_eq!(controller(&t, third), P2);
}

#[test]
fn control_auras_on_each_other_apply_in_timestamp_order() {
    // P1's Confiscate enchants P0's, which is then moved onto P1's and has the newer timestamp.
    // Each depends on the other, so P1's applies first: P1 controls P0's, which then gives P1's
    // to the same player.
    cr!("613.8b", "613.8a", "613.7e", "613.1b");
    interp!("dependency-loop-starts-with-its-oldest-member");
    let mut t = TestGame::new(2);
    let moved = t.battlefield(P0, "Confiscate");
    let older = aura_on(&mut t, P1, "Confiscate", moved);
    assert!(t.g.attach(moved, Entity::Object(older)));
    t.g.recompute();
    assert_eq!([older, moved].map(|o| controller(&t, o)), [P1; 2]);
}

#[test]
fn duplicants_creature_types_wait_for_what_changes_the_exiled_cards() {
    // "... this creature has the power, toughness, and creature types of the last creature card
    // exiled with it": which types those are is what the other effect changes, whichever of the
    // two is older.
    cr!("613.8a", "613.8b", "613.1d");
    ruling!(
        "Duplicant",
        "Duplicant's base power and toughness change to the imprinted card's power and toughness"
    );
    for name in ["Arcane Adaptation", "Maskwood Nexus"] {
        for later in [false, true] {
            let mut t = TestGame::new(2);
            let bears = t.battlefield(P0, "Grizzly Bears");
            let enter = |t: &mut TestGame| {
                if name == "Arcane Adaptation" {
                    choose_creature_type(t, P0, "Goblin");
                }
                t.enter(P0, name);
                t.resolve_all();
            };
            if !later {
                enter(&mut t);
            }
            t.answer_targets(P1, &[bears.into()]);
            t.answer_yes(P1, true);
            let dup = t.enter(P1, "Duplicant");
            t.resolve_all();
            if later {
                enter(&mut t);
            }
            t.g.recompute();
            assert!(t.in_exile("Grizzly Bears"));
            assert_eq!(t.pt(dup), (2, 2));
            for ty in ["Bear", "Goblin", "Shapeshifter"] {
                assert!(has_subtype(&t, dup, ty), "{name}, later: {later}: {ty}");
            }
            let every_type = name == "Maskwood Nexus";
            assert_eq!(has_subtype(&t, dup, "Elf"), every_type, "later: {later}");
        }
    }
}
