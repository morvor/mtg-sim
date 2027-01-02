//! Special actions (CR 116) that aren't tied to a keyword: turning a face-down manifested
//! or cloaked permanent face up (CR 116.2b; morph and disguise are in
//! `kw/morph_face_up.rs`), actions effects allow later (CR 116.2c), ignoring a static
//! ability's effect (CR 116.2d), discarding a card any time you could cast an instant
//! (CR 116.2e), turning a face-down conspiracy face up (CR 116.2j), and paying a Room's
//! unlock cost (CR 116.2m, in `rooms.rs`). Keyword special actions (suspend, foretell,
//! plot, companion) live in `kw/`.
//!
//! Special actions don't use the stack (CR 116.1); the player who takes one receives
//! priority afterward (CR 116.3), and the choice of how to pay hybrid or Phyrexian mana
//! symbols in its cost is made immediately before paying (CR 118.13c).

use crate::ability::*;
use crate::casting::Illegal;
use crate::decision::{Action, SpecialAction};
use crate::eval::Ctx;
use crate::game::Game;
use crate::keywords::KeywordKind;
use crate::mana::SpendContext;
use crate::object::*;
use crate::types::*;

/// A special action an effect allows a player to take later (CR 116.2c).
#[derive(Clone, Debug)]
pub struct SpecialOffer {
    pub id: u32,
    pub def: SpecialActionDef,
    /// The context of the effect that allowed it ("that permanent or player").
    pub ctx: Ctx,
    pub duration: Duration,
    pub repeatable: bool,
    pub created_turn: u32,
}

/// A card a keyword special action put somewhere, with the turn it happened: a foretold
/// card (CR 702.143a), a plotted card (CR 702.170a).
#[derive(Clone, Debug)]
pub struct KeywordMark {
    pub obj: ObjectId,
    pub kind: KeywordKind,
    pub turn: u32,
    /// A cost the effect that marked it gave it (a foretell cost other than the card's
    /// printed one, CR 702.143d).
    pub cost: Option<Cost>,
    /// A cost the effect gave it that is the mana cost of the face or half it's cast as,
    /// reduced by this much generic mana ("Its foretell cost is its mana cost reduced by
    /// {2}").
    pub mana_cost_reduced_by: Option<u32>,
}

