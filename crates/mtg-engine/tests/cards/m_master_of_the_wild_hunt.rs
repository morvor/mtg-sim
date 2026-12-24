//! Master of the Wild Hunt (compiled: `Effect::DealDamageDividedAmong` after the Wolves' damage).

use mtg_engine::testing::*;
use mtg_engine::types::{Color, ColorSet};
use mtg_engine::*;

#[test]
fn wolves_gang_up_and_take_damage_back() {
    cr!("120.3");
    ruling!(
        "Master of the Wild Hunt",
        "Only a Wolf creature tapped as part of the ability's effect can be dealt damage"
    );
    let mut t = TestGame::new(2);
    let master = t.battlefield(P0, "Master of the Wild Hunt");
    let w1 = t.battlefield(P0, "Grizzled Wolverine");
    let wolves: Vec<ObjectId> = (0..2).map(|_| t.battlefield(P0, "Dire Wolves")).collect();
    let _ = w1;
    let wurm = t.battlefield(P1, "Craw Wurm");
    // The Wurm (6/4) assigns 6 damage: 3 to each Wolf.
    t.answer(P1, DecisionKind::Divide, Answer::Numbers(vec![3, 3]));
    t.activate(P0, master, 0, &[Entity::Object(wurm)]).unwrap();
    t.resolve_all();
    assert!(t.in_graveyard(P1, "Craw Wurm"));
    for w in wolves {
        assert!(!t.on_battlefield(w));
    }
}

#[test]
fn the_wolves_are_tapped_by_the_effect_and_only_they_take_damage_back() {
    cr!("120.3", "608.2c");
    ruling!(
        "Master of the Wild Hunt",
        "All Wolves you control are tapped as part of the activated ability's effect, not as a cost."
    );
    ruling!(
        "Master of the Wild Hunt",
        "Only a Wolf creature tapped as part of the ability's effect can be dealt damage"
    );
    let mut t = TestGame::new(2);
    let master = t.battlefield(P0, "Master of the Wild Hunt");
    let tapped_already = t.battlefield(P0, "Dire Wolves");
    t.g.objects[tapped_already.0 as usize].tapped = true;
    let wolf = t.battlefield(P0, "Dire Wolves");
    let giant = t.battlefield(P1, "Hill Giant");
    // The Giant (3/3) is dealt 2 and deals 3 back, all to the one Wolf tapped this way.
    t.activate(P0, master, 0, &[Entity::Object(giant)]).unwrap();
    // Not a cost: the Wolf is still untapped while the ability waits to resolve.
    assert!(!t.obj_now(wolf).tapped);
    t.resolve_all();
    assert_eq!(t.obj_now(giant).damage, 2);
    assert!(!t.on_battlefield(wolf));
    assert!(t.on_battlefield(tapped_already));
    assert_eq!(t.obj_now(tapped_already).damage, 0);
}

#[test]
fn an_illegal_target_means_nothing_happens() {
    cr!("608.2b");
    ruling!(
        "Master of the Wild Hunt",
        "If the target creature is an illegal target by the time Master of the Wild Hunt's ability tries to resolve"
    );
    let mut t = TestGame::new(2);
    let master = t.battlefield(P0, "Master of the Wild Hunt");
    let wolf = t.battlefield(P0, "Dire Wolves");
    let giant = t.battlefield(P1, "Hill Giant");
    t.activate(P0, master, 0, &[Entity::Object(giant)]).unwrap();
    t.g.destroy(giant, None);
    t.resolve_all();
    assert!(!t.obj_now(wolf).tapped);
}

#[test]
fn by_default_the_damage_back_is_divided_evenly() {
    cr!("120.3");
    interp!("default-division");
    let mut t = TestGame::new(2);
    let master = t.battlefield(P0, "Master of the Wild Hunt");
    let w1 = t.battlefield(P0, "Dire Wolves");
    let w2 = t.battlefield(P0, "Dire Wolves");
    let giant = t.battlefield(P1, "Hill Giant");
    // The Giant (3/3) is dealt 4 and dies, dealing 3 back: 2 to the first Wolf, 1 to the
    // second.
    t.activate(P0, master, 0, &[Entity::Object(giant)]).unwrap();
    t.resolve_all();
    assert!(!t.on_battlefield(giant));
    assert!(!t.on_battlefield(w1));
    assert_eq!(t.obj_now(w2).damage, 1);
}

#[test]
fn its_upkeep_trigger_creates_a_wolf() {
    cr!("603.2", "111.1", "111.2", "111.3");
    let wolves = |t: &TestGame| -> Vec<ObjectId> {
        t.g.battlefield
            .iter()
            .copied()
            .filter(|w| t.g.obj(*w).is_token() && t.g.obj(*w).chars.has_subtype("Wolf"))
            .collect()
    };
    let mut t = TestGame::new(2);
    t.battlefield(P0, "Master of the Wild Hunt");
    t.set_step(P1, mtg_engine::turn::Step::End);
    t.advance_to(P0, mtg_engine::turn::Step::Draw);
    t.resolve_all();
    let made = wolves(&t);
    assert_eq!(made.len(), 1);
    // A 2/2 green Wolf under P0's control.
    assert_eq!(t.g.obj(made[0]).controller, P0);
    assert_eq!(t.pt(made[0]), (2, 2));
    assert_eq!(
        t.g.obj(made[0]).chars.colors,
        ColorSet::single(Color::Green)
    );
    // "Your upkeep": P1's upkeep makes no other.
    t.advance_to(P1, mtg_engine::turn::Step::Draw);
    t.resolve_all();
    assert_eq!(wolves(&t), made);
}
