//! Damage sources and prevention effects (CR 609.7, 615): choosing "a source of your
//! choice", locking the objects a resolved replacement or prevention effect refers to,
//! damage that can't be prevented, prevention shields shared by simultaneous damage, and
//! "damage is prevented" events.

use crate::ability::*;
use crate::eval::Ctx;
use crate::events::Event;
use crate::game::*;
use crate::object::*;
use crate::replacement::{ReplEvent, ReplKey};
use crate::types::*;

/// The damage a prevention effect's additional instruction refers to as "that damage" /
/// "that many" ("prevent that damage and mill twice that many cards"): all the damage that
/// would have been dealt, even if it can't be prevented (CR 615.12; Angel of Suffering's,
/// Polukranos's and Sekki's rulings), as opposed to "the damage prevented this way"
/// (`Value::EventAmount`, nothing if it can't be prevented: Stormwild Capridor's ruling).
pub const THAT_DAMAGE: Var = crate::ability::vars::USER + 9870;

/// `e` with its references to the event's amount ("that many") meaning the damage that
/// would have been dealt ([`THAT_DAMAGE`]).
pub fn that_damage_amounts(e: &Effect) -> Option<Effect> {
    use serde_json::Value as J;
    fn walk(v: J) -> J {
        match v {
            J::String(s) if s == "EventAmount" => serde_json::json!({ "Var": THAT_DAMAGE }),
            J::Object(m) => J::Object(m.into_iter().map(|(k, v)| (k, walk(v))).collect()),
            J::Array(a) => J::Array(a.into_iter().map(walk).collect()),
            other => other,
        }
    }
    serde_json::from_value(walk(serde_json::to_value(e).ok()?)).ok()
}

/// The inverse of [`that_damage_amounts`], for rendering: "that many" again.
pub fn that_damage_as_event_amount(e: &Effect) -> Effect {
    use serde_json::Value as J;
    fn walk(v: J) -> J {
        match v {
            J::Object(m) if m.len() == 1 && m.get("Var") == Some(&J::from(THAT_DAMAGE)) => {
                J::String("EventAmount".into())
            }
            J::Object(m) => J::Object(m.into_iter().map(|(k, v)| (k, walk(v))).collect()),
            J::Array(a) => J::Array(a.into_iter().map(walk).collect()),
            other => other,
        }
    }
    serde_json::to_value(e)
        .ok()
        .and_then(|v| serde_json::from_value(walk(v)).ok())
        .unwrap_or_else(|| e.clone())
}

/// Whether a prevention effect's additional instruction (CR 615.5) is about the object the
/// damage would have been dealt to ("put a +1/+1 counter on that creature for each 1
/// damage prevented this way"): applied to simultaneous damage to several objects, it
/// happens once for each of them, rather than once for all the damage.
pub fn followup_about_recipient(e: &Effect) -> bool {
    serde_json::to_string(e).is_ok_and(|s| s.contains("\"TriggerObject\""))
}

/// Whether a prevention effect's additional instruction is about the source of the damage
/// prevented ("Whenever damage from a creature is prevented this way, ... to that
/// creature", Judgment of Alexander): it happens once for each source whose damage is
/// prevented at the same time.
pub fn followup_about_source(e: &Effect) -> bool {
    serde_json::to_string(e).is_ok_and(|s| s.contains("\"TriggerOtherObject\""))
}

/// Whether a prevention effect's additional instruction (CR 615.5) happens for each damage
/// event it's applied to, rather than once for all simultaneous damage: putting a fixed
/// number of counters, which only effects worded "If a [source or creature] would deal
/// damage" do ("prevent that damage and put a +1/+1 counter on ~": one counter for each
/// creature whose damage it is, Ironscale Hydra's and Nine Lives's rulings). Other
/// instructions happen once ("Remove a +1/+1 counter from ~": only one is removed for damage
/// from several sources at once, Phantom Tiger's ruling). Either way it's the same for damage
/// that can't be prevented (register
/// `prevention-additional-effect-once-for-unpreventable-damage`).
pub fn followup_each_event(e: &Effect) -> bool {
    matches!(
        e,
        Effect::AddCounters {
            n: Value::Const(_),
            ..
        }
    )
}

/// Whether the event a static prevention effect waits for is a certain source dealing damage
/// ("If a spell you control would deal damage to an opponent", Hostility), not something
/// being dealt damage ("If damage would be dealt to this creature", Undergrowth Champion):
/// it's applied to each such source's damage to each recipient on its own, and its additional
/// instruction happens for each, as Nine Lives' ruling has it for damage from several sources
/// (register `prevention-of-a-sources-damage-happens-for-each`).
pub fn about_a_source(e: &ReplacementEvent) -> bool {
    match e {
        ReplacementEvent::Damage { source, .. }
        | ReplacementEvent::NoncombatDamage { source, .. } => !matches!(source, Filter::Any),
        ReplacementEvent::Where { event, .. } => about_an_amount(e) || about_a_source(event),
        _ => false,
    }
}

