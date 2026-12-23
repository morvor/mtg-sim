//! CR 120.2, 608.2c: one "[source] deals [damage] to A and [damage] to B" is one
//! instruction, so all of its damage is dealt at the same time, as one event, also when one
//! of its amounts or recipients is worked out from another (Liquid Fire's "5 minus X damage
//! to that creature's controller", Cone of Flame's "a third target"). Two "deals" are two
//! events, in order (register `one-deals-is-one-damage-event`).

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
    let contest = |illegal: Option<usize>| {
        let mut t = TestGame::new(2);
        let skitter = t.battlefield(P0, "Necroskitter");
        let giant = t.battlefield(P1, "Hill Giant");
        t.set_step(P0, Step::PrecombatMain);
        cast(&mut t, P0, "Grim Contest", &[obj(skitter), obj(giant)]);
        if let Some(i) = illegal {
            t.g.exile_object([skitter, giant][i], None);
        }
        t.resolve_all();
        (t, skitter, giant)
    };
    let (t, skitter, giant) = contest(None);
    assert_eq!(t.obj_now(skitter).damage, 3, "{}", t.dump_log());
    // The Giant died. (Necroskitter's own ability may return it, as a new object.)
    assert!(!t.g.is_live(giant), "{}", t.dump_log());
    // With either creature gone, the other isn't dealt damage.
    let (t, _, giant) = contest(Some(0));
    assert!(t.on_battlefield(giant), "{}", t.dump_log());
    assert_eq!(t.obj_now(giant).damage, 0);
    assert!(t.obj_now(giant).counters.is_empty(), "{}", t.dump_log());
    let (t, skitter, _) = contest(Some(1));
    assert!(t.on_battlefield(skitter), "{}", t.dump_log());
    assert_eq!(t.obj_now(skitter).damage, 0, "{}", t.dump_log());
}

#[test]
fn form_of_the_dinosaur_deals_its_damage_before_the_creature_does() {
    cr!("120.2b", "608.2c", "614.1a");
    interp!("one-deals-is-one-damage-event");
    supported("Form of the Dinosaur");
    supported("Soul-Scar Mage");
    // "... this enchantment deals 15 damage to target creature an opponent controls and that
    // creature deals damage equal to its power to you": two "deals". Soul-Scar Mage has the
    // 15 damage put fifteen -1/-1 counters on the 10/10 instead, before it deals damage equal
    // to its power, now less than 0.
    for (mage, life) in [(false, 5), (true, 15)] {
        let mut t = TestGame::new(2);
        t.enter(P0, "Form of the Dinosaur");
        t.resolve_all();
        assert_eq!(t.life(P0), 15);
        if mage {
            t.battlefield(P0, "Soul-Scar Mage");
        }
        let colossus = t.battlefield(P1, "Colossus of Akros");
        t.answer_targets(P0, &[obj(colossus)]);
        t.set_step(P0, Step::Untap);
        t.advance_to(P0, Step::Upkeep);
        t.resolve_all();
        let what = format!("mage: {mage}: {}", t.dump_log());
        assert_eq!(t.life(P0), life, "{what}");
        assert_eq!(t.on_battlefield(colossus), !mage, "{what}");
    }
}

#[test]
fn what_one_source_deals_one_recipient_at_once_is_one_event() {
    cr!("120.2b", "120.4b", "615.1a", "614.1a");
    interp!("one-source-one-recipient-at-once-is-one-damage-event");
    ruling!(
        "Urza's Armor",
        "If a spell or ability damages multiple things, divide up the damage before applying this effect, and prevent the 1 damage to you only."
    );
    supported("Urza's Armor");
    supported("Benevolent Unicorn");
    // "Char deals 4 damage to any target and 2 damage to you", targeting yourself: 6 damage,
    // of which Urza's Armor prevents 1. Targeting someone else, it prevents 1 of the 2.
    for (target, lost) in [(P0, [5, 0]), (P1, [1, 4])] {
        let mut t = TestGame::new(2);
        t.battlefield(P0, "Urza's Armor");
        t.set_step(P0, Step::PrecombatMain);
        cast_resolve(&mut t, P0, "Char", &[Entity::Player(target)]);
        let now = [20 - t.life(P0), 20 - t.life(P1)];
        assert_eq!(now, lost, "{}", t.dump_log());
    }
    // "Kaervek's Hex deals 1 damage to each nonblack creature and an additional 1 damage to
    // each green creature": 2 damage to a green creature that isn't black, 1 with Benevolent
    // Unicorn ("it deals that much damage minus 1 to that permanent or player instead").
    for (unicorn, damage) in [(false, [2, 1]), (true, [1, 0])] {
        let mut t = TestGame::new(2);
        if unicorn {
            t.battlefield(P1, "Benevolent Unicorn");
        }
        let wurm = t.battlefield(P1, "Craw Wurm");
        let angel = t.battlefield(P1, "Serra Angel");
        t.set_step(P0, Step::PrecombatMain);
        cast_resolve(&mut t, P0, "Kaervek's Hex", &[]);
        let now = [t.obj_now(wurm).damage, t.obj_now(angel).damage];
        assert_eq!(now, damage, "{}", t.dump_log());
    }
}
