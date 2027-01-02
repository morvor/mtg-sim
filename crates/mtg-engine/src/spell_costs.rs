//! A spell's own conditional cost changes and alternative costs (CR 601.2b, 601.2f,
//! 118.9): "This spell costs {2} less to cast if it targets a tapped creature.", "If you
//! control a Swamp, you may pay 4 life rather than pay this spell's mana cost."

use crate::ability::*;
use crate::eval::Ctx;
use crate::game::Game;
use crate::keywords::KeywordKind;
use crate::object::*;
use crate::types::*;
use std::borrow::Cow;
use std::collections::HashSet;
use std::sync::Arc;

/// "for each target beyond the first" (strive): how many targets the spell `ctx.source`
/// has beyond the first, once they're chosen (CR 601.2c); none before that.
pub const TARGETS_BEYOND_FIRST: &str = "spell_targets_beyond_first";

pub fn custom_value(g: &Game, name: &str, ctx: &Ctx) -> Option<i64> {
    if name != TARGETS_BEYOND_FIRST {
        return None;
    }
    let n: usize = ctx
        .source
        .and_then(|s| g.obj(s).stack.as_deref())
        .map_or(0, |si| {
            si.chosen
                .iter()
                .map(|cm| cm.targets.iter().map(Vec::len).sum::<usize>())
                .sum()
        });
    Some(n.saturating_sub(1) as i64)
}

/// Whether the spell `s` is another one than the source of an effect or ability: neither the
/// source itself nor the spell that became it, for a permanent. An earlier spell of the same
/// card is another one (CR 400.7).
pub fn is_another(g: &Game, s: ObjectId, ctx: &Ctx) -> bool {
    ctx.source
        .is_none_or(|src| s != src && !g.is_permanent_of(src, s))
}

/// "if you've cast another spell this turn" in a spell's own cost change: a spell other
/// than this one (`ctx.source`), which isn't cast until its costs are paid (CR 601.2i).
pub const CAST_ANOTHER_SPELL: &str = "spell_costs:cast_another_spell_this_turn";
/// "... another instant or sorcery spell ..." / "... an instant or sorcery spell ...".
pub const CAST_ANOTHER_INSTANT_OR_SORCERY: &str =
    "spell_costs:cast_another_instant_or_sorcery_this_turn";

pub fn custom_condition(g: &Game, name: &str, ctx: &Ctx) -> Option<bool> {
    let instant_or_sorcery = match name {
        CAST_ANOTHER_SPELL => false,
        CAST_ANOTHER_INSTANT_OR_SORCERY => true,
        _ => return None,
    };
    Some(g.history.spells_cast.iter().any(|(p, s)| {
        *p == ctx.controller
            && is_another(g, *s, ctx)
            && (!instant_or_sorcery || {
                let t = &g.obj(*s).chars.card_types;
                t.contains(CardType::Instant) || t.contains(CardType::Sorcery)
            })
    }))
}

/// Whether a condition depends on choices made while the spell is proposed (its targets,
/// or which optional costs are paid, CR 601.2b–c), which aren't known before then.
fn depends_on_choices(c: &Condition) -> bool {
    match c {
        Condition::SelMatches(Sel::This, Filter::Targets(_)) | Condition::CostPaid(_) => true,
        Condition::Not(c) => depends_on_choices(c),
        Condition::And(v) | Condition::Or(v) => v.iter().any(depends_on_choices),
        _ => false,
    }
}

pub(crate) fn is_reduction(c: &CostChange) -> bool {
    matches!(
        c,
        CostChange::ReduceGeneric(_)
            | CostChange::ReduceColored(..)
            | CostChange::ReduceMana { .. }
    )
}

/// Whether the choices a cost change can depend on (the targets of `card`, the optional
/// costs paid for it) aren't made yet: it's only considered for casting, or it's a spell
/// whose optional costs are being offered (`cost_choices::Announcing`). (Not if it's judged
/// as though none of those choices changed its cost, `SpecialState::nothing_assumed`.)
pub fn undecided(g: &Game, card: ObjectId) -> bool {
    g.special.nothing_assumed != Some(card)
        && (g.obj(card).zone != Zone::Stack || g.special.undecided == Some(card))
}

