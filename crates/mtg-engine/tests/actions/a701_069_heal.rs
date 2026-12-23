//! CR 701.69: heal.

use crate::a701_028_071_common::*;
use mtg_engine::ability::{Effect, KeywordAction, Sel, Value};
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::types::*;
use mtg_engine::*;

fn damage(t: &mut TestGame, to: ObjectId, n: i32) {
    let src = t.battlefield(P1, "Prodigal Pyromancer");
    run(
        t,
        P1,
        Some(src),
        Effect::DealDamage {
            source: Sel::This,
            amount: Value::c(n),
            to: Sel::Target(0),
        },
        &[Entity::Object(to)],
    );
}

#[test]
fn healing_removes_marked_damage() {
    cr!("701.69a");
    let mut t = TestGame::new(2);
    let giant = t.battlefield(P0, "Hill Giant");
    t.g.objects[giant.0 as usize].damage = 2;
    // Heal 1 damage, then all of it.
    run(
        &mut t,
        P0,
        None,
        ka(KeywordAction::Heal, Sel::Target(0), 1),
        &[Entity::Object(giant)],
    );
    assert_eq!(t.obj_now(giant).damage, 1);
    run(
        &mut t,
        P0,
        None,
        ka(KeywordAction::Heal, Sel::Target(0), -1),
        &[Entity::Object(giant)],
    );
    assert_eq!(t.obj_now(giant).damage, 0);
}

#[test]
fn all_other_damage_already_dealt_is_healed() {
    cr!("701.69a");
    // Wolverine, Fierce Fighter (3/5): "If damage would be dealt to Wolverine, instead that
    // damage is dealt, but all other damage already dealt to him is healed."
    let mut t = TestGame::new(2);
    let wolverine = t.battlefield(P0, "Wolverine, Fierce Fighter");
    damage(&mut t, wolverine, 3);
    t.settle();
    assert_eq!(t.obj_now(wolverine).damage, 3);
    // Three more damage would be lethal; the other three are healed.
    damage(&mut t, wolverine, 3);
    t.settle();
    assert!(t.on_battlefield(wolverine));
    assert_eq!(t.obj_now(wolverine).damage, 3);
    damage(&mut t, wolverine, 1);
    t.settle();
    assert_eq!(t.obj_now(wolverine).damage, 1);
    // Lethal damage at once still destroys him.
    damage(&mut t, wolverine, 5);
    t.settle();
    assert!(!t.on_battlefield(wolverine));
}

#[test]
fn damage_dealt_at_the_same_time_isnt_healed() {
    cr!("701.69a", "510.2");
    interp!("other-damage-already-dealt-excludes-simultaneous-damage");
    // "... all other damage already dealt to him is healed": what's marked on Wolverine
    // before the damage is dealt, not what another source deals at the same time.
    for (blocker, survives) in [("Grizzly Bears", true), ("Hill Giant", false)] {
        let mut t = TestGame::new(2);
        let wolverine = t.battlefield(P0, "Wolverine, Fierce Fighter");
        damage(&mut t, wolverine, 2);
        t.settle();
        let blocks: Vec<(ObjectId, ObjectId)> = (0..2)
            .map(|_| (t.battlefield(P1, blocker), wolverine))
            .collect();
        t.set_step(P0, Step::BeginningOfCombat);
        t.attack(&[(wolverine, Entity::Player(P1))], &blocks);
        assert_eq!(t.on_battlefield(wolverine), survives, "{}", t.dump_log());
        if survives {
            assert_eq!(t.obj_now(wolverine).damage, 4);
        }
    }
}

#[test]
fn damage_that_isnt_marked_heals_all_that_is() {
    cr!("701.69a", "120.3d");
    interp!("other-damage-already-dealt-excludes-simultaneous-damage");
    // Glistener Elf (1/1 with infect) puts a -1/-1 counter on him instead of marking damage.
    let mut t = TestGame::new(2);
    let wolverine = t.battlefield(P0, "Wolverine, Fierce Fighter");
    damage(&mut t, wolverine, 3);
    t.settle();
    let elf = t.battlefield(P1, "Glistener Elf");
    t.set_step(P0, Step::BeginningOfCombat);
    t.attack(&[(wolverine, Entity::Player(P1))], &[(elf, wolverine)]);
    assert_eq!(t.obj_now(wolverine).damage, 0, "{}", t.dump_log());
    assert_eq!(t.pt(wolverine), (2, 4));
}

#[test]
fn healing_the_damage_of_a_source_with_deathtouch_doesnt_save_it() {
    cr!("701.69a", "704.5h");
    // 1 damage by Typhoid Rats, then 1 by another source, which heals it, before
    // state-based actions are checked: he has still been dealt damage by a source with
    // deathtouch since they last were.
    let mut t = TestGame::new(2);
    let wolverine = t.battlefield(P0, "Wolverine, Fierce Fighter");
    let rats = t.battlefield(P1, "Typhoid Rats");
    let bears = t.battlefield(P1, "Grizzly Bears");
    for source in [rats, bears] {
        t.g.deal_damage(source, Entity::Object(wolverine), 1, false);
    }
    assert_eq!(t.obj_now(wolverine).damage, 1);
    t.settle();
    assert!(!t.on_battlefield(wolverine), "{}", t.dump_log());
}
