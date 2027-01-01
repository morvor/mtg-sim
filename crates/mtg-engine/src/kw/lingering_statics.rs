//! "If ~ leaves the battlefield, this effect continues until end of turn." (Titania's
//! Song): a static ability with [`StaticAbility::lingers`]. When its source leaves the
//! battlefield, its continuous effect goes on until the stated time. It's the same effect
//! continuing, so it still applies at each moment to whatever its text indicates (CR
//! 611.3a; one that enters later is affected as it enters, CR 611.3c), as the user decided
//! (register `static-effect-continuing-after-its-source-leaves-keeps-its-objects`), its
//! values following each object, with the static ability's timestamp (CR 613.7a).

use crate::ability::*;
use crate::events::Event;
use crate::game::{Affected, ContinuousEffect, Game};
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
            ..
        } = ev
        else {
            return;
        };
        // Its lingering static abilities, as it last existed (CR 603.10).
        let lingering: Vec<(Filter, Vec<Modification>, Duration)> = g
            .obj(*old)
            .chars
            .abilities
            .iter()
            .filter_map(|a| match &a.kind {
                AbilityKind::Static(StaticAbility {
                    effect: StaticEffect::Continuous { affected, mods },
                    lingers: Some(d),
                    ..
                }) => Some((affected.clone(), mods.clone(), d.clone())),
                _ => None,
            })
            .collect();
        if lingering.is_empty() {
            return;
        }
        let controller = g.obj(*old).controller;
        let timestamp = g.obj(*old).statics_timestamp();
        for (affected, mods, duration) in lingering {
            let id = g.new_effect_id();
            g.effects.push(ContinuousEffect {
                id,
                source: Some(*old),
                controller,
                timestamp,
                duration,
                affected: Affected::Filter(affected),
                mods,
                layer1: None,
                created_turn: g.turn.number,
            });
            g.dirty = true;
        }
    }
}

inventory::submit! { KeywordRegistration(&LingeringStatics) }
