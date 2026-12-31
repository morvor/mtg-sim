//! Illusionary Mask's constructs (the wording is parsed in
//! `oracle/patterns/face_down_cast.rs`):
//!
//! * [`PAYABLE_WITH_SPENT`] (`Filter::Custom`): "a creature card whose mana cost could be
//!   paid by some amount of, or all of, the mana you spent on {X}" — both the amount and
//!   the types of the mana spent on the ability's cost count (Illusionary Mask's ruling); a
//!   card with no mana cost can't be paid for (CR 118.6); X in its cost is 0 (CR 107.3).
//! * [`CAST_FACE_DOWN`] (`Effect::Custom`): "you may cast that card face down as a 2/2
//!   creature spell without paying its mana cost" — cast during the resolution (CR 608.2g)
//!   as a face-down spell (CR 708.4: like a morph spell, so it may be turned face up for a
//!   morph cost only if it would have morph, the ruling) for no cost; it can be responded
//!   to and countered (ruling). The spell is "it" afterwards.
//! * [`TURNS_UP_INSTEAD`] (`Effect::Custom`): "If the creature that spell becomes as it
//!   resolves has not been turned face up and would assign or deal damage, be dealt
//!   damage, or become tapped, instead it's turned face up and assigns or deals damage, is
//!   dealt damage, or becomes tapped." — a replacement effect (CR 614.1a, no stack) on the
//!   permanent the spell becomes (CR 400.7a-d, `linked_notes::followed`), which goes on
//!   after the source has left the battlefield (ruling); as it's turned face up its
//!   "enters" abilities don't apply (CR 708.8). The spells are kept in the linked-object
//!   store under [`SPELLS`] until the permanent has been turned face up, by this effect or
//!   any other way: from then on the effect doesn't apply, though it's face down again.

use super::{KeywordRegistration, KeywordRules};
use crate::ability::Var;
use crate::casting::CastOption;
use crate::eval::Ctx;
use crate::events::Event;
use crate::game::Game;
use crate::keywords::KeywordKind;
use crate::linked_notes::{followed, LinkKey, Noted};
use crate::mana::{Mana, ManaType, SpendContext};
use crate::object::{CastMethod, FaceState, Zone};
use crate::types::*;

/// `Filter::Custom`: a card whose mana cost could be paid by some or all of the mana spent
/// on the resolving ability's cost.
pub const PAYABLE_WITH_SPENT: &str =
    "whose mana cost could be paid by some amount of, or all of, the mana spent on {X}";

/// `Effect::Custom` name prefix, followed by a variable number: "you may cast [the card in
/// that variable] face down as a 2/2 creature spell without paying its mana cost".
pub const CAST_FACE_DOWN: &str =
    "you may cast the card in variable face down as a 2/2 creature spell without paying its mana cost: ";

/// `Effect::Custom`: the permanent the spell "it" (cast just before) becomes is turned face
/// up instead as it would assign or deal damage, be dealt damage, or become tapped.
pub const TURNS_UP_INSTEAD: &str =
    "the creature that spell becomes is turned face up instead as it would assign or deal damage, be dealt damage, or become tapped";

/// Rows `[spell]`: the spells [`TURNS_UP_INSTEAD`] applies to.
const SPELLS: &str = "face-down spells turned face up instead";

/// The instruction casting the card in `var`.
pub fn cast_face_down(var: Var) -> String {
    format!("{CAST_FACE_DOWN}{var}")
}

/// The variable of a [`CAST_FACE_DOWN`] instruction.
pub fn cast_var(name: &str) -> Option<Var> {
    name.strip_prefix(CAST_FACE_DOWN)?.parse().ok()
}

/// The mana spent on the cost of the ability `ctx` resolves.
fn spent(g: &Game, ctx: &Ctx) -> Vec<ManaType> {
    ctx.stack_obj
        .and_then(|s| g.try_obj(s))
        .and_then(|o| o.stack.as_deref())
        .map(|si| si.cast.mana_spent.clone())
        .unwrap_or_default()
}

/// Whether the mana cost of `card` could be paid by some or all of `spent` (with X as 0).
fn payable_with(g: &Game, card: ObjectId, spent: &[ManaType]) -> bool {
    let Some(cost) = g.obj(card).chars.mana_cost.clone() else {
        return false;
    };
    let pool: Vec<Mana> = spent.iter().map(|t| Mana::new(*t)).collect();
    crate::mana::find_payment(&pool, &cost.with_x(0), &SpendContext::default(), 0).is_some()
}

