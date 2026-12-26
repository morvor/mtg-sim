//! Loops of prevention effects (register `prevention-followup-loops`) whose damage goes up and
//! down: a player whose choices make it smaller each time around ends them, and one who could
//! has to (CR 104.4b, 733.3).

use crate::r614_audit_common::{cast_resolve, supported};
use mtg_engine::decision::{Agent, Answer, Decision, PassiveAgent};
use mtg_engine::game::{Game, GameResult};
use mtg_engine::mana::ManaType;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::*;

/// Applies the first of the effects it wants that is offered. `wants` gets how often it was
/// asked so far and whether anyone was told to choose differently before.
struct Picks {
    inner: Box<dyn Agent>,
    asked: usize,
    wants: Box<dyn Fn(usize, bool) -> Vec<&'static str> + Send>,
}

fn told(g: &Game) -> bool {
    g.log
        .iter()
        .any(|l| l.text.contains("must choose differently to end a loop"))
}

impl Agent for Picks {
    fn decide(&mut self, g: &Game, p: PlayerId, d: &Decision) -> Answer {
        if let Decision::ChooseReplacement { options } = d {
            self.asked += 1;
            let wants = (self.wants)(self.asked, told(g));
            let i = wants
                .iter()
                .find_map(|w| {
                    let w = w.to_lowercase();
                    options.iter().position(|o| o.to_lowercase().contains(&w))
                })
                .unwrap_or(0);
            return Answer::Index(i);
        }
        self.inner.decide(g, p, d)
    }

    fn only_choice(&mut self, g: &Game, p: PlayerId, d: &Decision) {
        self.inner.only_choice(g, p, d);
    }
}

fn picks(
    t: &mut TestGame,
    p: PlayerId,
    wants: impl Fn(usize, bool) -> Vec<&'static str> + Send + 'static,
) {
    let mut agents = t.g.agents.0.lock().unwrap();
    let inner = std::mem::replace(&mut agents[p.idx()], Box::new(PassiveAgent));
    agents[p.idx()] = Box::new(Picks {
        inner,
        asked: 0,
        wants: Box::new(wants),
    });
}

const COMEUPPANCE: &str = "Comeuppance (effect";
const DOUBLE: &str = "double that damage";
const HALF: &str = "prevent half that damage";
const ONE_LESS: &str = "prevent 1 of that damage";
const ONE_MORE: &str = "plus 1 instead";

/// P0 has Gisela ("... prevent half that damage, rounded up") and a Comeuppance, P1 a
/// Comeuppance and Furnace of Rath. P1 always applies Comeuppance first. P0 applies Furnace
/// of Rath, then Comeuppance, until told to choose differently; from then on always Gisela,
/// then Comeuppance: the damage halves each time around, and the chain ends.
#[test]
fn a_choice_that_halves_the_damage_each_time_ends_the_loop() {
    cr!("104.4b", "616.1", "733.3");
    interp!("prevention-followup-loops");
    supported("Gisela, Blade of Goldnight");
    supported("Furnace of Rath");
    let mut t = TestGame::new(2);
    t.set_step(P0, Step::PrecombatMain);
    t.battlefield(P0, "Gisela, Blade of Goldnight");
    t.battlefield(P1, "Furnace of Rath");
    cast_resolve(&mut t, P0, "Comeuppance", &[]);
    cast_resolve(&mut t, P1, "Comeuppance", &[]);
    picks(&mut t, P0, |_, told| {
        if told {
            vec![HALF, COMEUPPANCE]
        } else {
            vec![DOUBLE, COMEUPPANCE]
        }
    });
    picks(&mut t, P1, |_, _| vec![COMEUPPANCE]);
    cast_resolve(&mut t, P0, "Lightning Bolt", &[Entity::Player(P1)]);
    assert_eq!(t.g.result, None, "{}", t.dump_log());
    assert_eq!((t.life(P0), t.life(P1)), (20, 20));
}