/// Special-action state kept by the game.
#[derive(Clone, Debug, Default)]
pub struct SpecialState {
    pub offers: Vec<SpecialOffer>,
    pub next_offer: u32,
    pub marks: Vec<KeywordMark>,
    /// Each player's chosen companion (CR 103.2b), and whether they've put it into their
    /// hand (CR 702.139a).
    pub companions: Vec<(PlayerId, ObjectId, bool)>,
    /// How many spells are being cast / abilities activated right now, the cards drawn
    /// meanwhile (kept face down until then, CR 121.8), and the "as you draw it" choices
    /// waiting until then: (player, card, nth card drawn this turn).
    pub casting: u32,
    /// Cards being discarded to pay a cost right now (`Game::pay_cost_part`), also where
    /// `casting` is 0: a cost paid as a spell or ability resolves (CR 118.12), an attack or
    /// block cost, a special action's cost. A cost isn't an effect, so "if an effect causes
    /// you to discard a card" doesn't apply to such a discard (Library of Leng's ruling,
    /// `discard_rules::DISCARDED_BY_EFFECT`).
    pub cost_discards: u32,
    /// The spell whose optional additional costs are being checked for being payable
    /// (`cost_choices::Announcing`), its targets and the costs still to be announced not
    /// chosen yet: a cost reduction that depends on those is assumed to apply, as for a card
    /// only considered for casting (`spell_costs::undecided`).
    pub undecided: Option<ObjectId>,
    /// The names of the optional additional costs of that spell that won't be paid: offered
    /// and declined, or not payable (`cost_choices::Announcing::declined`).
    pub declined: Vec<smol_str::SmolStr>,
    /// The spell the cards spliced onto which are decided, or taken to be as it's checked
    /// whether one more could be paid for (`splice::offer_splices`).
    pub splices_decided: Option<ObjectId>,
    /// The card considered for casting with none of those reductions assumed to apply.
    pub nothing_assumed: Option<ObjectId>,
    /// The player casting a spell "if able" during a resolution right now (Wild
    /// Evocation's "casts it without paying its mana cost if able", CR 608.2g): they may
    /// still decline to activate mana abilities for it (CR 601.2g; see
    /// `cost_rules::agrees_to_activate_mana_abilities`).
    pub casting_if_able: Option<PlayerId>,
    /// That player once they've declined: casting the spell again, they pay its cost from
    /// their mana pool alone, none of their mana abilities (nor special actions that add
    /// mana) planned or activated (`mana_abilities::sources_inner`, `Effect::CastCard`). Also
    /// the player of a mana ability performed again as an illegal action is reversed
    /// (`kept_mana_abilities::perform_again`).
    pub pool_only: Option<PlayerId>,
    /// While the default X is looked for with many permanents that convoke or improvise could tap
    /// (`default_x::greatest_paid`): those try only their usual choices, and a payment is given
    /// up after few steps.
    pub short_search: bool,
    /// How many more symbols are tried for the payments planned, where one of many is to be chosen
    /// (`mana_abilities::price::at_the_least`, `mana_abilities::payments::each_payment`).
    pub steps_left: Option<crate::mana_abilities::StepsLeft>,
    /// This is a copy of the game that something is tried out on, whose players make the default
    /// choices (`mana_abilities::looking_ahead`, `mtg_api::legal::can_take`): no payment is looked
    /// for beside one that can be made (`mana_abilities::payments::each_payment`).
    pub tried_out: bool,
    /// While payments beside a planned one are looked for: what they may cost
    /// (`mana_abilities::payments::each_payment`).
    pub payment_limits: crate::mana_abilities::payments::Limits,
    /// The payment the player chose for the cost being paid, if they were asked
    /// (`mana_abilities::payments::choose`): what it costs. When the parts of the cost are then
    /// tried in another order, they aren't asked again.
    pub payment_chosen: Option<Vec<crate::mana_abilities::payments::Part>>,
    /// While a default choice is looked for that a spell with assist could be paid for with as much
    /// help as another player could give, as no choice is without (`Announcing::spendable_with_help`).
    pub counts_on_help: bool,
    /// On a copy of the game that looks ahead in a payment: how many objects there were as that
    /// began. Those that have come to be since aren't planned for (`mana_abilities::sources_inner`).
    pub planned_among: Option<usize>,
    /// While a keyword of a spell chooses by default how it pays for part of the spell's total cost
    /// (convoke, improvise, delve): those that pay after it that it counts on
    /// (`kw::PaidOtherwise`).
    pub pay_after: Vec<crate::keywords::KeywordKind>,
    /// The activated abilities being activated right now, innermost last (CR 602.2):
    /// (player, source, ability uid).
    pub activating: Vec<(PlayerId, ObjectId, u64)>,
    pub drawn_while_casting: Vec<ObjectId>,
    pub deferred_draws: Vec<(PlayerId, ObjectId, u32)>,
    /// Sticker sheets and the stickers on objects (CR 123).
    pub stickers: crate::stickers::StickerState,
    /// The unlocked designations of Rooms (CR 709.5c).
    pub rooms: crate::rooms::RoomState,
    /// Cards exiled as Adventure spells resolved (CR 716.3d).
    pub adventures: crate::adventure::AdventureState,
    /// Spells cast as prepare spells, and copies of them (CR 723.3d).
    pub prepare_spells: Vec<ObjectId>,
    /// Cards a player may spend mana of any type to cast (CR 118.14): (player, card,
    /// duration, source, turn created).
    pub any_type_mana: Vec<(PlayerId, ObjectId, Duration, Option<ObjectId>, u32)>,
    /// Cards a player may spend mana as though it were mana of any color to cast (CR
    /// 609.4b; colorless symbols still need colorless mana), as `any_type_mana`.
    pub any_color_mana: Vec<(PlayerId, ObjectId, Duration, Option<ObjectId>, u32)>,
    /// (source, player, turn): the player ignores the source's static effects until end
    /// of that turn (CR 116.2d).
    pub ignoring: Vec<(ObjectId, PlayerId, u32)>,
}

/// Marks `obj` as foretold/plotted/... this turn.
pub fn mark(g: &mut Game, obj: ObjectId, kind: KeywordKind) {
    mark_with_cost(g, obj, kind, None);
}