/// Whether the event an effect waits for is a source dealing so much damage ("If a source would
/// deal 3 or less damage to this creature", Callous Giant): what each source would deal.
pub fn about_an_amount(e: &ReplacementEvent) -> bool {
    match e {
        ReplacementEvent::Where { event, cond } => {
            serde_json::to_string(cond).is_ok_and(|s| s.contains("\"EventAmount\""))
                || about_an_amount(event)
        }
        _ => false,
    }
}

/// What a prevention effect does besides preventing the damage dealt at the same time that it's
/// applied to (CR 615.5), once for all of it.
#[derive(Clone, Debug)]
pub struct Followup {
    /// The effect.
    pub key: ReplKey,
    /// The effect as the player who chooses among them is shown it.
    pub text: String,
    /// The player whose choice it was to apply it, for the first of that damage (CR 616.1).
    pub chooser: PlayerId,
    /// The effects applied before it to some of that damage.
    pub after: Vec<ReplKey>,
    pub ctx: Ctx,
    pub effect: Effect,
}

/// What `followups` do, in the order they do it (register `rider-order`): that in which the
/// effects were applied (CR 616.1f). Where one player's permanents or they themselves are dealt
/// damage at the same time, that order is the player's only for effects applied to the same
/// damage. Which of the others was applied first depends on nothing but the order the damage was
/// given in, which means nothing (CR 510.2), so that player chooses if one of them deals damage:
/// what another did by then may matter to that (removed the recipient's last shield counter).
pub(crate) fn in_order(g: &mut Game, followups: Vec<Followup>) -> Vec<(Ctx, Effect)> {
    let players: Vec<PlayerId> = followups.iter().map(|f| f.chooser).collect();
    let mut left = followups;
    let mut out = Vec::new();
    for p in players {
        let own = || (left.iter().enumerate()).filter(|(_, f)| f.chooser == p);
        let waits = |f: &Followup| own().any(|(_, other)| f.after.contains(&other.key));
        let mut next: Vec<usize> = (own().filter(|(_, f)| !waits(f))).map(|(i, _)| i).collect();
        if next.is_empty() {
            next.extend(own().map(|(i, _)| i).take(1));
        }
        let matters = own().any(|(_, f)| deals_damage(&f.effect));
        let i = if matters && next.len() > 1 {
            let texts = next.iter().map(|i| {
                let f = &left[*i];
                (&*f.text, f.ctx.source, f.ctx.controller)
            });
            let options = crate::prompts::told_apart(&texts.collect::<Vec<_>>());
            let prompt = "Choose which of these effects does the rest of what it says first";
            next[g.ask_option(p, None, prompt, options)]
        } else {
            next[0]
        };
        let f = left.remove(i);
        out.push((f.ctx, f.effect));
    }
    out
}

/// Whether a prevention effect's additional instruction deals damage itself (not an ability it
/// has trigger: "When damage is prevented this way, ...").
fn deals_damage(e: &Effect) -> bool {
    serde_json::to_string(e).is_ok_and(|s| {
        let deals = ["\"DealDamage", "\"DealDividedDamage"];
        deals.iter().any(|d| s.contains(d)) && !s.contains("\"Reflexive\"")
    })
}

/// Replaces references to chosen objects in a filter (targets, variables, "a source of
/// your choice") with those objects, so an effect created by a resolving spell or
/// ability keeps referring to them (CR 609.7b, 611.2c).
pub fn lock_filter(g: &Game, f: &Filter, ctx: &Ctx) -> Filter {
    match f {
        Filter::In(sel) => match &**sel {
            Sel::This => Filter::In(sel.clone()),
            _ => Filter::Objects(g.eval_sel_objects(sel, ctx)),
        },
        Filter::And(v) => Filter::And(v.iter().map(|x| lock_filter(g, x, ctx)).collect()),
        Filter::Or(v) => Filter::Or(v.iter().map(|x| lock_filter(g, x, ctx)).collect()),
        Filter::Not(x) => Filter::Not(Box::new(lock_filter(g, x, ctx))),
        // "each creature blocking it" (Feint): the creatures blocking that object as the
        // effect is created (the object is known only then).
        // "each creature it's blocking" (Sewers of Estark): likewise.
        Filter::BlockingAnyOf(sel) | Filter::BlockRelation { other: sel, .. }
            if !matches!(**sel, Sel::This) =>
        {
            Filter::Objects(
                g.permanents()
                    .map(|o| o.id)
                    .filter(|&o| g.matches(o, f, ctx))
                    .collect(),
            )
        }
        // "creatures target opponent controls": that player, whoever controls what later.
        Filter::ControlledBy(PlayerRel::Target(k)) => {
            let ps = ctx
                .targets
                .get(*k as usize)
                .into_iter()
                .flatten()
                .filter_map(|e| match e {
                    Entity::Player(p) => Some(PlayerFilter::Is(*p)),
                    _ => None,
                })
                .collect();
            Filter::ControllerMatches(Box::new(PlayerFilter::Or(ps)))
        }
        // "permanents that player controls" in a triggered ability: the player the
        // trigger was about (CR 611.2c-like locking of the event's player).
        Filter::ControlledBy(rel @ (PlayerRel::TriggerPlayer | PlayerRel::Var(_))) => {
            let ps = g
                .player_ids()
                .into_iter()
                .filter(|p| g.player_rel_matches(*rel, *p, ctx))
                .map(PlayerFilter::Is)
                .collect();
            Filter::ControllerMatches(Box::new(PlayerFilter::Or(ps)))
        }
        // "A source of your choice that shares a color with the exiled card / with the
        // mana spent on this activation cost": the colors as the effect is created (the
        // mana and the resolving ability are gone afterwards).
        Filter::SharesColor(sel) if !matches!(**sel, Sel::This) => {
            let mut colors = ColorSet::NONE;
            for o in g.eval_sel_objects(sel, ctx) {
                colors = colors.union(g.obj(o).chars.colors);
            }
            colors_filter(colors)
        }
        Filter::Custom(n) if n == crate::kw::cast_history::SHARES_COLOR_WITH_MANA_SPENT => {
            colors_filter(crate::kw::cast_history::colors_spent_on_this_ability(
                g, ctx,
            ))
        }
        // "If a creature dealt damage by the targeted creature would die this turn"
        // (Runesword): that creature, as the effect is created.
        Filter::DealtDamageThisTurnBy(_) => lock_damage_history(g, f, ctx),
        // "Sources of the color of your choice": the color chosen as the effect was
        // created (CR 609.7b).
        other => {
            let mut f = other.clone();
            crate::choices::lock_filter(g, &mut f, ctx);
            f
        }
    }
}

