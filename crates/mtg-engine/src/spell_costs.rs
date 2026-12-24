//! A spell's own conditional cost changes and alternative costs (CR 601.2b, 601.2f,
//! 118.9): "This spell costs {2} less to cast if it targets a tapped creature.", "If you
//! control a Swamp, you may pay 4 life rather than pay this spell's mana cost."

use crate::ability::*;
use crate::eval::Ctx;
use crate::game::Game;
use crate::keywords::KeywordKind;
use crate::object::*;
use crate::types::*;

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
            && Some(*s) != ctx.source
            && Some(g.current(*s)) != ctx.source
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
/// whose optional costs are being offered (`cost_choices::Announcing`).
pub fn undecided(g: &Game, card: ObjectId) -> bool {
    g.obj(card).zone != Zone::Stack || g.special.undecided == Some(card)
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

/// Whether the spell `card` would be with the characteristics `chars`, cast by `method` (if
/// that's known), could get a target `f` describes, while its targets aren't chosen yet:
/// only then may "costs {2} less to cast if it targets a black permanent" apply. (`ctx`: of the
/// ability that says so.) The cards that may still be spliced onto a spell being cast could have
/// one for it (for a card that's only considered for casting, the spell is judged with them too:
/// `Game::can_begin_cast_checking`). If that depends on something else still to be announced (X
/// or a creature type, if it isn't, another target), it's assumed it could.
fn could_target(
    g: &Game,
    card: ObjectId,
    chars: &Characteristics,
    method: Option<&CastMethod>,
    f: &Asked<'_>,
    ctx: &Ctx,
) -> bool {
    let caster = ctx.event.as_ref().and_then(|e| e.player);
    let mut spell = Ctx::new(Some(card), caster.unwrap_or(ctx.controller));
    spell.casting_card = ctx.casting_card;
    let x = g.obj(card).stack.as_deref().and_then(|si| si.x);
    spell.x = x.unwrap_or(0);
    let on_stack = g.obj(card).zone == Zone::Stack;
    // (A spell being cast has the text of the cards spliced onto it, once they're chosen.)
    let chars = if on_stack { &g.obj(card).chars } else { chars };
    let splices = if on_stack && g.special.splices_decided != Some(card) {
        crate::splice::spliceable(g, spell.controller, card)
    } else {
        Vec::new()
    };
    let texts = std::iter::once(chars).chain(splices.iter().map(|(_, chars, _)| chars));
    let mut specs: Vec<TargetSpec> = Vec::new();
    for a in texts.flat_map(|c| &c.abilities) {
        if let AbilityKind::Spell(s) = &a.kind {
            specs.extend(s.body.targets.iter().cloned());
            let modes = s.body.modal.iter().flat_map(|m| &m.modes);
            specs.extend(modes.flat_map(|m| m.targets.iter().cloned()));
        }
    }
    specs.retain(|s| crate::kw::awaken::has_target(s, method));
    specs.extend(crate::attach::aura_target_spec(chars));
    if method.is_some_and(|m| *m == CastMethod::Keyword(KeywordKind::Mutate)) {
        specs.push(crate::kw::mutate::target_spec(g, card));
    }
    let no_type = g.obj(card).choices.creature_type.is_none();
    let depends = |s: &TargetSpec| {
        s.per_player.is_some()
            || s.related_to.is_some()
            || serde_json::to_string(&s.what).map_or(true, |j| {
                x.is_none() && j.contains("\"X\"")
                    || no_type && j.contains("\"ChosenType\"")
                    || j.contains("\"Target\"")
            })
    };
    specs.iter().any(|s| {
        g.legal_target_candidates(s, &spell, card)
            .iter()
            .any(|e| f.is(g, *e, ctx))
            || depends(s)
    })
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
    if g.obj(card).zone != Zone::Stack && filter_has_targets(&f) {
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