/// Marks `obj` as foretold/plotted/... this turn, with a cost the marking effect gives it.
pub fn mark_with_cost(g: &mut Game, obj: ObjectId, kind: KeywordKind, cost: Option<Cost>) {
    let turn = g.turn.number;
    g.special.marks.push(KeywordMark {
        obj,
        kind,
        turn,
        cost,
        mana_cost_reduced_by: None,
    });
}

/// Marks `obj` as foretold/plotted/... this turn, with a cost the marking effect gives it
/// equal to the mana cost of the face it's cast as reduced by {`n`}.
pub fn mark_with_reduced_mana_cost(g: &mut Game, obj: ObjectId, kind: KeywordKind, n: u32) {
    let turn = g.turn.number;
    g.special.marks.push(KeywordMark {
        obj,
        kind,
        turn,
        cost: None,
        mana_cost_reduced_by: Some(n),
    });
}

/// The turn `obj` was marked with `kind`, if it was (and is still the same object).
pub fn marked(g: &Game, obj: ObjectId, kind: KeywordKind) -> Option<u32> {
    g.special
        .marks
        .iter()
        .rev()
        .find(|m| m.obj == obj && m.kind == kind && g.is_live(obj))
        .map(|m| m.turn)
}

/// Whether `p` is ignoring the effects of `source` this turn (CR 116.2d).
pub fn ignores(g: &Game, source: ObjectId, p: PlayerId) -> bool {
    g.special
        .ignoring
        .iter()
        .any(|(s, q, turn)| *s == source && *q == p && *turn == g.turn.number)
}

/// The variable recording the id of the delayed triggered ability an effect created last
/// ([`SpecialActionEffect::StopDelayedTrigger`]).
pub const LAST_DELAYED: Var = vars::USER + 6490;

/// The delayed triggered ability a [`SpecialActionEffect::StopDelayedTrigger`] offer
/// stops, if it hasn't triggered (or been stopped) yet.
fn delayed_to_stop(g: &Game, o: &SpecialOffer) -> Option<u32> {
    let id = u32::try_from(*o.ctx.nums.get(&LAST_DELAYED)?).ok()?;
    g.delayed_triggers.iter().any(|d| d.id == id).then_some(id)
}

fn offer_active(g: &Game, o: &SpecialOffer) -> bool {
    if matches!(o.def.action, SpecialActionEffect::StopDelayedTrigger)
        && delayed_to_stop(g, o).is_none()
    {
        return false;
    }
    match o.duration {
        Duration::EndOfTurn => o.created_turn == g.turn.number,
        _ => !g.effect_expired(&o.duration, o.ctx.source, o.ctx.controller),
    }
}

/// Ends "until end of turn" special actions and ignoring (CR 514.2).
pub fn end_of_turn(g: &mut Game) {
    let turn = g.turn.number;
    g.special
        .offers
        .retain(|o| !(matches!(o.duration, Duration::EndOfTurn) && o.created_turn == turn));
    // Offers to stop a delayed triggered ability that has triggered.
    let stale: Vec<u32> = g
        .special
        .offers
        .iter()
        .filter(|o| {
            matches!(o.def.action, SpecialActionEffect::StopDelayedTrigger)
                && delayed_to_stop(g, o).is_none()
        })
        .map(|o| o.id)
        .collect();
    g.special.offers.retain(|o| !stale.contains(&o.id));
    g.special.ignoring.retain(|(_, _, t)| *t != turn);
}

/// Adds a special action offer (CR 116.2c).
pub fn offer(g: &mut Game, def: SpecialActionDef, ctx: &Ctx, duration: Duration, repeatable: bool) {
    let id = g.special.next_offer;
    g.special.next_offer += 1;
    let created_turn = g.turn.number;
    g.special.offers.push(SpecialOffer {
        id,
        def,
        ctx: ctx.clone(),
        duration,
        repeatable,
        created_turn,
    });
}

/// The special-action statics of objects, with the zones they function from.
fn static_actions(g: &Game) -> Vec<(ObjectId, u64, SpecialActionDef)> {
    let mut out = Vec::new();
    for id in g.live_objects() {
        let o = g.obj(id);
        for a in &o.chars.abilities {
            let AbilityKind::Static(s) = &a.kind else {
                continue;
            };
            let StaticEffect::SpecialAction(def) = &s.effect else {
                continue;
            };
            if g.ability_functions(o, s.zone, s.is_cda) {
                out.push((id, a.uid, def.clone()));
            }
        }
    }
    out
}