/// Objects of any of these colors (none for no colors).
fn colors_filter(colors: ColorSet) -> Filter {
    Filter::Or(
        Color::ALL
            .iter()
            .filter(|c| colors.contains(**c))
            .map(|c| Filter::Color(*c))
            .collect(),
    )
}

/// A replacement effect's instructions with the X of the spell or ability that created it
/// as a number (the instructions run later, when that X is gone).
pub fn lock_x(d: &ReplacementDef, ctx: &Ctx) -> ReplacementDef {
    use serde_json::Value as J;
    fn walk(v: J, x: i32) -> J {
        match v {
            J::Object(m) => J::Object(
                m.into_iter()
                    .map(|(k, v)| {
                        let numeric = matches!(k.as_str(), "n" | "count" | "amount" | "times");
                        if numeric && v == J::String("X".into()) {
                            (k, serde_json::json!({ "Const": x }))
                        } else {
                            (k, walk(v, x))
                        }
                    })
                    .collect(),
            ),
            J::Array(a) => J::Array(a.into_iter().map(|v| walk(v, x)).collect()),
            other => other,
        }
    }
    let ReplacementAction::Instead(e) = &d.action else {
        return d.clone();
    };
    let locked = serde_json::to_value(&**e)
        .ok()
        .and_then(|v| serde_json::from_value(walk(v, ctx.x)).ok());
    match locked {
        Some(e) => ReplacementDef {
            action: ReplacementAction::Instead(Box::new(e)),
            ..d.clone()
        },
        None => d.clone(),
    }
}

/// Locks a player filter naming chosen players ("target player", "that player") onto those
/// players (see [`lock_filter`]). Only players among the chosen entities count: "any
/// target" that is a creature names no player.
pub fn lock_players(g: &Game, f: &PlayerFilter, ctx: &Ctx) -> PlayerFilter {
    match f {
        PlayerFilter::Ref(r) => {
            let ps: Vec<PlayerId> = match &**r {
                PlayerRef::Target(k) => ctx
                    .targets
                    .get(*k as usize)
                    .into_iter()
                    .flatten()
                    .filter_map(|e| match e {
                        Entity::Player(p) => Some(*p),
                        _ => None,
                    })
                    .collect(),
                // "that planeswalker's controller", "that player": the players they are as
                // the effect is created.
                PlayerRef::TriggerPlayer
                | PlayerRef::TriggerMover
                | PlayerRef::Iterated
                | PlayerRef::ControllerOf(_)
                | PlayerRef::ControllerAsTriggered(_)
                | PlayerRef::OwnerOf(_) => g.eval_players(r, ctx).into_iter().collect(),
                _ => return f.clone(),
            };
            PlayerFilter::Or(ps.into_iter().map(PlayerFilter::Is).collect())
        }
        PlayerFilter::Or(v) => {
            PlayerFilter::Or(v.iter().map(|x| lock_players(g, x, ctx)).collect())
        }
        other => other.clone(),
    }
}

/// "Creatures dealt damage by [that creature] this turn" in an effect created now: the
/// creature named is locked in (CR 608.2h: the resolving ability's target means nothing
/// afterwards), while which creatures it has dealt damage to is checked as the effect
/// applies (`kw/damage_history_by.rs`). The source itself ("dealt damage by ~") is the
/// effect's source, as it already is.
pub fn lock_damage_history(g: &Game, f: &Filter, ctx: &Ctx) -> Filter {
    match f {
        Filter::DealtDamageThisTurnBy(sel) if !matches!(**sel, Sel::This) => {
            let ids = g.eval_sel_objects(sel, ctx);
            Filter::Custom(crate::kw::damage_history_by::dealt_damage_by(&ids).into())
        }
        Filter::And(v) => Filter::And(v.iter().map(|x| lock_damage_history(g, x, ctx)).collect()),
        Filter::Or(v) => Filter::Or(v.iter().map(|x| lock_damage_history(g, x, ctx)).collect()),
        Filter::Not(x) => Filter::Not(Box::new(lock_damage_history(g, x, ctx))),
        other => other.clone(),
    }
}

