//! Rules for copies beyond the basic copy effect (CR 707):
//!
//! * exceptions to entering as a copy that are additional effects, conditional, or
//!   linked triggered abilities (CR 707.9e–707.9g), see [`CopyExtra`];
//! * copying a spell for each object or player it could target, or with a specified new
//!   target (CR 707.10d, 707.10e);
//! * token copies of double-faced permanents and cards (CR 707.8a);
//! * copies of cards: in the card's zone, to be cast (CR 707.12); by name, from the
//!   Oracle card reference (CR 707.13); from a noted card's last known information
//!   (CR 707.14).

use crate::ability::*;
use crate::eval::Ctx;
use crate::game::{Affected, ContinuousEffect, Game, Layer1};
use crate::object::*;
use crate::types::*;
use serde::{Deserialize, Serialize};
use smol_str::SmolStr;

/// A part of a copy exception that isn't a plain modification of the copiable values:
/// an additional effect (CR 707.9e), an exception that applies only if the copy has
/// certain characteristics (CR 707.9f), or a linked triggered ability (CR 707.9g). It's
/// recorded as the permanent's entry is being modified and performed as it enters, if it
/// enters as a copy and no other copy effect was applied after the one it belongs to.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct CopyExtra {
    pub ctx: Ctx,
    pub only_if: Option<Filter>,
    pub mods: Vec<Modification>,
    pub effect: Effect,
}

impl CopyExtra {
    /// Whether it says how long the copy effect lasts ("until ~ is turned face down, it becomes
    /// a copy of that creature", Vesuvan Shapeshifter).
    pub(crate) fn limits_duration(&self) -> bool {
        use crate::procedures::Procedure;
        matches!(&self.effect, Effect::Procedure(p) if matches!(**p, Procedure::CopyEffectLasts(_)))
    }

    /// Takes the additional effect (CR 707.9e) or linked triggered ability (CR 707.9g) away, and
    /// says whether anything is left: what changes what the copy effect makes the permanent.
    pub(crate) fn only_what_it_copies(&mut self) -> bool {
        if !self.limits_duration() {
            self.effect = Effect::Noop;
        }
        !self.mods.is_empty() || self.limits_duration()
    }
}

/// `Filter::Custom` name: an object that the spell an ability triggered on could target, as each
/// of its targets, other than the one it targeted ([`first_targets`]; "if you control one or more
/// other creatures that spell could target", CR 115.9, 707.10e).
pub const TRIGGER_SPELL_COULD_TARGET: &str = "copy rules:the triggering spell could target it";

/// `Filter::Custom` name: in the filter of the objects a spell is copied for (an
/// [`Effect::CopySpellRetargeted`]'s `among`, joined by `Or`), players are included too
/// ("for each other permanent or player the spell could target"). It matches no object.
pub const ANY_PLAYER: &str = "copy rules:or player";

/// The object a permanent entering as a copy copies, for its copy exceptions ("if you
/// control that creature", "When you do, tap the copied creature").
pub const COPIED: Var = vars::USER + 5120;

/// `Filter::Custom` prefix: the object the entering permanent copies ([`COPIED`]) matches
/// the filter (JSON) that follows: "except it has vanishing 3 if that creature doesn't
/// have vanishing" (CR 707.9f).
pub const COPIED_MATCHES: &str = "copy rules:the copied object matches:";

/// Evaluates [`COPIED_MATCHES`].
pub fn custom_filter(g: &Game, name: &str, id: ObjectId, ctx: &Ctx) -> Option<bool> {
    if name == ANY_PLAYER {
        return Some(false);
    }
    if name == TRIGGER_SPELL_COULD_TARGET {
        let spell = g
            .eval_sel(&Sel::TriggerSpell, ctx)
            .into_iter()
            .find_map(|e| e.object())?;
        let e = Entity::Object(id);
        return Some(
            copyable(g, spell)
                && !first_targets(g, spell, ctx).contains(&e)
                && legal_for_each_target(g, spell, e),
        );
    }
    let json = name.strip_prefix(COPIED_MATCHES)?;
    let f: Filter = serde_json::from_str(json).ok()?;
    let copied = ctx
        .vars
        .get(&COPIED)
        .and_then(|v| v.first())
        .and_then(|e| e.object());
    Some(copied.is_some_and(|o| g.matches(o, &f, ctx)))
}