/// Whether `p` could turn the face-down permanent `id` face up for its morph or disguise
/// cost (CR 702.37e, 702.168d), by `kw/morph_face_up.rs` (with X = 0).
fn morph_or_disguise_payable(g: &Game, p: PlayerId, id: ObjectId) -> bool {
    crate::kw::morph_face_up::face_up_cost(g, id).is_some_and(|(_, mut cost)| {
        if let Some(m) = cost.mana.clone().filter(|m| m.has_x()) {
            cost.mana = Some(m.with_x(0));
        }
        g.can_pay_cost_keeping_source(p, &cost, Some(id), &Ctx::new(Some(id), p))
    })
}

/// The cost of turning a face-down manifested or cloaked permanent face up (CR 116.2b):
/// the mana cost of a creature card (CR 701.40b, 701.58b). A manifested or cloaked card
/// with morph or disguise may also be turned face up for that cost instead (CR 701.40c–d,
/// 701.58c–d), by `kw/morph_face_up.rs`.
pub fn turn_face_up_cost(g: &Game, id: ObjectId) -> Option<Cost> {
    let o = g.obj(id);
    if !o.face_down
        || o.zone != Zone::Battlefield
        || crate::rule_statics::face_up::cant_be_turned_face_up(g, id)
    {
        return None;
    }
    let card = o.card.as_ref()?;
    let face = card.characteristics(FaceState::Front);
    let kind = o.choices.text.as_deref().unwrap_or("");
    if matches!(kind, "Manifest" | "Cloak") && face.card_types.contains(CardType::Creature) {
        return face.mana_cost.clone().map(Cost::mana);
    }
    None
}

/// The special actions (other than keyword ones and playing lands) `p` could take now.
pub fn available(g: &Game, p: PlayerId) -> Vec<Action> {
    let mut out = Vec::new();
    if !g.has_priority(p) {
        return out;
    }
    // CR 116.2b: face-down permanents the player controls that can be turned face up.
    for id in g.battlefield.iter().copied() {
        let o = g.obj(id);
        if o.controller == p && o.face_down {
            if let Some(cost) = turn_face_up_cost(g, id) {
                if g.can_pay_cost_keeping_source(p, &cost, Some(id), &Ctx::new(Some(id), p)) {
                    out.push(Action::Special(SpecialAction::TurnFaceUp { obj: id }));
                }
            }
        }
    }
    // CR 116.2m: unlock costs of locked halves of Rooms.
    out.extend(crate::rooms::unlock_actions(g, p));
    // CR 116.2j: face-down conspiracies in the command zone the player owns.
    for id in g.command.iter().copied() {
        let o = g.obj(id);
        if o.owner == p && o.face_down && o.base.is(CardType::Conspiracy) {
            out.push(Action::Special(SpecialAction::TurnFaceUp { obj: id }));
        }
    }
    // CR 116.2d, 116.2e: special actions granted by static abilities.
    for (src, uid, def) in static_actions(g) {
        let ctl = g.obj(src).controller;
        let ctx = Ctx::new(Some(src), ctl);
        if !g.player_filter_matches(&def.who, p, &ctx) {
            continue;
        }
        if matches!(def.action, SpecialActionEffect::IgnoreSourceEffects) && ignores(g, src, p) {
            continue;
        }
        if g.can_pay_cost(p, &def.cost, Some(src), &Ctx::new(Some(src), p)) {
            out.push(Action::Special(SpecialAction::Static {
                source: src,
                ability: uid,
            }));
        }
    }
    // CR 116.2c: special actions effects allow.
    for o in &g.special.offers {
        if !offer_active(g, o) {
            continue;
        }
        if !g.player_filter_matches(&o.def.who, p, &o.ctx) {
            continue;
        }
        if g.can_pay_cost(p, &o.def.cost, o.ctx.source, &o.ctx) {
            out.push(Action::Special(SpecialAction::Offer { id: o.id }));
        }
    }
    out
}

