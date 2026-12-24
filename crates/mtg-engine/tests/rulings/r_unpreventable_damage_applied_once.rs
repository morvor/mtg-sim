//! How often a static ability that prevents damage performs its additional effect (CR 615.5)
//! when the damage can't be prevented (CR 615.12) and several sources deal it at the same
//! time: once for all the damage dealt at once, whether all, some or none of it can be
//! prevented (CR 615.12a; register `prevention-additional-effect-once-for-unpreventable-damage`).
//! Worded "if a source would deal damage" (Nine Lives), it's once for each source either way.

use crate::r_p041_common::*;
use mtg_engine::testing::*;
use mtg_engine::*;

/// The counters of `kind` left of ten on P0's `name`, and the damage marked on it, once it
/// has attacked and been blocked by P1's `blockers`.
fn blocked(name: &str, kind: &str, leyline: bool, blockers: &[&str]) -> (u32, u32) {
    supported(name);
    let mut t = TestGame::new(2);
    if leyline {
        t.battlefield(P1, "Leyline of Punishment");
    }
    let id = t.battlefield(P0, name);
    t.g.add_counters(obj(id), kind, 10, None);
    let blocks: Vec<_> = blockers
        .iter()
        .map(|b| (t.battlefield(P1, b), id))
        .collect();
    t.attack(&[(id, pl(P1))], &blocks);
    assert!(t.on_battlefield(id), "{name}: {}", t.dump_log());
    (t.counters(id, kind), damage_marked(&t, id))
}

#[test]
fn one_counter_is_removed_for_all_the_damage_that_cant_be_prevented() {
    cr!("615.5", "615.12", "615.12a", "510.2");
    interp!("prevention-additional-effect-once-for-unpreventable-damage");
    ruling!(
        "Undergrowth Champion",
        "its prevention effect will apply once to all that damage. You'll remove only one +1/+1 counter."
    );
    ruling!(
        "Undergrowth Champion",
        "If damage that can't be prevented is dealt to Undergrowth Champion while it has a +1/+1 counter on it, you'll still remove a +1/+1 counter on it."
    );
    ruling!(
        "Oathsworn Knight",
        "If damage that can't be prevented is dealt to Oathsworn Knight, one counter is still removed from it."
    );
    ruling!(
        "Oathsworn Knight",
        "its last ability applies once. All of that damage is prevented, and only one counter is removed."
    );
    supported("Leyline of Punishment");
    for name in [
        "Phantom Tiger",
        "Undergrowth Champion",
        "Oathsworn Knight",
        "Unbreathing Horde",
    ] {
        // Hill Giant's 3 damage and Grizzly Bears' 2: one counter for all of it, prevented or
        // not, and one for the Giant's alone.
        let two = ["Hill Giant", "Grizzly Bears"];
        assert_eq!(blocked(name, "+1/+1", false, &two), (9, 0), "{name}");
        assert_eq!(blocked(name, "+1/+1", true, &two), (9, 5), "{name}");
        assert_eq!(blocked(name, "+1/+1", true, &two[..1]), (9, 3), "{name}");
    }
}

#[test]
fn damage_that_can_and_damage_that_cant_be_prevented_is_one_application() {
    cr!("615.5", "615.12", "615.12a", "510.2");
    interp!("prevention-additional-effect-once-for-unpreventable-damage");
    supported("Excruciator");
    // "Damage that would be dealt by this creature can't be prevented.": one counter for the
    // Excruciator's 7 damage and what the Champion's ability prevents, whichever of them it's
    // applied to first.
    for blockers in [
        ["Excruciator", "Memnite", "Memnite"],
        ["Memnite", "Memnite", "Excruciator"],
        ["Memnite", "Excruciator", "Memnite"],
    ] {
        assert_eq!(
            blocked("Undergrowth Champion", "+1/+1", false, &blockers),
            (9, 7),
            "{blockers:?}"
        );
    }
}

