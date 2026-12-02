//! The loop watch's game states (CR 732.3, 104.4b) depend only on the game: two runs of
//! one game in one process see the same states, though the ids of the abilities created
//! during a game (a mana rider, an ability compiled or granted anew) come from a counter
//! shared by the whole process.

use mtg_engine::ability::AbilityKind;
use mtg_engine::card::CardDef;
use mtg_engine::decision::Decision;
use mtg_engine::object::{Characteristics, Zone};
use mtg_engine::oracle::{self, CompileContext};
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::types::*;
use mtg_engine::*;
use smol_str::SmolStr;
use std::sync::Arc;

/// An artifact compiled from `text` with the real oracle compiler (anew each time, so its
/// abilities get new ids).
fn artifact(name: &str, text: &str) -> CardDef {
    let tl = TypeLine::parse("Artifact");
    let ctx = CompileContext {
        card_name: name,
        full_name: name,
        type_line: &tl,
        layout: mtg_engine::card::Layout::Normal,
        face_index: 0,
        keywords: &[],
        power: None,
        toughness: None,
    };
    let compiled = oracle::compile(text, &ctx);
    assert!(compiled.unsupported.is_empty(), "{name}: {text}");
    CardDef::custom(Characteristics {
        name: SmolStr::new(name),
        card_types: tl.card_types,
        abilities: compiled.abilities,
        rules_text: Arc::from(text),
        ..Default::default()
    })
}

fn first_activated(t: &TestGame, src: ObjectId) -> u64 {
    t.g.obj(src)
        .chars
        .abilities
        .iter()
        .find(|a| matches!(a.kind, AbilityKind::Activated(_)))
        .map(|a| a.uid)
        .expect("an activated ability")
}

/// P0 taps the Bears with its rod whenever they're untapped and the stack is empty; P1
/// untaps them with its rod whenever they're tapped: a fragmented loop (CR 732.3).
struct Looper {
    rod: ObjectId,
    uid: u64,
    bears: ObjectId,
    tap: bool,
}

impl Agent for Looper {
    fn name(&self) -> &str {
        "looper"
    }
    fn decide(&mut self, g: &Game, _p: PlayerId, d: &Decision) -> Answer {
        match d {
            Decision::Priority { actions } => {
                let act = Action::Activate {
                    source: self.rod,
                    ability: self.uid,
                };
                let wants = g.stack.is_empty() && g.obj(self.bears).tapped != self.tap;
                if wants && actions.contains(&act) {
                    Answer::Action(act)
                } else {
                    Answer::Action(Action::Pass)
                }
            }
            Decision::ChooseTargets { .. } => Answer::Entities(vec![Entity::Object(self.bears)]),
            _ => Answer::Default,
        }
    }
}

/// A fragmented loop watched in a game with a granted ability (with `grant`: the Bears
/// gained "{T}: You gain 1 life." from an artifact compiled anew) or a mana rider (with `rider`: Scaled
/// Nurturer's "When you spend this mana to cast a Dragon creature spell, you gain 2 life."
/// in P0's mana pool): the loop watch's bookkeeping once the loop was broken, with ability
/// ids renamed (the actions players chose hold the rods' ability ids).
fn loop_watch(grant: bool, rider: bool) -> String {
    let mut t = TestGame::new(2);
    let tap_rod = t.custom(
        P0,
        artifact("Tapping Rod", "{0}: Tap target creature."),
        Zone::Battlefield,
    );
    let untap_rod = t.custom(
        P1,
        artifact("Untapping Rod", "{0}: Untap target creature."),
        Zone::Battlefield,
    );
    let wind_rod = t.custom(
        P0,
        artifact(
            "Wind Rod",
            "{0}: Target creature gains \"{T}: You gain 1 life.\" until end of turn.",
        ),
        Zone::Battlefield,
    );
    let bears = t.battlefield(P1, "Grizzly Bears");
    let nurturer = t.battlefield(P0, "Scaled Nurturer");
    if grant {
        t.activate(P0, wind_rod, 0, &[Entity::Object(bears)]).unwrap();
        t.resolve_all();
        assert!(format!("{:?}", t.g.effects).contains("AddAbility"));
    }
    if rider {
        t.activate(P0, nurturer, 0, &[]).unwrap();
        assert!(t.g.player(P0).mana_pool.mana.iter().any(|m| m.rider.is_some()));
    }
    let (u0, u1) = (first_activated(&t, tap_rod), first_activated(&t, untap_rod));
    t.g.set_agent(
        P0,
        Box::new(Looper {
            rod: tap_rod,
            uid: u0,
            bears,
            tap: true,
        }),
    );
    t.g.set_agent(
        P1,
        Box::new(Looper {
            rod: untap_rod,
            uid: u1,
            bears,
            tap: false,
        }),
    );
    // Until P0, made to choose differently (CR 732.3), passed with the Bears untapped and
    // the stack empty, the mana still in its pool.
    let ok = t.g.run_until(3000, |g| {
        g.turn.priority == Some(P1) && g.stack.is_empty() && !g.obj(bears).tapped
    });
    assert!(ok, "the loop wasn't broken");
    assert_eq!(t.g.turn.step, Step::PrecombatMain);
    assert_eq!(t.g.player(P0).mana_pool.mana.len(), rider as usize);
    let text = format!("{:?}", t.g.shortcuts);
    assert!(text.contains(": 3"), "{text}");
    mtg_engine::properties::agent::rename_uids(&text)
}

#[test]
fn the_loop_watch_sees_the_same_states_with_a_granted_ability_in_two_runs_of_a_game() {
    cr!("732.3");
    interp!("mandatory-loop-detection");
    assert_eq!(loop_watch(true, false), loop_watch(true, false));
}

#[test]
fn the_loop_watch_sees_the_same_states_with_a_mana_rider_in_two_runs_of_a_game() {
    cr!("732.3", "106.6a");
    interp!("mandatory-loop-detection");
    assert_eq!(loop_watch(false, true), loop_watch(false, true));
}