/// The special actions effects allow `p` to take "any time you could activate a mana
/// ability" (CR 605.3a, 116.2c) whose cost is only life and that add mana ("you may pay 1
/// life. If you do, add {C}."), with `p` able to pay that life now: (offer id, context,
/// life each use costs, the mana effect). `mana_abilities::mana_sources` plans with
/// them, so they can be taken while a mana payment is being made.
pub fn mana_offers(g: &Game, p: PlayerId) -> Vec<(u32, Ctx, u32, Effect)> {
    let mut out = Vec::new();
    for o in &g.special.offers {
        if !o.def.mana_timing || !offer_active(g, o) {
            continue;
        }
        let SpecialActionEffect::Effect(e @ Effect::AddMana { .. }) = &o.def.action else {
            continue;
        };
        let cost = &o.def.cost;
        if cost.mana.is_some() || !cost.parts.iter().all(|c| matches!(c, CostPart::PayLife(_))) {
            continue;
        }
        if !g.player_filter_matches(&o.def.who, p, &o.ctx)
            || !g.can_pay_cost(p, cost, o.ctx.source, &o.ctx)
        {
            continue;
        }
        let mut ctx = o.ctx.clone();
        ctx.controller = p;
        let life: i64 = cost
            .parts
            .iter()
            .map(|c| match c {
                CostPart::PayLife(v) => g.eval_value(v, &ctx).max(0),
                _ => 0,
            })
            .sum();
        out.push((o.id, ctx, life as u32, e.clone()));
    }
    out
}

/// Pays the cost of a special action (CR 116.1). The choice of how to pay symbols that
/// can be paid in more than one way is made immediately before paying (CR 118.13c).
/// Nothing is paid if the whole cost can't be.
pub fn pay(g: &mut Game, p: PlayerId, cost: &Cost, src: Option<ObjectId>, ctx: &Ctx) -> bool {
    pay_for(g, p, cost, src, ctx, None)
}

/// [`pay`], for a special action whose cost mana may be restricted to ("Spend this mana
/// only to foretell cards", "... to unlock doors", CR 106.6).
pub fn pay_for(
    g: &mut Game,
    p: PlayerId,
    cost: &Cost,
    src: Option<ObjectId>,
    ctx: &Ctx,
    purpose: Option<crate::mana::SpendPurpose>,
) -> bool {
    pay_inner(g, p, cost, src, ctx, purpose, false)
}

/// [`pay_for`], for a special action that acts on the permanent `src` once the cost is
/// paid: turning it face up (CR 116.2b, 702.37e), unlocking one of its doors (CR 116.2m).
/// The payment keeps it on the battlefield: no mana ability sacrifices it
/// (`SpendContext::keep_source`; `Game::can_pay_cost_keeping_source` says whether the
/// cost can be paid so). If it leaves anyway as the cost is paid (chosen for a part such
/// as "return a Bird you control to its owner's hand"), it's a new object (CR 400.7) the
/// action can't act on: the action can't be completed, so it's reversed and nothing is
/// paid (CR 734.1). Actions that don't act on their source once it's paid ("sacrifice a
/// permanent ... to ignore this effect", which may be the source itself, CR 116.2d;
/// discarding Circling Vultures, CR 116.2e) use [`pay`].
pub fn pay_keeping_source(
    g: &mut Game,
    p: PlayerId,
    cost: &Cost,
    src: ObjectId,
    ctx: &Ctx,
    purpose: Option<crate::mana::SpendPurpose>,
) -> bool {
    pay_inner(g, p, cost, Some(src), ctx, purpose, true)
}

fn pay_inner(
    g: &mut Game,
    p: PlayerId,
    cost: &Cost,
    src: Option<ObjectId>,
    ctx: &Ctx,
    purpose: Option<crate::mana::SpendPurpose>,
    keep_source: bool,
) -> bool {
    let snapshot = g.clone();
    let mut cost = cost.clone();
    let with_life = crate::cost_rules::choose_payment_ways(g, p, src, &mut cost);
    // A special action isn't part of the effect that allows it (CR 116.1, 116.2c), and so neither
    // is its cost (`Ctx::cost_is_part_of_an_effect`).
    let mut ctx = ctx.clone();
    ctx.stack_obj = None;
    let spend = SpendContext {
        source: src,
        keep_source,
        purpose,
        // "Spend this mana only on costs that contain {X}": a special action's cost with
        // {X}, X chosen immediately before it's paid (CR 107.3d; `ctx.cost_has_x` says so
        // once X is bound).
        has_x: ctx.cost_has_x || crate::defined_x_costs::contains_x(&cost),
        life_announced: with_life.life,
        life_permitted: with_life.mana > 0,
        ..Default::default()
    };
    match g.pay_total_cost(p, &cost, src, &spend, &ctx) {
        Ok(_) if !keep_source || src.is_none_or(|s| g.is_live(s)) => true,
        _ => {
            g.roll_back(snapshot);
            false
        }
    }
}

