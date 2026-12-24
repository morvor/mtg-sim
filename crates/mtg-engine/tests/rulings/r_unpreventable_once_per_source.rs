//! How often a static ability that prevents damage performs its additional effect (CR 615.5)
//! when the damage can't be prevented (CR 615.12) and several sources deal it at the same
//! time: "only once per source of damage" (Unstable Footing's and Leyline of Punishment's
//! rulings), apart from the once it's performed for all the damage it does prevent. Register
//! `unpreventable-damage-once-per-source`; found by the comparison with the clean-room
//! reference (replace-ref-update).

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
fn a_counter_is_removed_for_each_source_of_damage_that_cant_be_prevented() {
    cr!("615.5", "615.12", "615.12a", "510.2");
    interp!("unpreventable-damage-once-per-source");
    ruling!(
        "Leyline of Punishment",
        "If they have additional effects that don't depend on the amount of damage prevented, those additional effects will still work. Such effects are applied only once per source of damage."
    );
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
        // Hill Giant's 3 damage and Grizzly Bears' 2, prevented: one counter for all of it.
        let two = ["Hill Giant", "Grizzly Bears"];
        assert_eq!(blocked(name, "+1/+1", false, &two), (9, 0), "{name}");
        // Not prevented: one for each of the two, or for the only one.
        assert_eq!(blocked(name, "+1/+1", true, &two), (8, 5), "{name}");
        assert_eq!(blocked(name, "+1/+1", true, &two[..1]), (9, 3), "{name}");
    }
}

#[test]
fn damage_that_can_and_damage_that_cant_be_prevented_dealt_at_the_same_time() {
    cr!("615.5", "615.12", "615.13", "510.2");
    interp!("unpreventable-damage-once-per-source");
    ruling!(
        "Unstable Footing",
        "Such effects are applied only once per source of damage."
    );
    supported("Excruciator");
    // "Damage that would be dealt by this creature can't be prevented.": a counter for the
    // Excruciator's 7 damage, and one for all that the Champion's ability prevents, whichever
    // of them it's applied to first.
    for blockers in [
        ["Excruciator", "Memnite", "Memnite"],
        ["Memnite", "Memnite", "Excruciator"],
        ["Memnite", "Excruciator", "Memnite"],
    ] {
        assert_eq!(
            blocked("Undergrowth Champion", "+1/+1", false, &blockers),
            (8, 7),
            "{blockers:?}"
        );
    }
}

#[test]
fn a_shield_counter_is_removed_for_each_source_of_damage_that_cant_be_prevented() {
    cr!("122.1c", "615.5", "615.12");
    interp!("unpreventable-damage-once-per-source");
    ruling!(
        "Brokers Veteran",
        "If a permanent with a shield counter is dealt unpreventable damage, that damage will be dealt and a shield counter will still be removed."
    );
    ruling!(
        "Brokers Veteran",
        "If a permanent that would be dealt damage has more than one shield counter on it, that damage is prevented and only one shield counter is removed."
    );
    let two = ["Grizzly Bears", "Memnite"];
    assert_eq!(blocked("Colossal Dreadmaw", "shield", false, &two), (9, 0));
    assert_eq!(blocked("Colossal Dreadmaw", "shield", true, &two), (8, 3));
    assert_eq!(
        blocked("Colossal Dreadmaw", "shield", true, &two[..1]),
        (9, 2)
    );
}

#[test]
fn as_many_counters_as_the_damage_whether_or_not_it_is_prevented() {
    cr!("615.5", "615.12");
    interp!("unpreventable-damage-once-per-source");
    ruling!(
        "Polukranos, Unchained",
        "If damage that can't be prevented is dealt to Polukranos, the damage is dealt and you'll simultaneously remove that many +1/+1 counters from it"
    );
    ruling!(
        "Protean Hydra",
        "If unpreventable damage is dealt to Protean Hydra, the Hydra’s second ability will try to prevent it and fail (meaning that damage has its normal results), and it will also remove that many +1/+1 counters from Protean Hydra."
    );
    // "Remove that many +1/+1 counters": 2 and 1 are the same three counters as 3.
    let two = ["Grizzly Bears", "Memnite"];
    for name in ["Polukranos, Unchained", "Protean Hydra"] {
        assert_eq!(blocked(name, "+1/+1", false, &two), (7, 0), "{name}");
        assert_eq!(blocked(name, "+1/+1", true, &two), (7, 3), "{name}");
    }
}