/// How a copy of a card defined by name is made.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub enum NamedCopy {
    /// "Choose a card name [that hasn't been chosen] from among [names]. Create a copy of
    /// the card with the chosen name." The copy's characteristics come from the Oracle
    /// card reference, and it's created outside the game (CR 707.13). With `unchosen`, the
    /// source remembers the names chosen for it.
    OneOf { names: Vec<SmolStr>, unchosen: bool },
    /// "Create a copy of the card with the noted name": the characteristics of that card
    /// as it last existed where it was noted (a graveyard) are its copiable values
    /// (CR 707.14). The copy is created in that zone (CR 707.12; interpretation
    /// `copy-of-a-noted-card-is-made-in-the-graveyard`).
    LastKnown,
}

/// The extras of a copy effect that apply to the permanent `id` as it is with the copy effect
/// alone (CR 707.9f: whether a conditional exception applies is determined from what the
/// permanent would be if the copy effect applied without it, its other exceptions
/// included). `copied` is the object it copies, which the exceptions call "that creature"
/// or "the copied creature" ([`COPIED`]).
fn applying_extras(
    g: &Game,
    id: ObjectId,
    copied: Option<ObjectId>,
    extras: &[CopyExtra],
) -> Vec<CopyExtra> {
    let copied_var: Vec<Entity> = copied.map(Entity::Object).into_iter().collect();
    extras
        .iter()
        .map(|x| {
            let mut x = x.clone();
            x.ctx.set_var(COPIED, copied_var.clone());
            x
        })
        .filter(|x| {
            x.only_if.as_ref().is_none_or(|f| {
                let ctl = g.obj(id).controller;
                let mut c = Ctx::new(Some(id), ctl);
                c.set_var(COPIED, copied_var.clone());
                g.matches(id, f, &c)
            })
        })
        .collect()
}

/// The counters a copy effect's exceptions have a permanent enter with
/// ([`copy_extra_counters`]).
#[derive(Default)]
pub struct CopyExtraCounters {
    /// Those an exception itself adds ("except it enters with an additional +1/+1 counter on
    /// it"): an additional effect of the replacement effect that has it enter as a copy
    /// (CR 707.9e).
    pub added: Vec<(CounterKind, u32)>,
    /// Those an ability an exception gives the copy has it enter with ("it has vanishing 3"),
    /// with that ability's text: the ability is among those of the copy (CR 707.9a), and its
    /// effect is one of its own (CR 702.63a, 614.1c).
    pub by_abilities: Vec<(CounterKind, u32, String)>,
}

/// The counters the copy effect's exceptions have the permanent `id` enter with ("except it
/// enters with an additional +1/+1 counter on it if it's a creature"), as it exists, or
/// would exist, on the battlefield with the copy effect (CR 614.12, 707.9f).
pub fn copy_extra_counters(
    g: &Game,
    id: ObjectId,
    copied: Option<ObjectId>,
    extras: &[CopyExtra],
) -> CopyExtraCounters {
    let applying = applying_extras(g, id, copied, extras);
    let mut out = CopyExtraCounters::default();
    for m in applying.iter().flat_map(|x| &x.mods) {
        let abilities = match m {
            Modification::AddKeyword(k) => crate::kw::derived(k),
            Modification::AddAbility(a) => vec![a.clone()],
            _ => vec![],
        };
        for a in abilities {
            if let AbilityKind::Static(st) = &a.kind {
                if let StaticEffect::Replacement(ReplacementDef {
                    event: ReplacementEvent::EntersBattlefield(Filter::Source),
                    action: ReplacementAction::EnterWithCounters(kind, Value::Const(n)),
                    ..
                }) = &st.effect
                {
                    if *n > 0 {
                        out.by_abilities
                            .push((kind.clone(), *n as u32, a.text.clone()));
                    }
                }
            }
        }
    }
    for x in &applying {
        if let Effect::EnterWithCounters { kind, n } = &x.effect {
            let mut c = x.ctx.clone();
            c.source = Some(id);
            let k = g.eval_value(n, &c).max(0) as u32;
            if kind.as_str() == EACH_KIND_ON_COPIED {
                // "the same number and kinds of counters the copied permanent has on it".
                let on_it = copied.map(|o| &g.obj(o).counters).into_iter().flatten();
                out.added.extend(
                    on_it
                        .filter(|(_, on)| **on > 0 && k > 0)
                        .map(|(kind, on)| (kind.clone(), on * k)),
                );
            } else if k > 0 {
                out.added.push((kind.clone(), k));
            }
        }
    }
    out
}

