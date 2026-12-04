//! Work item register-sweep-5 (Dec 4): the plain bugs its sweep fixed. Stolen Uniform's
//! delayed "When you lose control of that Equipment this turn" ability, compiled to trigger
//! only once, triggers each time control is lost that turn (a stated duration, CR 603.7b).

use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::*;

/// Stolen Uniform: "Choose target creature you control and target Equipment. Gain control of
/// that Equipment until end of turn. Attach it to the chosen creature. When you lose control
/// of that Equipment this turn, if it's attached to a creature you control, unattach it."
/// P1 takes the Bonesplitter back with Memnarch ("{3}{U}: Gain control of target artifact."):
/// the delayed ability unattaches it. P0 takes it again with Hijack ("Gain control of target
/// artifact or creature until end of turn."), equips it to the Bears, and P1 takes it back
/// with Memnarch a second time: the delayed ability triggers again and unattaches it. Before
/// the fix it triggered only the first time (`once`), and the Bonesplitter stayed on P0's
/// Bears under P1's control.
#[test]
fn stolen_uniforms_delayed_ability_triggers_each_time_control_is_lost_this_turn() {
    cr!("603.7b");
    ruling!(
        "Stolen Uniform",
        "will trigger any time you lose control of that Equipment this turn"
    );
    let mut t = TestGame::new(2);
    let bears = t.battlefield(P0, "Grizzly Bears");
    let split = t.battlefield(P1, "Bonesplitter");
    let memnarch = t.battlefield(P1, "Memnarch");
    t.advance_to(P0, Step::PrecombatMain);
    t.lands(P0, "Island", 1);
    t.lands(P0, "Mountain", 4);
    t.lands(P1, "Island", 8);
    let uniform = t.hand(P0, "Stolen Uniform");
    t.cast(P0, uniform)
        .targets(&[Entity::Object(bears), Entity::Object(split)])
        .go();
    t.resolve_all();
    assert_eq!(t.obj_now(split).controller, P0);
    assert_eq!(t.obj_now(split).attached_to, Some(Entity::Object(bears)));
    assert_eq!(t.pt(bears), (4, 2));

    // The first loss of control: another effect gives it to P1.
    t.activate(P1, memnarch, 1, &[Entity::Object(split)])
        .expect("Memnarch");
    t.resolve_all();
    assert_eq!(t.obj_now(split).controller, P1);
    assert_eq!(t.obj_now(split).attached_to, None, "{}", t.dump_log());
    assert_eq!(t.pt(bears), (2, 2));

    // P0 takes it again and equips the Bears with it.
    let hijack = t.hand(P0, "Hijack");
    t.cast(P0, hijack).target(Entity::Object(split)).go();
    t.resolve_all();
    assert_eq!(t.obj_now(split).controller, P0);
    t.activate(P0, split, 0, &[Entity::Object(bears)])
        .expect("equip");
    t.resolve_all();
    assert_eq!(t.obj_now(split).attached_to, Some(Entity::Object(bears)));
    assert_eq!(t.pt(bears), (4, 2));

    // The second loss of control the same turn triggers it again.
    t.activate(P1, memnarch, 1, &[Entity::Object(split)])
        .expect("Memnarch");
    t.resolve_all();
    assert_eq!(t.obj_now(split).controller, P1);
    assert_eq!(t.obj_now(split).attached_to, None, "{}", t.dump_log());
    assert_eq!(t.pt(bears), (2, 2));
}
