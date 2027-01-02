//! Shared helpers for the item `rulings-notes-1` (`r_notes1_*.rs`): the card notes of Marvel
//! Super Heroes' release notes that Scryfall lacks, batches N01 and N02
//! (`docs/release-notes/README.md`). (The helpers of the rulings batches are used too.)

#![allow(dead_code)]

use mtg_engine::ability::*;
use mtg_engine::decision::{Agent, Answer, Decision};
use mtg_engine::mana::ManaType;
use mtg_engine::testing::*;
use mtg_engine::types::*;
use mtg_engine::*;
use std::collections::VecDeque;
use std::sync::{Arc, Mutex};

pub fn e(id: ObjectId) -> Entity {
    Entity::Object(id)
}

/// The object as it is now, as a target or choice.
pub fn now(t: &TestGame, id: ObjectId) -> Entity {
    Entity::Object(t.g.current(id))
}

/// `p`'s mana pool gets ten mana of each type.
pub fn rich(t: &mut TestGame, p: PlayerId) {
    for ty in [
        ManaType::W,
        ManaType::U,
        ManaType::B,
        ManaType::R,
        ManaType::G,
        ManaType::C,
    ] {
        t.g.players[p.idx()].mana_pool.add_type(ty, 10);
    }
}

/// `p`'s mana pool is emptied, then gets the mana `mana` ("UUR"; "C" is colorless).
pub fn only_mana(t: &mut TestGame, p: PlayerId, mana: &str) {
    t.g.players[p.idx()].mana_pool = Default::default();
    for c in mana.chars() {
        let ty = match c {
            'W' => ManaType::W,
            'U' => ManaType::U,
            'B' => ManaType::B,
            'R' => ManaType::R,
            'G' => ManaType::G,
            _ => ManaType::C,
        };
        t.g.players[p.idx()].mana_pool.add_type(ty, 1);
    }
}

/// How much mana is in `p`'s pool.
pub fn mana_left(t: &TestGame, p: PlayerId) -> u32 {
    t.g.player(p).mana_pool.total() as u32
}

/// `p` casts the real card `name` from their hand with mana to spare and the given targets
/// (one per slot). Returns the spell; nothing resolves.
pub fn cast_rich(t: &mut TestGame, p: PlayerId, name: &str, targets: &[Entity]) -> ObjectId {
    crate::r_s01_common::supported(name);
    rich(t, p);
    let card = t.hand(p, name);
    t.cast_with(p, card, targets)
        .unwrap_or_else(|err| panic!("casting {name} failed: {err:?}"))
}

pub fn plus1(t: &TestGame, id: ObjectId) -> u32 {
    t.counters(id, counters::PLUS1)
}

pub fn tapped(t: &TestGame, id: ObjectId) -> bool {
    t.obj_now(id).tapped
}

/// `p` puts `n` +1/+1 counters on `id`, as a resolving effect of theirs would; what that
/// triggers is put on the stack.
pub fn grow(t: &mut TestGame, p: PlayerId, id: ObjectId, n: i32) {
    let target = now(t, id);
    let mut ctx = mtg_engine::eval::Ctx::new(None, p);
    ctx.targets = vec![vec![target]];
    t.g.exec(
        &Effect::AddCounters {
            what: Sel::Target(0),
            kind: counters::PLUS1.into(),
            n: Value::c(n),
        },
        &mut ctx,
    );
    t.g.flush_events();
    t.settle();
}

/// The permanent as it would be had it come under its controller's control on an earlier turn.
pub fn old(t: &mut TestGame, p: PlayerId, name: &str) -> ObjectId {
    let id = t.battlefield(p, name);
    t.g.turn.number = t.g.turn.number.max(3);
    t.g.objects[id.0 as usize].entered_turn = 1;
    id
}

/// Whether an ability of `source` is on the stack.
pub fn waiting(t: &TestGame, source: ObjectId) -> usize {
    crate::r_s25_common::abilities_from(t, source).len()
}

/// The prompts of the yes/no questions asked of `p` since decision `from`.
pub fn yes_no(t: &TestGame, p: PlayerId, from: usize) -> Vec<String> {
    t.asked()[from..]
        .iter()
        .filter_map(|(q, d)| match d {
            Decision::YesNo { prompt, .. } if *q == p => Some(prompt.clone()),
            _ => None,
        })
        .collect()
}

/// The names a player picks by (see [`picks`]) and the candidates there were so far.
#[derive(Default)]
pub struct PickList {
    pub names: VecDeque<Vec<&'static str>>,
    pub seen: Vec<Vec<Entity>>,
}

pub type Picks = Arc<Mutex<PickList>>;

/// Wraps `p`'s agent: the next choices among objects are answered with the candidates of the
/// given names, one list per choice (for objects that exist only once the effect resolves,
/// such as copies of cards). An empty list chooses nothing. After the last, the scripted
/// answers go on.
pub fn picks(t: &mut TestGame, p: PlayerId, names: &[&[&'static str]]) -> Picks {
    struct Picker {
        inner: Box<dyn Agent>,
        list: Picks,
    }
    impl Agent for Picker {
        fn decide(&mut self, g: &Game, p: PlayerId, d: &Decision) -> Answer {
            if let Decision::ChooseEntities { candidates, .. } = d {
                let mut list = self.list.lock().unwrap();
                list.seen.push(candidates.clone());
                if let Some(want) = list.names.pop_front() {
                    let mut chosen: Vec<Entity> = Vec::new();
                    for n in want {
                        let c = candidates
                            .iter()
                            .find(|c| {
                                !chosen.contains(c)
                                    && matches!(c, Entity::Object(o) if g.obj(*o).chars.name == n)
                            })
                            .unwrap_or_else(|| panic!("{n} isn't among the choices of {d:?}"));
                        chosen.push(*c);
                    }
                    return Answer::Entities(chosen);
                }
            }
            self.inner.decide(g, p, d)
        }
        fn only_choice(&mut self, g: &Game, p: PlayerId, d: &Decision) {
            if let Decision::ChooseEntities { candidates, .. } = d {
                let mut list = self.list.lock().unwrap();
                list.seen.push(candidates.clone());
                list.names.pop_front();
            }
            self.inner.only_choice(g, p, d);
        }
    }
    let list: Picks = Arc::new(Mutex::new(PickList {
        names: names.iter().map(|n| n.to_vec()).collect(),
        seen: vec![],
    }));
    let mut agents = t.g.agents.0.lock().unwrap();
    let inner = std::mem::replace(
        &mut agents[p.idx()],
        Box::new(mtg_engine::decision::PassiveAgent),
    );
    agents[p.idx()] = Box::new(Picker {
        inner,
        list: list.clone(),
    });
    drop(agents);
    list
}

/// The abilities on the stack, bottom first: each one's source and its targets.
pub fn abilities(t: &TestGame) -> Vec<(ObjectId, Vec<Entity>)> {
    use mtg_engine::object::StackKind;
    t.g.stack
        .iter()
        .filter_map(|id| match t.g.obj(*id).stack.as_deref().map(|s| &s.kind) {
            Some(StackKind::Activated { source, .. } | StackKind::Triggered { source, .. }) => {
                Some((*source, crate::r_s25_common::targets_of(t, *id)))
            }
            _ => None,
        })
        .collect()
}

/// How often a permanent has connived this turn.
pub fn connives(t: &TestGame) -> usize {
    use mtg_engine::events::Event;
    (t.turn_events.iter())
        .filter(|e| matches!(e, Event::Custom { name, .. } if *name == mtg_engine::kwa::connive::CONNIVED))
        .count()
}