/// Performs the copy exception extras of a permanent that entered as a copy (`copy`: the
/// copy effect it entered with), save the counters it enters with
/// ([`copy_extra_counters`]). Other effects are returned to be performed as it enters.
pub fn apply_copy_extras(
    g: &mut Game,
    id: ObjectId,
    copy: Option<u32>,
    copied: Option<ObjectId>,
    extras: &[CopyExtra],
) -> Vec<(Ctx, Effect)> {
    let Some(eid) = copy else {
        // Not a copy: the exceptions of a copy effect don't apply.
        return vec![];
    };
    if extras.is_empty() {
        return vec![];
    }
    let applying = applying_extras(g, id, copied, extras);
    let mods: Vec<Modification> = applying.iter().flat_map(|x| x.mods.clone()).collect();
    if !mods.is_empty() {
        if let Some(e) = g.effects.iter_mut().find(|e| e.id == eid) {
            if let Some(Layer1::Copy { exceptions, .. }) = &mut e.layer1 {
                exceptions.extend(mods);
            }
        }
        g.dirty = true;
        g.recompute();
    }
    let mut later = Vec::new();
    for x in applying {
        match &x.effect {
            Effect::Noop | Effect::EnterWithCounters { .. } => {}
            // "until ~ is turned face down, it becomes a copy ..." (Vesuvan Shapeshifter):
            // the copy effect it enters with lasts that long.
            Effect::Procedure(p) => {
                if let crate::procedures::Procedure::CopyEffectLasts(d) = p.as_ref() {
                    if let Some(e) = g.effects.iter_mut().find(|e| e.id == eid) {
                        e.duration = d.clone();
                    }
                    g.dirty = true;
                }
            }
            e => later.push((x.ctx.clone(), e.clone())),
        }
    }
    later
}

/// The target slots (per chosen mode) of a spell or ability on the stack.
fn target_slots(g: &Game, id: ObjectId) -> Vec<(usize, usize, TargetSpec)> {
    let body = g.stack_body(id);
    let Some(si) = g.obj(id).stack.as_deref() else {
        return vec![];
    };
    let mut out = Vec::new();
    for (cm, m) in si.chosen.iter().enumerate() {
        let specs = match (m.mode, &body.modal) {
            (Some(k), Some(modal)) => modal
                .modes
                .get(k)
                .map(|x| x.targets.clone())
                .unwrap_or_default(),
            _ => body.targets.clone(),
        };
        for (slot, v) in m.targets.iter().enumerate() {
            if let Some(spec) = specs.get(slot) {
                for _ in v {
                    out.push((cm, slot, spec.clone()));
                }
            }
        }
    }
    out
}

/// Whether `e` would be a legal target for each instance of the word "target" of the
/// spell or ability `id` (CR 707.10d, 707.10e).
pub(crate) fn legal_for_each_target(g: &Game, id: ObjectId, e: Entity) -> bool {
    let slots = target_slots(g, id);
    if slots.is_empty() || e == Entity::Object(id) {
        return false;
    }
    let ctx = g.stack_ctx(id);
    slots
        .iter()
        .all(|(_, _, spec)| g.is_legal_target(spec, e, &ctx, id))
}

