//! Scenarios built with our engine's `TestGame` from real cards: the reference's own test
//! inputs (crates/mtg-replace-ref/tests/reference) as far as they can be built, and the
//! reference's debatable readings. Each runs with the replacement log captured; the
//! records are compared like any other.

use mtg_engine::replace_log::{capture, Record};
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::*;

pub struct Scenario {
    pub name: &'static str,
    /// The reference test (or reading) it mirrors.
    pub mirrors: &'static str,
    pub run: fn(&mut TestGame),
}

/// Runs a scenario, returning the records it produced.
pub fn run(s: &Scenario) -> Vec<Record> {
    let (_, recs) = capture(s.name, || {
        let mut t = TestGame::new(2);
        (s.run)(&mut t);
    });
    recs
}

fn bolt(t: &mut TestGame, p: PlayerId, target: impl Into<Entity>) {
    t.lands(p, "Mountain", 1);
    let b = t.hand(p, "Lightning Bolt");
    t.cast(p, b).target(target).go();
    t.resolve();
}

pub fn all() -> Vec<Scenario> {
    vec![
        Scenario {
            name: "rest_in_peace_bolted_bear",
            mirrors: "cards_zones::rest_in_peace_cards_and_tokens_never_reach_a_graveyard",
            run: |t| {
                t.battlefield(P0, "Rest in Peace");
                let bear = t.battlefield(P1, "Grizzly Bears");
                bolt(t, P0, bear);
            },
        },
        Scenario {
            name: "furnace_bolt_face",
            mirrors: "cr614::furnace",
            run: |t| {
                t.battlefield(P1, "Furnace of Rath");
                bolt(t, P0, P1);
            },
        },
        Scenario {
            name: "fog_combat",
            mirrors: "cr615::r615_1_prevented_damage_isnt_dealt",
            run: |t| {
                let a = t.battlefield(P0, "Grizzly Bears");
                t.lands(P1, "Forest", 1);
                let fog = t.hand(P1, "Fog");
                t.set_step(P0, Step::BeginningOfCombat);
                t.g.turn.priority = Some(P1);
                t.cast(P1, fog).go();
                t.resolve();
                t.attack(&[(a, Entity::Player(P1))], &[]);
            },
        },
        Scenario {
            name: "kalitas_bolted_bear",
            mirrors: "cards_zones::kalitas_rulings",
            run: |t| {
                t.battlefield(P0, "Kalitas, Traitor of Ghet");
                let bear = t.battlefield(P1, "Grizzly Bears");
                bolt(t, P0, bear);
            },
        },
        Scenario {
            name: "thought_reflection_draw",
            mirrors: "cards_draw::thought_reflection_doubles_each_draw_once",
            run: |t| {
                t.battlefield(P0, "Thought Reflection");
                t.lands(P0, "Island", 1);
                let o = t.hand(P0, "Opt");
                t.cast(P0, o).go();
                t.resolve();
            },
        },
    ]
}