/// P1's Tomik (+1), P0's Protection of the Hekma (−1) and Comeuppance, P1's Comeuppance. P0
/// lets the damage grow a few times, then always applies Protection of the Hekma, then
/// Comeuppance: 1 less each time.
#[test]
fn a_choice_that_lowers_the_damage_each_time_ends_the_loop() {
    cr!("104.4b", "616.1", "733.3");
    interp!("prevention-followup-loops");
    supported("Protection of the Hekma");
    supported("Tomik, Izzet Sparkmage");
    let mut t = TestGame::new(2);
    t.set_step(P0, Step::PrecombatMain);
    t.battlefield(P0, "Protection of the Hekma");
    t.battlefield(P1, "Tomik, Izzet Sparkmage");
    cast_resolve(&mut t, P0, "Comeuppance", &[]);
    cast_resolve(&mut t, P1, "Comeuppance", &[]);
    picks(&mut t, P0, |n, _| {
        if n <= 6 {
            vec![ONE_MORE, COMEUPPANCE]
        } else {
            vec![ONE_LESS, COMEUPPANCE]
        }
    });
    picks(&mut t, P1, |_, _| vec![COMEUPPANCE]);
    cast_resolve(&mut t, P0, "Lightning Bolt", &[Entity::Player(P1)]);
    assert_eq!(t.g.result, None, "{}", t.dump_log());
    assert_eq!((t.life(P0), t.life(P1)), (20, 20));
}

/// A very large first event that shrinks by 1 each time: ends on its own.
#[test]
fn large_starting_damage_that_shrinks_isnt_cut() {
    cr!("615.5", "616.1");
    interp!("prevention-followup-loops");
    supported("Blaze");
    let mut t = TestGame::new(2);
    t.set_step(P0, Step::PrecombatMain);
    t.battlefield(P0, "Protection of the Hekma");
    cast_resolve(&mut t, P0, "Comeuppance", &[]);
    cast_resolve(&mut t, P1, "Comeuppance", &[]);
    picks(&mut t, P0, |_, _| vec![ONE_LESS, COMEUPPANCE]);
    t.g.players[P0.idx()].mana_pool.add_type(ManaType::R, 2_001);
    let c = t.hand(P0, "Blaze");
    t.g.turn.priority = Some(P0);
    t.cast(P0, c).x(2_000).target(P1).go();
    t.resolve_all();
    assert_eq!(t.g.result, None);
    assert_eq!((t.life(P0), t.life(P1)), (20, 20));
}

/// The player who grows the damage first and lowers it again of their own accord, without
/// having been told: from 3 to 96, then halved each time.
#[test]
fn growing_then_halving_without_being_told() {
    cr!("104.4b", "616.1", "733.3");
    interp!("prevention-followup-loops");
    let mut t = TestGame::new(2);
    t.set_step(P0, Step::PrecombatMain);
    t.battlefield(P0, "Gisela, Blade of Goldnight");
    t.battlefield(P1, "Furnace of Rath");
    cast_resolve(&mut t, P0, "Comeuppance", &[]);
    cast_resolve(&mut t, P1, "Comeuppance", &[]);
    picks(&mut t, P0, |n, _| {
        if n <= 10 {
            vec![DOUBLE, COMEUPPANCE]
        } else {
            vec![HALF, COMEUPPANCE]
        }
    });
    picks(&mut t, P1, |_, _| vec![COMEUPPANCE]);
    cast_resolve(&mut t, P0, "Lightning Bolt", &[Entity::Player(P1)]);
    assert_eq!(t.g.result, None, "{}", t.dump_log());
    assert_eq!((t.life(P0), t.life(P1)), (20, 20));
}