#[test]
fn if_a_source_would_deal_damage_is_once_for_each_source_whether_or_not_its_prevented() {
    // Nine Lives: "If a source would deal damage to you, prevent that damage and put an
    // incarnation counter on this enchantment." Ironscale Hydra: "If a creature would deal
    // combat damage to this creature, prevent that damage and put a +1/+1 counter on this
    // creature."
    cr!("615.5", "615.12", "615.12a", "510.2");
    interp!("prevention-additional-effect-once-for-unpreventable-damage");
    ruling!(
        "Leyline of Punishment",
        "Such effects are applied only once per source of damage."
    );
    ruling!(
        "Unstable Footing",
        "Such effects are applied only once per source of damage."
    );
    ruling!(
        "Ironscale Hydra",
        "You put only one +1/+1 counter on Ironscale Hydra per creature whose combat damage is prevented"
    );
    ruling!(
        "Nine Lives",
        "If more than one source deals damage to you at once, prevent the damage from each of them"
    );
    supported("Nine Lives");
    supported("Ironscale Hydra");
    supported("Unstable Footing");
    let two = ["Hill Giant", "Grizzly Bears"];
    assert_eq!(
        blocked("Ironscale Hydra", "+1/+1", false, &two),
        (12, 0),
        "prevented"
    );
    assert_eq!(
        blocked("Ironscale Hydra", "+1/+1", true, &two),
        (12, 5),
        "not prevented"
    );
    // Under Unstable Footing, two attackers' damage: two counters.
    for (footing, life) in [(false, 20), (true, 15)] {
        let mut t = TestGame::new(2);
        let lives = t.battlefield(P1, "Nine Lives");
        let attackers = two.map(|n| (t.battlefield(P0, n), pl(P1)));
        if footing {
            cast_resolve(&mut t, P0, "Unstable Footing", &[]);
        }
        t.attack(&attackers, &[]);
        assert_eq!(t.life(P1), life);
        assert_eq!(t.counters(lives, "incarnation"), 2, "footing: {footing}");
    }
}

#[test]
fn one_shield_counter_is_removed_for_all_the_damage_that_cant_be_prevented() {
    cr!("122.1c", "615.5", "615.12", "615.12a");
    interp!("prevention-additional-effect-once-for-unpreventable-damage");
    ruling!(
        "Brokers Veteran",
        "If a permanent with a shield counter is dealt unpreventable damage, that damage will be dealt and a shield counter will still be removed."
    );
    ruling!(
        "Brokers Veteran",
        "If a permanent that would be dealt damage has more than one shield counter on it, that damage is prevented and only one shield counter is removed."
    );
    let two = ["Grizzly Bears", "Memnite"];
    let maw = "Colossal Dreadmaw";
    assert_eq!(blocked(maw, "shield", false, &two), (9, 0));
    assert_eq!(blocked(maw, "shield", true, &two), (9, 3));
    assert_eq!(blocked(maw, "shield", true, &two[..1]), (9, 2));
}

#[test]
fn as_many_counters_as_the_damage_are_removed_together() {
    cr!("615.5", "615.12", "615.12a", "603.12");
    interp!("prevention-additional-effect-once-for-unpreventable-damage");
    ruling!(
        "Polukranos, Unchained",
        "If damage that can't be prevented is dealt to Polukranos, the damage is dealt and you'll simultaneously remove that many +1/+1 counters from it"
    );
    ruling!(
        "Protean Hydra",
        "If unpreventable damage is dealt to Protean Hydra, the Hydra’s second ability will try to prevent it and fail (meaning that damage has its normal results), and it will also remove that many +1/+1 counters from Protean Hydra."
    );
    let two = ["Grizzly Bears", "Memnite"];
    for name in ["Polukranos, Unchained", "Protean Hydra"] {
        assert_eq!(blocked(name, "+1/+1", false, &two), (7, 0), "{name}");
        assert_eq!(blocked(name, "+1/+1", true, &two), (7, 3), "{name}");
    }
    // Magma Pummeler: "When one or more counters are removed from this creature this way, it
    // deals that much damage to any target." One removal of three counters, one trigger.
    supported("Magma Pummeler");
    for leyline in [false, true] {
        let mut t = TestGame::new(2);
        if leyline {
            t.battlefield(P1, "Leyline of Punishment");
        }
        let pummeler = t.battlefield(P0, "Magma Pummeler");
        t.g.add_counters(obj(pummeler), "+1/+1", 7, None);
        let damage = two.map(|n| (t.battlefield(P1, n), obj(pummeler)));
        let damage = [(damage[0].0, damage[0].1, 2), (damage[1].0, damage[1].1, 1)];
        t.answer_targets(P0, &[pl(P1)]);
        damage_at_once(&mut t, &damage, true);
        assert_eq!(t.counters(pummeler, "+1/+1"), 4);
        assert_eq!(t.g.stack.len(), 1, "one trigger, Leyline: {leyline}");
        t.resolve_all();
        assert_eq!(t.life(P1), 17);
    }
}
