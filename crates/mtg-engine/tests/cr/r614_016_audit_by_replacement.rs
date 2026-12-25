//! CR 614.16 audit: effects that modify "an effect" creating tokens or putting counters
//! also modify the tokens and counters another replacement or prevention effect creates or
//! puts, even when the event it replaced (a death by lethal damage, combat damage) wasn't
//! an effect's.

use crate::r614_audit_common::*;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::types::counters;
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
    cr!("614.16", "609.1", "616.1f", "120.3d");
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
}

// --- Counters no effect would put (a cost's, damage's, a turn-based action's), whose number
// another replacement effect changes: "even if the original event being modified wasn't itself
// an effect". Unchanged, Doubling Season leaves them alone (r122_counter_putters.rs,
// tests/rulings/gap_event_causes.rs).

/// The loyalty Ajani, Caller of the Pride gets for the cost of "+1: Put a +1/+1 counter on up
/// to one target creature." while P0 controls `with`; the choices among replacement effects
/// are answered with `answers`.
fn loyalty_for_a_plus_one(with: &[&str], answers: &[usize]) -> (TestGame, u32) {
    supported("Ajani, Caller of the Pride");
    let mut t = TestGame::new(2);
    for name in with {
        supported(name);
        t.battlefield(P0, name);
    }
    let ajani = t.battlefield(P0, "Ajani, Caller of the Pride");
    t.set_step(P0, Step::PrecombatMain);
    let before = t.counters(ajani, counters::LOYALTY);
    pick_replacements(&mut t, P0, answers);
    t.activate(P0, ajani, 0, &[]).unwrap();
    let got = t.counters(ajani, counters::LOYALTY) - before;
    (t, got)
}

#[test]
fn doubling_season_doubles_a_loyalty_cost_another_effect_changed() {
    cr!("614.16", "606.4", "616.1f");
    let loyalty = |with: &[&str]| {
        let (t, got) = loyalty_for_a_plus_one(with, &[]);
        assert_eq!(replacement_choices(&t), vec![], "{with:?}");
        got
    };
    assert_eq!(loyalty(&["Doubling Season"]), 1);
    // "If one or more counters would be put on a permanent your team controls, that many plus
    // one of each of those kinds of counters are put on that permanent instead." Doubling
    // Season can't apply to the cost, so Pir's effect is the only one at first; it puts two
    // counters, which Doubling Season doubles.
    assert_eq!(loyalty(&["Pir, Imaginative Rascal"]), 2);
    assert_eq!(loyalty(&["Pir, Imaginative Rascal", "Doubling Season"]), 4);
    assert_eq!(loyalty(&["Doubling Season", "Pir, Imaginative Rascal"]), 4);
    assert_eq!(
        loyalty(&["Vorinclex, Monstrous Raider", "Doubling Season"]),
        4
    );
}

#[test]
fn doubling_season_isnt_among_the_first_effects_offered_for_a_cost() {
    cr!("614.16", "616.1", "616.1f");
    let with = [
        "Doubling Season",
        "Pir, Imaginative Rascal",
        "Vorinclex, Monstrous Raider",
    ];
    // Pir's or Vorinclex's effect applies first: (1 + 1) × 2 × 2, or 1 × 2, then + 1 and × 2
    // in either order.
    let (t, got) = loyalty_for_a_plus_one(&with, &[]);
    let asked = replacement_choices(&t);
    assert!([5, 6, 8].contains(&got), "{got}");
    let (who, first) = &asked[0];
    assert_eq!(*who, P0);
    assert_eq!(first.len(), 2, "{first:?}");
    option_index(first, "Pir");
    option_index(first, "Vorinclex");
    let (_, second) = &asked[1];
    assert_eq!(second.len(), 2, "{second:?}");
    option_index(second, "Doubling Season");
    assert_eq!(
        outcomes(|answers| loyalty_for_a_plus_one(&with, answers)),
        [5, 6, 8].into()
    );
}

#[test]
fn doubling_season_doubles_a_cost_put_on_a_creature_another_effect_changed() {
    cr!("614.16", "602.2b", "118.3");
    supported("Hatchet Bully");
    // "{2}{R}, {T}, Put a -1/-1 counter on a creature you control: This creature deals 2
    // damage to any target."
    let counters_on_wurm = |with: &[&str]| {
        let mut t = TestGame::new(2);
        for name in with {
            supported(name);
            t.battlefield(P0, name);
        }
        let bully = t.battlefield(P0, "Hatchet Bully");
        let wurm = t.battlefield(P0, "Craw Wurm");
        t.lands(P0, "Mountain", 3);
        t.set_step(P0, Step::PrecombatMain);
        t.answer(
            P0,
            DecisionKind::Entities,
            Answer::Entities(vec![Entity::Object(wurm)]),
        );
        t.activate(P0, bully, 0, &[Entity::Player(P1)]).unwrap();
        let put = t.counters(wurm, counters::MINUS1);
        t.resolve_all();
        assert_eq!(t.life(P1), 18);
        put
    };
    assert_eq!(counters_on_wurm(&["Doubling Season"]), 1);
    // Winding Constrictor: "If one or more counters would be put on an artifact or creature
    // you control, that many plus one of each of those kinds of counters are put on that
    // permanent instead."
    assert_eq!(
        counters_on_wurm(&["Doubling Season", "Winding Constrictor"]),
        4
    );
}

#[test]
fn doubling_season_doubles_a_turn_based_lore_counter_another_effect_changed() {
    cr!("614.16", "715.3c", "703.4f");
    supported("History of Benalia");
    let lore = |with: &[&str]| {
        let mut t = TestGame::new(2);
        for name in with {
            supported(name);
            t.battlefield(P0, name);
        }
        let saga = t.battlefield(P0, "History of Benalia");
        t.g.objects[saga.0 as usize]
            .counters
            .insert(counters::LORE.into(), 1);
        t.set_step(P0, Step::Draw);
        crate::r703_common::to_step_start(&mut t, P0, Step::PrecombatMain);
        t.counters(saga, counters::LORE) - 1
    };
    assert_eq!(lore(&["Doubling Season"]), 1);
    assert_eq!(lore(&["Pir, Imaginative Rascal"]), 2);
    assert_eq!(lore(&["Pir, Imaginative Rascal", "Doubling Season"]), 4);
}

#[test]
fn doubling_season_doubles_wither_counters_another_effect_changed() {
    cr!("614.16", "120.3d", "702.80a");
    supported("Boggart Ram-Gang");
    // P1's 3/3 with wither deals 3 damage to P0's Craw Wurm.
    let counters_on_wurm = |with: &[&str]| {
        let mut t = TestGame::new(2);
        for name in with {
            supported(name);
            t.battlefield(P0, name);
        }
        let wurm = t.battlefield(P0, "Craw Wurm");
        let gang = t.battlefield(P1, "Boggart Ram-Gang");
        t.g.deal_damage(gang, Entity::Object(wurm), 3, false);
        t.counters(wurm, counters::MINUS1)
    };
    assert_eq!(counters_on_wurm(&["Doubling Season"]), 3);
    // Vizier of Remedies: "that many -1/-1 counters minus one are put on it instead".
    assert_eq!(counters_on_wurm(&["Vizier of Remedies"]), 2);
    assert_eq!(
        counters_on_wurm(&["Doubling Season", "Vizier of Remedies"]),
        4
    );
}
