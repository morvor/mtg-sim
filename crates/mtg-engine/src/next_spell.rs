//! Effects that apply to spells as they're cast (CR 601.2a): continuous effects that
//! modify "the next spell you cast" (CR 611.2f), and static abilities that make spells
//! gain abilities as they're cast (CR 610.5).

use crate::ability::*;
use crate::eval::Ctx;
use crate::game::*;
use crate::keywords::KeywordKind;
use crate::mana::CostNeed;
use crate::object::{Characteristics, GameObject, Zone};
use crate::types::*;

/// A continuous effect waiting for the next matching spell its controller casts
/// (CR 611.2f).
#[derive(Clone, Debug)]
pub struct NextSpellEffect {
    pub id: u32,
    pub player: PlayerId,
    pub source: Option<ObjectId>,
    pub filter: Filter,
    pub mods: Vec<Modification>,
    /// How long it waits for that spell.
    pub expires: Duration,
    pub created_turn: u32,
}

/// Creates a "the next [filter] spell you cast [this turn] has ..." effect. It doesn't
/// apply to anything yet (CR 611.2f).
pub fn exec_next_spell(
    g: &mut Game,
    filter: &Filter,
    mods: &[Modification],
    expires: &Duration,
    ctx: &Ctx,
) {
    let id = g.new_effect_id();
    let mut mods = g.fix_mods(mods, ctx);
    // "The next spell you cast this turn costs {X} less to cast, where X is ...": X is
    // determined now (CR 608.2h).
    crate::kw::spell_cost_grammar::lock_granted_cost_changes(g, &mut mods, ctx);
    // "The next spell of the chosen type you cast this turn": the type chosen by now.
    let mut filter = filter.clone();
    crate::choices::lock_filter(g, &mut filter, ctx);
    // The other half of the pair is the effect created just before.
    if filter_has_custom(&filter, SAME_AS_THE_ONE_BEFORE) {
        let before = g.next_spell_effects.last().map(|e| e.id);
        name_partner(&mut filter, before);
    }
    g.next_spell_effects.push(NextSpellEffect {
        id,
        player: ctx.controller,
        source: ctx.source,
        filter,
        mods,
        expires: expires.clone(),
        created_turn: g.turn.number,
    });
}

/// Whether the waiting effect lets the next matching spell be cast as though it had flash
/// ("The next creature spell you cast this turn can be cast as though it had flash.",
/// CR 601.3b; "... has flash"): it's still waiting this turn.
pub fn gives_flash(g: &Game, e: &NextSpellEffect) -> bool {
    let current = !matches!(e.expires, Duration::EndOfTurn | Duration::ThisTurn)
        || e.created_turn == g.turn.number;
    current
        && e.mods.iter().any(|m| {
            matches!(m, Modification::AddKeyword(k)
                if k.kind == crate::keywords::KeywordKind::Flash)
        })
}

/// Static abilities of the form "[filter] spells you cast have [ability]" or "...
/// gain [ability] as you cast them": they grant the ability to a spell as it's put on the
/// stack (CR 601.2a), rather than applying continuously to whichever spells are on the
/// stack ("[filter] spells you control have [ability]", `Filter::SpellOnStack`, CR
/// 611.3a). "Gain ... as you cast them" is a one-shot effect the spell keeps (CR 610.5,
/// `StaticAbility::as_cast`); a "have" grant is lost if it stops applying while the spell
/// is cast (CR 611.3b, `recheck_static_cast_grants`). An ability that's used as the spell is
/// cast (convoke, cascade) or that the permanent keeps (blitz's, CR 611.3d) then stays on the
/// spell. A "have" grant of an ability that works only while the spell is on the stack (split
/// second) isn't one of these: it applies continuously, as CR 611.3a-b say, to every such
/// spell on the stack while its source is there (register `cast-grant-have-after-cast`).
pub fn is_cast_grant(s: &StaticAbility) -> bool {
    if s.is_cda || applies_while_on_the_stack(s) {
        return false;
    }
    let StaticEffect::Continuous { affected, mods } = &s.effect else {
        return false;
    };
    affected.zone() == Some(ZoneKind::Stack)
        && !mentions(affected, &Filter::SpellOnStack)
        && !mentions_source(affected)
        && !mods.is_empty()
        && mods.iter().all(|m| {
            matches!(
                m,
                Modification::AddKeyword(_)
                    | Modification::AddKeywordOwnCost(..)
                    | Modification::AddAbility(_)
            )
        })
}

