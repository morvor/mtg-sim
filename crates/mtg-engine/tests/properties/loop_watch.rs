//! The loop watch's game states (CR 733.3, 104.4b) depend only on the game: two runs of
//! one game in one process see the same states, though the ids of the abilities created
//! during a game (a mana rider, an ability compiled or granted anew) come from a counter
//! shared by the whole process.

use super::common::{artifact_with, compile_artifact};
use mtg_engine::ability::AbilityKind;
use mtg_engine::card::CardDef;
use mtg_engine::decision::Decision;
use mtg_engine::object::Zone;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::types::*;
use mtg_engine::*;

/// An artifact with rules text `text`, compiled anew (see [`compile_artifact`]).
fn artifact(name: &str, text: &str) -> CardDef {
    artifact_with(name, text, compile_artifact(name, text))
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
/// untaps them with its rod whenever they're tapped: a fragmented loop (CR 733.3).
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
/// gained "{T}: You gain 1 life." from an artifact compiled anew) or a mana rider (with
/// `rider`: Scaled Nurturer's "When you spend this mana to cast a Dragon creature spell,
/// you gain 2 life." in P0's mana pool): the loop watch's bookkeeping once the loop was
/// broken, with ability ids renamed (the actions players chose hold the rods' ability ids).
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
        t.activate(P0, wind_rod, 0, &[Entity::Object(bears)])
            .unwrap();
        t.resolve_all();
        assert!(format!("{:?}", t.g.effects).contains("AddAbility"));
    }
    if rider {
        t.activate(P0, nurturer, 0, &[]).unwrap();
        assert!(t
            .g
            .player(P0)
            .mana_pool
            .mana
            .iter()
            .any(|m| m.rider.is_some()));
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
    // Until P0, made to choose differently (CR 733.3), passed with the Bears untapped and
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
    cr!("733.3");
    interp!("mandatory-loop-detection");
    assert_eq!(loop_watch(true, false), loop_watch(true, false));
}

#[test]
fn the_loop_watch_sees_the_same_states_with_a_mana_rider_in_two_runs_of_a_game() {
    cr!("733.3");
    interp!("mandatory-loop-detection");
    assert_eq!(loop_watch(false, true), loop_watch(false, true));
}

/// Outside `without_ability_uids`, an ability's debug output is the derived one, uid
/// included (the properties compare debug text up to renaming the uids, `rename_uids`);
/// inside it, also after a nested call has returned, the uid is left out.
#[test]
fn an_abilitys_debug_output_leaves_out_its_uid_only_inside_without_ability_uids() {
    use mtg_engine::ability::without_ability_uids;
    /// The fields of `mtg_engine::ability::AbilityDef`, with the derived `Debug`.
    #[derive(Debug)]
    #[allow(dead_code)]
    struct AbilityDef {
        uid: u64,
        kind: AbilityKind,
        text: String,
        link: u16,
        part: Option<mtg_engine::ability::CardPart>,
    }
    let compiled = &compile_artifact(
        "Wind Rod",
        "{0}: Target creature gains \"{T}: You gain 1 life.\" until end of turn.",
    )[0];
    let a = mtg_engine::ability::AbilityDef::with_link(compiled.kind.clone(), "Wind", 7);
    let derived = AbilityDef {
        uid: a.uid,
        kind: a.kind.clone(),
        text: a.text.clone(),
        link: a.link,
        part: a.part,
    };
    // The granted ability inside the activated one has a uid of its own.
    let derived_text = format!("{derived:?}");
    assert_eq!(derived_text.matches("uid: ").count(), 2, "{derived_text}");
    assert_eq!(format!("{a:?}"), derived_text);
    assert_eq!(format!("{a:#?}"), format!("{derived:#?}"));
    let hidden = |s: String| {
        let re = regex::Regex::new(r"\buid: \d+").unwrap();
        re.replace_all(&s, "uid: _").into_owned()
    };
    let inside = without_ability_uids(|| {
        let nested = without_ability_uids(|| format!("{a:#?}"));
        (nested, format!("{:?}", [&a]))
    });
    assert_eq!(
        inside,
        (
            hidden(format!("{derived:#?}")),
            hidden(format!("{:?}", [&derived]))
        )
    );
    assert_eq!(format!("{a:?}"), derived_text);
}
