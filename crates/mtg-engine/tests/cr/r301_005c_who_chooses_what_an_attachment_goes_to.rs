//! An effect that would attach an Equipment or an Aura to more than one creature ("create a
//! token, then attach this Equipment to it" with the token created twice): the controller of
//! the Equipment or Aura, not of the effect, chooses which one it goes to (CR 301.5c, 303.4d).

use super::r105_util::add_pool;
use super::r601_audit_common::supported;
use mtg_engine::decision::{Agent, Answer, Decision, PassiveAgent};
use mtg_engine::mana::ManaType;
use mtg_engine::testing::*;
use mtg_engine::*;
use std::collections::VecDeque;

fn rich(t: &mut TestGame, p: PlayerId) {
    for ty in [ManaType::W, ManaType::U, ManaType::B, ManaType::C] {
        add_pool(t, p, &[ty; 4]);
    }
}

/// The tokens of the creature type `kind` that `p` controls, in the order they were created.
fn tokens(t: &TestGame, p: PlayerId, kind: &str) -> Vec<Entity> {
    t.g.permanents()
        .filter(|o| o.is_token() && o.controller == p && o.chars.has_subtype(kind))
        .map(|o| Entity::Object(o.id))
        .collect()
}

/// `p` answers the next questions of what to attach something to with the candidates at these
/// positions (the tokens exist only once the effect resolves).
fn hosts(t: &mut TestGame, p: PlayerId, picks: &[usize]) {
    struct Hosts {
        inner: Box<dyn Agent>,
        picks: VecDeque<usize>,
    }
    impl Agent for Hosts {
        fn decide(&mut self, g: &Game, p: PlayerId, d: &Decision) -> Answer {
            // (Asked of the script too, which keeps the log.)
            let scripted = self.inner.decide(g, p, d);
            match d {
                Decision::ChooseEntities {
                    candidates, prompt, ..
                } if prompt.contains("what to attach") => match self.picks.pop_front() {
                    Some(i) => Answer::Entities(vec![candidates[i]]),
                    None => scripted,
                },
                _ => scripted,
            }
        }
    }
    let mut agents = t.g.agents.0.lock().unwrap();
    let inner = std::mem::replace(&mut agents[p.idx()], Box::new(PassiveAgent));
    agents[p.idx()] = Box::new(Hosts {
        inner,
        picks: picks.iter().copied().collect(),
    });
}

/// The choices of what to attach something to made since `from`: who was asked, and between what.
fn choices(t: &TestGame, from: usize) -> Vec<(PlayerId, Vec<Entity>)> {
    t.offered_since(from)
        .into_iter()
        .filter_map(|(p, d)| match d {
            Decision::ChooseEntities {
                candidates, prompt, ..
            } if prompt.contains("what to attach") => Some((p, candidates)),
            _ => None,
        })
        .collect()
}

#[test]
fn an_equipments_controller_chooses_which_of_two_germs_it_equips() {
    cr!("301.5c", "702.92a", "701.3a");
    for name in ["Batterskull", "Stolen Uniform", "Doubling Season"] {
        supported(name);
    }
    for stolen in [false, true] {
        let mut t = TestGame::new(2);
        t.battlefield(P0, "Doubling Season");
        let bears = t.battlefield(P1, "Grizzly Bears");
        rich(&mut t, P0);
        let skull = t.hand(P0, "Batterskull");
        t.cast(P0, skull).go();
        t.resolve();
        let skull = t.g.current(skull);
        assert_eq!(t.stack_len(), 1);
        if stolen {
            // P1 takes it in response to its living weapon ability, for the turn.
            rich(&mut t, P1);
            let uniform = t.hand(P1, "Stolen Uniform");
            t.cast(P1, uniform).target(bears).target(skull).go();
            t.resolve();
            assert_eq!(t.obj(skull).controller, P1);
            assert_eq!(t.obj(skull).attached_to, Some(Entity::Object(bears)));
        }
        let (who, other) = if stolen { (P1, P0) } else { (P0, P1) };
        let from = t.asked().len();
        hosts(&mut t, who, &[1]);
        hosts(&mut t, other, &[0]);
        t.resolve();
        // (The other Germ is gone by now: a 0/0.)
        let asked = choices(&t, from);
        assert_eq!(asked.len(), 1);
        assert_eq!((asked[0].0, asked[0].1.len()), (who, 2));
        assert_eq!(t.obj(skull).attached_to, Some(asked[0].1[1]));
        assert_eq!(tokens(&t, P0, "Germ"), [asked[0].1[1]]);
    }
}