/// Whether the abilities a "[filter] spells you cast have [ability]" static ability grants
/// work only while the spell is on the stack: split second and rebound, and for spells that
/// never become permanents the abilities that change what their damage does.
fn applies_while_on_the_stack(s: &StaticAbility) -> bool {
    let StaticEffect::Continuous { affected, mods } = &s.effect else {
        return false;
    };
    !s.as_cast && grants_only_stack_abilities(affected, mods)
}

/// [`applies_while_on_the_stack`] for `mods` granted to the spells matching `affected`.
pub(crate) fn grants_only_stack_abilities(affected: &Filter, mods: &[Modification]) -> bool {
    fn never_permanents(f: &Filter) -> bool {
        match f {
            Filter::Type(t) => matches!(t, CardType::Instant | CardType::Sorcery),
            Filter::And(v) => v.iter().any(never_permanents),
            Filter::Or(v) => !v.is_empty() && v.iter().all(never_permanents),
            _ => false,
        }
    }
    !mods.is_empty()
        && mods.iter().all(|m| match m {
            Modification::AddKeyword(k) => match k.kind {
                KeywordKind::SplitSecond | KeywordKind::Rebound => true,
                KeywordKind::Lifelink
                | KeywordKind::Deathtouch
                | KeywordKind::Wither
                | KeywordKind::Infect => never_permanents(affected),
                _ => false,
            },
            _ => false,
        })
}

/// `Filter::Custom` conjunct of a waiting effect's filter: it applies to each matching
/// spell its controller casts while it lasts ("as you cast spells from your hand this
/// turn, they gain cascade"), rather than only to the next one. Matches every object.
pub const EACH_SPELL_THIS_TURN: &str = "next spell:each spell this turn";

/// `Filter::Custom` conjunct of a waiting effect's filter: the effect waits for the next
/// matching card its controller *plays* ("the next creature card you play this turn can be
/// played as though it had flash"), so a land card with that quality played as a land
/// (Dryad Arbor) uses it up and gets its timing too (CR 305.1, 702.8a). Matches every
/// object.
pub const CARD_YOU_PLAY: &str = "next spell:card you play";

/// `Filter::Custom` conjunct of a waiting effect's filter: the effect gives what the effect
/// created just before it gives, with it ("the next A spell and the next B spell you cast
/// this turn have undaunted"): a spell that is both is given it once. (Register
/// `next-a-and-next-b-spell-have-it-once`.) Matches every object.
pub const SAME_AS_THE_ONE_BEFORE: &str = "next spell:with the one before";

/// `Filter::Custom` prefix [`SAME_AS_THE_ONE_BEFORE`] becomes as the effect is created: with
/// the id of the effect it was created with.
pub const WITH_EFFECT: &str = "next spell:with effect ";

/// Names the effect that the effect with this filter was created with.
fn name_partner(f: &mut Filter, before: Option<u32>) {
    match f {
        Filter::Custom(n) if n == SAME_AS_THE_ONE_BEFORE => {
            *f = match before {
                Some(id) => Filter::Custom(format!("{WITH_EFFECT}{id}").into()),
                None => Filter::Any,
            }
        }
        Filter::And(v) => v.iter_mut().for_each(|x| name_partner(x, before)),
        _ => {}
    }
}

/// The effect that the waiting effect `e` gives the same thing with ([`WITH_EFFECT`]).
pub(crate) fn partner(e: &NextSpellEffect) -> Option<u32> {
    fn find(f: &Filter) -> Option<u32> {
        match f {
            Filter::Custom(n) => n.strip_prefix(WITH_EFFECT)?.parse().ok(),
            Filter::And(v) => v.iter().find_map(find),
            _ => None,
        }
    }
    find(&e.filter)
}

/// Whether a waiting effect lets player `p` play the land card `card` as though it had
/// flash: one waiting for the next matching card `p` plays (not merely casts).
pub fn lets_land_be_played_with_flash(g: &Game, p: PlayerId, card: ObjectId) -> bool {
    g.next_spell_effects.iter().any(|e| {
        e.player == p
            && filter_has_custom(&e.filter, CARD_YOU_PLAY)
            && gives_flash(g, e)
            && g.matches(
                card,
                &crate::casting::as_spell_filter(&e.filter),
                &Ctx::new(e.source, e.player),
            )
    })
}

