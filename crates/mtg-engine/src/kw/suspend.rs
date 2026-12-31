//! CR 702.62 Suspend. "Suspend N—[cost]" means "If you could begin to cast this card by
//! putting it onto the stack from your hand, you may pay [cost] and exile it with N time
//! counters on it. This action doesn't use the stack" (a special action, CR 116.2f), "At
//! the beginning of your upkeep, if this card is suspended, remove a time counter from
//! it," and "When the last time counter is removed from this card, if it's exiled, you
//! may play it without paying its mana cost if able. If you don't, it remains exiled. If
//! you cast a creature spell this way, it gains haste until you lose control of the spell
//! or the permanent it becomes."
//!
//! "Suspend X—[cost]. X can't be 0." (Roiling Horror) is suspend whose number of time
//! counters is the X (at least 1) paid in its cost; its keyword has `n` = -1.

use super::{KeywordRegistration, KeywordRules};
use crate::ability::*;
use crate::casting::{CastOption, Illegal};
use crate::decision::{Action, Answer, Decision, SpecialAction};
use crate::eval::Ctx;
use crate::events::MoveCause;
use crate::game::{Affected, ContinuousEffect, Game};
use crate::keywords::{Keyword, KeywordKind};
use crate::object::*;
use crate::replacement::{EtbInfo, MoveEv};
use crate::types::*;

pub struct Suspend;

/// The custom effect name of the last ability ("you may play it without paying its mana
/// cost").
pub const CAST_SUSPENDED: &str = "suspend_cast";

/// `TriggerCond::Custom`: "Whenever a time counter is removed from this card" (Roiling
/// Horror, a card with suspend X): triggers once for each time counter removed.
pub const TIME_COUNTER_REMOVED: &str = "suspend:a time counter is removed from this card";

/// `Condition::Custom`: the controller of the haste effect still controls the creature
/// spell cast with suspend (the effect's source), or the permanent it became.
const STILL_CONTROLLED: &str = "suspend:you control the spell or the permanent it became";

fn suspend_keyword(g: &Game, card: ObjectId) -> Option<Keyword> {
    g.obj(card)
        .chars
        .keywords()
        .find(|k| k.kind == KeywordKind::Suspend)
        .cloned()
}

/// "If you could begin to cast this card by putting it onto the stack from your hand",
/// considering effects that would prohibit casting it (CR 702.62a, 702.62c).
fn could_begin_to_cast(g: &Game, p: PlayerId, card: ObjectId) -> bool {
    let chars = g.face_characteristics(card, FaceState::Front);
    g.obj(card).zone == Zone::Hand(p)
        && g.timing_allows_cast(p, card, &chars, &CastOption::normal(FaceState::Front))
        && !g.cast_prohibited(p, card, &chars)
}

/// "Suspend X—[cost]. X can't be 0." (Roiling Horror): the number of time counters is the
/// X paid in the cost (`n` is -1).
fn is_suspend_x(kw: &Keyword) -> bool {
    kw.n.is_some_and(|n| n < 0)
}

/// The suspend cost with X (if any) bound to `x`.
fn cost_with_x(kw: &Keyword, x: u32) -> Cost {
    let mut cost = kw.cost.clone().unwrap_or_default();
    if let Some(m) = cost.mana.as_mut() {
        *m = m.with_x(x);
    }
    cost
}

fn time_counters(sel: Sel) -> Value {
    Value::CountersOn(Box::new(sel), Some(counters::TIME.into()))
}