/// Locks the filters of a replacement definition (see [`lock_filter`]). "Creatures" as sources
/// of damage are creature permanents here (CR 109.2): only the effects of static abilities apply
/// to other sources with that property (CR 609.7c; register
/// `creatures-as-sources-for-resolved-effects`).
pub fn lock_def(g: &Game, d: &ReplacementDef, ctx: &Ctx) -> ReplacementDef {
    let lf = |f: &Filter| lock_filter(g, f, ctx);
    let event = match &d.event {
        ReplacementEvent::EntersBattlefield(f) => ReplacementEvent::EntersBattlefield(lf(f)),
        ReplacementEvent::ZoneChange { filter, from, to } => ReplacementEvent::ZoneChange {
            filter: lf(filter),
            from: *from,
            to: *to,
        },
        ReplacementEvent::Dies(f) => ReplacementEvent::Dies(lf(f)),
        ReplacementEvent::DamageCausedByTargeting(f) => {
            ReplacementEvent::DamageCausedByTargeting(lf(f))
        }
        ReplacementEvent::Damage {
            source,
            to_players,
            to_objects,
            combat_only,
        } => ReplacementEvent::Damage {
            source: lf(source).said_of_permanents(),
            to_players: to_players.as_ref().map(|p| lock_players(g, p, ctx)),
            to_objects: to_objects.as_ref().map(lf),
            combat_only: *combat_only,
        },
        ReplacementEvent::NoncombatDamage {
            source,
            to_players,
            to_objects,
        } => ReplacementEvent::NoncombatDamage {
            source: lf(source).said_of_permanents(),
            to_players: to_players.as_ref().map(|p| lock_players(g, p, ctx)),
            to_objects: to_objects.as_ref().map(lf),
        },
        ReplacementEvent::Where { event, cond } => {
            let inner = ReplacementDef {
                event: (**event).clone(),
                ..d.clone()
            };
            ReplacementEvent::Where {
                event: Box::new(lock_def(g, &inner, ctx).event),
                cond: cond.clone(),
            }
        }
        ReplacementEvent::PutCounters {
            on_objects,
            on_players,
            kind,
        } => ReplacementEvent::PutCounters {
            on_objects: on_objects.as_ref().map(lf),
            // "That player can't get counters for as long as ...": the player as the effect
            // is created.
            on_players: on_players.as_ref().map(|p| lock_players(g, p, ctx)),
            kind: kind.clone(),
        },
        ReplacementEvent::PutCountersMatching {
            on_objects,
            on_players,
            kind,
            by,
            effect_only,
        } => ReplacementEvent::PutCountersMatching {
            on_objects: on_objects.as_ref().map(lf),
            on_players: on_players.clone(),
            kind: kind.clone(),
            by: *by,
            effect_only: *effect_only,
        },
        ReplacementEvent::Destroy(f) => ReplacementEvent::Destroy(lf(f)),
        ReplacementEvent::GainLife(pf) => ReplacementEvent::GainLife(lock_players(g, pf, ctx)),
        ReplacementEvent::LoseLife(pf) => ReplacementEvent::LoseLife(lock_players(g, pf, ctx)),
        ReplacementEvent::LifeReducedTo { who, to } => ReplacementEvent::LifeReducedTo {
            who: lock_players(g, who, ctx),
            to: *to,
        },
        // "If target player would draw a card": the player is locked in too.
        ReplacementEvent::Draw(PlayerFilter::Ref(r)) => match g.eval_player(r, ctx) {
            Some(p) => ReplacementEvent::Draw(PlayerFilter::Is(p)),
            None => d.event.clone(),
        },
        other => other.clone(),
    };
    // The object or player damage is redirected to is locked in too.
    let lock_to = |sel: &Sel| {
        // A recipient relative to the damage event ("that source's controller") is
        // determined as the damage would be dealt.
        if serde_json::to_string(sel).is_ok_and(|s| s.contains("\"Trigger")) {
            return sel.clone();
        }
        let to = g.eval_sel(sel, ctx);
        match to.first() {
            Some(Entity::Player(p)) => Sel::Players(PlayerRef::Player(*p)),
            Some(Entity::Object(_)) => Sel::All(Filter::Objects(
                to.iter().filter_map(|e| e.object()).collect(),
            )),
            None => Sel::None,
        }
    };
    let action = match &d.action {
        // The instructions after a prevention can refer to the targets of the spell or
        // ability that created the effect ("If damage is prevented this way, ~ deals that
        // much damage to any target."): they're locked in as the effect is created.
        ReplacementAction::PreventAndThen(n, e) => {
            ReplacementAction::PreventAndThen(n.clone(), Box::new(lock_targets(e, ctx)))
        }
        ReplacementAction::Redirect(sel) => ReplacementAction::Redirect(lock_to(sel)),
        // "The next time you would draw a card this turn, ~ deals 2 damage to any target
        // instead." (Words of War): the activated ability's targets, chosen as it was
        // activated (CR 115.1c), are locked in as the effect is created; an object that
        // has since left its zone is a new object the effect doesn't find (CR 400.7).
        ReplacementAction::Instead(e) => ReplacementAction::Instead(Box::new(lock_targets(e, ctx))),
        // "produce mana of the chosen color" (Hall of Gemstone): the color chosen as the
        // effect is created.
        ReplacementAction::ManaChange(c) if c.to == ManaChangeTo::ChosenColor => {
            match g.source_choices(ctx).and_then(|ch| ch.color) {
                Some(col) => ReplacementAction::ManaChange(ManaChange {
                    to: ManaChangeTo::Type(crate::mana::ManaType::from_color(col)),
                    ..c.clone()
                }),
                None => d.action.clone(),
            }
        }
        // "They enter as copies of the chosen creature" (Mystic Reflection): the target
        // is locked in as the effect is created.
        ReplacementAction::EnterAsCopy {
            filter,
            optional,
            tapped,
        } => ReplacementAction::EnterAsCopy {
            filter: lf(filter),
            optional: *optional,
            tapped: *tapped,
        },
        ReplacementAction::RedirectNext(sel, n) => {
            ReplacementAction::RedirectNext(lock_to(sel), n.clone())
        }
        // "That creature enters with X additional +1/+1 counters on it, where X is the
        // number of colors of mana spent to cast it": a number the resolving ability
        // determines (CR 608.2h) is locked in.
        ReplacementAction::EnterWithCounters(k, n) if resolution_dependent(n) => {
            ReplacementAction::EnterWithCounters(
                k.clone(),
                Value::Const(g.eval_value(n, ctx) as i32),
            )
        }
        // "{X}, {T}: If a source you control would deal noncombat damage ... this turn, it
        // deals that much damage plus X instead": the ability's X is locked in (CR 107.3,
        // 608.2h); it has no value once the ability has left the stack.
        ReplacementAction::Add(n)
            if serde_json::to_string(n).is_ok_and(|j| j.contains("\"X\"")) =>
        {
            ReplacementAction::Add(Value::Const(g.eval_value(n, ctx) as i32))
        }
        other => other.clone(),
    };
    ReplacementDef {
        event,
        action,
        self_replacement: d.self_replacement,
        optional: d.optional,
    }
}