/// Takes a special action handled here. Returns None if it isn't one of these.
pub fn perform(g: &mut Game, p: PlayerId, sa: &SpecialAction) -> Option<Result<(), Illegal>> {
    if let Some(r) = crate::rooms::perform(g, p, sa) {
        return Some(r);
    }
    let bad = |s: &str| Some(Err(Illegal(s.into())));
    match sa {
        SpecialAction::TurnFaceUp { obj } => {
            let obj = *obj;
            if !g.is_live(obj) {
                return bad("no such object");
            }
            let o = g.obj(obj);
            if o.zone == Zone::Command {
                // CR 116.2j: a face-down conspiracy its owner turns face up.
                if o.owner != p || !o.face_down || !o.base.is(CardType::Conspiracy) {
                    return bad("can't turn that face up");
                }
                crate::variants::turn_face_up_in_command(g, obj);
                return Some(Ok(()));
            }
            if o.controller != p {
                return bad("you don't control that permanent");
            }
            // Morph and disguise: see `kw/morph_face_up.rs`. A manifested or cloaked
            // card with one of them may be turned face up either way (CR 701.40c–d,
            // 701.58c–d): its controller chooses when both costs could be paid.
            let cost = turn_face_up_cost(g, obj)?;
            if morph_or_disguise_payable(g, p, obj) {
                let mana_payable =
                    g.can_pay_cost_keeping_source(p, &cost, Some(obj), &Ctx::new(Some(obj), p));
                if !mana_payable
                    || g.ask_option(
                        p,
                        Some(obj),
                        "Turn it face up by paying",
                        vec!["Its mana cost".into(), "Its morph or disguise cost".into()],
                    ) == 1
                {
                    return None;
                }
            }
            // Mana that may be spent only to turn permanents face up pays it (CR 106.6).
            let way = if g.obj(obj).choices.text.as_deref() == Some("Cloak") {
                crate::mana::FaceUpWay::Cloak
            } else {
                crate::mana::FaceUpWay::Manifest
            };
            let purpose = Some(crate::mana::SpendPurpose::TurnFaceUp(way));
            if !pay_keeping_source(g, p, &cost, obj, &Ctx::new(Some(obj), p), purpose) {
                return bad("can't pay the cost");
            }
            crate::facedown::turn_face_up(g, obj, true);
            Some(Ok(()))
        }
        SpecialAction::Static { source, ability } => {
            let (source, ability) = (*source, *ability);
            let Some((_, _, def)) = static_actions(g)
                .into_iter()
                .find(|(s, u, _)| *s == source && *u == ability)
            else {
                return bad("no such special action");
            };
            let ctl = g.obj(source).controller;
            if !g.player_filter_matches(&def.who, p, &Ctx::new(Some(source), ctl)) {
                return bad("you can't take that special action");
            }
            let mut ctx = Ctx::new(Some(source), p);
            if !pay(g, p, &def.cost, Some(source), &ctx) {
                return bad("can't pay the cost");
            }
            match &def.action {
                SpecialActionEffect::IgnoreSourceEffects => {
                    let turn = g.turn.number;
                    g.special.ignoring.push((source, p, turn));
                    g.dirty = true;
                    g.recompute();
                }
                SpecialActionEffect::Effect(e) => g.exec(e, &mut ctx),
                // Only offered by effects.
                SpecialActionEffect::StopDelayedTrigger => {}
            }
            Some(Ok(()))
        }
        SpecialAction::Offer { id } => {
            let Some(o) = g
                .special
                .offers
                .iter()
                .find(|o| o.id == *id && offer_active(g, o))
                .cloned()
            else {
                return bad("no such special action");
            };
            if !g.player_filter_matches(&o.def.who, p, &o.ctx) {
                return bad("you can't take that special action");
            }
            let mut ctx = o.ctx.clone();
            if !pay(g, p, &o.def.cost, o.ctx.source, &ctx) {
                return bad("can't pay the cost");
            }
            if !o.repeatable {
                g.special.offers.retain(|x| x.id != o.id);
            }
            match &o.def.action {
                SpecialActionEffect::Effect(e) => {
                    ctx.controller = p;
                    g.exec(e, &mut ctx);
                }
                SpecialActionEffect::StopDelayedTrigger => {
                    if let Some(id) = delayed_to_stop(g, &o) {
                        g.delayed_triggers.retain(|d| d.id != id);
                    }
                }
                SpecialActionEffect::IgnoreSourceEffects => {}
            }
            Some(Ok(()))
        }
        _ => None,
    }
}