impl KeywordRules for Suspend {
    fn kinds(&self) -> &'static [KeywordKind] {
        &[KeywordKind::Suspend]
    }

    fn derived(&self, _kw: &Keyword) -> Option<Vec<Ability>> {
        // CR 702.62b: suspended = in exile, with suspend, with a time counter on it.
        let suspended = Condition::And(vec![
            Condition::SelMatches(Sel::This, Filter::InZone(ZoneKind::Exile)),
            Condition::Compare(time_counters(Sel::This), Cmp::Gt, Value::c(0)),
        ]);
        let mut upkeep = TriggeredAbility::new(
            TriggerCond::BeginningOf {
                step: TriggerStep::Upkeep,
                whose: PlayerRel::You,
            },
            Body::effect(Effect::RemoveCounters {
                what: Sel::This,
                kind: Some(counters::TIME.into()),
                n: Value::c(1),
            }),
        );
        upkeep.intervening_if = Some(suspended);
        upkeep.zone = FunctionZone::Exile;
        let mut last = TriggeredAbility::new(
            TriggerCond::Where {
                trigger: Box::new(TriggerCond::CountersRemoved {
                    filter: Filter::Source,
                    kind: Some(counters::TIME.into()),
                    each: false,
                }),
                cond: Condition::Compare(time_counters(Sel::This), Cmp::Eq, Value::c(0)),
            },
            Body::effect(Effect::Custom(CAST_SUSPENDED.into())),
        );
        last.intervening_if = Some(Condition::SelMatches(
            Sel::This,
            Filter::InZone(ZoneKind::Exile),
        ));
        last.zone = FunctionZone::Exile;
        Some(vec![
            AbilityDef::new(AbilityKind::Triggered(upkeep), "Suspend"),
            AbilityDef::new(AbilityKind::Triggered(last), "Suspend"),
        ])
    }

    fn custom_condition(&self, g: &Game, name: &str, ctx: &Ctx) -> Option<bool> {
        (name == STILL_CONTROLLED).then(|| {
            ctx.source.is_some_and(|s| {
                let now = g.current(s);
                g.is_live(now)
                    && matches!(g.obj(now).zone, Zone::Stack | Zone::Battlefield)
                    && g.obj(now).controller == ctx.controller
            })
        })
    }

    fn custom_trigger(
        &self,
        _g: &Game,
        name: &str,
        src: ObjectId,
        _ctl: PlayerId,
        ev: &crate::events::Event,
    ) -> Option<Vec<EventInfo>> {
        if name != TIME_COUNTER_REMOVED {
            return None;
        }
        // Once for each time counter removed from the card.
        Some(match ev {
            crate::events::Event::CountersRemoved {
                target: Entity::Object(o),
                kind,
                n,
                by,
            } if *o == src && kind.as_str() == counters::TIME => {
                let info = EventInfo {
                    object: Some(*o),
                    player: *by,
                    amount: 1,
                    ..Default::default()
                };
                vec![info; *n as usize]
            }
            _ => vec![],
        })
    }

    fn special_actions(&self, g: &Game, p: PlayerId) -> Vec<Action> {
        g.player(p)
            .hand
            .iter()
            .copied()
            .filter(|c| g.has_priority(p) && could_begin_to_cast(g, p, *c))
            .filter(|c| {
                suspend_keyword(g, *c).is_some_and(|k| {
                    // "Suspend X": X can't be 0, so at least X = 1 must be payable.
                    let cost = cost_with_x(&k, 1);
                    g.can_pay_cost(p, &cost, Some(*c), &Ctx::new(Some(*c), p))
                })
            })
            .map(|card| Action::Special(SpecialAction::Suspend { card }))
            .collect()
    }

    fn perform_special_action(
        &self,
        g: &mut Game,
        p: PlayerId,
        sa: &SpecialAction,
    ) -> Option<Result<(), Illegal>> {
        let SpecialAction::Suspend { card } = sa else {
            return None;
        };
        let card = *card;
        let bad = |s: &str| Some(Err(Illegal(s.into())));
        if !g.is_live(card) || !g.has_priority(p) || !could_begin_to_cast(g, p, card) {
            return bad("can't suspend that card now");
        }
        let Some(kw) = suspend_keyword(g, card) else {
            return bad("no suspend");
        };
        // "Suspend X—[cost with {X}]. X can't be 0.": the player chooses X, pays the cost
        // with that X, and exiles the card with X time counters.
        let x = if is_suspend_x(&kw) {
            let max = g.max_mana_available(p) as i64;
            let payable = |g: &Game, x: u32| {
                g.can_pay_cost(
                    p,
                    &cost_with_x(&kw, x),
                    Some(card),
                    &Ctx::new(Some(card), p),
                )
            };
            match g.ask(
                p,
                Decision::ChooseX {
                    source: card,
                    min: 1,
                    max,
                },
            ) {
                // X can't be 0, and the cost with the chosen X must be payable.
                Answer::Number(n) if n >= 1 && n <= max && payable(g, n as u32) => n as u32,
                _ => (1..=max.max(1) as u32)
                    .rev()
                    .find(|x| payable(g, *x))
                    .unwrap_or(1),
            }
        } else {
            0
        };
        let cost = cost_with_x(&kw, x);
        let mut ctx = Ctx::new(Some(card), p);
        // A suspend cost with {X} is a cost that contains {X} (CR 107.3d; Rosheen
        // Meanderer's ruling: "a suspend cost").
        ctx.cost_has_x = kw
            .cost
            .as_ref()
            .is_some_and(crate::defined_x_costs::contains_x);
        if !crate::special_actions::pay(g, p, &cost, Some(card), &ctx) {
            return bad("can't pay the suspend cost");
        }
        let new = g.move_object_ev(MoveEv {
            obj: card,
            to: Zone::Exile,
            pos: LibraryPosition::Top,
            cause: MoveCause::Exile,
            by: Some(p),
            etb: EtbInfo::default(),
            source: None,
        });
        if let Some(new) = new {
            let n = if is_suspend_x(&kw) {
                x
            } else {
                kw.n.unwrap_or(0).max(0) as u32
            };
            if n > 0 {
                // Suspending is a special action (CR 116.2f): not an effect.
                g.put_counters(
                    Entity::Object(new),
                    counters::TIME,
                    n,
                    crate::event_causes::CounterPut::rule(p),
                );
            }
        }
        Some(Ok(()))
    }
}