/// Called as player `p` plays the land card `card` (still where it was played from):
/// effects waiting for the next matching card `p` plays are used up (CR 305.1).
pub fn land_played(g: &mut Game, p: PlayerId, card: ObjectId) {
    let turn = g.turn.number;
    let pending = std::mem::take(&mut g.next_spell_effects);
    let keep = pending
        .into_iter()
        .filter(|e| {
            let current = !matches!(e.expires, Duration::EndOfTurn | Duration::ThisTurn)
                || e.created_turn == turn;
            !(current
                && e.player == p
                && filter_has_custom(&e.filter, CARD_YOU_PLAY)
                && g.matches(
                    card,
                    &crate::casting::as_spell_filter(&e.filter),
                    &Ctx::new(e.source, e.player),
                ))
        })
        .collect();
    g.next_spell_effects = keep;
}

pub(crate) fn filter_has_custom(f: &Filter, name: &str) -> bool {
    match f {
        Filter::Custom(n) => n == name,
        Filter::And(v) => v.iter().any(|x| filter_has_custom(x, name)),
        _ => false,
    }
}

/// Whether the filter has `part` among its conjuncts.
fn mentions(f: &Filter, part: &Filter) -> bool {
    match f {
        Filter::And(v) => v.iter().any(|x| mentions(x, part)),
        _ => std::mem::discriminant(f) == std::mem::discriminant(part),
    }
}

/// Whether a cast grant depends on the mana spent to cast the spell ("Each spell you cast
/// has split second if mana from an artifact was spent to cast it"): that's known only once
/// the total cost is paid, so the grant is applied then, as the spell becomes cast
/// (CR 601.2h-i), rather than as it's put on the stack.
fn depends_on_mana_spent(f: &Filter) -> bool {
    match f {
        Filter::Custom(n) => n.starts_with(crate::kw::cast_history::SPENT_SOME),
        Filter::And(v) => v.iter().any(depends_on_mana_spent),
        _ => false,
    }
}

fn mentions_source(f: &Filter) -> bool {
    match f {
        Filter::Source => true,
        Filter::And(v) | Filter::Or(v) => v.iter().any(mentions_source),
        Filter::Not(x) => mentions_source(x),
        _ => false,
    }
}