/// Whether `obj` is a face-down permanent that a recorded spell became and that hasn't been
/// turned face up.
fn masked(g: &Game, obj: ObjectId) -> bool {
    let Some(o) = g.try_obj(obj) else {
        return false;
    };
    o.face_down
        && o.zone == Zone::Battlefield
        && g.linked_notes
            .records(&LinkKey::rule(SPELLS))
            .iter()
            .filter_map(|r| r[0].object())
            .any(|s| g.obj(s).zone == Zone::Stack && followed(g, s) == Some(obj))
}

/// Turns `obj` face up instead, if it's such a permanent. One that can't be turned face up
/// (Karlov Watchdog) stays as it is, and the effect goes on applying to it: it "has not been
/// turned face up".
fn turn_up_instead(g: &mut Game, obj: ObjectId) {
    if !masked(g, obj) {
        return;
    }
    let by = g.obj(obj).controller;
    let before = g.describe(obj);
    if crate::facedown::turn_face_up_by(g, obj, by) {
        g.log(|_| format!("{before} is turned face up instead"));
        forget(g, obj);
    }
}

/// `obj` has been turned face up: the effect no longer applies to it ("has not been turned
/// face up"), even if it's turned face down again.
fn forget(g: &mut Game, obj: ObjectId) {
    if let Some(p) = g.obj(obj).prev {
        g.linked_notes
            .retain(&LinkKey::rule(SPELLS), |r| r[0] != Noted::Object(p));
    }
}

pub struct FaceDownCast;

impl KeywordRules for FaceDownCast {
    fn kinds(&self) -> &'static [KeywordKind] {
        &[]
    }

    fn custom_filter(&self, g: &Game, name: &str, id: ObjectId, ctx: &Ctx) -> Option<bool> {
        (name == PAYABLE_WITH_SPENT).then(|| payable_with(g, id, &spent(g, ctx)))
    }

    fn custom_effect(&self, g: &mut Game, name: &str, ctx: &mut Ctx) -> bool {
        if name == TURNS_UP_INSTEAD {
            let spells: Vec<ObjectId> = ctx
                .vars
                .get(&crate::ability::vars::IT)
                .into_iter()
                .flatten()
                .filter_map(|e| e.object())
                .filter(|s| g.obj(*s).zone == Zone::Stack)
                .collect();
            for s in spells {
                g.linked_notes
                    .push(LinkKey::rule(SPELLS), vec![Noted::Object(s)]);
            }
            return true;
        }
        let Some(var) = cast_var(name) else {
            return false;
        };
        let p = ctx.controller;
        ctx.vars.insert(crate::ability::vars::IT, vec![]);
        let Some(card) = ctx
            .vars
            .get(&var)
            .and_then(|v| v.iter().find_map(|e| e.object()))
        else {
            return true;
        };
        if !g.is_live(card) || g.obj(card).zone != Zone::Hand(p) {
            return true;
        }
        let mut opt = CastOption::normal(FaceState::Front);
        opt.method = CastMethod::FaceDown(KeywordKind::Morph);
        opt.alt_cost = Some(crate::ability::Cost::free());
        opt.any_time = true;
        let prompt = "Cast it face down as a 2/2 creature spell?";
        if !g.can_begin_cast_checking(p, card, &opt, true)
            || !g.ask_yes_no(p, Some(card), prompt, true)
        {
            return true;
        }
        if let Ok(spell) = g.cast_with_option(p, card, opt) {
            ctx.vars
                .insert(crate::ability::vars::IT, vec![Entity::Object(spell)]);
        }
        true
    }

    fn on_event(&self, g: &mut Game, ev: &Event) {
        // Turned face up for its morph cost or by an effect.
        if let Event::TurnedFaceUp { obj, .. } = ev {
            forget(g, *obj);
        }
    }

    fn before_tap(&self, g: &mut Game, obj: ObjectId) {
        turn_up_instead(g, obj);
    }

    fn before_damage(&self, g: &mut Game, events: &[(ObjectId, Entity, u32)]) {
        for (src, to, _) in events {
            turn_up_instead(g, *src);
            if let Entity::Object(o) = to {
                turn_up_instead(g, *o);
            }
        }
    }

    fn before_combat_damage_assignment(&self, g: &mut Game, creatures: &[ObjectId]) {
        for c in creatures {
            // A creature with 0 or less power assigns no combat damage (CR 510.1a).
            if masked(g, *c) && g.obj(*c).power() > 0 {
                turn_up_instead(g, *c);
            }
        }
    }
}

inventory::submit! { KeywordRegistration(&FaceDownCast) }
