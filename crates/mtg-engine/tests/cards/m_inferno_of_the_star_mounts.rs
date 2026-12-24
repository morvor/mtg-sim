//! Inferno of the Star Mounts (formerly hand-written; compiled by `src/oracle/patterns/power_becomes_this_way.rs`).

use mtg_engine::testing::*;
use mtg_engine::*;

fn pump(t: &mut TestGame, inferno: ObjectId, times: usize) {
    for _ in 0..times {
        t.activate(P0, inferno, 0, &[]).unwrap();
        t.resolve_all();
    }
}

#[test]
fn deals_20_when_this_ability_makes_its_power_20() {
    cr!("603.12");
    ruling!(
        "Inferno of the Star Mounts",
        "causes the power of Inferno of the Star Mounts to become exactly 20"
    );
    let mut t = TestGame::new(2);
    let inferno = t.battlefield(P0, "Inferno of the Star Mounts");
    t.lands(P0, "Mountain", 15);
    t.answer_targets(P0, &[Entity::Player(P1)]);
    // 6 power: thirteen activations reach 19, the fourteenth makes it 20.
    pump(&mut t, inferno, 13);
    assert_eq!(t.life(P1), 20);
    pump(&mut t, inferno, 1);
    assert_eq!(t.pt(inferno).0, 20);
    assert_eq!(t.life(P1), 0);
}

#[test]
fn not_at_21() {
    cr!("603.12");
    ruling!(
        "Inferno of the Star Mounts",
        "If its power becomes 21 or greater this way, the ability won't trigger"
    );
    let mut t = TestGame::new(2);
    let inferno = t.battlefield(P0, "Inferno of the Star Mounts");
    t.lands(P0, "Mountain", 1);
    // Already at 20 power by another effect: pumping to 21 doesn't trigger.
    t.g.add_counters(Entity::Object(inferno), "+1/+1", 14, None);
    t.answer_targets(P0, &[Entity::Player(P1)]);
    pump(&mut t, inferno, 1);
    assert_eq!(t.pt(inferno).0, 21);
    assert_eq!(t.life(P1), 20);
}

#[test]
fn becoming_20_another_way_doesnt_trigger_it() {
    cr!("603.12");
    ruling!(
        "Inferno of the Star Mounts",
        "If its power becomes 20 in any other way, the ability won't trigger."
    );
    let mut t = TestGame::new(2);
    let inferno = t.battlefield(P0, "Inferno of the Star Mounts");
    t.lands(P0, "Mountain", 1);
    t.answer_targets(P0, &[Entity::Player(P1)]);
    // 6 power and fourteen +1/+1 counters: 20, not by the ability; the ability then makes
    // it 21.
    t.g.add_counters(Entity::Object(inferno), "+1/+1", 14, None);
    t.g.flush_events();
    t.resolve_all();
    assert_eq!(t.pt(inferno).0, 20);
    assert_eq!(t.life(P1), 20);
    pump(&mut t, inferno, 1);
    assert_eq!(t.pt(inferno).0, 21);
    assert_eq!(t.life(P1), 20);
}

#[test]
fn it_can_trigger_again_once_its_power_went_down() {
    cr!("603.12");
    ruling!(
        "Inferno of the Star Mounts",
        "if you have a way to decrease its power, you can cause the triggered ability to trigger multiple times in a single turn"
    );
    let mut t = TestGame::new(2);
    let inferno = t.battlefield(P0, "Inferno of the Star Mounts");
    t.lands(P0, "Mountain", 2);
    let bears = t.battlefield(P1, "Grizzly Bears");
    t.g.add_counters(Entity::Object(inferno), "+1/+1", 13, None);
    t.g.flush_events();
    t.answer_targets(P0, &[Entity::Object(bears)]);
    pump(&mut t, inferno, 1);
    assert!(!t.on_battlefield(bears));
    // A -1/-1 counter brings it back to 19; pumping again makes it 20 again.
    t.g.add_counters(Entity::Object(inferno), "-1/-1", 1, None);
    t.g.flush_events();
    t.resolve_all();
    assert_eq!(t.pt(inferno).0, 19);
    t.answer_targets(P0, &[Entity::Object(inferno)]);
    pump(&mut t, inferno, 1);
    assert!(!t.on_battlefield(inferno), "20 damage to itself");
}