/// Variables holding the targets of the spell or ability that created a replacement
/// effect, for its instructions (see [`lock_targets`]).
const LOCKED_TARGETS: Var = vars::USER + 6150;

/// Replaces references to the targets of the resolving spell or ability in an effect's
/// instructions with variables set to those targets when the instructions run.
fn lock_targets(e: &Effect, ctx: &Ctx) -> Effect {
    use serde_json::Value as J;
    fn walk(v: J, used: &mut Vec<u8>) -> J {
        match v {
            J::Object(m) => {
                if m.len() == 1 {
                    if let Some(J::Number(n)) = m.get("Target") {
                        if let Some(k) = n.as_u64() {
                            used.push(k as u8);
                            let mut o = serde_json::Map::new();
                            o.insert("Var".into(), J::from(LOCKED_TARGETS + k as Var));
                            return J::Object(o);
                        }
                    }
                }
                J::Object(m.into_iter().map(|(k, v)| (k, walk(v, used))).collect())
            }
            J::Array(a) => J::Array(a.into_iter().map(|x| walk(x, used)).collect()),
            other => other,
        }
    }
    let Ok(json) = serde_json::to_value(e) else {
        return e.clone();
    };
    let mut used = Vec::new();
    let Ok(body) = serde_json::from_value::<Effect>(walk(json, &mut used)) else {
        return e.clone();
    };
    if used.is_empty() {
        return e.clone();
    }
    used.sort();
    used.dedup();
    let mut seq: Vec<Effect> = used
        .into_iter()
        .map(|k| {
            let ents = ctx.targets.get(k as usize).cloned().unwrap_or_default();
            let objs: Vec<ObjectId> = ents.iter().filter_map(|x| x.object()).collect();
            let mut sels = vec![Sel::All(Filter::Objects(objs))];
            for x in &ents {
                if let Entity::Player(p) = x {
                    sels.push(Sel::Players(PlayerRef::Player(*p)));
                }
            }
            Effect::Store {
                var: LOCKED_TARGETS + k as Var,
                sel: Sel::Union(sels),
            }
        })
        .collect();
    seq.push(body);
    Effect::Seq(seq)
}

/// Whether a value can only be determined while the ability that creates an effect
/// resolves: its variables, X, the triggering event or spell.
fn resolution_dependent(v: &Value) -> bool {
    let j = serde_json::to_string(v).unwrap_or_default();
    [
        "\"Var\"",
        "\"X\"",
        "EventAmount",
        "TriggerSpell",
        "trigger spell:",
        "opus:",
    ]
    .iter()
    .any(|w| j.contains(w))
}

