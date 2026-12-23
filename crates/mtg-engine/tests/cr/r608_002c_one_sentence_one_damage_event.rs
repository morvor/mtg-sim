//! CR 120.2, 608.2c: one "[source] deals [damage] to A and [damage] to B" is one
//! instruction, so all of its damage is dealt at the same time, as one event, also when one
//! of its amounts or recipients is worked out from another (Liquid Fire's "5 minus X damage
//! to that creature's controller", Cone of Flame's "a third target").

use crate::r614_audit_common::*;
use mtg_engine::events::Event;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::types::*;
use mtg_engine::*;

/// How many times `source`'s ability triggered this turn.
fn triggers_of(t: &TestGame, source: ObjectId) -> usize {
    t.g.turn_events
        .iter()
        .filter(|e| matches!(e, Event::AbilityTriggeredOnStack { source: s, .. } if *s == source))
        .count()
}

fn commando() -> (TestGame, ObjectId) {
    supported("Blaze Commando");
    let mut t = TestGame::new(2);
    let commando = t.battlefield(P0, "Blaze Commando");
    t.set_step(P0, Step::PrecombatMain);
    (t, commando)
}

#[test]
fn liquid_fire_deals_its_damage_once() {
    cr!("120.2", "608.2c", "603.2c");
    ruling!(
        "Blaze Commando",
        "Blaze Commando’s ability triggers each time an instant or sorcery spell you control deals damage (or, put another way, the number of times the word “deals” appears in its instructions)"
    );
    ruling!(
        "Liquid Fire",
        "If you choose 0, the creature’s controller will be dealt 5 damage. If you choose 5, that player will not be dealt any damage."
    );
    for (x, triggers) in [(0, 1), (2, 1), (5, 1)] {
        let (mut t, commando) = commando();
        let wall = t.battlefield(P1, "Colossus of Akros");
        t.answer(P0, DecisionKind::Number, decision::Answer::Number(x));
        cast_resolve(&mut t, P0, "Liquid Fire", &[obj(wall)]);
        let what = format!("{x}: {}", t.dump_log());
        assert_eq!(i64::from(t.obj_now(wall).damage), x, "{what}");
        assert_eq!(i64::from(t.life(P1)), 20 - (5 - x), "{what}");
        assert_eq!(triggers_of(&t, commando), triggers, "{what}");
    }
}

#[test]
fn cone_of_flame_deals_its_damage_once() {
    cr!("120.2", "608.2c", "603.2c", "608.2b");
    ruling!(
        "Blaze Commando",
        "Blaze Commando’s ability triggers each time an instant or sorcery spell you control deals damage (or, put another way, the number of times the word “deals” appears in its instructions)"
    );
    ruling!(
        "Cone of Flame",
        "If one or two of Cone of Flame’s targets are illegal when it resolves, you can’t change how much damage will be dealt to the remaining legal targets."
    );
    for gone in [false, true] {
        let (mut t, commando) = commando();
        let a = t.battlefield(P1, "Colossus of Akros");
        let b = t.battlefield(P1, "Colossus of Akros");
        cast(
            &mut t,
            P0,
            "Cone of Flame",
            &[Entity::Player(P1), obj(a), obj(b)],
        );
        if gone {
            t.g.exile_object(a, None);
        }
        t.resolve_all();
        let what = format!("gone: {gone}: {}", t.dump_log());
        assert_eq!(t.life(P1), 19, "{what}");
        if !gone {
            assert_eq!(t.obj_now(a).damage, 2, "{what}");
        }
        assert_eq!(t.obj_now(b).damage, 3, "{what}");
        assert_eq!(triggers_of(&t, commando), 1, "{what}");
    }
}

#[test]
fn serpentine_spike_deals_its_damage_once_and_exiles_each_creature() {
    cr!("120.2", "608.2c", "603.2c", "614.1a");
    ruling!(
        "Blaze Commando",
        "Blaze Commando’s ability triggers each time an instant or sorcery spell you control deals damage (or, put another way, the number of times the word “deals” appears in its instructions)"
    );
    ruling!(
        "Serpentine Spike",
        "A creature doesn’t necessarily have to be dealt lethal damage by Serpentine Spike to be exiled. After being dealt damage, if it would die for any reason that turn, it’ll be exiled instead."
    );
    let (mut t, commando) = commando();
    let bears = t.battlefield(P1, "Grizzly Bears");
    let giant = t.battlefield(P1, "Hill Giant");
    let wall = t.battlefield(P1, "Colossus of Akros");
    // The Colossus is only damaged; it would die later.
    cast_resolve(
        &mut t,
        P0,
        "Serpentine Spike",
        &[obj(bears), obj(giant), obj(wall)],
    );
    let log = t.dump_log();
    assert_eq!(triggers_of(&t, commando), 1, "{log}");
    assert!(t.in_exile("Grizzly Bears"), "{log}");
    assert!(t.in_exile("Hill Giant"), "{log}");
    assert_eq!(t.obj_now(wall).damage, 4, "{log}");
    t.g.sacrifice(wall, P1);
    assert!(t.in_exile("Colossus of Akros"), "{}", t.dump_log());
}

#[test]
fn firespout_with_both_colors_deals_its_damage_once() {
    cr!("120.2", "608.2c", "603.2c");
    ruling!(
        "Blaze Commando",
        "Blaze Commando’s ability triggers each time an instant or sorcery spell you control deals damage (or, put another way, the number of times the word “deals” appears in its instructions)"
    );
    ruling!(
        "Firespout",
        "This spell checks on resolution to see if any mana of the appropriate colors were spent to pay its cost."
    );
    supported("Firespout");
    for (lands, hawk_hit) in [(["Mountain", "Forest"], 3), (["Mountain", "Mountain"], 0)] {
        let (mut t, commando) = commando();
        let hawk = t.battlefield(P1, "Serra Angel");
        let giant = t.battlefield(P1, "Colossus of Akros");
        for land in lands {
            t.lands(P0, land, 1);
        }
        t.lands(P0, "Wastes", 1);
        let spout = t.hand(P0, "Firespout");
        t.cast(P0, spout).go();
        t.resolve_all();
        let what = format!("{lands:?}: {}", t.dump_log());
        assert_eq!(t.obj_now(hawk).damage, hawk_hit, "{what}");
        assert_eq!(t.obj_now(giant).damage, 3, "{what}");
        assert_eq!(triggers_of(&t, commando), 1, "{what}");
    }
}

#[test]
fn grim_contests_creatures_deal_their_damage_at_the_same_time() {
    cr!("120.2", "608.2c", "702.80a");
    ruling!(
        "Grim Contest",
        "If either target is an illegal target as Grim Contest tries to resolve, neither creature will deal or be dealt damage."
    );
    supported("Grim Contest");
    supported("Necroskitter");
    // Necroskitter (1/4, wither) puts four -1/-1 counters on Hill Giant (3/3) as the Giant
    // deals 3 damage to it: the Giant's toughness was 3 when both dealt their damage.
    let mut t = TestGame::new(2);
    let skitter = t.battlefield(P0, "Necroskitter");
    let giant = t.battlefield(P1, "Hill Giant");
    t.set_step(P0, Step::PrecombatMain);
    cast_resolve(&mut t, P0, "Grim Contest", &[obj(skitter), obj(giant)]);
    assert_eq!(t.obj_now(skitter).damage, 3, "{}", t.dump_log());
    // The Giant died. (Necroskitter's own ability may return it, as a new object.)
    assert!(!t.g.is_live(giant), "{}", t.dump_log());
}
