//! Work item register-sweep-5 (Dec 4): the plain bugs its sweep fixed. Stolen Uniform's
//! delayed "When you lose control of that Equipment this turn" ability, compiled to trigger
//! only once, triggers each time control is lost that turn (a stated duration, CR 603.7b).
//! The review's: a permanent that phases in as the permanent it was phased out "until"
//! leaves the battlefield wasn't on the battlefield for an ability that looks back at that
//! event (CR 603.10, 610.4, 702.26b).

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

/// Lifeline: "Whenever a creature dies, if another creature is on the battlefield, return the
/// first card to the battlefield under its owner's control at the beginning of the next end
/// step." Oubliette: "When this enchantment enters, target creature phases out until this
/// enchantment leaves the battlefield. Tap that creature as it phases in this way." P1's
/// Grizzly Bears is phased out by Oubliette; Planar Cleansing ("Destroy all nonland
/// permanents.") destroys Lifeline, Oubliette and P0's Hill Giant at once. Immediately before
/// that event the Giant was the only creature: the Bears was treated as though it didn't
/// exist (CR 702.26b) and phases in only immediately after the event (CR 610.4). Lifeline's
/// ability looks back (CR 603.10a) and its intervening "if" is false then, so it doesn't
/// trigger (CR 603.4). Before the review's fix the look-back saw the Bears, already phased
/// in as the events were flushed: the ability triggered, and the Giant came back at the end
/// step. With two Hill Giants, the same event triggers it once for each (the control: the
/// look-back sees the other Giant dying with each), and both come back: as the abilities
/// resolve, the Bears is on the battlefield (Lifeline's 2010-03-01 ruling has the condition
/// checked again then).
#[test]
fn a_creature_phasing_in_as_oubliette_leaves_wasnt_there_for_lifelines_look_back() {
    cr!("603.10a", "603.4", "610.4", "702.26b");
    ruling!(
        "Oubliette",
        "it phases in immediately after Oubliette leaves the battlefield"
    );
    interp!("lookback-intervening-if-sees-the-board-before");
    for giants in [1, 2] {
        let mut t = TestGame::new(2);
        t.advance_to(P0, Step::PrecombatMain);
        t.battlefield(P0, "Lifeline");
        let bears = t.battlefield(P1, "Grizzly Bears");
        t.answer_targets(P0, &[Entity::Object(bears)]);
        t.enter(P0, "Oubliette");
        t.resolve_all();
        assert!(t.obj_now(bears).phased_out);
        for _ in 0..giants {
            t.battlefield(P0, "Hill Giant");
        }
        t.lands(P0, "Plains", 6);
        let cleansing = t.hand(P0, "Planar Cleansing");
        t.cast(P0, cleansing).go();
        t.resolve();
        t.settle();
        assert!(t.named_on_battlefield("Hill Giant").is_empty());
        assert!(!t.obj_now(bears).phased_out && t.obj_now(bears).tapped);
        let expected = if giants == 1 { 0 } else { giants };
        assert_eq!(t.stack_len(), expected, "{}", t.dump_log());
        t.resolve_all();
        t.advance_to(P0, Step::End);
        t.settle();
        t.resolve_all();
        assert_eq!(
            t.named_on_battlefield("Hill Giant").len(),
            expected,
            "{}",
            t.dump_log()
        );
    }
}