/// P1's Divine Deflection for 3,000 answers P0's Comeuppance while Furnace of Rath doubles
/// the damage each time around: it's used up, so the chain ends on its own though the damage
/// gets large.
#[test]
fn a_large_shield_that_is_used_up_isnt_cut() {
    cr!("615.5", "615.7");
    interp!("prevention-followup-loops");
    supported("Divine Deflection");
    let mut t = TestGame::new(2);
    t.set_step(P0, Step::PrecombatMain);
    t.battlefield(P0, "Furnace of Rath");
    cast_resolve(&mut t, P0, "Comeuppance", &[]);
    t.g.players[P1.idx()].mana_pool.add_type(ManaType::W, 3_001);
    let deflection = t.hand(P1, "Divine Deflection");
    t.g.turn.priority = Some(P1);
    t.cast(P1, deflection).x(3_000).target(P0).go();
    t.resolve_all();
    picks(&mut t, P0, |_, _| vec![DOUBLE, COMEUPPANCE]);
    picks(&mut t, P1, |_, _| vec!["Divine Deflection", COMEUPPANCE]);
    cast_resolve(&mut t, P0, "Lightning Bolt", &[Entity::Player(P1)]);
    assert_eq!(
        t.g.result,
        Some(GameResult::Win(vec![P0])),
        "{}",
        t.dump_log()
    );
}

/// P0 has Urza's Armor ("If a source would deal damage to you, prevent 1 of that damage.")
/// and a Comeuppance, P1 Tomik (1 more) and a Comeuppance. P0 alone could end the loop, by
/// always applying Urza's Armor, then Comeuppance; they apply Tomik's effect first whenever
/// they may, so they go on choosing it after having chosen differently as told.
#[test]
fn a_player_who_can_end_the_loop_but_goes_back_to_going_on() {
    cr!("104.4b", "616.1", "733.3");
    interp!("prevention-followup-loops");
    supported("Urza's Armor");
    supported("Tomik, Izzet Sparkmage");
    let mut t = TestGame::new(2);
    t.set_step(P0, Step::PrecombatMain);
    t.battlefield(P0, "Urza's Armor");
    t.battlefield(P1, "Tomik, Izzet Sparkmage");
    cast_resolve(&mut t, P0, "Comeuppance", &[]);
    cast_resolve(&mut t, P1, "Comeuppance", &[]);
    picks(&mut t, P0, |_, _| vec![ONE_MORE, COMEUPPANCE, ONE_LESS]);
    picks(&mut t, P1, |_, _| vec![COMEUPPANCE]);
    cast_resolve(&mut t, P0, "Lightning Bolt", &[Entity::Player(P1)]);
    assert_eq!(t.g.result, None, "{}", t.dump_log());
    assert_eq!((t.life(P0), t.life(P1)), (20, 20));
}

/// P0 has Tomik (1 more), Urza's Armor (1 less) and a Comeuppance, P1 Gisela (P0 is dealt
/// double, P1 half) and a Comeuppance. Either player alone could end the loop, P0 with Urza's
/// Armor, then Comeuppance, P1 with Gisela, then Comeuppance; both apply Comeuppance alone if
/// they may, else what makes the damage larger, then Comeuppance. (Repeating "1 more, then
/// half" lowers the damage only to 1.)
#[test]
fn two_players_who_can_each_end_the_loop_but_go_back_to_going_on() {
    cr!("104.4b", "616.1", "733.3");
    interp!("prevention-followup-loops");
    supported("Urza's Armor");
    supported("Tomik, Izzet Sparkmage");
    supported("Gisela, Blade of Goldnight");
    let mut t = TestGame::new(2);
    t.set_step(P0, Step::PrecombatMain);
    t.battlefield(P0, "Tomik, Izzet Sparkmage");
    t.battlefield(P0, "Urza's Armor");
    t.battlefield(P1, "Gisela, Blade of Goldnight");
    cast_resolve(&mut t, P0, "Comeuppance", &[]);
    cast_resolve(&mut t, P1, "Comeuppance", &[]);
    picks(&mut t, P0, |_, _| vec![COMEUPPANCE, DOUBLE, ONE_LESS]);
    picks(&mut t, P1, |_, _| vec![COMEUPPANCE, ONE_MORE, HALF]);
    cast_resolve(&mut t, P0, "Lightning Bolt", &[Entity::Player(P1)]);
    assert_eq!(t.g.result, None, "{}", t.dump_log());
    assert_eq!((t.life(P0), t.life(P1)), (20, 20));
}
