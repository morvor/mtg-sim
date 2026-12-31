use super::vg6e_common::*;
#[test]
fn vg6e_dbg() {
    let mut t = TestGame::new(2);
    let t = &mut t;
    let r = t.battlefield(P0, "Reno and Rude");
    let ring = t.battlefield(P0, "Sol Ring");
    t.g.deal_damage(r, pl(P1), 2, true);
    t.settle();
    let c = t.library_top(P1, "Shock");
    t.answer_yes(P0, true);
    t.answer_choose(P0, &[obj(ring)]);
    t.resolve();
    println!("{:?} {:?} {:?}", t.zone(c), t.g.turn.step, t.zone(ring));
    let f = &mut fork(t);
    println!("{}", playable_as_is(f, P0, c));
    f.lands(P0, "Forest", 1);
    println!("forest {}", playable_as_is(f, P0, c));
    f.settle();
    println!("forest {}", playable_as_is(f, P0, c));
    f.lands(P0, "Mountain", 1);
    println!("mountain {}", playable_as_is(f, P0, c));
    let c = f.g.current(c);
    f.cast(P0, c).target(pl(P1)).go();
}
#[test]
fn vg6e_dump() {
    for c in std::env::var("DUMP").unwrap_or_default().split('|') {
        if !c.is_empty() {
            println!("{c}: {:?}", mtg_engine::card::abilities_of(&mtg_engine::card::card(c), 0));
        }
    }
}