/// `c`, an additional cost the spell `card` says it has, with the evidence it collects "where X
/// is the total mana value of the permanents this spell targets" (Urgent Necropsy) determined
/// by the spell's targets, once they're chosen (CR 601.2c, 601.2f).
pub(crate) fn with_evidence_of_targets(g: &Game, card: ObjectId, c: &Cost) -> Cost {
    let mut c = c.clone();
    let Some(si) = g.obj(card).stack.as_deref().filter(|_| !undecided(g, card)) else {
        return c;
    };
    for part in &mut c.parts {
        if let CostPart::CollectEvidenceOf(v) = part {
            let mut ctx = Ctx::new(Some(card), g.obj(card).controller);
            ctx.targets = si.chosen.iter().flat_map(|m| m.targets.clone()).collect();
            *part = CostPart::CollectEvidence(g.eval_value(v, &ctx).max(0) as u32);
        }
    }
    c
}

/// Whether the optional additional cost recorded as `name` in `CastInfo::paid` was
/// announced for the spell `card` (true) or won't be paid, as its controller was offered it
/// and declined, or couldn't pay it (false). `None`: that isn't known yet.
pub fn announced(g: &Game, card: ObjectId, name: &str) -> Option<bool> {
    let paid = g.obj(card).stack.as_deref().map(|si| &si.cast.paid);
    if paid.is_some_and(|v| v.iter().any(|n| n == name)) {
        Some(true)
    } else if g.special.undecided == Some(card) {
        let declined = g.special.declined.iter().any(|n| n == name);
        declined.then_some(false)
    } else {
        None
    }
}

/// Whether the condition `c` of a spell's own cost change could turn out to be `want`,
/// given what's announced so far: what isn't (its targets, the optional costs still to be
/// offered) could go either way, `could` saying which targets the spell could have, and
/// `known` whether an optional cost is known to be paid or not.
fn could_be(
    g: &Game,
    c: &Condition,
    want: bool,
    could: &dyn Fn(&Filter) -> bool,
    known: &dyn Fn(&str) -> Option<bool>,
    ctx: &Ctx,
) -> bool {
    let be = |c: &Condition, want| could_be(g, c, want, could, known, ctx);
    match c {
        Condition::SelMatches(Sel::This, Filter::Targets(f)) => !want || could(f),
        Condition::CostPaid(name) => known(name).is_none_or(|b| b == want),
        Condition::Not(c) => be(c, !want),
        Condition::And(v) if want => v.iter().all(|c| be(c, true)),
        Condition::And(v) => v.iter().any(|c| be(c, false)),
        Condition::Or(v) if want => v.iter().any(|c| be(c, true)),
        Condition::Or(v) => v.iter().all(|c| be(c, false)),
        _ => g.eval_cond(c, ctx) == want,
    }
}

/// What a cost change asks of a target.
#[derive(Clone, Copy)]
pub(crate) enum Asked<'a> {
    /// `Filter::Targets`: an object.
    Object(&'a Filter),
    /// `Filter::StackTargets`: an object or a player.
    Any(&'a TargetsFilter),
}

impl Asked<'_> {
    fn is(&self, g: &Game, e: Entity, ctx: &Ctx) -> bool {
        match self {
            Asked::Object(f) => e
                .object()
                .is_some_and(|o| crate::target_rules::described_object(g, o, f, ctx)),
            Asked::Any(TargetsFilter::Count(_)) => true,
            Asked::Any(
                TargetsFilter::Targets { objects, players }
                | TargetsFilter::Only { objects, players },
            ) => crate::target_rules::target_matches(g, e, objects, players, ctx),
        }
    }
}

/// Whether what the spell `chars` costs may depend on its mana value, and so on its X.
pub(crate) fn depends_on_mana_value(g: &Game, chars: &Characteristics) -> bool {
    let asks = |j: serde_json::Result<String>| j.is_ok_and(|s| s.contains("ManaValue"));
    chars.mana_cost.as_ref().is_some_and(|m| m.has_x())
        && g.statics
            .cost_modifiers
            .iter()
            .any(|(_, _, cm)| asks(serde_json::to_string(cm)))
}