/// Puts a copy of `spell` onto the stack under `controller`'s control with each of its
/// targets changed to `e`. With `copy_must_target`, a copy that can't itself target `e`
/// isn't created (CR 707.10e; Beamsplitter Mage's ruling: an effect that changed the
/// original on the stack, such as its color, doesn't apply to the copy, so the original
/// could target `e` while the copy can't). Copies "for each [object] that spell could
/// target" (CR 707.10d) are decided from the original's point of view instead (Ink-Treader
/// Nephilim's ruling), and such a copy may be countered on resolution. Interpretation
/// `copy-target-legality-original-or-copy`.
fn copy_targeting(
    g: &mut Game,
    spell: ObjectId,
    controller: PlayerId,
    e: Entity,
    copy_must_target: bool,
) -> Option<ObjectId> {
    let events_before = g.events.len();
    let copy = crate::copy::copy_spell_quiet(g, spell, controller)?;
    if let Some(si) = g.objects[copy.0 as usize].stack.as_mut() {
        for m in si.chosen.iter_mut() {
            for v in m.targets.iter_mut() {
                for t in v.iter_mut() {
                    *t = e;
                }
            }
        }
    }
    if copy_must_target {
        g.dirty = true;
        g.recompute();
        if !legal_for_each_target(g, copy, e) {
            crate::copy::uncreate_copy(g, copy, events_before);
            return None;
        }
    }
    g.emit(crate::events::Event::BecameTarget {
        target: e,
        by: copy,
        controller,
    });
    g.dirty = true;
    Some(copy)
}

/// What the spell or ability `id` targets, or targeted as it was last on the stack.
pub(crate) fn targets_of(g: &Game, id: ObjectId) -> Vec<Entity> {
    let chosen = g.obj(id).stack.iter().flat_map(|si| si.chosen.iter());
    chosen
        .flat_map(|m| m.targets.iter().flatten().copied())
        .collect()
}

/// What "each other creature", "one or more other creatures" and "another opponent" of an effect
/// that copies the spell or ability `id` are other than. For an ability that triggered on it,
/// that's the target the trigger condition speaks of ("a spell that targets only ~", "... only a
/// single Golem"), even if it isn't its target any more: like "that creature", it's what the
/// condition referred to (CR 608.2k). For another effect (Radiate), it's what it targets.
pub(crate) fn first_targets(g: &Game, id: ObjectId, ctx: &Ctx) -> Vec<Entity> {
    let on_it = ctx.event.as_ref().filter(|ev| ev.spell == Some(id));
    match on_it {
        Some(ev) if !ev.spell_targets.is_empty() => ev.spell_targets.clone(),
        _ => targets_of(g, id),
    }
}

/// Whether `spell` can be copied: it's on the stack, or it's a spell that has left the
/// stack (countered in response to the ability that copies it), which is copied as it last
/// existed there (CR 608.2h), as `copy::copy_spell` does.
pub(crate) fn copyable(g: &Game, spell: ObjectId) -> bool {
    let o = g.obj(spell);
    o.zone == Zone::Stack
        && (g.is_live(spell) || (o.kind != ObjKind::StackAbility && o.stack.is_some()))
}

/// CR 707.10d: copies `spell` for each other object or player it could target (other than
/// [`first_targets`]), or with `among` for each of those it describes; each copy targets a
/// different one of them. Returns the copies in the order they were made: the caller has their
/// controller order them ([`crate::copy::order_copies`]) together with any copies an effect
/// adds to them, which are put onto the stack at the same time (CR 405.3), so the controller is
/// asked once.
pub fn copy_for_each_target(
    g: &mut Game,
    spell: ObjectId,
    controller: PlayerId,
    among: Option<&Filter>,
    ctx: &Ctx,
) -> Vec<ObjectId> {
    if !copyable(g, spell) {
        return vec![];
    }
    if g.dirty {
        g.recompute();
    }
    let first = first_targets(g, spell, ctx);
    let slots = target_slots(g, spell);
    let Some((_, _, spec)) = slots.first() else {
        return vec![];
    };
    let cands: Vec<Entity> = g
        .legal_target_candidates(spec, &g.stack_ctx(spell), spell)
        .into_iter()
        .filter(|e| !first.contains(e))
        .filter(|e| legal_for_each_target(g, spell, *e))
        .filter(|e| match (among, e) {
            (None, _) => true,
            (Some(f), Entity::Object(o)) => g.matches(*o, f, ctx),
            // "for each other permanent or player the spell could target" (Radiate).
            (Some(f), Entity::Player(_)) => {
                matches!(f, Filter::Or(v) if v.iter().any(|x| matches!(x, Filter::Custom(n) if n == ANY_PLAYER)))
            }
        })
        .collect();
    cands
        .into_iter()
        .filter_map(|e| copy_targeting(g, spell, controller, e, false))
        .collect()
}

