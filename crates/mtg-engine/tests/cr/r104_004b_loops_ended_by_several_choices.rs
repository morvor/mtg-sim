//! Loops of prevention effects (register `prevention-followup-loops`) that end only by several
//! choices together, two chains begun by one event, and counters beyond what fits.

use crate::r614_audit_common::{cast_resolve, supported};
use mtg_engine::decision::{Agent, Answer, Decision, PassiveAgent};
use mtg_engine::game::{Game, GameResult};
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::*;
use std::sync::{Arc, Mutex};

/// Applies the first of the effects it wants that is offered.
struct Picks {
    inner: Box<dyn Agent>,
    asked: usize,
    count: Arc<Mutex<usize>>,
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
            *self.count.lock().unwrap() += 1;
            let wants = (self.wants)(self.asked, told(g));
            let i = wants
                .iter()
                .find_map(|w| {
                    // "#2 Comeuppance": the second one offered.
                    let (nth, w) = match w.strip_prefix("#2 ") {
                        Some(w) => (1, w),
                        None => (0, *w),
                    };
                    let w = w.to_lowercase();
                    options
                        .iter()
                        .enumerate()
                        .filter(|(_, o)| o.to_lowercase().contains(&w))
                        .nth(nth)
                        .map(|(i, _)| i)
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
) -> Arc<Mutex<usize>> {
    let mut agents = t.g.agents.0.lock().unwrap();
    let inner = std::mem::replace(&mut agents[p.idx()], Box::new(PassiveAgent));
    let count = Arc::new(Mutex::new(0));
    agents[p.idx()] = Box::new(Picks {
        inner,
        asked: 0,
        count: count.clone(),
        wants: Box::new(wants),
    });
    count
}

const COMEUPPANCE: &str = "Comeuppance (effect";
const ONE_LESS: &str = "prevent 1 of that damage";
const ONE_MORE: &str = "plus 1 instead";
const DOUBLE: &str = "double that damage";

/// P0 has Urza's Armor (1 less) and a Comeuppance, P1 Tomik (1 more) and two Comeuppances.
/// P0's Forked Bolt deals its damage to P1 or, if `both`, 1 to P1 and 1 to P1's
/// planeswalker; P1 has one Comeuppance prevent the damage to them and the other the damage
/// to the planeswalker (so two chains begin), then always uses the first one.
/// Returns how often P0 was asked which effect to apply.
fn forked(both: bool) -> (TestGame, usize) {
    supported("Urza's Armor");
    supported("Tomik, Izzet Sparkmage");
    supported("Forked Bolt");
    let mut t = TestGame::new(2);
    t.set_step(P0, Step::PrecombatMain);
    t.battlefield(P0, "Urza's Armor");
    t.battlefield(P1, "Tomik, Izzet Sparkmage");
    let jace = t.battlefield(P1, "Jace Beleren");
    t.g.obj_mut(jace).counters.insert("loyalty".into(), 5);
    cast_resolve(&mut t, P0, "Comeuppance", &[]);
    cast_resolve(&mut t, P1, "Comeuppance", &[]);
    cast_resolve(&mut t, P1, "Comeuppance", &[]);
    let count = picks(&mut t, P0, |_, _| vec![ONE_MORE, COMEUPPANCE, ONE_LESS]);
    picks(&mut t, P1, move |n, _| {
        if both && n == 2 {
            vec!["#2 Comeuppance (effect"]
        } else {
            vec![COMEUPPANCE]
        }
    });
    let mut targets = vec![Entity::Player(P1)];
    if both {
        targets.push(Entity::Object(jace));
    }
    t.lands(P0, "Mountain", 1);
    let bolt = t.hand(P0, "Forked Bolt");
    t.cast(P0, bolt).targets(&targets).go();
    t.resolve_all();
    assert_eq!(t.obj_now(jace).counters["loyalty"], 5);
    let n = *count.lock().unwrap();
    (t, n)
}

/// The second of two chains begun by one event: P0 hasn't given any answer in it yet, so
/// nothing keeps them from choosing as they like (CR 616.1).
#[test]
fn second_chain_isnt_bound_by_the_first_ones_answers() {
    cr!("616.1", "733.3");
    interp!("prevention-followup-loops");
    let (t, one) = forked(false);
    assert_eq!(t.g.result, None, "{}", t.dump_log());
    let (t, two) = forked(true);
    assert_eq!(t.g.result, None, "{}", t.dump_log());
    // P0 is asked in the second chain, too, as often as in a chain of its own.
    assert!(two > one + 100, "asked {one} in one chain, {two} in two");
}

/// P1 has Tomik (1 more), Thor, Asgard's Avenger and two Comeuppances used in turn, so that
/// each time around has two instructions of P1's and two choices of P0's, who has Urza's
/// Armor (1 less) and a Comeuppance.
fn two_choices_a_round(prefer: Vec<&'static str>, alternate: bool) -> Option<GameResult> {
    let mut t = TestGame::new(2);
    t.set_step(P0, Step::PrecombatMain);
    t.battlefield(P0, "Urza's Armor");
    t.battlefield(P1, "Tomik, Izzet Sparkmage");
    t.battlefield(P1, "Thor, Asgard's Avenger");
    cast_resolve(&mut t, P0, "Comeuppance", &[]);
    cast_resolve(&mut t, P1, "Comeuppance", &[]);
    cast_resolve(&mut t, P1, "Comeuppance", &[]);
    picks(&mut t, P0, move |_, _| prefer.clone());
    picks(&mut t, P1, move |n, _| {
        if alternate && n % 2 == 0 {
            vec!["#2 Comeuppance (effect"]
        } else {
            vec![COMEUPPANCE]
        }
    });
    cast_resolve(&mut t, P0, "Lightning Bolt", &[Entity::Player(P1)]);
    t.g.result.clone()
}

/// P0 alone ends the loop by always applying Urza's Armor, then Comeuppance: it's no draw if
/// they do so only when told to.
#[test]
fn two_choices_a_round_that_end_the_loop_together() {
    cr!("104.4b", "616.1", "733.3");
    interp!("prevention-followup-loops");
    for alternate in [false, true] {
        assert_eq!(
            two_choices_a_round(vec![ONE_LESS, COMEUPPANCE], alternate),
            None
        );
        assert_eq!(
            two_choices_a_round(vec![ONE_MORE, COMEUPPANCE, ONE_LESS], alternate),
            None,
            "alternating {alternate}"
        );
    }
}

/// Damage doubled by two Furnaces of Rath goes back and forth between two Comeuppances until
/// P1 must end the loop with Purity. Selfless Squire has triggered for each prevention, for
/// more counters in all (with two Doubling Seasons) than a number of counters can be.
#[test]
fn more_counters_than_fit() {
    cr!("615.13", "122.1a");
    interp!("prevention-followup-loops");
    let mut t = TestGame::new(2);
    t.set_step(P0, Step::PrecombatMain);
    for (p, c) in [
        (P0, "Furnace of Rath"),
        (P0, "Furnace of Rath"),
        (P1, "Purity"),
        (P1, "Doubling Season"),
        (P1, "Doubling Season"),
        (P1, "Selfless Squire"),
    ] {
        supported(c);
        t.battlefield(p, c);
    }
    for p in [P0, P1] {
        cast_resolve(&mut t, p, "Comeuppance", &[]);
    }
    for p in [P0, P1] {
        picks(&mut t, p, |_, _| vec![DOUBLE, COMEUPPANCE]);
    }
    cast_resolve(&mut t, P0, "Lightning Bolt", &[Entity::Player(P1)]);
    assert_eq!(t.g.result, None, "{}", t.dump_log());
    let squire = t.named_on_battlefield("Selfless Squire")[0];
    assert_eq!(t.pt(squire), (i32::MAX, i32::MAX));
}

const HALF: &str = "prevent half that damage";

/// P0 has Tomik (1 more) and a Comeuppance, P1 Gisela (half of the damage to P1, twice the
/// damage to P0) and a Comeuppance; each applies the effects in the order given, unless told
/// to choose differently.
fn half_or_double(zero: Vec<&'static str>, one: Vec<&'static str>) -> Option<GameResult> {
    supported("Tomik, Izzet Sparkmage");
    supported("Gisela, Blade of Goldnight");
    let mut t = TestGame::new(2);
    t.set_step(P0, Step::PrecombatMain);
    t.battlefield(P0, "Tomik, Izzet Sparkmage");
    t.battlefield(P1, "Gisela, Blade of Goldnight");
    cast_resolve(&mut t, P0, "Comeuppance", &[]);
    cast_resolve(&mut t, P1, "Comeuppance", &[]);
    picks(&mut t, P0, move |_, _| zero.clone());
    picks(&mut t, P1, move |_, _| one.clone());
    cast_resolve(&mut t, P0, "Lightning Bolt", &[Entity::Player(P1)]);
    t.g.result.clone()
}

/// Either player ends the loop (the other only does what they're told): P0 by never doubling
/// the damage, P1 by halving it, then applying Comeuppance. So it's no draw if both go back
/// to the answers that keep it going whenever they may.
#[test]
fn players_who_go_back_to_doubling_and_adding() {
    cr!("104.4b", "616.1", "733.3");
    interp!("prevention-followup-loops");
    assert_eq!(
        half_or_double(vec![DOUBLE, COMEUPPANCE], vec![HALF, COMEUPPANCE]),
        None
    );
    for one in [
        vec![ONE_MORE, HALF, COMEUPPANCE],
        vec![ONE_MORE, COMEUPPANCE, HALF],
        vec![HALF, ONE_MORE, COMEUPPANCE],
        vec![COMEUPPANCE, ONE_MORE, HALF],
    ] {
        assert_eq!(half_or_double(vec![COMEUPPANCE], one.clone()), None);
        let both = half_or_double(vec![DOUBLE, COMEUPPANCE], one.clone());
        assert_eq!(both, None, "P1 applies {one:?}");
    }
}