/// The objects a player may choose as a source of damage (CR 609.7a): permanents,
/// spells on the stack, objects referred to by objects on the stack, by replacement or
/// prevention effects waiting to apply, or by delayed triggered abilities waiting to
/// trigger (even if they've left the zone they were in), and face-up objects in the
/// command zone.
pub fn source_candidates(g: &Game) -> Vec<ObjectId> {
    let mut out: Vec<ObjectId> = g.permanent_ids();
    let push = |o: ObjectId, out: &mut Vec<ObjectId>| {
        if !out.contains(&o) {
            out.push(o);
        }
    };
    for s in g.stack.clone() {
        let o = g.obj(s);
        if o.is_spell() {
            push(s, &mut out);
        }
        if let Some(si) = &o.stack {
            if let StackKind::Activated { source, .. } | StackKind::Triggered { source, .. } =
                &si.kind
            {
                push(*source, &mut out);
            }
            for cm in &si.chosen {
                for e in cm.targets.iter().flatten() {
                    if let Entity::Object(x) = e {
                        push(*x, &mut out);
                    }
                }
            }
        }
    }
    for r in &g.replacements {
        if let Some(s) = r.source {
            push(s, &mut out);
        }
        for o in r.objects.iter().flatten() {
            push(*o, &mut out);
        }
        if let ReplacementEvent::Damage { source, .. }
        | ReplacementEvent::NoncombatDamage { source, .. } = &r.def.event
        {
            for o in filter_objects(source) {
                push(o, &mut out);
            }
        }
    }
    for d in &g.delayed_triggers {
        if let Some(s) = d.source {
            push(s, &mut out);
        }
    }
    for c in g.command.clone() {
        if !g.obj(c).face_down {
            push(c, &mut out);
        }
    }
    out
}

fn filter_objects(f: &Filter) -> Vec<ObjectId> {
    match f {
        Filter::Objects(v) => v.clone(),
        Filter::And(v) | Filter::Or(v) => v.iter().flat_map(filter_objects).collect(),
        _ => vec![],
    }
}

/// "A source of your choice" (CR 609.7a): the source is chosen as the effect is created.
/// A source doesn't need to be able to deal damage. The choice is stored in `var`.
pub fn exec_choose_source(g: &mut Game, who: &PlayerRef, filter: &Filter, var: Var, ctx: &mut Ctx) {
    let p = g.eval_player(who, ctx).unwrap_or(ctx.controller);
    let cands: Vec<ObjectId> = source_candidates(g)
        .into_iter()
        .filter(|o| g.matches(*o, filter, ctx))
        .collect();
    let chosen = g.ask_objects(p, ctx.source, "Choose a source of damage", cands, 1, 1);
    ctx.vars
        .insert(var, chosen.into_iter().map(Entity::Object).collect());
}

/// Whether an effect says that no damage can be prevented (CR 615.12), for damage `source` would
/// deal to `target`. With a limited range of influence, that's damage whose source and recipient
/// are both within range of the player whose effect it is, as for an effect that prevents damage
/// and names neither (CR 801.10, 801.13b; register `unpreventable-damage-within-range`).
pub fn damage_cant_be_prevented(g: &Game, source: ObjectId, target: Entity) -> bool {
    use crate::multiplayer::range::{sees_object, sees_player};
    let applies = |from: Option<ObjectId>, by: PlayerId, r: &Restriction| {
        matches!(r, Restriction::DamageCantBePrevented)
            && sees_object(g, by, from, source)
            && match target {
                Entity::Player(p) => sees_player(g, by, from, p),
                Entity::Object(o) => sees_object(g, by, from, o),
            }
    };
    g.cant_effects()
        .iter()
        .any(|(s, c, r)| applies(Some(*s), *c, r))
        || g.rule_effects
            .iter()
            .any(|e| applies(e.source, e.controller, &e.restriction))
}

/// Whether damage `source` would deal to `target` can't be prevented (CR 615.12): all damage,
/// or damage from that source.
pub fn damage_from_cant_be_prevented(g: &Game, source: ObjectId, target: Entity) -> bool {
    damage_cant_be_prevented(g, source, target)
        || g.restricted_obj(source, |r| match r {
            Restriction::SourceDamageCantBePrevented(f) => Some(f),
            _ => None,
        })
}

/// Whether a damage event from `source` to `target` can't be prevented (CR 615.12): all damage,
/// damage from that source, or combat damage ("combat damage can't be prevented").
pub fn damage_event_cant_be_prevented(
    g: &Game,
    source: ObjectId,
    target: Entity,
    combat: bool,
) -> bool {
    damage_from_cant_be_prevented(g, source, target)
        || (combat
            && g.restricted_obj(source, |r| match r {
                Restriction::CombatDamageCantBePrevented(f) => Some(f),
                _ => None,
            }))
}

/// Whether damage from `source` to `target` can't be prevented or redirected because of an
/// effect naming the recipient ("Damage that would be dealt to that creature this turn
/// can't be prevented or dealt instead to another permanent or player", Whippoorwill; "If
/// ~ would deal damage to a creature, that damage can't be ...", Lava Burst).
pub fn damage_cant_be_prevented_or_redirected(g: &Game, source: ObjectId, target: Entity) -> bool {
    let Entity::Object(t) = target else {
        return false;
    };
    g.restricted_obj(t, |r| match r {
        Restriction::DamageToCantBePreventedOrRedirected(f) => Some(f),
        _ => None,
    }) || g
        .all_restrictions()
        .iter()
        .any(|(s, c, r, locked)| match r {
            Restriction::SourceDamageToCantBePreventedOrRedirected { source: f, to } => {
                let ctx = Ctx::new(*s, *c);
                g.restriction_applies(source, f, &ctx, locked) && g.matches(t, to, &ctx)
            }
            _ => false,
        })
}