/// CR 707.10e: copies `spell` with a specified new target: each of the copy's targets must
/// be that object or player; if it isn't legal for each, the copy isn't created. If
/// several were specified (e.g. an effect created more tokens than usual), the copy's
/// controller chooses one of the legal ones.
pub fn copy_with_target(
    g: &mut Game,
    spell: ObjectId,
    controller: PlayerId,
    targets: Vec<Entity>,
) -> Option<ObjectId> {
    if !copyable(g, spell) {
        return None;
    }
    if g.dirty {
        g.recompute();
    }
    if crate::stack_export::recording() {
        let verdicts: Vec<(Entity, bool)> = targets
            .iter()
            .map(|e| (*e, legal_for_each_target(g, spell, *e)))
            .collect();
        crate::stack_export::copy_with_target(g, spell, controller, &verdicts);
    }
    let legal: Vec<Entity> = targets
        .into_iter()
        .filter(|e| legal_for_each_target(g, spell, *e))
        .collect();
    let e = match legal.len() {
        0 => return None,
        1 => legal[0],
        _ => g
            .ask_entities(
                controller,
                Some(spell),
                "Choose the copy's target",
                legal.clone(),
                1,
                1,
            )
            .first()
            .copied()
            .filter(|e| legal.contains(e))
            .unwrap_or(legal[0]),
    };
    let made = copy_targeting(g, spell, controller, e, true);
    if crate::stack_export::recording() {
        crate::stack_export::copy_with_target_made(e, made.is_some());
    }
    made
}

/// CR 707.8a: a token that's a copy of a double-faced permanent or card is a
/// double-faced token with both faces, entering with the face up that the original has
/// up: that face of `src`, `None` if `src` isn't such an object (a merged permanent isn't one,
/// CR 731.2i). The same goes for a copy of a double-faced spell (CR 707.10g).
pub fn double_faced_copy_face(g: &Game, src: ObjectId) -> Option<FaceState> {
    let o = g.obj(src);
    let card = o.card.as_ref()?;
    let double_faced = card.layout.is_double_faced() && card.faces.len() >= 2;
    (double_faced && !o.face_down && o.merged_with.is_empty()).then_some(match o.face {
        FaceState::Back => FaceState::Back,
        _ => FaceState::Front,
    })
}

/// Whether a copy of `src`, a double-faced object, takes the characteristics of each of its
/// faces from the card, with the changes of [`face_effects`] (CR 707.8a, 707.10g), instead of
/// a single set of copied values. Not when a copy effect gives `src` the values of something
/// else, which are then those of both its faces.
pub fn has_values_of_its_faces(g: &Game, src: ObjectId) -> bool {
    let changes = g.obj(src).copiable_changes.as_deref();
    double_faced_copy_face(g, src).is_some() && !changes.is_some_and(|c| c.is_copy)
}

/// The effects that give `copy`, a double-faced copy of `src` ([`has_values_of_its_faces`]),
/// the copiable values of both its faces: the changes both faces of `src` have, as it last
/// existed if it's gone (the exceptions it was itself copied with, what "as ... enters"
/// abilities made of it: CR 608.2h, 707.2, 707.3), then the exceptions `mods` of the copy
/// effect making it (CR 707.9b). They're applied in that order, each on its own, and have no
/// ids yet.
pub fn face_effects(
    g: &Game,
    src: ObjectId,
    copy: ObjectId,
    mods: &[Modification],
) -> Vec<ContinuousEffect> {
    let had = g.obj(src).copiable_changes.as_deref();
    let had = had.map(|c| c.changes.clone()).unwrap_or_default();
    let exceptions = (!mods.is_empty()).then(|| Layer1::FaceExceptions(mods.to_vec()));
    let effect = |layer1| ContinuousEffect {
        id: 0,
        source: Some(copy),
        controller: g.obj(copy).controller,
        timestamp: 0,
        duration: Duration::Permanent,
        affected: Affected::Objects(vec![copy]),
        mods: vec![],
        layer1: Some(layer1),
        created_turn: g.turn.number,
    };
    had.into_iter().chain(exceptions).map(effect).collect()
}

