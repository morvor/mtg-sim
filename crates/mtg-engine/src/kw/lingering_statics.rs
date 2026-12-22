//! "If ~ leaves the battlefield, this effect continues until end of turn." (Titania's
//! Song): a static ability with [`StaticAbility::lingers`]. When its source leaves the
//! battlefield, its continuous effect goes on, until the stated time, for the objects it
//! was applying to then, and only those (no rule covers a static ability's effect outliving
//! its source: provisional interpretation
//! `static-effect-continuing-after-its-source-leaves-keeps-its-objects`), each value it
//! uses determined as it leaves (CR 608.2h), keeping the static ability's timestamp
//! (CR 613.7a): it's the same effect continuing.

use crate::ability::*;
use crate::events::Event;
use crate::game::Game;
use crate::keywords::KeywordKind;
use crate::kw::{KeywordRegistration, KeywordRules};
use crate::object::Zone;

struct LingeringStatics;

impl KeywordRules for LingeringStatics {
    fn kinds(&self) -> &'static [KeywordKind] {
        &[]
    }

    fn on_event(&self, g: &mut Game, ev: &Event) {
        let Event::ZoneChange {
            old,
            from: Zone::Battlefield,
            lookback,
            ..
        } = ev
        else {
            return;
        };
        // Its lingering static abilities, as it last existed (CR 603.10).
        let lingering: Vec<(u64, Filter, Vec<Modification>, Duration)> = g
            .obj(*old)
            .chars
            .abilities
            .iter()
            .filter_map(|a| match &a.kind {
                AbilityKind::Static(StaticAbility {
                    effect: StaticEffect::Continuous { affected, mods },
                    lingers: Some(d),
                    ..
                }) => Some((a.uid, affected.clone(), mods.clone(), d.clone())),
                _ => None,
            })
            .collect();
        if lingering.is_empty() {
            return;
        }
        let controller = g.obj(*old).controller;
        let timestamp = g.obj(*old).timestamp;
        for (uid, affected, mods, duration) in lingering {
            // The objects it was applying to just before it left: those it started to
            // apply to as characteristics were last computed (CR 613.6), not those its
            // text describes without it. (With a later March of the Machines, Titania's
            // Song's effect applied first, a dependency loop, CR 613.8b, and the artifacts
            // it made creatures stay affected though March's effect would now make them
            // creatures anyway.)
            let was_affecting = lookback.as_ref().and_then(|lb| {
                lb.static_affected
                    .iter()
                    .find(|((src, u), _)| src == old && *u == uid)
                    .map(|(_, objs)| objs.clone())
            });
            let affected = match was_affecting {
                Some(objs) => Filter::Objects(objs),
                // Without a look-back snapshot: those its text describes without it.
                None => affected,
            };
            g.recompute();
            let mut ctx = crate::eval::Ctx::new(Some(*old), controller);
            let before = g.effects.len();
            g.exec(
                &Effect::Modify {
                    what: Sel::All(affected),
                    mods,
                    duration,
                },
                &mut ctx,
            );
            for e in &mut g.effects[before..] {
                e.timestamp = timestamp;
            }
            g.dirty = true;
        }
    }
}

inventory::submit! { KeywordRegistration(&LingeringStatics) }
