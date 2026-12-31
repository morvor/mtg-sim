//! Shared helpers for the tests of RulesGuru's batch rg-11, first part
//! (`rulesguru_rg11a_*.rs`, docs/rulesguru/README.md): which replacement effect a player
//! applies first, and what was shuffled and created.

#![allow(dead_code)]

use mtg_engine::decision::{Agent, Answer, Decision};
use mtg_engine::events::Event;
use mtg_engine::testing::*;
use mtg_engine::*;

/// Whenever `p` orders replacement effects (CR 616.1), they apply the first one of
/// `order` that's offered (named by a part of its text); without one, their script answers.
pub fn prefer(t: &mut TestGame, p: PlayerId, order: &[&'static str]) {
    struct Prefer {
        inner: Box<dyn Agent>,
        order: Vec<&'static str>,
        script: std::sync::Arc<std::sync::Mutex<Script>>,
    }
    impl Agent for Prefer {
        fn decide(&mut self, g: &mtg_engine::game::Game, p: PlayerId, d: &Decision) -> Answer {
            if let Decision::ChooseReplacement { options } = d {
                let at = |n: &&str| options.iter().position(|o| o.contains(*n));
                if let Some(i) = self.order.iter().find_map(at) {
                    self.script.lock().unwrap().asked.push((p, d.clone()));
                    return Answer::Index(i);
                }
            }
            self.inner.decide(g, p, d)
        }

        fn only_choice(&mut self, g: &mtg_engine::game::Game, p: PlayerId, d: &Decision) {
            self.inner.only_choice(g, p, d);
        }
    }
    let script = t.script.clone();
    let mut agents = t.g.agents.0.lock().unwrap();
    let inner = std::mem::replace(
        &mut agents[p.idx()],
        Box::new(mtg_engine::decision::PassiveAgent),
    );
    agents[p.idx()] = Box::new(Prefer {
        inner,
        order: order.to_vec(),
        script,
    });
}

/// The names, controllers and owners of all the tokens, P0's first.
pub fn all_tokens(t: &TestGame) -> Vec<(String, PlayerId, PlayerId)> {
    let mut v: Vec<_> =
        t.g.permanents()
            .filter(|o| o.is_token())
            .map(|o| (o.chars.name.to_string(), o.controller, o.owner))
            .collect();
    v.sort_by_key(|(_, controller, _)| *controller);
    v
}

/// The players who ordered replacement effects since decision `from`.
pub fn who_ordered(t: &TestGame, from: usize) -> Vec<PlayerId> {
    let asked = t.asked();
    let of = |(p, d): &(PlayerId, Decision)| {
        matches!(d, Decision::ChooseReplacement { .. }).then_some(*p)
    };
    asked[from..].iter().filter_map(of).collect()
}

/// How often `p`'s library was shuffled this turn.
pub fn shuffles(t: &TestGame, p: PlayerId) -> usize {
    let events = t.g.turn_events.iter();
    events
        .filter(|e| matches!(e, Event::Shuffled { player } if *player == p))
        .count()
}

/// The names of the cards in `p`'s library from the top.
pub fn library(t: &TestGame, p: PlayerId) -> Vec<String> {
    let cards = t.g.player(p).library.iter().rev();
    cards.map(|c| t.g.obj(*c).chars.name.to_string()).collect()
}