/// What "a copy of [phrase]" refers to when the phrase names the object the ability
/// calls "it" (`it`). "That card" is the card that permanent became in its new zone, so
/// it's copied as the card (Myrkul, Lord of Bones: "create a token that's a copy of that
/// card" copies the card as it last existed in the graveyard; CR 400.7, 608.2h); "it" and
/// "that creature" keep referring to the permanent (see [`token_copy_sources`]).
pub fn copied_referent(phrase: &str, it: &Sel) -> Sel {
    match (phrase, it) {
        ("that card", Sel::TriggerLki) => Sel::TriggerObject,
        _ => it.clone(),
    }
}

/// The objects "create a token that's a copy of [it / that creature / this creature]"
/// copies. A permanent the ability refers to that has since left the battlefield is copied
/// as it last existed there, from its last known information (CR 608.2h, 707.2) — not as
/// the card it became in its new zone ("you may exile it. If you do, create a token that's
/// a copy of that creature": a dead Clone that was copying Hill Giant makes a Hill Giant).
/// That includes a permanent remembered in a variable as the card it became when it left
/// the battlefield ("Whenever you sacrifice ~ or another artifact, ... at the beginning of
/// the next end step, create a token that's a copy of that artifact").
///
/// "The exiled card" the ability's cost exiled ("Exile an artifact card ... from your
/// graveyard: Create two tokens that are copies of the exiled card", Osgir) is that card
/// (CR 400.7j), copied as it last existed in exile once it has left (CR 608.2h;
/// interpretation `token-copy-of-a-card-the-cost-exiled`). So is a card a player chose as a
/// card ([`note_chosen_cards`]).
pub fn token_copy_sources(g: &mut Game, sel: &Sel, ctx: &mut Ctx) -> Vec<ObjectId> {
    // CR 608.2h: an Aura that was attached to nothing as it last existed on the battlefield
    // (its permanent left first) has no "enchanted permanent" to copy.
    if matches!(sel, Sel::AttachedTo)
        && ctx
            .source
            .is_some_and(|s| crate::attach::attached_to_nothing(g, s))
    {
        return vec![];
    }
    if matches!(sel, Sel::TriggerLki | Sel::This) {
        let lki: Vec<ObjectId> = g
            .eval_sel(sel, ctx)
            .into_iter()
            .filter_map(|e| e.object())
            .collect();
        if !lki.is_empty()
            && lki
                .iter()
                .all(|o| !g.is_live(*o) && g.obj(*o).zone == Zone::Battlefield)
        {
            return lki;
        }
    }
    let objs = g.resolve_objects(sel, ctx);
    if !matches!(sel, Sel::Var(_)) {
        return objs;
    }
    let cards = ctx.vars.get(&CHOSEN_CARDS).map_or(&[][..], Vec::as_slice);
    let mut sources = Vec::new();
    for o in objs {
        let left = g.obj(o).prev.filter(|p| {
            !cards.contains(&Entity::Object(o))
                && g.obj(o).zone != Zone::Battlefield
                && !g.is_live(*p)
                && g.obj(*p).zone == Zone::Battlefield
        });
        match left {
            // Each card of a melded or merged permanent was that one permanent.
            Some(p) if sources.contains(&p) => {}
            _ => sources.push(left.unwrap_or(o)),
        }
    }
    sources
}

/// The cards the spell or ability had a player choose as cards ([`note_chosen_cards`]).
const CHOSEN_CARDS: Var = vars::USER + 43_503;

/// Notes the cards a player chose with `f` if it asks for cards ("whenever one or more creatures
/// you control ... are put into exile, you may choose a creature card from among them ...
/// becomes a copy of it"): "it" is that card, whatever the permanent it was had been copying (CR
/// 400.7, 707.2; Kaya, Spirits' Justice's ruling).
pub fn note_chosen_cards(f: &Filter, chosen: &[Entity], ctx: &mut Ctx) {
    if !chosen.is_empty() && asks_for_cards(f) {
        let cards = ctx.vars.entry(CHOSEN_CARDS).or_default();
        cards.extend_from_slice(chosen);
    }
}

