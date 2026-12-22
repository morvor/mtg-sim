//! CR 702.26f: a "for as long as" duration that tracks a permanent ends when that permanent
//! phases out, "because they can no longer see it", and doesn't begin again as it phases
//! in. Here the tracked permanent is one the resolving spell or ability named other than
//! the affected objects or the source: "that creature's power" (Old Man of the Sea), "that
//! creature remains tapped" (Zygon Infiltrator), "it has a vow counter" on a creature the
//! spell chose (Promise of Loyalty), "that creature has a duty counter" (Immortal
//! Obligation). Those references are fixed as the effect begins (`duration_refs.rs`), and
//! until the review of the layers.rs mutation sample a phased-out permanent they named
//! still met the condition.

use mtg_engine::card::card;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::*;

fn supported(name: &str) {
    let c = card(name);
    assert!(
        c.is_fully_supported(),
        "{name}: unsupported {:?}",
        c.unsupported_text()
    );
}

fn controller(t: &mut TestGame, id: ObjectId) -> PlayerId {
    t.g.recompute();
    t.obj_now(id).controller
}

#[test]
fn old_man_of_the_sea_loses_the_creature_as_it_phases_out() {
    cr!("702.26f", "611.2b", "702.26a");
    ruling!(
        "Divine Smite",
        "Any continuous effects with a “for as long as” duration, such as that of Mind Flayer, ignore phased-out objects. If ignoring those objects causes the effect's conditions to no longer be met, the duration will expire."
    );
    ruling!(
        "Divine Smite",
        "If an opponent gains control of your nonblack creature, you phase it out with Divine Smite, and the duration of the control-change effect expires before it phases back in, your creature phases in under your control as that opponent's next untap step begins."
    );
    supported("Old Man of the Sea");
    supported("Divine Smite");
    // Old Man of the Sea: "{T}: Gain control of target creature with power less than or
    // equal to this creature's power for as long as this creature remains tapped and that
    // creature's power remains less than or equal to this creature's power."
    let mut t = TestGame::new(2);
    let old = t.battlefield(P0, "Old Man of the Sea");
    t.g.objects[old.0 as usize].summoning_sick = false;
    let bears = t.battlefield(P1, "Grizzly Bears");
    t.lands(P1, "Plains", 2);
    t.advance_to(P0, Step::PrecombatMain);
    t.activate(P0, old, 0, &[Entity::Object(bears)]).unwrap();
    t.resolve_all();
    assert_eq!(controller(&mut t, bears), P0);
    // P1 phases its stolen Bears out: P0 controls them, so they're an opponent's creature.
    let smite = t.hand(P1, "Divine Smite");
    t.cast_with(P1, smite, &[Entity::Object(bears)]).unwrap();
    t.resolve_all();
    assert!(t.obj_now(bears).phased_out);
    // They phase in as P0's next untap step begins (they phased out under P0's control),
    // where P0 keeps Old Man of the Sea tapped: its own part of the duration still holds,
    // and the Bears' power is still 2, but the duration ended as the Bears phased out.
    t.advance_to(P1, Step::Upkeep);
    assert!(t.obj_now(bears).phased_out);
    t.answer_yes(P0, false);
    t.advance_to(P0, Step::Upkeep);
    assert!(!t.obj_now(bears).phased_out);
    assert!(t.obj_now(old).tapped);
    assert_eq!(t.pt(bears), (2, 2));
    assert_eq!(controller(&mut t, bears), P1);
}

#[test]
fn zygon_infiltrator_stops_copying_the_creature_as_it_phases_out() {
    cr!("702.26f", "611.2b");
    ruling!(
        "Divine Smite",
        "Any continuous effects with a “for as long as” duration, such as that of Mind Flayer, ignore phased-out objects. If ignoring those objects causes the effect's conditions to no longer be met, the duration will expire."
    );
    supported("Zygon Infiltrator");
    supported("Divine Smite");
    // Zygon Infiltrator: "{2}{U}: Tap another target creature and put a stun counter on it.
    // This creature becomes a copy of that creature for as long as that creature remains
    // tapped. Activate only as a sorcery."
    let mut t = TestGame::new(2);
    let zygon = t.battlefield(P0, "Zygon Infiltrator");
    let giant = t.battlefield(P1, "Hill Giant");
    t.lands(P0, "Island", 3);
    t.lands(P0, "Plains", 2);
    t.advance_to(P0, Step::PrecombatMain);
    t.activate(P0, zygon, 0, &[Entity::Object(giant)]).unwrap();
    t.resolve_all();
    assert_eq!(t.obj_now(zygon).chars.name.as_str(), "Hill Giant");
    let smite = t.hand(P0, "Divine Smite");
    t.cast_with(P0, smite, &[Entity::Object(giant)]).unwrap();
    t.resolve_all();
    assert!(t.obj_now(giant).phased_out);
    t.g.recompute();
    assert_eq!(t.obj_now(zygon).chars.name.as_str(), "Zygon Infiltrator");
    // The Hill Giant phases in tapped (its stun counter is removed instead of untapping
    // it): the duration doesn't begin again.
    t.advance_to(P1, Step::Upkeep);
    assert!(!t.obj_now(giant).phased_out);
    assert!(t.obj_now(giant).tapped);
    assert_eq!(t.obj_now(zygon).chars.name.as_str(), "Zygon Infiltrator");
}

