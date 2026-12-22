//! Homura, Human Ascendant (formerly hand-written; compiled by `src/oracle/patterns/return_flipped.rs`).

use mtg_engine::object::FaceState;
use mtg_engine::testing::*;
use mtg_engine::*;

#[test]
fn returns_flipped_when_it_dies() {
    cr!("710.2", "603.6c");
    let mut t = TestGame::new(2);
    let h = t.battlefield(P0, "Homura, Human Ascendant // Homura's Essence");
    let bear = t.battlefield(P0, "Grizzly Bears");
    t.g.destroy(h, None);
    t.resolve_all();
    let e = t.named_on_battlefield("Homura's Essence");
    assert_eq!(e.len(), 1);
    let o = t.g.obj(e[0]);
    assert!(o.flipped);
    assert_eq!(o.face, FaceState::Flipped);
    assert_eq!(o.controller, P0);
    // Homura's Essence: creatures you control get +2/+2.
    assert_eq!(t.pt(bear), (4, 4));
}

#[test]
fn it_returns_under_the_control_of_its_dies_abilitys_controller() {
    cr!("110.2a", "603.3a", "603.10a");
    // P1 controls P0's Homura when it dies: the dies ability is P1's (it looks back in
    // time, CR 603.10a; CR 603.3a), and "return it to the battlefield" (no controller
    // stated) puts it onto the battlefield under the control of the player it instructs,
    // that ability's controller (CR 110.2a), not its owner.
    let mut t = TestGame::new(2);
    let h = t.battlefield(P0, "Homura, Human Ascendant // Homura's Essence");
    t.g.objects[h.0 as usize].controller = P1;
    t.g.objects[h.0 as usize].base_controller = P1;
    t.g.recompute();
    let bear = t.battlefield(P1, "Grizzly Bears");
    t.g.destroy(h, None);
    t.resolve_all();
    let e = t.named_on_battlefield("Homura's Essence");
    assert_eq!(e.len(), 1);
    assert_eq!(t.g.obj(e[0]).owner, P0);
    assert_eq!(t.g.obj(e[0]).controller, P1);
    // P1's creatures get +2/+2.
    assert_eq!(t.pt(bear), (4, 4));
}