/// How `card` is being cast, if it's on the stack.
pub(crate) fn cast_method(g: &Game, card: ObjectId) -> Option<CastMethod> {
    let o = g.obj(card);
    let si = o.stack.as_deref().filter(|_| o.zone == Zone::Stack);
    si.map(|si| si.cast.method.clone())
}

/// Whether a spell cast by `method` is cast for its mutate cost.
fn is_mutating(method: Option<&CastMethod>) -> bool {
    method.is_some_and(|m| *m == CastMethod::Keyword(KeywordKind::Mutate))
}

/// Who casts the spell whose cost a cost change with the context `ctx` changes.
fn caster(ctx: &Ctx) -> PlayerId {
    let caster = ctx.event.as_ref().and_then(|e| e.player);
    caster.unwrap_or(ctx.controller)
}

/// The texts that give the spell `card` its targets as `caster` casts it: its own, those of the
/// cards spliced onto it included (`chars`, until it's on the stack), and those of the cards
/// that may still be spliced onto it. (For a card that's only considered for casting, the spell
/// is judged with them too: `Game::can_begin_cast_checking`.)
fn texts<'a>(
    g: &'a Game,
    card: ObjectId,
    chars: &'a Characteristics,
    caster: PlayerId,
) -> Vec<Cow<'a, Characteristics>> {
    if g.obj(card).zone != Zone::Stack {
        return vec![Cow::Borrowed(chars)];
    }
    let mut texts = vec![Cow::Borrowed(&g.obj(card).chars)];
    if g.special.splices_decided != Some(card) {
        let splices = crate::splice::spliceable(g, caster, card).into_iter();
        texts.extend(splices.map(|(_, chars, _)| Cow::Owned(chars)));
    }
    texts
}

/// The targets the spell `card` would ask `caster` for with the characteristics `chars`, cast by
/// `method` (if that's known), each mode's included, while they aren't chosen yet ([`texts`]).
fn target_specs(
    g: &Game,
    card: ObjectId,
    chars: &Characteristics,
    method: Option<&CastMethod>,
    caster: PlayerId,
) -> Vec<TargetSpec> {
    let texts = texts(g, card, chars, caster);
    let mut specs: Vec<TargetSpec> = Vec::new();
    for a in texts.iter().flat_map(|c| &c.abilities) {
        if let AbilityKind::Spell(s) = &a.kind {
            specs.extend(s.body.targets.iter().cloned());
            let modes = s.body.modal.iter().flat_map(|m| &m.modes);
            specs.extend(modes.flat_map(|m| m.targets.iter().cloned()));
        }
    }
    specs.retain(|s| crate::kw::awaken::has_target(s, method));
    specs.extend(crate::attach::aura_target_as_cast(&texts[0]));
    if is_mutating(method) {
        specs.push(crate::kw::mutate::target_spec(g, card));
    }
    specs
}

/// Whether what the spell `card` could target as `spec` depends on something else still to be
/// announced: X, a creature type (if it isn't yet), another target, a chosen opponent.
fn depends_on_announcements(g: &Game, card: ObjectId, spec: &TargetSpec) -> bool {
    let o = g.obj(card);
    let no_x = o.stack.as_deref().and_then(|si| si.x).is_none();
    let no_type = o.choices.creature_type.is_none();
    let depends = |what: String| {
        let asks = |word: &str| what.contains(&format!("\"{word}\""));
        no_x && asks("X")
            || no_type && asks("ChosenType")
            || ["Target", "TargetOrController", "Chosen", "ChosenOpponent"]
                .into_iter()
                .any(asks)
    };
    spec.per_player.is_some()
        || spec.related_to.is_some()
        || serde_json::to_string(&spec.what).map_or(true, depends)
}

/// The context `caster` chooses the targets of the spell `card` in, which has or would have the
/// characteristics `chars`.
fn targeting(g: &Game, card: ObjectId, caster: PlayerId, chars: &Characteristics) -> Ctx {
    let chars = Arc::new(chars.clone());
    let mut spell = crate::spell_preview::choosing_targets(g, caster, card, chars);
    let x = g.obj(card).stack.as_deref().and_then(|si| si.x);
    spell.x = x.unwrap_or(0);
    spell
}