/// The last ability of suspend: its controller may play the exiled card without paying
/// its mana cost; a creature spell cast this way gains haste (CR 702.62a).
pub fn cast_suspended(g: &mut Game, ctx: &mut Ctx) {
    let Some(card) = ctx.source else {
        return;
    };
    if !g.is_live(card) || g.obj(card).zone != Zone::Exile {
        return;
    }
    let p = g.obj(card).owner;
    // (A land, exiled as a creature by the spell Suspend, is played as a land if it can be.)
    let (land, ways) = crate::casting::playable_as(g, p, card, true, None);
    if !land && ways.is_empty() {
        return;
    }
    let prompt = crate::prompts::whether_to_play(g, p, card, land, &ways, true);
    if !g.ask_yes_no(p, Some(card), &prompt, true) {
        return;
    }
    let Ok(Some(spell)) = crate::casting::play_during_resolution(g, p, card, true, None) else {
        return;
    };
    if g.obj(spell).chars.is(CardType::Creature) {
        // The effect follows the spell to the permanent it becomes (CR 611.3d), until its
        // caster loses control of the spell or that permanent.
        let id = g.new_effect_id();
        let ts = g.new_timestamp();
        let turn = g.turn.number;
        g.effects.push(ContinuousEffect {
            id,
            source: Some(spell),
            controller: p,
            timestamp: ts,
            duration: Duration::WhileCondition(Condition::Custom(STILL_CONTROLLED.into())),
            affected: Affected::Objects(vec![spell]),
            mods: vec![Modification::AddKeyword(Keyword::new(KeywordKind::Haste))],
            layer1: None,
            created_turn: turn,
        });
        g.carried_effects.push(id);
        g.dirty = true;
    }
}

inventory::submit! { KeywordRegistration(&Suspend) }
