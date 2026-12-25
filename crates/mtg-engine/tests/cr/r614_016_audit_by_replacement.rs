//! CR 614.16 audit: effects that modify "an effect" creating tokens or putting counters
//! also modify the tokens and counters another replacement or prevention effect creates or
//! puts, even when the event it replaced (a death by lethal damage, combat damage) wasn't
//! an effect's.

use crate::r614_audit_common::*;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::*;

#[test]
fn doubling_season_doubles_the_zombies_kalitas_creates_for_creatures_killed_by_damage() {
    cr!("614.16", "704.5g");
    supported("Pyroclasm");
    let mut t = TestGame::new(2);
    t.battlefield(P0, "Kalitas, Traitor of Ghet");
    t.battlefield(P0, "Doubling Season");
    t.battlefield(P1, "Grizzly Bears");
    t.battlefield(P1, "Grizzly Bears");
    // Pyroclasm's damage is lethal to the Bears (Kalitas, a 3/4, survives); the state-based
    // action destroys them, and Kalitas's replacement effect creates a Zombie for each,
    // which Doubling Season doubles.
    cast_resolve(&mut t, P0, "Pyroclasm", &[]);
    assert_eq!(t.named_on_battlefield("Grizzly Bears").len(), 0);
    assert_eq!(t.named_on_battlefield("Zombie Token").len(), 4);
    assert_eq!(t.named_on_battlefield("Kalitas, Traitor of Ghet").len(), 1);
}

/// P1's Hill Giant attacks P0, whose Grizzly Bears block; P0 controls Vigor and `extra`.
fn giant_blocked_by_bears_under_vigor(extra: &str) -> (TestGame, ObjectId) {
    supported("Vigor");
    let mut t = TestGame::new(2);
    t.battlefield(P0, "Vigor");
    t.battlefield(P0, extra);
    let bears = t.battlefield(P0, "Grizzly Bears");
    let giant = t.battlefield(P1, "Hill Giant");
    t.set_step(P1, Step::PrecombatMain);
    t.attack(&[(giant, Entity::Player(P0))], &[(bears, giant)]);
    (t, bears)
}

#[test]
fn hardened_scales_adds_to_the_counters_vigor_puts_for_prevented_combat_damage() {
    // (Hardened Scales applies to any counters put on a creature, CR 122.6; Doubling
    // Season's "if an effect would put" is the wording CR 614.16 is about.)
    cr!("615.5", "122.6");
    let (t, bears) = giant_blocked_by_bears_under_vigor("Hardened Scales");
    assert!(t.on_battlefield(bears));
    assert_eq!(damage_on(&t, bears), 0);
    // 3 prevented, so three counters, plus one.
    assert_eq!(plus_counters(&t, bears), 4);
}

#[test]
fn doubling_season_doubles_the_counters_vigor_puts_for_prevented_combat_damage() {
    cr!("614.16", "615.5");
    let (t, bears) = giant_blocked_by_bears_under_vigor("Doubling Season");
    assert!(t.on_battlefield(bears));
    // "If an effect would put one or more counters": Vigor's prevention effect puts them.
    assert_eq!(plus_counters(&t, bears), 6);
}

#[test]
fn doubling_season_doubles_counters_another_replacement_effect_changed() {
    cr!("614.16", "609.1", "616.1f", "120.3d", "715.3c");
    interp!("counters-a-replacement-effect-changed-are-put-by-an-effect");
    ruling!(
        "Selesnya Loft Gardens",
        "Any -1/-1 counters that are placed on a creature because of wither or infect are also not doubled."
    );
    supported("Winding Constrictor");
    supported("Vizier of Remedies");
    // Septic Rats (2/2, infect) blocks Autochthon Wurm (9/14): 2 counters, put as the result of damage.
    // Constrictor's "that many plus one ... are put on that permanent instead" and Vizier's
    // "that many ... minus one are put on it instead" have an effect put them.
    let wurm = |others: &[&str]| {
        let mut t = TestGame::new(2);
        for n in others {
            t.battlefield(P0, n);
        }
        let wurm = t.battlefield(P0, "Autochthon Wurm");
        let rats = t.battlefield(P1, "Septic Rats");
        t.set_step(P0, Step::PrecombatMain);
        t.attack(&[(wurm, Entity::Player(P1))], &[(rats, wurm)]);
        t.counters(wurm, "-1/-1")
    };
    assert_eq!(wurm(&["Doubling Season"]), 2);
    assert_eq!(wurm(&["Winding Constrictor"]), 3);
    assert_eq!(
        wurm(&["Doubling Season", "Winding Constrictor"]),
        (2 + 1) * 2
    );
    assert_eq!(
        wurm(&["Doubling Season", "Vizier of Remedies"]),
        (2 - 1) * 2
    );
    // A Saga's lore counter each turn is a turn-based action's.
    for (others, n) in [
        (&["Doubling Season"][..], 1),
        (&["Doubling Season", "Pir, Imaginative Rascal"], (1 + 1) * 2),
    ] {
        let mut t = TestGame::new(2);
        for n in others {
            t.battlefield(P0, n);
        }
        let saga = t.battlefield(P0, "Medomai's Prophecy");
        let before = t.counters(saga, "lore");
        t.set_step(P0, Step::Draw);
        t.advance_to(P0, Step::PrecombatMain);
        assert_eq!(t.counters(saga, "lore"), before + n, "{others:?}");
    }
}
