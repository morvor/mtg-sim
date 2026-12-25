//! "Note the number and kind of counters that were on that creature" and "return that
//! exiled card to the battlefield ... with the noted number and kind of counters on it"
//! (Tawnos's Coffin): an instruction notes, for the abilities linked to the resolving one
//! (CR 607.2e; a delayed triggered ability it creates is linked to it, CR 603.7), the
//! counters that were on the objects a variable holds, as they last existed (CR 608.2h);
//! a [`Destination`](crate::ability::Destination) with `noted_counters` has each object it
//! moves enter with the counters noted for it (CR 122.6). The records are kept in the
//! linked-object store (`linked_notes.rs`) under the ability's link. The wording is parsed
//! in `oracle/patterns/exile_with_auras_noted_counters.rs`.

use super::{KeywordRegistration, KeywordRules};
use crate::ability::Var;
use crate::eval::Ctx;
use crate::game::Game;
use crate::keywords::KeywordKind;
use crate::linked_notes::{LinkKey, Noted};
use crate::types::*;

/// `Effect::Custom` name prefix, followed by a variable number: "Note the number and kind
/// of counters that were on [the objects in that variable]".
pub const NOTE: &str = "noted counters: note the counters that were on variable ";

/// The instruction noting the counters of the objects in `var`.
pub fn note(var: Var) -> crate::ability::Effect {
    crate::ability::Effect::Custom(format!("{NOTE}{var}").into())
}

/// The variable a [`NOTE`] instruction is about.
pub fn note_var(name: &str) -> Option<Var> {
    name.strip_prefix(NOTE)?.parse().ok()
}

/// The key the resolving ability's notes are kept under.
fn key(ctx: &Ctx) -> Option<LinkKey> {
    Some(LinkKey::Ability(ctx.source?, ctx.link))
}

/// The counters noted for `obj` (or for the object it was before its latest zone change:
/// the exiled card a noted creature became) by the abilities linked to the one `ctx` is
/// about. Only that object's: a card the same ability exiled before, which returned and
/// was exiled again, is a new object each time (CR 400.7), and an earlier note is about
/// an earlier object.
pub fn noted_for(g: &Game, ctx: &Ctx, obj: ObjectId) -> Vec<(CounterKind, u32)> {
    let Some(k) = key(ctx) else {
        return vec![];
    };
    g.linked_notes
        .records(&k)
        .iter()
        .filter(|r| {
            r.first().and_then(Noted::object).is_some_and(|o| {
                // (Each of the cards of a merged or melded one, CR 713.8c, 731.3c.)
                o == obj || g.obj(o).next == Some(obj) || crate::merge::is_card_of(g, o, obj)
            })
        })
        .filter_map(|r| r.get(1).and_then(Noted::counters))
        .flatten()
        .cloned()
        .collect()
}

pub struct NotedCounters;

impl KeywordRules for NotedCounters {
    fn kinds(&self) -> &'static [KeywordKind] {
        &[]
    }

    fn custom_effect(&self, g: &mut Game, name: &str, ctx: &mut Ctx) -> bool {
        let Some(var) = note_var(name) else {
            return false;
        };
        let Some(k) = key(ctx) else {
            return true;
        };
        let objs: Vec<ObjectId> = ctx
            .vars
            .get(&var)
            .into_iter()
            .flatten()
            .filter_map(|e| e.object())
            .collect();
        for o in objs {
            // As it last existed: an object that has left the battlefield keeps the
            // counters it had there (CR 608.2h).
            let counters: Vec<(CounterKind, u32)> = g
                .obj(o)
                .counters
                .iter()
                .filter(|(_, n)| **n > 0)
                .map(|(k, n)| (k.clone(), *n))
                .collect();
            g.linked_notes
                .push(k.clone(), vec![Noted::Object(o), Noted::Counters(counters)]);
        }
        true
    }
}

inventory::submit! { KeywordRegistration(&NotedCounters) }