/// Whether the spell `card` would be with the characteristics `chars`, cast by `method` (if
/// that's known), could get a target `f` describes, while its targets aren't chosen yet:
/// only then may "costs {2} less to cast if it targets a black permanent" apply. (`ctx`: of the
/// ability that says so.) If that depends on something else still to be announced, it's assumed
/// it could.
fn could_target(
    g: &Game,
    card: ObjectId,
    chars: &Characteristics,
    method: Option<&CastMethod>,
    f: &Asked<'_>,
    ctx: &Ctx,
) -> bool {
    let caster = caster(ctx);
    let spell = targeting(g, card, caster, chars);
    let specs = target_specs(g, card, chars, method, caster);
    specs.iter().any(|s| {
        g.legal_target_candidates(s, &spell, card)
            .iter()
            .any(|e| f.is(g, *e, ctx))
            || depends_on_announcements(g, card, s)
    })
}

/// Whether `card`, which isn't a spell yet, could be given the qualities `what` asks of the spell
/// once it's proposed (`kw/proposal_qualities.rs`, "as though it had flash if it targets a
/// commander") by the targets it could get, cast with the characteristics `chars` by the
/// controller of `ctx`: only then may the player begin to cast it that way (CR 601.3b).
pub(crate) fn could_be_proposed_with(
    g: &Game,
    card: ObjectId,
    chars: &Characteristics,
    what: &Filter,
    ctx: &Ctx,
) -> bool {
    match what {
        Filter::And(v) => v
            .iter()
            .all(|f| could_be_proposed_with(g, card, chars, f, ctx)),
        Filter::Or(v) => match v.as_slice() {
            [Filter::Not(not_yet), Filter::StackTargets(t)]
                if matches!(**not_yet, Filter::InZone(ZoneKind::Stack)) =>
            {
                could_target(g, card, chars, None, &Asked::Any(t), ctx)
            }
            _ => true,
        },
        _ => true,
    }
}

/// The most objects of type `t` (objects and players, without one) that the spell of
/// [`could_target`] could have as targets, for "costs {1} less to cast for each target" (CR
/// 601.2c): it may be allowed more than there are ("return up to two target creature cards from
/// your graveyard to your hand"), and it has only the targets of the modes chosen (CR 700.2c).
pub(crate) fn most_targets(
    g: &Game,
    card: ObjectId,
    chars: &Characteristics,
    method: Option<&CastMethod>,
    t: Option<CardType>,
    ctx: &Ctx,
) -> i64 {
    use crate::kw::spell_cost_grammar::{is_permanent_of_type, MANY};
    let caster = caster(ctx);
    let mut spell = targeting(g, card, caster, chars);
    spell.cast = g.obj(card).stack.as_deref().map(|si| si.cast.clone());
    let counts = |e: &Entity| match (*e, t) {
        (Entity::Object(o), Some(t)) => o != card && is_permanent_of_type(g, o, t),
        (Entity::Object(o), None) => o != card,
        (Entity::Player(_), t) => t.is_none(),
    };
    // Everything they could be, as long as that's known.
    let mut among = Some(HashSet::new());
    let mut most_of = |spec: &TargetSpec| {
        let max = match g.eval_value(&spec.max, &spell) {
            // (A count that depends on announced choices, "X target creatures", has no limit.)
            max if max <= 0 => MANY,
            max => max,
        };
        if depends_on_announcements(g, card, spec) {
            among = None;
            return max;
        }
        let mut found = g.legal_target_candidates(spec, &spell, card);
        found.retain(&counts);
        let most = max.min(found.len() as i64);
        if let Some(among) = &mut among {
            among.extend(found);
        }
        most
    };
    let texts = texts(g, card, chars, caster);
    let mut most = 0;
    for a in texts.iter().flat_map(|c| &c.abilities) {
        let AbilityKind::Spell(s) = &a.kind else {
            continue;
        };
        let mut of = |specs: &[TargetSpec]| -> i64 {
            let had = |s: &&TargetSpec| crate::kw::awaken::has_target(s, method);
            specs.iter().filter(had).map(&mut most_of).sum()
        };
        most += of(&s.body.targets);
        if let Some(m) = &s.body.modal {
            let mut each: Vec<i64> = m.modes.iter().map(|m| of(&m.targets)).collect();
            each.sort_unstable_by_key(|n| std::cmp::Reverse(*n));
            // How many modes it may have, unless that's still to be announced.
            let modes = match m.max {
                Value::Const(n) if !chars.has_keyword(KeywordKind::Entwine) => n.max(0) as usize,
                _ => MANY as usize,
            };
            most += match m.allow_repeat {
                true => each.first().map_or(0, |n| n * modes as i64),
                false => each.iter().take(modes).sum(),
            };
        }
    }
    if chars.has_subtype("Aura") || is_mutating(method) {
        among = None;
        most += 1;
    }
    let among = among.unwrap_or_else(|| {
        let objects = g.live_objects().into_iter().map(Entity::Object);
        let players = g.players.iter().map(|p| Entity::Player(p.id));
        objects.chain(players).filter(counts).collect()
    });
    most.min(among.len() as i64)
}