fn not_players(f: &PlayerFilter, ps: &[PlayerId]) -> PlayerFilter {
    let mut v = vec![f.clone()];
    v.extend(
        ps.iter()
            .map(|p| PlayerFilter::Not(Box::new(PlayerFilter::Is(*p)))),
    );
    PlayerFilter::And(v)
}

fn not_objects(f: &Filter, objs: &[ObjectId]) -> Filter {
    if objs.is_empty() {
        return f.clone();
    }
    Filter::And(vec![
        f.clone(),
        Filter::Not(Box::new(Filter::Objects(objs.to_vec()))),
    ])
}

/// A restriction that doesn't apply to the players in `ps` or to objects they control
/// (`objs`) (CR 116.2d).
fn excluding(r: &Restriction, ps: &[PlayerId], objs: &[ObjectId]) -> Restriction {
    use Restriction as R;
    match r {
        R::CantAttack(f) => R::CantAttack(not_objects(f, objs)),
        R::CantBlock(f) => R::CantBlock(not_objects(f, objs)),
        R::CantAttackOrBlock(f) => R::CantAttackOrBlock(not_objects(f, objs)),
        R::DoesntUntap(f) => R::DoesntUntap(not_objects(f, objs)),
        R::DoesntUntapDuringUntapStepOf { who, what } => R::DoesntUntapDuringUntapStepOf {
            who: who.clone(),
            what: not_objects(what, objs),
        },
        R::CantCast { who, what } => R::CantCast {
            who: not_players(who, ps),
            what: what.clone(),
        },
        R::CantActivate {
            who,
            sources,
            include_mana,
        } => R::CantActivate {
            who: not_players(who, ps),
            sources: sources.clone(),
            include_mana: *include_mana,
        },
        R::CantGainLife(f) => R::CantGainLife(not_players(f, ps)),
        R::CantLoseLife(f) => R::CantLoseLife(not_players(f, ps)),
        R::CantSearch(f) => R::CantSearch(not_players(f, ps)),
        R::SorcerySpeedOnly(f) => R::SorcerySpeedOnly(not_players(f, ps)),
        R::CantPlayLands(f) => R::CantPlayLands(not_players(f, ps)),
        R::CantPlayLandCards { who, what } => R::CantPlayLandCards {
            who: not_players(who, ps),
            what: what.clone(),
        },
        R::MaxDrawsPerTurn(f, n) => R::MaxDrawsPerTurn(not_players(f, ps), *n),
        R::MaxSpellsPerTurn(f, n) => R::MaxSpellsPerTurn(not_players(f, ps), *n),
        other => other.clone(),
    }
}

/// CR 116.2d: restrictions from sources whose effects some players are ignoring don't
/// apply to those players or to the objects they control. Called as static abilities
/// are collected.
pub fn apply_ignoring(g: &Game, restrictions: &mut [(ObjectId, PlayerId, Restriction)]) {
    if g.special.ignoring.is_empty() {
        return;
    }
    for (src, _, r) in restrictions.iter_mut() {
        let ps: Vec<PlayerId> = g
            .special
            .ignoring
            .iter()
            .filter(|(s, _, t)| *s == *src && *t == g.turn.number)
            .map(|(_, p, _)| *p)
            .collect();
        if ps.is_empty() {
            continue;
        }
        let objs: Vec<ObjectId> = g
            .battlefield
            .iter()
            .copied()
            .filter(|o| ps.contains(&g.obj(*o).controller))
            .collect();
        *r = excluding(r, &ps, &objs);
    }
}