/// Whether a replacement action is a prevention effect (CR 615.1a).
pub fn is_prevention(a: &ReplacementAction) -> bool {
    matches!(
        a,
        ReplacementAction::Prevent
            | ReplacementAction::PreventAmount(_)
            | ReplacementAction::PreventPerSource(_)
            | ReplacementAction::PreventPortion(_)
            | ReplacementAction::PreventAndThen(..)
    )
}

/// Records that a prevention effect prevented damage (CR 615.13). `key` identifies the
/// prevention effect so that events for simultaneous damage can be merged.
pub fn damage_prevented(
    g: &mut Game,
    key: u64,
    by: Option<ObjectId>,
    source: ObjectId,
    target: Entity,
    amount: u32,
) {
    if amount == 0 {
        return;
    }
    g.emit(Event::DamagePrevented {
        source,
        target,
        amount,
        by,
        key,
    });
}

/// CR 615.13: an ability that triggers when damage is prevented triggers once each time a
/// prevention effect is applied to one or more simultaneous damage events. Merges the
/// events emitted since `start` for the same prevention effect and recipient.
pub fn merge_prevention_events(g: &mut Game, start: usize) {
    if g.events.len() <= start + 1 {
        return;
    }
    let tail: Vec<Event> = g.events.split_off(start);
    let mut out: Vec<Event> = Vec::new();
    for e in tail {
        if let Event::DamagePrevented {
            target,
            amount,
            key,
            ..
        } = &e
        {
            if let Some(Event::DamagePrevented { amount: a, .. }) = out.iter_mut().find(|x| {
                matches!(x, Event::DamagePrevented { target: t2, key: k2, .. }
                    if t2 == target && k2 == key)
            }) {
                *a += *amount;
                continue;
            }
        }
        out.push(e);
    }
    g.events.extend(out);
}

/// A shield from a resolved spell or ability ("the next 2 damage that a source of your
/// choice would deal to you and/or permanents you control this turn", Harm's Way,
/// Refraction Trap; CR 615.7, 614.9) that would apply to simultaneous damage dealt to two
/// or more of its recipients, more damage than is left of it: its controller divides
/// what's left of it among those recipients, at most the damage each would be dealt
/// (Harm's Way's ruling: "You choose which 2 damage is redirected. ... you can choose to
/// redirect 1 damage ... to each of two different recipients"; Refraction Trap's: "You
/// don't decide until the point at which the source would deal its damage"). Damage the
/// shield can't be applied to (it can't be prevented, or redirected) takes no part of it
/// (CR 615.12, 614.9). A recipient's part goes to the damage dealt to it in the order its
/// controller put that damage in ([`order_for_shields`], CR 615.7). Recorded in
/// `Game::per_source_division` under the shield's key, for each damage event; an invalid
/// answer applies the shield in the order the events are replaced.
pub fn divide_shields(g: &mut Game, events: &[(ObjectId, Entity, u32)], combat: bool) {
    let shields: Vec<(u32, PlayerId, Option<ObjectId>, u32, bool)> = g
        .replacements
        .iter()
        .filter_map(|r| {
            r.remaining.filter(|n| *n > 0).map(|n| {
                (
                    r.id,
                    r.controller,
                    r.source,
                    n,
                    is_prevention(&r.def.action),
                )
            })
        })
        .collect();
    for (id, chooser, effect_source, left, prevention) in shields {
        let idx: Vec<usize> = (0..events.len())
            .filter(|i| {
                let (source, target, amount) = events[*i];
                g.instance_matches(
                    id,
                    &ReplEvent::Damage {
                        source,
                        target,
                        amount,
                        combat,
                    },
                ) && !damage_cant_be_prevented_or_redirected(g, source, target)
                    && !(prevention && damage_event_cant_be_prevented(g, source, target, combat))
            })
            .collect();
        // Each recipient, with the damage the shield could apply to.
        let mut recipients: Vec<(Entity, u32)> = Vec::new();
        for i in &idx {
            let (_, target, amount) = events[*i];
            match recipients.iter_mut().find(|r| r.0 == target) {
                Some(r) => r.1 += amount,
                None => recipients.push((target, amount)),
            }
        }
        let total: u32 = recipients.iter().map(|r| r.1).sum();
        if recipients.len() < 2 || total <= left {
            continue;
        }
        let ans = g.ask(
            chooser,
            crate::decision::Decision::Divide {
                source: effect_source.unwrap_or(events[idx[0]].0),
                total: left,
                recipients: recipients.iter().map(|r| r.0).collect(),
                min_each: 0,
            },
        );
        let div: Vec<u32> = match ans {
            crate::decision::Answer::Numbers(v)
                if v.len() == recipients.len()
                    && v.iter().all(|n| *n >= 0)
                    && crate::decision::checked_sum(&v) == Some(left as i64)
                    && v.iter().zip(&recipients).all(|(n, r)| *n <= r.1 as i64) =>
            {
                v.into_iter().map(|n| n as u32).collect()
            }
            _ => continue,
        };
        let key = crate::replacement::numeric_key(crate::replacement::ReplKey::Instance(id));
        for ((recipient, _), mut part) in recipients.into_iter().zip(div) {
            for i in idx.iter().filter(|i| events[**i].1 == recipient) {
                let (source, _, amount) = events[*i];
                let n = part.min(amount);
                part -= n;
                match g
                    .per_source_division
                    .iter_mut()
                    .find(|d| d.0 == key && d.1 == source && d.2 == recipient)
                {
                    Some(d) => d.3 += n,
                    None => g.per_source_division.push((key, source, recipient, n)),
                }
            }
        }
    }
}