/// Whether the spell's own cost change `cm` (an ability `s` of the spell `card`, which has
/// the characteristics `chars`) applies to its total cost (CR 601.2f). The condition is
/// checked once the spell's targets and other choices are made; before that (while checking
/// whether it could be cast, or which optional costs could be paid), a change that depends
/// on those choices is assumed to apply if it's a reduction, unless the spell could have no
/// such target or the optional cost it's for was declined or can't be paid, and not to apply
/// if it's an increase, unless what's announced already makes it.
pub fn own_change_applies(
    g: &Game,
    card: ObjectId,
    chars: &Characteristics,
    s: &StaticAbility,
    cm: &CostModifier,
    ctx: &Ctx,
) -> bool {
    let Some(cond) = &s.condition else {
        return true;
    };
    if undecided(g, card) && depends_on_choices(cond) {
        let method = cast_method(g, card);
        let could =
            |f: &Filter| could_target(g, card, chars, method.as_ref(), &Asked::Object(f), ctx);
        let known = |name: &str| {
            announced(g, card, name).or_else(|| {
                let caster = ctx.event.as_ref().and_then(|e| e.player);
                let p = caster.unwrap_or(ctx.controller);
                let costs = crate::cost_choices::optional_costs_named(g, card, chars, name);
                let payable = |c| g.can_pay_cost_optimistic(p, c, Some(card), chars);
                (!costs.is_empty() && !costs.iter().any(payable)).then_some(false)
            })
        };
        return if is_reduction(&cm.change) {
            could_be(g, cond, true, &could, &known, ctx)
        } else {
            !could_be(g, cond, false, &could, &known, ctx)
        };
    }
    g.eval_cond(cond, ctx)
}

/// Whether a filter looks at a spell's targets ("spells that target a creature") or at
/// the optional costs paid for it ("if you paid life this way", see `kw/offered_costs.rs`):
/// choices made as it's proposed (CR 601.2b–c).
fn filter_has_targets(f: &Filter) -> bool {
    match f {
        Filter::Targets(_) | Filter::StackTargets(_) => true,
        Filter::Custom(n) => n.starts_with(crate::kw::offered_costs::PAID_OFFERED_COST),
        Filter::And(v) | Filter::Or(v) => v.iter().any(filter_has_targets),
        Filter::Not(x) => filter_has_targets(x),
        _ => false,
    }
}

