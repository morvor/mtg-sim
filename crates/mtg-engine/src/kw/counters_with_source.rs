//! "a land that a mire counter was put onto with ~ but that a mire counter has not been
//! removed from with ~" (Cyclopean Tomb): the counters the abilities of a source put on
//! and removed from objects, recorded in the linked-object store as the abilities resolve
//! (records `[source, object, kind, +1 put / -1 removed]`, oldest first), and the filter
//! ([`with_source_filter`]) of the objects whose latest such record for that kind is a
//! counter put. The source of a delayed triggered ability is the source of the ability
//! that created it (CR 603.7e), so "with ~" covers the delayed ability the Tomb's dying
//! creates. A permanent that changed zones is a new object (CR 400.7).
//!
//! Which of those objects the effect's controller may choose: those that still have such
//! counters, or all of them if none has any (register `cyclopean-tomb-land-choice`).

use crate::eval::Ctx;
use crate::events::Event;
use crate::game::Game;
use crate::keywords::KeywordKind;
use crate::kw::{KeywordRegistration, KeywordRules};
use crate::linked_notes::{LinkKey, Noted};
use crate::object::StackKind;
use crate::types::{Entity, ObjectId};

/// The store's rule, and the prefix of the custom filter's name (followed by the kind).
pub const COUNTERS_WITH_SOURCE: &str = "counter put onto it with ~ and not removed with ~:";

/// The filter's name for counters of `kind`.
pub fn with_source_filter(kind: &str) -> String {
    format!("{COUNTERS_WITH_SOURCE}{kind}")
}

/// The source of the resolving ability, if an ability is resolving.
fn resolving_source(g: &Game) -> Option<ObjectId> {
    let r = g.resolving?;
    match g.try_obj(r)?.stack.as_deref()?.kind {
        StackKind::Activated { source, .. } | StackKind::Triggered { source, .. } => Some(source),
        StackKind::Spell => None,
    }
}

/// Whether the latest record of counters of `kind` the source's abilities put on or
/// removed from `id` is a counter put.
fn put_and_not_removed(g: &Game, src: ObjectId, id: ObjectId, kind: &str) -> bool {
    g.linked_notes
        .records(&LinkKey::rule(COUNTERS_WITH_SOURCE))
        .iter()
        .filter(|r| {
            r[0] == Noted::Object(src) && r[1] == Noted::Object(id) && r[2].name() == Some(kind)
        })
        .last()
        .is_some_and(|r| r[3] == Noted::Number(1))
}

struct CountersWithSource;

impl KeywordRules for CountersWithSource {
    fn kinds(&self) -> &'static [KeywordKind] {
        &[]
    }

    fn on_event(&self, g: &mut Game, ev: &Event) {
        let (target, kind, n, sign) = match ev {
            Event::CountersAdded {
                target: Entity::Object(o),
                kind,
                n,
                ..
            } => (*o, kind, *n, 1),
            Event::CountersRemoved {
                target: Entity::Object(o),
                kind,
                n,
                ..
            } => (*o, kind, *n, -1),
            _ => return,
        };
        if n == 0 {
            return;
        }
        let Some(src) = resolving_source(g) else {
            return;
        };
        g.linked_notes.push(
            LinkKey::rule(COUNTERS_WITH_SOURCE),
            vec![
                Noted::Object(src),
                Noted::Object(target),
                Noted::Name(kind.clone()),
                Noted::Number(sign),
            ],
        );
    }

    fn custom_filter(&self, g: &Game, name: &str, id: ObjectId, ctx: &Ctx) -> Option<bool> {
        let kind = name.strip_prefix(COUNTERS_WITH_SOURCE)?;
        let Some(src) = ctx.source else {
            return Some(false);
        };
        if !put_and_not_removed(g, src, id, kind) {
            return Some(false);
        }
        if g.obj(id).counter(kind) > 0 {
            return Some(true);
        }
        // Without such counters, only if no such object has any.
        let any_with = g
            .linked_notes
            .records(&LinkKey::rule(COUNTERS_WITH_SOURCE))
            .iter()
            .filter(|r| r[0] == Noted::Object(src) && r[2].name() == Some(kind))
            .filter_map(|r| r[1].object())
            .any(|o| {
                g.is_live(o)
                    && g.obj(o).zone == crate::object::Zone::Battlefield
                    && g.obj(o).counter(kind) > 0
                    && put_and_not_removed(g, src, o, kind)
            });
        Some(!any_with)
    }
}

inventory::submit! { KeywordRegistration(&CountersWithSource) }