/// CR 615.7: when a prevention shield would apply to damage from two or more sources
/// dealt to the same permanent or player at the same time, that player or the
/// permanent's controller chooses which damage the shield prevents (by ordering the
/// damage events the shield is applied to).
pub fn order_for_shields(g: &mut Game, events: &mut [(ObjectId, Entity, u32)], combat: bool) {
    let recipients: Vec<Entity> = {
        let mut v: Vec<Entity> = Vec::new();
        for (_, t, _) in events.iter() {
            if !v.contains(t) {
                v.push(*t);
            }
        }
        v
    };
    for r in recipients {
        let idx: Vec<usize> = (0..events.len()).filter(|i| events[*i].1 == r).collect();
        let originals: Vec<(ObjectId, Entity, u32)> = idx.iter().map(|i| events[*i]).collect();
        let damage: Vec<ReplEvent> = originals
            .iter()
            .map(|(source, target, amount)| ReplEvent::Damage {
                source: *source,
                target: *target,
                amount: *amount,
                combat,
            })
            .collect();
        let Some(order) = order_of_damage(g, r, &damage) else {
            continue;
        };
        for (k, i) in idx.iter().enumerate() {
            events[*i] = originals[order[k]];
        }
    }
}

/// Whether a static effect prevents each 1 damage dealt to a permanent only as long as counters
/// on it last ("For each 1 damage that would be dealt to ~, if it has a +1/+1 counter on it,
/// remove a +1/+1 counter from it and prevent that 1 damage.", Rock Hydra), and which of
/// `damage`, dealt to it at the same time, it prevents can matter: there's more than the
/// counters are for, or another effect applies too. The permanent's controller chooses, as for a
/// shield (register `counters-that-prevent-each-1-damage-chosen-like-a-shield`).
fn counters_run_out(g: &Game, damage: &[ReplEvent]) -> bool {
    use crate::replacement::{event_amount, CandScope};
    let limit = |d: &ReplacementDef| match &d.action {
        ReplacementAction::PreventAndThen(v, _) => v.clone(),
        _ => None,
    };
    if !(g.statics.replacements.iter()).any(|r| limit(&r.4).is_some()) {
        return false;
    }
    let effects: Vec<_> = (damage.iter())
        .map(|ev| g.replacement_candidates(ev, &[], CandScope::All))
        .collect();
    let mut static_ones = effects.iter().flatten().filter(|c| c.instance.is_none());
    static_ones.any(|c| {
        let Some(limit) = limit(&c.def) else {
            return false;
        };
        let counters = g.eval_value(&limit, &Ctx::new(c.source, c.controller));
        let on: Vec<usize> = (0..damage.len())
            .filter(|i| effects[*i].iter().any(|x| x.key == c.key))
            .collect();
        let amounts = on.iter().filter_map(|i| event_amount(&damage[*i]));
        let total: i64 = amounts.map(i64::from).sum();
        let others = on.iter().any(|i| effects[*i].len() > 1);
        on.len() > 1 && counters > 0 && (total > counters || others)
    })
}

/// The order in which a shield is applied to `damage`, which `to` would be dealt at the same
/// time, as that player or the permanent's controller chooses ([`order_for_shields`]). `None` if
/// there's no shield that would apply to two or more of the events.
pub(crate) fn order_of_damage(
    g: &mut Game,
    to: Entity,
    damage: &[ReplEvent],
) -> Option<Vec<usize>> {
    let shielded = g.replacements.iter().any(|inst| {
        inst.remaining.is_some()
            && (damage.iter())
                .filter(|ev| g.instance_matches(inst.id, ev))
                .count()
                >= 2
    });
    if !shielded && !counters_run_out(g, damage) {
        return None;
    }
    let chooser = match to {
        Entity::Player(p) => p,
        Entity::Object(o) => g.obj(o).controller,
    };
    let items: Vec<String> = damage
        .iter()
        .map(|ev| match ev {
            ReplEvent::Damage { source, amount, .. } => {
                format!("{amount} damage from {}", g.describe(*source))
            }
            other => format!("{other:?}"),
        })
        .collect();
    let prompt = "Order the damage the prevention shield applies to (first is prevented first)";
    Some(g.ask_order(chooser, prompt, items))
}