#[test]
fn promise_of_loyaltys_restriction_ends_as_the_creature_phases_out() {
    cr!("702.26f", "611.2b");
    ruling!(
        "Slip Out the Back",
        "Any continuous effects with a “for as long as” duration, such as that of Extraction Specialist, ignore phased-out objects. If ignoring those objects causes the effect's conditions to no longer be met, the duration will expire."
    );
    supported("Promise of Loyalty");
    supported("Slip Out the Back");
    // Promise of Loyalty: "Each player puts a vow counter on a creature they control and
    // sacrifices the rest. Each of those creatures can't attack you or planeswalkers you
    // control for as long as it has a vow counter on it."
    let mut t = TestGame::new(2);
    t.lands(P0, "Plains", 5);
    t.lands(P1, "Island", 1);
    let bears = t.battlefield(P0, "Grizzly Bears");
    let angel = t.battlefield(P1, "Serra Angel");
    let spell = t.hand(P0, "Promise of Loyalty");
    t.answer_choose(P0, &[Entity::Object(bears)]);
    t.answer_choose(P1, &[Entity::Object(angel)]);
    t.cast(P0, spell).go();
    t.resolve_all();
    assert_eq!(t.counters(angel, "vow"), 1);
    assert!(!t.g.can_attack_target(angel, Entity::Player(P0)));
    // "Put a +1/+1 counter on target creature. It phases out."
    let slip = t.hand(P1, "Slip Out the Back");
    t.cast_with(P1, slip, &[Entity::Object(angel)]).unwrap();
    t.resolve_all();
    assert!(t.obj_now(angel).phased_out);
    // It phases in during P1's untap step with its vow counter, free to attack P0.
    t.advance_to(P1, Step::PrecombatMain);
    assert!(!t.obj_now(angel).phased_out);
    assert_eq!(t.counters(angel, "vow"), 1);
    t.g.recompute();
    assert!(t.g.can_attack_target(angel, Entity::Player(P0)));
}

#[test]
fn immortal_obligations_restrictions_end_as_the_creature_phases_out() {
    cr!("702.26f", "611.2b");
    supported("Immortal Obligation");
    supported("Slip Out the Back");
    // Immortal Obligation: "Return target creature card from an opponent's graveyard to the
    // battlefield under their control with a duty counter on it. For as long as that
    // creature has a duty counter on it, it is goaded, can't attack you or a permanent you
    // control, and can't block creatures you control."
    let mut t = TestGame::new(2);
    t.lands(P0, "Plains", 2);
    t.lands(P1, "Island", 1);
    let card = t.graveyard(P1, "Hill Giant");
    let spell = t.hand(P0, "Immortal Obligation");
    t.cast_with(P0, spell, &[Entity::Object(card)]).unwrap();
    t.resolve_all();
    let giant = t.g.current(card);
    assert!(t.on_battlefield(giant));
    assert_eq!(t.counters(giant, "duty"), 1);
    t.g.recompute();
    assert_eq!(t.g.goaders(giant), vec![P0]);
    assert!(!t.g.can_attack_target(giant, Entity::Player(P0)));
    let slip = t.hand(P1, "Slip Out the Back");
    t.cast_with(P1, slip, &[Entity::Object(giant)]).unwrap();
    t.resolve_all();
    assert!(t.obj_now(giant).phased_out);
    // It phases in during P1's untap step, still with its duty counter: neither goaded nor
    // kept from attacking P0 any more.
    t.advance_to(P1, Step::PrecombatMain);
    assert!(!t.obj_now(giant).phased_out);
    assert_eq!(t.counters(giant, "duty"), 1);
    t.g.recompute();
    assert!(t.g.goaders(giant).is_empty());
    assert!(t.g.can_attack_target(giant, Entity::Player(P0)));
}