/// Called as a spell is put on the stack while being cast (CR 601.2a): effects waiting
/// for the next spell begin to apply to it (CR 611.2f), and static abilities make it
/// gain abilities (CR 610.5).
pub fn spell_put_on_stack(g: &mut Game, spell: ObjectId, p: PlayerId) {
    g.recompute();
    let turn = g.turn.number;
    // (The effects on spells gone from the stack are gone, CR 400.7.)
    g.stack_only_effects
        .retain(|id| g.effects.iter().any(|e| e.id == *id));
    // Waiting effects that expired ("this turn") are gone.
    g.next_spell_effects.retain(|e| {
        !(matches!(e.expires, Duration::EndOfTurn | Duration::ThisTurn) && e.created_turn != turn)
    });
    // (source, controller, what it gives the spell, whether it's a static ability's)
    let mut apply: Vec<(Option<ObjectId>, PlayerId, Vec<Modification>, bool)> = Vec::new();
    let pending = std::mem::take(&mut g.next_spell_effects);
    let mut keep = Vec::new();
    let mut applied: Vec<u32> = Vec::new();
    for e in pending {
        let ctx = Ctx::new(e.source, e.player);
        if e.player == p && g.matches(spell, &e.filter, &ctx) {
            // "The next A spell and the next B spell you cast this turn have ...": it's both.
            if partner(&e).is_some_and(|id| applied.contains(&id)) {
                continue;
            }
            applied.push(e.id);
            // "As you cast spells from your hand this turn, they gain cascade": every such
            // spell this turn, not only the next.
            if filter_has_custom(&e.filter, EACH_SPELL_THIS_TURN) {
                apply.push((e.source, e.player, e.mods.clone(), false));
                keep.push(e);
            } else {
                apply.push((e.source, e.player, e.mods, false));
            }
        } else {
            keep.push(e);
        }
    }
    g.next_spell_effects = keep;
    // CR 611.3d: abilities granted to spells cast with a permission, until end of game.
    let from = g.obj(spell).stack.as_ref().and_then(|s| s.cast.from);
    let mut carried: Vec<(Option<ObjectId>, PlayerId, Vec<Modification>)> = Vec::new();
    for id in g.live_objects() {
        let o = g.obj(id);
        for a in &o.chars.abilities {
            let AbilityKind::Static(s) = &a.kind else {
                continue;
            };
            let StaticEffect::CastGrant { zone, what, mods } = &s.effect else {
                continue;
            };
            if !g.ability_functions(o, s.zone, s.is_cda) || from != Some(*zone) {
                continue;
            }
            let ctx = Ctx::new(Some(id), o.controller);
            if o.controller == p && g.matches(spell, what, &ctx) {
                carried.push((Some(id), o.controller, mods.clone()));
            }
        }
    }
    for (source, controller, mods) in carried {
        let id = g.new_effect_id();
        let ts = g.new_timestamp();
        g.effects.push(ContinuousEffect {
            id,
            source,
            controller,
            timestamp: ts,
            duration: Duration::Permanent,
            affected: Affected::Objects(vec![spell]),
            mods,
            layer1: None,
            created_turn: turn,
        });
        g.carried_effects.push(id);
    }
    // "Spells you cast have ..." (CR 611.3a-b) and "... gain ... as you cast them" (CR
    // 610.5) abilities of objects.
    for id in g.live_objects() {
        let o = g.obj(id);
        for a in &o.chars.abilities {
            let AbilityKind::Static(s) = &a.kind else {
                continue;
            };
            if !is_cast_grant(s) || !g.ability_functions(o, s.zone, s.is_cda) {
                continue;
            }
            let StaticEffect::Continuous { affected, mods } = &s.effect else {
                continue;
            };
            if depends_on_mana_spent(affected) {
                continue;
            }
            let ctx = Ctx::new(Some(id), o.controller);
            if s.condition.as_ref().is_some_and(|c| !g.eval_cond(c, &ctx)) {
                continue;
            }
            if g.matches(spell, affected, &ctx) {
                // The layers skip these statics (`is_cast_grant`), so this is where they're
                // exercised (structure log).
                crate::structure::record(a, &o.chars.name, "static");
                apply.push((Some(id), o.controller, mods.clone(), true));
            }
        }
    }
    for (source, controller, mods, from_static) in apply {
        let id = g.new_effect_id();
        let ts = g.new_timestamp();
        // CR 400.7b: an ability a static ability granted to a permanent spell that
        // functions on the battlefield (offspring's triggered ability) continues to apply
        // to the permanent the spell becomes; one that doesn't (convoke) doesn't. The
        // effect of a resolved spell or ability waiting for the next spell ("The next
        // spell you cast this turn has improvise", CR 611.2f) changed the spell's
        // characteristics, so it does (CR 400.7a).
        let carry = mods.iter().any(functions_on_battlefield);
        g.effects.push(ContinuousEffect {
            id,
            source,
            controller,
            timestamp: ts,
            duration: Duration::Permanent,
            affected: Affected::Objects(vec![spell]),
            mods,
            layer1: None,
            created_turn: turn,
        });
        if carry {
            g.carried_effects.push(id);
        } else if from_static {
            g.stack_only_effects.push(id);
        }
    }
    g.dirty = true;
}

/// Once the spell's total cost is paid (CR 601.2h-i): static abilities whose grants depend
/// on the mana spent to cast it make it gain their abilities (CR 611.3a).
pub fn grant_after_payment(g: &mut Game, spell: ObjectId) {
    // (The mana spent on it can also decide what a continuous effect gives it: Shadow the
    // Hedgehog's split second.)
    g.dirty = true;
    g.recompute();
    let mut apply: Vec<(ObjectId, PlayerId, Vec<Modification>)> = Vec::new();
    for id in g.live_objects() {
        let o = g.obj(id);
        for a in &o.chars.abilities {
            let AbilityKind::Static(s) = &a.kind else {
                continue;
            };
            if !is_cast_grant(s) || !g.ability_functions(o, s.zone, s.is_cda) {
                continue;
            }
            let StaticEffect::Continuous { affected, mods } = &s.effect else {
                continue;
            };
            if !depends_on_mana_spent(affected) {
                continue;
            }
            let ctx = Ctx::new(Some(id), o.controller);
            if s.condition.as_ref().is_some_and(|c| !g.eval_cond(c, &ctx)) {
                continue;
            }
            if g.matches(spell, affected, &ctx) {
                crate::structure::record(a, &o.chars.name, "static");
                apply.push((id, o.controller, mods.clone()));
            }
        }
    }
    if apply.is_empty() {
        return;
    }
    let turn = g.turn.number;
    for (source, controller, mods) in apply {
        let id = g.new_effect_id();
        let ts = g.new_timestamp();
        // CR 400.7b, as in `spell_put_on_stack`.
        let carry = mods.iter().any(functions_on_battlefield);
        g.effects.push(ContinuousEffect {
            id,
            source: Some(source),
            controller,
            timestamp: ts,
            duration: Duration::Permanent,
            affected: Affected::Objects(vec![spell]),
            mods,
            layer1: None,
            created_turn: turn,
        });
        if carry {
            g.carried_effects.push(id);
        } else {
            g.stack_only_effects.push(id);
        }
    }
    g.dirty = true;
}