/// `f` with its requirements on targets and optional costs assumed to be met (`met`), as
/// far as `could` says the spell could have such a target, or not; `known` says whether an
/// optional cost (`PAID_OFFERED_COST`) is already known to be paid or not.
fn assume_targets(
    f: &Filter,
    met: bool,
    could: &dyn Fn(&Asked<'_>) -> bool,
    known: &dyn Fn(&str) -> Option<bool>,
) -> Filter {
    let each = |v: &[Filter]| {
        v.iter()
            .map(|x| assume_targets(x, met, could, known))
            .collect()
    };
    match f {
        Filter::Targets(t) if met && could(&Asked::Object(t)) => Filter::Any,
        Filter::StackTargets(t) if met && could(&Asked::Any(t)) => Filter::Any,
        Filter::Targets(_) | Filter::StackTargets(_) => Filter::Not(Box::new(Filter::Any)),
        Filter::Custom(n) if filter_has_targets(f) => {
            if known(n).unwrap_or(met) {
                Filter::Any
            } else {
                Filter::Not(Box::new(Filter::Any))
            }
        }
        Filter::And(v) => Filter::And(each(v)),
        Filter::Or(v) => Filter::Or(each(v)),
        Filter::Not(x) => Filter::Not(Box::new(assume_targets(x, !met, could, known))),
        other => other.clone(),
    }
}

/// Whether a cost change from another object's static ability, for the spells `f`
/// describes ("Spells you cast that target a creature cost {2} less to cast"), applies to
/// casting `card` (CR 601.2f). A card not yet on the stack has no targets: while checking
/// whether it could be cast, a change that depends on its targets is assumed to apply if
/// it's a reduction for targets it could have, and not to apply if it's an increase, as for
/// the spell's own changes.
pub fn spells_change_applies(
    g: &Game,
    card: ObjectId,
    f: &Filter,
    change: &CostChange,
    ctx: &Ctx,
) -> bool {
    let f = crate::casting::as_spell_filter(f);
    if undecided(g, card) && filter_has_targets(&f) {
        let method = cast_method(g, card);
        let chars = &g.obj(card).chars;
        let could = |t: &Asked<'_>| could_target(g, card, chars, method.as_ref(), t, ctx);
        let known = |n: &str| {
            let cost = n.strip_prefix(crate::kw::offered_costs::PAID_OFFERED_COST)?;
            let paid_as = crate::kw::offered_costs::paid_name(cost, ctx.source?);
            announced(g, card, &paid_as)
        };
        return is_reduction(change)
            && g.matches(card, &assume_targets(&f, true, &could, &known), ctx);
    }
    g.matches(card, &f, ctx)
}

/// [`spells_change_applies`] for `card` cast as a spell with the characteristics `chars`
/// (one of its faces or halves, or an Adventure) by `method`, which may be face down (CR
/// 702.37c, 708.4): only those characteristics are considered (CR 601.3e, 716.3a). A Dragon
/// creature card's Adventure isn't a Dragon spell; a card cast face down is a face-down
/// creature spell ("Face-down creature spells you cast cost {1} less to cast").
pub fn spells_change_applies_as(
    g: &Game,
    card: ObjectId,
    chars: &Characteristics,
    method: &CastMethod,
    f: &Filter,
    change: &CostChange,
    ctx: &Ctx,
) -> bool {
    let f = crate::casting::as_spell_filter(f);
    let face_down = matches!(method, CastMethod::FaceDown(_));
    if undecided(g, card) && filter_has_targets(&f) {
        let could = |t: &Asked<'_>| could_target(g, card, chars, Some(method), t, ctx);
        return is_reduction(change)
            && crate::casting::matches_with_chars_as(
                g,
                card,
                chars,
                face_down,
                &assume_targets(&f, true, &could, &|_| None),
                ctx,
            );
    }
    crate::casting::matches_with_chars_as(g, card, chars, face_down, &f, ctx)
}

/// Whether an alternative cost with this condition may be chosen for `card` now
/// ("If you control a Swamp, you may pay 4 life rather than pay this spell's mana cost").
/// The condition is checked as the spell is proposed (CR 601.2b).
pub fn alternative_cost_allowed(g: &Game, p: PlayerId, card: ObjectId, s: &StaticAbility) -> bool {
    match &s.condition {
        None => true,
        Some(c) => g.eval_cond(c, &Ctx::new(Some(card), p)),
    }
}

/// The name recorded among the costs paid for a spell cast for an alternative cost with
/// this mana component ("If the {2}{U} cost was paid", the Masteries, CR 118.9). It names
/// the cost chosen, however much was actually paid after cost increases and reductions.
pub fn alternative_cost_name(m: &crate::mana::ManaCost) -> smol_str::SmolStr {
    smol_str::SmolStr::new(format!("alternative cost {m}"))
}
