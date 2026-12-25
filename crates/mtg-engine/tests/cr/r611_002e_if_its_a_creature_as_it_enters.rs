//! CR 611.2e with a condition about the permanent itself: "Whenever a creature an opponent
//! controls dies, you may pay {1}{B}. If you do, return that card to the battlefield under your
//! control. If it's a creature, it's a Zombie in addition to its other creature types." (Lim-Dûl
//! the Necromancer). The creature enters as a Zombie; a permanent that isn't a creature as it
//! enters is never made one.

use crate::r614_audit_common::*;
use mtg_engine::decision::Answer;
use mtg_engine::testing::*;
use mtg_engine::*;

const LIM_DUL: &str = "Lim-Dûl the Necromancer";

/// P0 controls Lim-Dûl, and two Swamps to pay for its ability with.
fn lim_dul() -> TestGame {
    supported(LIM_DUL);
    let mut t = TestGame::new(2);
    t.battlefield(P0, LIM_DUL);
    t.lands(P0, "Swamp", 2);
    t.answer_yes(P0, true);
    t
}

/// `id` dies, with Lim-Dûl's ability waiting on the stack.
fn dies(t: &mut TestGame, id: ObjectId) {
    t.g.destroy(id, None);
    t.settle();
    assert_eq!(t.stack_len(), 1);
}

/// "Whenever this creature or another Zombie enters, all non-Zombie creatures get -1/-1 until
/// end of turn." (Noxious Ghoul) sees a Zombie enter.
#[test]
fn the_creature_lim_dul_returns_enters_as_a_zombie() {
    cr!("611.2e", "603.6a");
    let mut t = lim_dul();
    t.battlefield(P0, "Noxious Ghoul");
    let bears = t.battlefield(P1, "Grizzly Bears");
    let giant = t.battlefield(P1, "Hill Giant");
    dies(&mut t, bears);
    t.resolve_all();
    let bears = t.g.current(bears);
    assert_eq!(t.obj_now(bears).controller, P0);
    assert!(t.obj_now(bears).chars.has_subtype("Zombie"));
    assert!(t.obj_now(bears).chars.has_subtype("Bear"));
    // The Ghoul's -1/-1, on the creatures that aren't Zombies only.
    assert_eq!(t.pt(giant), (2, 2));
    assert_eq!(t.pt(bears), (2, 2));
}

/// Metallic Mimic naming Zombie: "Each other creature you control of the chosen type enters
/// with an additional +1/+1 counter on it." applies to the creature as it would exist on the
/// battlefield (CR 614.12).
#[test]
fn the_creature_lim_dul_returns_enters_with_the_counter_zombies_enter_with() {
    cr!("611.2e", "614.12");
    let mut t = lim_dul();
    let zombie = mtg_engine::types::subtype_lists()
        .creature
        .iter()
        .position(|x| x == "Zombie")
        .expect("Zombie is a creature type");
    t.answer(P0, DecisionKind::Option, Answer::Index(zombie));
    t.enter(P0, "Metallic Mimic");
    t.settle();
    let bears = t.battlefield(P1, "Grizzly Bears");
    dies(&mut t, bears);
    t.resolve_all();
    let bears = t.g.current(bears);
    assert_eq!(plus_counters(&t, bears), 1);
}

/// Obsidian Battle-Axe (Kindred Artifact — Warrior Equipment), a creature under March of the
/// Machines, dies. Kindred cards have creature types (CR 308.1), but if March of the Machines
/// is gone as the ability resolves, the Axe isn't a creature as it enters: it isn't a Zombie,
/// and doesn't become one when another March of the Machines makes it a creature.
#[test]
fn a_kindred_card_that_enters_as_no_creature_is_never_a_zombie() {
    cr!("611.2e", "308.1", "205.3d");
    interp!("subtype-gained-only-if-it-corresponds-as-the-effect-begins");
    for march_stays in [true, false] {
        let mut t = lim_dul();
        let march = t.battlefield(P1, "March of the Machines");
        let axe = t.battlefield(P1, "Obsidian Battle-Axe");
        t.settle();
        assert!(t.obj_now(axe).is_creature());
        dies(&mut t, axe);
        if !march_stays {
            t.g.destroy(march, None);
            t.settle();
        }
        t.resolve_all();
        let axe = t.g.current(axe);
        assert_eq!(t.obj_now(axe).controller, P0);
        assert_eq!(t.obj_now(axe).is_creature(), march_stays);
        assert_eq!(t.obj_now(axe).chars.has_subtype("Zombie"), march_stays);
        t.battlefield(P1, "March of the Machines");
        t.settle();
        assert!(t.obj_now(axe).is_creature());
        assert_eq!(t.obj_now(axe).chars.has_subtype("Zombie"), march_stays);
        assert!(t.obj_now(axe).chars.has_subtype("Warrior"));
    }
}