/// As the spell becomes cast (CR 601.2i): an ability a static ability of an object made
/// the spell gain as it was put on the stack ("Spells you cast with mana value 6 or
/// greater have cascade") is lost if that static ability no longer applies to it — e.g.
/// its source was sacrificed or changed control while the spell's costs were paid
/// (CR 611.3b; Imoti, Celebrant of Bounty and Party Thrasher rulings). Abilities from
/// effects waiting for "the next spell you cast" (CR 611.2f) and one-shot grants ("...
/// gain evoke {4} as you cast them", CR 610.5, 601.2a; `StaticAbility::as_cast`) aren't
/// affected.
pub fn recheck_static_cast_grants(g: &mut Game, spell: ObjectId) {
    g.recompute();
    let mut drop: Vec<u32> = Vec::new();
    for e in &g.effects {
        let (Some(src), Affected::Objects(v)) = (e.source, &e.affected) else {
            continue;
        };
        if v.as_slice() != [spell] || e.layer1.is_some() {
            continue;
        }
        let mods = format!("{:?}", e.mods);
        let o = g.obj(src);
        // The static ability (of the source as it last existed) that granted this.
        let Some(s) = o.chars.abilities.iter().find_map(|a| match &a.kind {
            AbilityKind::Static(s)
                if is_cast_grant(s)
                    && matches!(&s.effect, StaticEffect::Continuous { mods: m, .. }
                        if format!("{m:?}") == mods) =>
            {
                Some(s)
            }
            _ => None,
        }) else {
            continue;
        };
        // CR 610.5: a one-shot grant was applied as the spell was put on the stack.
        if s.as_cast {
            continue;
        }
        let StaticEffect::Continuous { affected, .. } = &s.effect else {
            continue;
        };
        let ctx = Ctx::new(Some(src), o.controller);
        let applies = g.is_live(src)
            && g.ability_functions(o, s.zone, s.is_cda)
            && !s.condition.as_ref().is_some_and(|c| !g.eval_cond(c, &ctx))
            && g.matches(spell, affected, &ctx);
        if !applies {
            drop.push(e.id);
        }
    }
    if !drop.is_empty() {
        g.effects.retain(|e| !drop.contains(&e.id));
        g.carried_effects.retain(|id| !drop.contains(id));
        g.stack_only_effects.retain(|id| !drop.contains(id));
        g.dirty = true;
        g.recompute();
    }
}

/// What the automatic payment keeps on the battlefield while mana abilities are activated
/// for `spell`, cast by `p` with the characteristics `chars`, when the keywords `kinds` pay
/// part of its total cost: for each it has only from permanents ("Spells you cast have
/// delve.", Teval, Arbiter of Virtue), one of those. The spell must still have the keyword
/// as that cost is paid (CR 601.2g-h, 611.3b), so Ashnod's Altar sacrifices another creature
/// for the mana.
pub fn cast_grant_needs(
    g: &Game,
    p: PlayerId,
    spell: ObjectId,
    chars: &Characteristics,
    kinds: &[KeywordKind],
) -> Vec<CostNeed> {
    let mut out = Vec::new();
    for kind in kinds {
        // Its own, or one it keeps whatever happens (an emblem's, one gained "as you cast").
        let mut stays = g.obj(spell).copiable.has_keyword(*kind);
        let mut pool = Vec::new();
        for_each_cast_grant(g, p, spell, Some(chars), |o, s, m| {
            if matches!(m, Modification::AddKeyword(k) if k.kind == *kind) {
                stays |= s.as_cast || o.zone != Zone::Battlefield;
                pool.push(o.id);
            }
        });
        if !stays && !pool.is_empty() {
            out.push(CostNeed {
                pool,
                count: 1,
                taps: false,
            });
        }
    }
    out
}