/// Whether `f` asks for cards ("a creature card") and not for permanents ("a creature").
pub(crate) fn asks_for_cards(f: &Filter) -> bool {
    match f {
        Filter::Card | Filter::PermanentCard => true,
        Filter::And(v) => v.iter().any(asks_for_cards),
        Filter::Or(v) => !v.is_empty() && v.iter().all(asks_for_cards),
        _ => false,
    }
}

/// The card `card` with the copiable values `chars` in place of its printed ones, if it has only one
/// face and they differ: a copy of an object that was itself a copy with exceptions (paradigm on
/// the red copy Fork makes, CR 707.2, 707.9b) keeps them as it's cast.
fn with_copied_values(
    card: std::sync::Arc<crate::card::CardDef>,
    chars: &Characteristics,
) -> std::sync::Arc<crate::card::CardDef> {
    let [face] = card.faces.as_slice() else {
        return card;
    };
    let c = &face.chars;
    let texts =
        |c: &Characteristics| -> Vec<_> { c.abilities.iter().map(|a| a.text.clone()).collect() };
    let numbers = |c: &Characteristics| (c.power, c.toughness, c.loyalty, c.defense);
    let same = c.name == chars.name
        && c.mana_cost == chars.mana_cost
        && c.colors == chars.colors
        && numbers(c) == numbers(chars)
        && c.supertypes == chars.supertypes
        && c.card_types == chars.card_types
        && c.subtypes == chars.subtypes
        && texts(c) == texts(chars);
    if same {
        return card;
    }
    let mut copied = (*card).clone();
    copied.faces[0].chars = chars.clone();
    copied.faces[0].chars.printed = None;
    std::sync::Arc::new(copied)
}

/// Creates a copy of a card as an object of kind `CardCopy` in `zone`.
pub(crate) fn new_card_copy(
    g: &mut Game,
    card: Option<std::sync::Arc<crate::card::CardDef>>,
    chars: Characteristics,
    controller: PlayerId,
    zone: Zone,
) -> Option<ObjectId> {
    let card = with_copied_values(card?, &chars);
    let id = g.create_card_object(card, controller, zone);
    {
        let o = &mut g.objects[id.0 as usize];
        o.kind = ObjKind::CardCopy;
        o.base = chars.clone();
        o.copiable = chars.clone();
        o.chars = chars;
        o.controller = controller;
        o.base_controller = controller;
    }
    if let Some(l) = g.zone_list_mut(zone) {
        l.push(id);
    }
    g.dirty = true;
    Some(id)
}