#[test]
fn each_of_several_equipment_goes_where_it_is_chosen_to() {
    cr!("301.5c", "701.3a");
    let all = ["Helm of Kaldra", "Sword of Kaldra", "Shield of Kaldra"];
    for name in all {
        supported(name);
    }
    let mut t = TestGame::new(2);
    t.battlefield(P0, "Doubling Season");
    // (So that both tokens stay, CR 704.5j.)
    t.battlefield(P0, "Mirror Gallery");
    let [helm, sword, shield] = all.map(|n| t.battlefield(P0, n));
    rich(&mut t, P0);
    t.activate(P0, helm, 0, &[]).unwrap();
    let from = t.asked().len();
    hosts(&mut t, P0, &[0, 1, 0]);
    t.resolve();
    let kaldras = tokens(&t, P0, "Avatar");
    assert_eq!(kaldras.len(), 2);
    assert_eq!(choices(&t, from), vec![(P0, kaldras.clone()); 3]);
    for (equipment, i) in [(helm, 0), (sword, 1), (shield, 0)] {
        assert_eq!(t.obj(equipment).attached_to, Some(kaldras[i]));
    }
}

#[test]
fn an_auras_controller_chooses_which_of_two_cats_it_enchants() {
    cr!("303.4d", "701.3a");
    for name in ["Ajani's Chosen", "Aura Graft", "Pacifism"] {
        supported(name);
    }
    for stolen in [false, true] {
        let mut t = TestGame::new(2);
        t.battlefield(P0, "Ajani's Chosen");
        t.battlefield(P0, "Doubling Season");
        let bears = t.battlefield(P1, "Grizzly Bears");
        let giant = t.battlefield(P0, "Hill Giant");
        rich(&mut t, P0);
        let aura = t.hand(P0, "Pacifism");
        t.cast(P0, aura).target(bears).go();
        t.resolve();
        let aura = t.g.current(aura);
        assert_eq!(t.stack_len(), 1);
        if stolen {
            rich(&mut t, P1);
            let graft = t.hand(P1, "Aura Graft");
            t.answer_choose(P1, &[Entity::Object(giant)]);
            t.cast(P1, graft).target(aura).go();
            t.resolve();
            assert_eq!(t.obj(aura).controller, P1);
            assert_eq!(t.obj(aura).attached_to, Some(Entity::Object(giant)));
        }
        let (who, other) = if stolen { (P1, P0) } else { (P0, P1) };
        let from = t.asked().len();
        // Whether to attach it is up to the ability's controller.
        t.answer_yes(P0, true);
        hosts(&mut t, who, &[1]);
        hosts(&mut t, other, &[0]);
        t.resolve();
        let cats = tokens(&t, P0, "Cat");
        assert_eq!(cats.len(), 2);
        assert_eq!(choices(&t, from), [(who, cats.clone())]);
        assert_eq!(t.obj(aura).attached_to, Some(cats[1]));
    }
}

/// Put onto the battlefield attached to a token that was created twice: one of them, as the
/// player it enters under the control of chooses.
#[test]
fn an_equipment_enters_attached_to_one_of_two_tokens() {
    cr!("301.5c", "301.5e");
    for name in ["Forum Filibuster", "Short Sword"] {
        supported(name);
    }
    for pick in [0, 1] {
        let mut t = TestGame::new(2);
        t.battlefield(P0, "Doubling Season");
        t.battlefield(P0, "Forum Filibuster");
        let sword = t.graveyard(P0, "Short Sword");
        t.advance_to(P0, turn::Step::Upkeep);
        t.answer_targets(P0, &[Entity::Object(sword)]);
        let from = t.asked().len();
        hosts(&mut t, P0, &[pick]);
        t.resolve_all();
        let inklings = tokens(&t, P0, "Inkling");
        assert_eq!(inklings.len(), 2);
        assert_eq!(choices(&t, from), [(P0, inklings.clone())]);
        let sword = t.g.current(sword);
        assert_eq!(t.obj(sword).attached_to, Some(inklings[pick]));
    }
}