/// Whether a granted ability, or a granted keyword's abilities, function on the
/// battlefield (CR 400.7b): offspring's and evoke's triggered abilities, blitz's haste and
/// "draw a card", whatever its cost ("The blitz cost is equal to its mana cost.",
/// `Modification::AddKeywordOwnCost`); not convoke, cascade or flash.
fn functions_on_battlefield(m: &Modification) -> bool {
    fn ability(a: &Ability) -> bool {
        let zone = match &a.kind {
            AbilityKind::Activated(x) => x.zone,
            AbilityKind::Triggered(t) => t.zone,
            AbilityKind::Static(s) => s.zone,
            AbilityKind::Keyword(k) => return keyword(k),
            AbilityKind::Spell(_) | AbilityKind::Unsupported(_) => return false,
        };
        matches!(
            zone,
            FunctionZone::Battlefield | FunctionZone::BattlefieldOrCommand
        )
    }
    fn keyword(k: &crate::keywords::Keyword) -> bool {
        crate::kw::derived(k).iter().any(ability)
    }
    match m {
        Modification::AddKeyword(k) | Modification::AddKeywordOwnCost(k, _) => keyword(k),
        Modification::AddAbility(a) => ability(a),
        _ => false,
    }
}

/// Keywords the static abilities of objects `p` controls would make `card` gain as `p`
/// casts it ("Assassin spells you cast have freerunning {B}{B}", CR 611.3a; "... gain
/// evoke {4} as you cast them", CR 610.5). Those that offer a way to cast it (an
/// alternative cost, CR 601.2b, 601.3) must be known before it's cast.
pub fn cast_grant_keywords(g: &Game, p: PlayerId, card: ObjectId) -> Vec<crate::keywords::Keyword> {
    cast_grant_keywords_with(g, p, card, None)
}

/// [`cast_grant_keywords`] for `card` cast with the characteristics `chars` (a face other
/// than its front, CR 601.3e, 712.8b: the back face of a modal double-faced card).
pub fn cast_grant_keywords_as(
    g: &Game,
    p: PlayerId,
    card: ObjectId,
    chars: &crate::object::Characteristics,
) -> Vec<crate::keywords::Keyword> {
    cast_grant_keywords_with(g, p, card, Some(chars))
}

fn cast_grant_keywords_with(
    g: &Game,
    p: PlayerId,
    card: ObjectId,
    chars: Option<&crate::object::Characteristics>,
) -> Vec<crate::keywords::Keyword> {
    let mut out = Vec::new();
    for_each_cast_grant(g, p, card, chars, |_, _, m| match m {
        Modification::AddKeyword(k) => out.push(k.clone()),
        // "The emerge cost is equal to its mana cost."
        Modification::AddKeywordOwnCost(k, reduce) => out.push(crate::layers::own_cost_keyword(
            k,
            *reduce,
            &chars
                .cloned()
                .unwrap_or_else(|| g.characteristics_to_cast(card)),
        )),
        _ => {}
    });
    out
}

/// Each modification the static abilities of objects `p` controls make to `card` as `p`
/// casts it ([`is_cast_grant`]), with the object and its ability; `chars` as in
/// [`cast_grant_keywords_as`].
fn for_each_cast_grant(
    g: &Game,
    p: PlayerId,
    card: ObjectId,
    chars: Option<&Characteristics>,
    mut f: impl FnMut(&GameObject, &StaticAbility, &Modification),
) {
    for id in g.live_objects() {
        let o = g.obj(id);
        if o.controller != p {
            continue;
        }
        for a in &o.chars.abilities {
            let AbilityKind::Static(s) = &a.kind else {
                continue;
            };
            if !is_cast_grant(s) || !g.ability_functions(o, s.zone, s.is_cda) {
                continue;
            }
            let StaticEffect::Continuous { affected, mods } = &s.effect else {
                continue;
            };
            let ctx = Ctx::new(Some(id), o.controller);
            if s.condition.as_ref().is_some_and(|c| !g.eval_cond(c, &ctx)) {
                continue;
            }
            let filter = crate::casting::as_spell_filter(affected);
            let matches = match chars {
                Some(c) => crate::casting::matches_with_chars(g, card, c, &filter, &ctx),
                None => g.matches(card, &filter, &ctx),
            };
            if !matches {
                continue;
            }
            for m in mods {
                f(o, s, m);
            }
        }
    }
}
