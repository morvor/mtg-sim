//! Mutate (CR 702.140): "You may pay [cost] rather than pay this spell's mana cost. If
//! you do, it becomes a mutating creature spell and targets a non-Human creature with the
//! same owner as this spell." A mutating creature spell whose target is legal as it
//! resolves merges with it (CR 702.140c, 731.2); otherwise it resolves as a creature
//! spell (CR 702.140b).

use super::{KeywordRegistration, KeywordRules};
use crate::ability::*;
use crate::casting::CastOption;
use crate::game::Game;
use crate::keywords::{Keyword, KeywordKind};
use crate::object::*;
use crate::types::*;

pub struct Mutate;

/// `Value::Custom`: "the number of times ~ has mutated": the number of mutating creature
/// spells that merged with the source (CR 702.140c–d).
pub const TIMES_MUTATED: &str = "mutate:times this has mutated";
/// `TriggerCond::Custom`: "Whenever a creature you control mutates" (CR 702.140d).
pub const CREATURE_YOU_CONTROL_MUTATES: &str = "mutate:a creature you control mutates";

/// How many times the permanent `id` has mutated: each mutating spell that merged with it
/// added a component (a melded permanent's own two cards count as one component).
fn times_mutated(g: &Game, id: ObjectId) -> i64 {
    let o = g.obj(id);
    if o.merged_with.is_empty() || o.face == FaceState::Melded {
        return 0;
    }
    o.merged_with.len() as i64 - 1
}

/// Whether `spell` is on the stack cast for its mutate cost.
pub(crate) fn cast_mutating(g: &Game, spell: ObjectId) -> bool {
    let o = g.obj(spell);
    o.zone == Zone::Stack
        && o.stack
            .as_deref()
            .is_some_and(|si| matches!(si.cast.method, CastMethod::Keyword(KeywordKind::Mutate)))
}

/// The mutating spell's target: a non-Human creature with the same owner as the spell.
pub(crate) fn target_spec(g: &Game, spell: ObjectId) -> TargetSpec {
    let owner = g.obj(spell).owner;
    let owned: Vec<ObjectId> = g
        .battlefield
        .iter()
        .copied()
        .filter(|o| g.obj(*o).owner == owner)
        .collect();
    TargetSpec::object(
        Filter::And(vec![
            Filter::Type(CardType::Creature),
            Filter::Not(Box::new(Filter::Subtype("Human".into()))),
            Filter::Objects(owned),
        ]),
        "target non-Human creature with the same owner as this spell",
    )
}

/// The creature a mutating spell targets, if it's still a legal target.
fn legal_target(g: &Game, spell: ObjectId) -> Option<ObjectId> {
    let si = g.obj(spell).stack.as_deref()?;
    let t = *si.chosen.first()?.targets.first()?.first()?;
    let Entity::Object(t) = t else {
        return None;
    };
    let ctx = g.stack_ctx(spell);
    g.is_legal_target(&target_spec(g, spell), Entity::Object(t), &ctx, spell)
        .then_some(t)
}

impl KeywordRules for Mutate {
    fn kinds(&self) -> &'static [KeywordKind] {
        &[KeywordKind::Mutate]
    }

    /// CR 702.140a: an alternative cost, from wherever the card could be cast.
    fn cast_options(&self, g: &Game, p: PlayerId, card: ObjectId, kw: &Keyword) -> Vec<CastOption> {
        let o = g.obj(card);
        if o.zone != Zone::Hand(p)
            && !g.permitted_cards(p).contains(&card)
            && !super::cast_using_from_graveyard::allows(g, p, card, KeywordKind::Mutate)
        {
            return vec![];
        }
        let Some(cost) = kw.cost.clone() else {
            return vec![];
        };
        let mut opt = CastOption::normal(FaceState::Front);
        opt.method = CastMethod::Keyword(KeywordKind::Mutate);
        opt.alt_cost = Some(cost);
        opt.tag = Some("mutate");
        vec![opt]
    }

    /// A mutating creature spell targets a non-Human creature with the same owner.
    fn adjust_spell_body(&self, g: &Game, spell: ObjectId, _kw: &Keyword, mut body: Body) -> Body {
        if cast_mutating(g, spell) {
            body.targets.insert(0, target_spec(g, spell));
        }
        body
    }

    fn added_targets(&self, g: &Game, card: ObjectId, _opt: &CastOption) -> Vec<TargetSpec> {
        vec![target_spec(g, card)]
    }

    /// CR 702.140b: with an illegal target, it's no longer a mutating creature spell.
    fn is_mutating(&self, g: &Game, spell: ObjectId) -> bool {
        cast_mutating(g, spell) && legal_target(g, spell).is_some()
    }

    fn resolve_mutate(&self, g: &mut Game, spell: ObjectId) -> bool {
        if !cast_mutating(g, spell) {
            return false;
        }
        let Some(target) = legal_target(g, spell) else {
            return false;
        };
        crate::merge::mutate(g, spell, target);
        true
    }

    fn custom_value(&self, g: &Game, name: &str, ctx: &crate::eval::Ctx) -> Option<i64> {
        (name == TIMES_MUTATED).then(|| ctx.source.map_or(0, |s| times_mutated(g, s)))
    }

    fn custom_trigger(
        &self,
        g: &Game,
        name: &str,
        _src: ObjectId,
        ctl: PlayerId,
        ev: &crate::events::Event,
    ) -> Option<Vec<EventInfo>> {
        if name != CREATURE_YOU_CONTROL_MUTATES {
            return None;
        }
        Some(match ev {
            crate::events::Event::Custom {
                name: n,
                player,
                obj: Some(o),
                ..
            } if n == crate::merge::MUTATES
                && g.obj(*o).controller == ctl
                && g.obj(*o).is_creature() =>
            {
                vec![EventInfo {
                    object: Some(*o),
                    player: *player,
                    ..Default::default()
                }]
            }
            _ => vec![],
        })
    }
}

inventory::submit! { KeywordRegistration(&Mutate) }
