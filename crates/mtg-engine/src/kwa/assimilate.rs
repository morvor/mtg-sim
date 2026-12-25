//! CR 701.72: assimilate.
//!
//! * To assimilate a permanent, its performer gains control of it and puts a +1/+1 counter
//!   on it, and it becomes a Borg artifact creature (CR 701.72a).
//! * To assimilate a permanent card in another zone, its performer puts it onto the
//!   battlefield under their control with a +1/+1 counter on it, and it's a Borg artifact
//!   creature (CR 701.72b). A card that isn't a permanent card isn't assimilated.
//! * "Becomes a Borg artifact creature" keeps the object's other card types and its
//!   subtypes other than creature types, and replaces its creature types with Borg (CR
//!   205.1b; the cards' reminder text: "It's a Borg artifact creature and loses all other
//!   creature types."). Both the control change and the type change last indefinitely.
//! * The permanents an object's ability assimilated are linked to it ([`Sel::Linked`] of
//!   that ability's link): "permanents assimilated with [this object]" (CR 701.72c, 607).

use super::*;
use crate::types::counters;

/// The type change assimilating makes (CR 701.72a, 205.1b).
pub fn borg_artifact_creature() -> Vec<Modification> {
    vec![
        Modification::RemoveAllCreatureTypes,
        Modification::AddTypes(vec![CardType::Artifact, CardType::Creature]),
        Modification::AddSubtypes(vec![Subtype::from("Borg")]),
    ]
}

pub struct Assimilate;

impl KeywordActionRules for Assimilate {
    fn actions(&self) -> &'static [KeywordAction] {
        &[KeywordAction::Assimilate]
    }

    fn perform(&self, g: &mut Game, a: &Args, ctx: &mut Ctx) {
        let Some(you) = g.eval_player(a.who, ctx) else {
            return;
        };
        let mut assimilated: Vec<ObjectId> = Vec::new();
        // Whether anything could be assimilated ("If you can't, ..."), even if an effect then
        // had a card go somewhere else (CR 614.6).
        let mut could = false;
        for o in g.resolve_objects(a.what, ctx) {
            if !g.is_live(o) {
                continue;
            }
            ctx.set_var(kvars::ASSIMILATING, vec![Entity::Object(o)]);
            let one = Sel::Var(kvars::ASSIMILATING);
            if on_battlefield(g, o) {
                // CR 701.72a.
                g.exec(
                    &Effect::GainControl {
                        what: one.clone(),
                        who: PlayerRef::Player(you),
                        duration: Duration::Permanent,
                    },
                    ctx,
                );
                g.exec(
                    &Effect::AddCounters {
                        what: one.clone(),
                        kind: counters::PLUS1.into(),
                        n: Value::c(1),
                    },
                    ctx,
                );
                g.exec(
                    &Effect::Modify {
                        what: one,
                        mods: borg_artifact_creature(),
                        duration: Duration::Permanent,
                    },
                    ctx,
                );
                assimilated.push(g.current(o));
                could = true;
            } else {
                // CR 701.72b: only a permanent card.
                if !g.obj(o).chars.is_permanent_type() {
                    continue;
                }
                let mut to = Destination::battlefield();
                to.controller = Some(PlayerRef::Player(you));
                to.with_counters = vec![(counters::PLUS1.into(), Value::c(1))];
                to.with_mods = borg_artifact_creature();
                g.exec(&Effect::Move { what: one, to }, ctx);
                could |= ctx.prev_happened;
                let now = g.current(o);
                if now != o && on_battlefield(g, now) {
                    assimilated.push(now);
                }
            }
        }
        ctx.set_done(!assimilated.is_empty(), could);
        // CR 701.72c: linked to the ability that assimilated them.
        if let Some(src) = ctx.source {
            if !assimilated.is_empty() {
                // (A card put onto the battlefield may be linked by the move already.)
                let linked = g.objects[src.0 as usize]
                    .linked
                    .entry(ctx.link)
                    .or_default();
                for o in assimilated {
                    if !linked.contains(&o) {
                        linked.push(o);
                    }
                }
            }
        }
    }
}

inventory::submit! { KeywordActionRegistration(&Assimilate) }