/// Performs [`Effect::CopyCard`]. Returns the copies created.
pub fn copy_cards(
    g: &mut Game,
    what: &Sel,
    named: &Option<NamedCopy>,
    ctx: &mut Ctx,
) -> Vec<ObjectId> {
    let controller = ctx.controller;
    let mut out = Vec::new();
    match named {
        None => {
            // "Copy the enchanted instant card" (Spellweaver Volute): the card the Aura
            // enchanted as it last existed on the battlefield (CR 608.2h), even if that
            // card has since left its zone — and nothing if the Aura was attached to
            // nothing then.
            let enchanted = matches!(what, Sel::AttachedTo);
            if enchanted
                && ctx
                    .source
                    .is_some_and(|s| crate::attach::attached_to_nothing(g, s))
            {
                return out;
            }
            // "Copy that card" (God-Eternal Kefnet): the card the trigger names, as it
            // last existed if it has since left that zone (CR 608.2h); the copy is still
            // created where the card was (interpretation
            // `copy-of-a-card-that-left-is-made-where-it-was`). So are the cards the
            // ability's own cost exiled ("Copy those exiled cards", Baron Helmut Zemo; CR
            // 400.7j; interpretation
            // `cards-the-cost-exiled-copied-from-last-known-information`), an encoded
            // card (interpretation `cipher-copies-the-card-from-last-known-information`),
            // and the card whose own ability it is ("Create a copy of this card", the
            // ability Q, Stacking the Deck gives an exiled card; CR 113.7a, 608.2h).
            // Cards a linked ability exiled ("the exiled card", cards exiled with ~) aren't
            // copied once they've left exile (CR 607.2a; Isochron Scepter's ruling).
            let known_card = match what {
                Sel::TriggerObject | Sel::This => true,
                Sel::Var(v) => [crate::zones::COST_EXILED, crate::kw::cipher::ENCODED].contains(v),
                _ => false,
            };
            // CR 707.12: created in the zone the object is in.
            for o in g.resolve_objects(what, ctx) {
                if !g.is_live(o) && !enchanted && !known_card {
                    continue;
                }
                let ob = g.obj(o).clone();
                out.extend(new_card_copy(
                    g,
                    ob.card.clone(),
                    ob.copiable.clone(),
                    controller,
                    ob.zone,
                ));
            }
        }
        Some(NamedCopy::LastKnown) => {
            // CR 707.14: the noted card as it last existed where it was noted, which is also
            // where the copy is created (CR 707.12).
            let noted: Vec<ObjectId> = match what {
                Sel::Var(v) => ctx
                    .vars
                    .get(v)
                    .map(|es| es.iter().filter_map(|e| e.object()).collect())
                    .unwrap_or_default(),
                other => g.resolve_objects(other, ctx),
            };
            for o in noted {
                let ob = g.obj(o).clone();
                let chars = ob.copiable.clone();
                out.extend(new_card_copy(
                    g,
                    ob.card.clone(),
                    chars,
                    controller,
                    ob.zone,
                ));
            }
        }
        Some(NamedCopy::OneOf { names, unchosen }) => {
            // CR 707.13: a card defined by name, from the Oracle card reference, created
            // outside the game. The source keeps track of the names chosen for it.
            let src = ctx.source;
            let link = ctx.link;
            let chosen: Vec<SmolStr> = src
                .and_then(|s| g.obj(s).linked_choices.get(&link))
                .and_then(|c| c.text.clone())
                .map(|t| t.split('|').map(SmolStr::new).collect())
                .unwrap_or_default();
            let options: Vec<SmolStr> = names
                .iter()
                .filter(|n| !*unchosen || !chosen.contains(n))
                .cloned()
                .collect();
            if options.is_empty() {
                return out;
            }
            let k = g.ask_option(
                controller,
                src,
                "Choose a card name",
                options.iter().map(|n| n.to_string()).collect(),
            );
            let name = options[k.min(options.len() - 1)].clone();
            if let Some(s) = src {
                let mut all = chosen.clone();
                all.push(name.clone());
                let joined: Vec<&str> = all.iter().map(|n| n.as_str()).collect();
                g.objects[s.0 as usize]
                    .linked_choices
                    .entry(link)
                    .or_default()
                    .text = Some(SmolStr::new(joined.join("|")));
                g.objects[s.0 as usize].choices.card_name = Some(name.clone());
                crate::choices::own_choice(ctx, |then| then.card_name = Some(name.clone()));
            }
            if let Some(card) = crate::card::CardDb::global().get(&name) {
                let chars = card.characteristics(FaceState::Front);
                out.extend(new_card_copy(
                    g,
                    Some(card),
                    chars,
                    controller,
                    Zone::Outside(controller),
                ));
            }
        }
    }
    g.recompute();
    ctx.set_var(
        vars::CREATED,
        out.iter().map(|o| Entity::Object(*o)).collect(),
    );
    out
}

/// `Effect::Custom` name: the controller puts the objects the previous instruction
/// affected ("it") in the order they choose — the cards whose copies they'll cast one at
/// a time, in any order ("For each card exiled this way, copy it, and you may cast the
/// copy", CR 707.12, 707.12a; the last copy cast resolves first).
pub const ORDER_AFFECTED: &str = "order the affected objects";

pub fn custom_effect(g: &mut Game, name: &str, ctx: &mut Ctx) -> bool {
    if name != ORDER_AFFECTED {
        return false;
    }
    let items = ctx.vars.get(&vars::IT).cloned().unwrap_or_default();
    if items.len() > 1 {
        let names = items
            .iter()
            .map(|e| match e {
                Entity::Object(o) => g.obj(*o).chars.name.to_string(),
                Entity::Player(p) => p.to_string(),
            })
            .collect();
        let order = g.ask_order(ctx.controller, "Choose the order to copy them in", names);
        ctx.set_var(vars::IT, order.into_iter().map(|i| items[i]).collect());
    }
    true
}
