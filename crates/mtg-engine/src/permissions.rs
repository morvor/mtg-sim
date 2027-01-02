//! Permissions to play cards from zones other than the hand (CR 601.3, 305.1), and which
//! one a player uses.
//!
//! A card outside its owner's hand can be cast only if a rule or effect allows it
//! (CR 601.3): an effect's permission for that card ("Until end of turn, you may cast that
//! card", a [`crate::casting::PlayGrant`]), a static ability's or a resolved effect's
//! permission to play cards with certain qualities from a zone ("You may play lands from
//! your graveyard", a `PlayPermission`), or a rule or ability that is its own permission
//! (flashback, foretell, a commander in the command zone, ...). The qualities it asks of a
//! spell are checked against the card where it is, as the player begins to cast it, with the
//! characteristics it would be cast with (CR 601.3, 601.3e;
//! [`crate::spell_preview::characteristics_as_begun`]), and against the spell once it's
//! proposed (CR 601.2e, 601.6; [`crate::spell_preview::characteristics_as_proposed`]).
//!
//! When several permissions allow it, the player announces which one they're using as they
//! begin to play the card (CR 601.2, 305.1; Muldrotha, the Gravetide ruling). That is part
//! of the way the card is played ([`crate::casting::CastOption::permission`]): the player
//! gets that permission's terms ([`PlayTerms`]) — "you may cast that card" doesn't allow
//! playing it as a land; a required alternative cost ("If you cast a spell this way, pay
//! life equal to its mana value rather than pay its mana cost", CR 118.9b) replaces the mana
//! cost and can't be combined with another alternative cost (CR 118.9a); "as though it had
//! flash" (CR 702.8a); "costs {2} more" (CR 601.2f); "enters tapped" (CR 614.1d) — and uses
//! up exactly that permission if it can be used only once each turn
//! (`kw/once_each_turn_cast.rs`).
//!
//! Which ways of casting a card need such a permission is found by computing them twice:
//! with only the card's own permissions ([`own_permissions_only`]: rules and keywords such
//! as flashback, which let it be cast however other permissions stand) and with all of
//! them. A way of casting it that exists only with the others is offered once for each
//! permission that allows it, with that permission's terms ([`attach`]); so is one the
//! card's own permission allows outside its owner's hand, besides the card's own (the
//! player is asked which they're using, by default the card's own: register
//! `permission-choice-always-asked`).

use crate::ability::*;
use crate::casting::{matches_with_chars, CastOption};
use crate::eval::Ctx;
use crate::game::Game;
use crate::object::*;
use crate::types::*;
use smol_str::SmolStr;
use std::cell::Cell;

/// Which permission it is, as the game state is now.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PermissionKind {
    /// An effect's permission for that card: `Game::play_grants[i]`.
    Grant(usize),
    /// A permission to play cards with certain qualities from a zone:
    /// `Game::statics.play_permissions[i]`.
    Static(usize),
}

/// Which permission a spell was cast or a land played with, as recorded on the object
/// ([`GameObject::played_with`]): "When you cast a spell this way", "If you cast a
/// creature spell this way" (CR 400.7h, 400.7i). `way` identifies the effect that gave
/// an effect's permission (a [`crate::casting::PlayGrant`]); 0 for a static ability's
/// permission, identified by its source, the ability's `link`, which its "this way" rider
/// shares (CR 607.2h; `oracle::patterns::played_this_way::link_riders`), and the ability
/// itself (`ability`, its uid), so two static permissions of one source are told apart
/// even when they share a link (a permission that reads what's kept under link 0).
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct PermissionUse {
    pub source: Option<ObjectId>,
    pub way: u32,
    #[serde(default)]
    pub link: u16,
    /// The uid of the static ability that gives the permission (0 for an effect's).
    #[serde(default)]
    pub ability: u64,
}

/// `ctx.nums[THIS_WAY]`: the permissions the resolving effect gave ("You may play that
/// card this turn. When you play a card this way, ..."), see [`PermissionUse`].
pub const THIS_WAY: Var = vars::USER + 7357;

/// `Filter::Custom`: a spell cast (or land played) with a permission "this way" refers to:
/// one the effect that created the (delayed) triggered ability gave (`ctx.nums[THIS_WAY]`),
/// or else one a static ability of the source gives (Galea, Kindler of Hope).
pub const PLAYED_THIS_WAY: &str = "played_this_way";

/// Whether `id` was played with the permission "this way" means in `ctx`.
pub fn played_this_way(g: &Game, id: ObjectId, ctx: &Ctx) -> bool {
    let Some(u) = g.try_obj(id).and_then(|o| o.played_with) else {
        return false;
    };
    match ctx.nums.get(&THIS_WAY) {
        Some(w) => *w != 0 && u.way as i64 == *w,
        None => {
            u.way == 0
                && u.source.is_some()
                && u.source == ctx.source
                && u.link == ctx.link
                && same_paragraph(g, &u, ctx)
        }
    }
}

/// `Filter::Custom`: the spell that a card the effect's permission is for (one of its targets)
/// became, whichever permission it was cast with: "You may cast target creature card in a
/// graveyard this turn. When you cast it this turn, ..." (Havengul Lich) says when you cast
/// that card, not when you cast it "this way" (register `cast-it-this-turn-any-permission`).
pub const CAST_FROM_PERMITTED_CARD: &str = "cast_from_permitted_card";

/// Whether the spell `id` was one of `ctx`'s targets before it was cast (CR 400.7h), or was
/// cast with the permission the effect gave.
pub fn cast_from_permitted_card(g: &Game, id: ObjectId, ctx: &Ctx) -> bool {
    let was = g.try_obj(id).and_then(|o| o.prev);
    was.is_some_and(|w| {
        ctx.targets
            .iter()
            .flatten()
            .any(|t| *t == Entity::Object(w))
    }) || played_this_way(g, id, ctx)
}

/// Whether the static permission `u` records is the one printed in the paragraph of the
/// triggered ability asking (`ctx.ability_uid`): "each of those triggered abilities is
/// linked to the static ability" of its paragraph (CR 607.2h), so a rider refers to its
/// own permission, not to another static permission of the same source that shares its
/// link (both keep link 0 when one reads what's kept there, `link_riders`). The abilities
/// of one paragraph are compiled with its text. When either ability can't be found on the
/// source (no triggered ability asking), the source and link decide.
fn same_paragraph(g: &Game, u: &PermissionUse, ctx: &Ctx) -> bool {
    let Some(o) = u.source.and_then(|s| g.try_obj(s)) else {
        return true;
    };
    let find = |uid: u64| {
        (uid != 0)
            .then(|| o.chars.abilities.iter().find(|a| a.uid == uid))
            .flatten()
    };
    match (find(u.ability), find(ctx.ability_uid)) {
        (Some(perm), Some(rider)) => perm.text == rider.text,
        _ => true,
    }
}

/// A permission a player uses to play a card from where it is (CR 601.3, 305.1).
#[derive(Clone, Debug)]
pub struct CastPermission {
    /// The effect that gave it (see [`PermissionUse`]).
    pub way: u32,
    /// The link of the static ability that gives it (0 for an effect's).
    pub link: u16,
    /// The uid of the static ability that gives it (0 for an effect's).
    pub ability: u64,
    pub kind: PermissionKind,
    /// The object whose ability or effect gives it.
    pub source: Option<ObjectId>,
    /// "Without paying its mana cost": spells are cast with it only that way
    /// (`CastMethod::Free`, CR 118.9b).
    pub free: bool,
    /// Its terms.
    pub terms: PlayTerms,
    /// The once-each-turn use it is (its object and slot), if it's one.
    pub once: Option<(ObjectId, SmolStr)>,
    /// For a permission to play cards with certain qualities: those qualities (as a spell),
    /// with the object and player they're judged relative to. The spell must still have
    /// them once its proposal is complete (with the value chosen for X, CR 601.2e).
    pub qualities: Option<(Filter, Option<ObjectId>, PlayerId)>,
}

impl PartialEq for CastPermission {
    fn eq(&self, other: &Self) -> bool {
        self.kind == other.kind
    }
}

impl CastPermission {
    /// Whether spells can be cast with it only for an alternative cost it requires.
    pub fn requires_cost(&self) -> bool {
        self.free || self.terms.alt_cost.is_some()
    }
}

thread_local! {
    static OWN_ONLY: Cell<bool> = const { Cell::new(false) };
}

/// Runs `f` (an effect that may cast spells as it resolves) with the terms those spells
/// are cast with: "You may cast that card by paying {1} rather than paying its mana cost"
/// (CR 608.2g, 118.9). The terms are kept on the game, not in the effect's context, so
/// delayed triggers the effect creates (which copy its context) don't carry them.
pub fn with_resolution_terms<R>(
    g: &mut Game,
    terms: &PlayTerms,
    f: impl FnOnce(&mut Game) -> R,
) -> R {
    let prev = std::mem::replace(&mut g.resolution_alt_cost, terms.alt_cost.clone());
    let prev_extra = std::mem::replace(&mut g.resolution_extra_cost, terms.extra_cost.clone());
    let prev_reduction = std::mem::replace(&mut g.resolution_cost_reduction, terms.cost_reduction);
    let r = f(g);
    g.resolution_alt_cost = prev;
    g.resolution_extra_cost = prev_extra;
    g.resolution_cost_reduction = prev_reduction;
    r
}

/// The alternative cost spells cast while an effect resolves are cast for, if its terms
/// give one (see [`with_resolution_terms`]).
pub fn resolution_alt_cost(g: &Game) -> Option<Cost> {
    g.resolution_alt_cost.clone()
}

/// Whether only the card's own permissions (rules, its own abilities) count right now.
pub fn own_only() -> bool {
    OWN_ONLY.with(|c| c.get())
}

/// Runs `f` with only cards' own permissions counting: no effect's permission to play
/// cards from other zones (see the module documentation).
pub fn own_permissions_only<R>(f: impl FnOnce() -> R) -> R {
    struct Restore(bool);
    impl Drop for Restore {
        fn drop(&mut self) {
            OWN_ONLY.with(|c| c.set(self.0));
        }
    }
    let _restore = Restore(OWN_ONLY.with(|c| c.replace(true)));
    f()
}

/// The terms of a static permission: one to cast spells from somewhere other than the
/// hand for an alternative cost requires that cost (CR 118.9b) ("You may cast spells from
/// your hand without paying their mana costs" offers an alternative cost instead, see
/// `casting.rs`); spells cast with one may have flash.
fn static_terms(perm: &PlayPermission) -> (bool, PlayTerms) {
    let mut terms = perm.terms.clone();
    terms.flash |= perm.flash;
    let mut free = false;
    if perm.zone != ZoneKind::Hand {
        match &perm.cost {
            Some(c) if c.is_free() => free = true,
            Some(c) => terms.alt_cost = Some(c.clone()),
            None => {}
        }
    }
    (free, terms)
}

/// Whether the zone of a static permission holds `card` for `p`.
fn in_permission_zone(g: &Game, p: PlayerId, card: ObjectId, perm: &PlayPermission) -> bool {
    let o = g.obj(card);
    match perm.zone {
        // "you may play the top card of their library" (Xanathar, Guild Kingpin): the top
        // card of another player's library, whose owner the permission's qualities name.
        ZoneKind::Library if perm.top_only && perm.terms.any_owner => match o.zone {
            Zone::Library(q) => g.library_top(q) == Some(card),
            _ => false,
        },
        ZoneKind::Library => {
            if perm.top_only {
                g.library_top(p) == Some(card)
            } else {
                o.zone == Zone::Library(p)
            }
        }
        // "from the top of your graveyard", "from any graveyard".
        ZoneKind::Graveyard if perm.terms.any_owner => matches!(o.zone, Zone::Graveyard(_)),
        ZoneKind::Graveyard if perm.top_only => g.player(p).graveyard.last() == Some(&card),
        // Another player's graveyard counts as `p`'s while an effect lets them play cards
        // there as though they were in their own (CR 609.4, Shaman's Trance).
        ZoneKind::Graveyard => crate::as_though::in_graveyard_for(g, p, card),
        ZoneKind::Exile => o.zone == Zone::Exile,
        // "from that player's hand" (Sen Triplets): another player's hand.
        ZoneKind::Hand if perm.terms.any_owner => matches!(o.zone, Zone::Hand(_)),
        ZoneKind::Hand => o.zone == Zone::Hand(p),
        ZoneKind::Command => o.zone == Zone::Command,
        ZoneKind::Outside => o.zone == Zone::Outside(p),
        _ => false,
    }
}

/// The effects' permissions (not rules') that let `p` play `card` from where it is: as a
/// land (`land`) or as a spell with the characteristics `chars` it would have (CR 601.3e).
/// Ordered as a player would usually prefer them: permissions that can be used any number
/// of times before once-each-turn ones, then fewer terms first.
pub fn allowing(
    g: &Game,
    p: PlayerId,
    card: ObjectId,
    chars: &Characteristics,
    land: bool,
) -> Vec<CastPermission> {
    if own_only() || crate::zones::kept_outside(g, card) {
        return vec![];
    }
    let o = g.obj(card);
    // CR 406.3b, 601.3f: a face-down card in exile can be played only by a player who may look
    // at it, whatever permission they have (register
    // `face-down-exiled-card-played-only-by-who-may-look`).
    if o.zone == Zone::Exile && o.face_down && !crate::zones::may_look(g, p, card) {
        return vec![];
    }
    let mut out = Vec::new();
    // Grants from resolved effects name specific cards ("you may play that card").
    for (i, gr) in g.play_grants.iter().enumerate() {
        if gr.player != p || gr.object != card || (land && gr.terms.spells_only) {
            continue;
        }
        // "For as long as you control ~", "during any turn you attacked with ~", "during
        // your next turn", "you may cast red spells from among them" (see `PlayTerms`).
        let ctx = Ctx::new(gr.source, gr.player);
        if g.effect_expired(&gr.duration, gr.source, gr.duration_player())
            // "During your next turn": not before that turn begins (when the permission
            // becomes one that lasts until end of turn, see `turn.rs`).
            || (gr.terms.later_turn && matches!(gr.duration, Duration::UntilEndOfYourNextTurn))
            || gr
                .terms
                .condition
                .as_ref()
                .is_some_and(|c| !g.eval_cond(c, &ctx))
        {
            continue;
        }
        let qualities = match &gr.terms.what {
            Some(f) => {
                let f = if land {
                    f.clone()
                } else {
                    crate::casting::as_spell_filter(f)
                };
                if !matches_with_chars(g, card, chars, &f, &ctx) {
                    continue;
                }
                Some((f, gr.source, gr.player))
            }
            None => None,
        };
        out.push(CastPermission {
            way: gr.terms.way,
            link: 0,
            ability: 0,
            kind: PermissionKind::Grant(i),
            source: gr.source,
            free: gr.free,
            terms: gr.terms.clone(),
            once: None,
            qualities,
        });
        free_option(g, card, chars, land, &ctx, &mut out);
    }
    for (i, (src, ctl, perm, once, link, ability)) in g.statics.play_permissions.iter().enumerate()
    {
        if (land && !perm.lands) || (!land && !perm.spells) {
            continue;
        }
        let mut ctx = Ctx::new(Some(*src), *ctl);
        ctx.link = *link;
        if !g.player_rel_matches(perm.who, p, &ctx) || !in_permission_zone(g, p, card, perm) {
            continue;
        }
        // "Each player may play ... from among cards they exiled with ~": the cards are
        // judged for the player the permission is for (`PlayerRel::Iterated`).
        ctx.iter_player = Some(p);
        let once = once
            .as_ref()
            .map(|slot| crate::kw::once_each_turn_cast::used_by(slot, p));
        // A single-use permission already used ("You may cast a creature spell from your
        // graveyard this turn"), or one that applies only while a condition holds.
        if once.as_ref().is_some_and(|slot| {
            g.history
                .once_permissions_used
                .iter()
                .any(|(o, s)| o == src && s == slot)
        }) || perm
            .terms
            .condition
            .as_ref()
            .is_some_and(|c| !g.eval_cond(c, &ctx))
        {
            continue;
        }
        let f = if land {
            perm.what.clone()
        } else {
            crate::casting::as_spell_filter(&perm.what)
        };
        if !matches_for_some_x(g, card, chars, &f, &ctx, land) {
            continue;
        }
        let (free, terms) = static_terms(perm);
        out.push(CastPermission {
            way: 0,
            link: *link,
            ability: *ability,
            kind: PermissionKind::Static(i),
            source: Some(*src),
            free,
            terms,
            once: once.map(|slot| (*src, slot)),
            qualities: Some((spell_qualities(&f), Some(*src), *ctl)),
        });
        free_option(g, card, chars, land, &ctx, &mut out);
    }
    out.sort_by_key(|c| {
        (
            c.once.is_some(),
            c.terms.cost_increase,
            c.terms.lands_enter_tapped,
        )
    });
    out
}

/// "You may cast Equipment spells this way without paying their mana costs": the
/// permission just added to `out` also lets a spell with those qualities be cast without
/// paying its mana cost (CR 118.9), offered as the same permission used that way.
fn free_option(
    g: &Game,
    card: ObjectId,
    chars: &Characteristics,
    land: bool,
    ctx: &Ctx,
    out: &mut Vec<CastPermission>,
) {
    let Some(last) = out.last() else {
        return;
    };
    let Some(f) = last.terms.free_option.as_ref() else {
        return;
    };
    if land || last.free || last.terms.alt_cost.is_some() {
        return;
    }
    let f = crate::casting::as_spell_filter(f);
    if !matches_with_chars(g, card, chars, &f, ctx) {
        return;
    }
    let mut free = last.clone();
    free.free = true;
    // The spell must still have those qualities once proposed (CR 601.2e).
    free.qualities = Some(match free.qualities.take() {
        Some((q, src, ctl)) => (Filter::and(vec![q, f]), src, ctl),
        None => (f, ctx.source, ctx.controller),
    });
    out.push(free);
}

/// The qualities of a permission's filter a spell must still have once its proposal is
/// complete (CR 601.2e, 601.3e): not where the card was ("cards exiled with ~", "in your
/// graveyard"), which was judged as it began to be cast, before it moved to the stack.
fn spell_qualities(f: &Filter) -> Filter {
    match f {
        Filter::In(_) | Filter::InZone(_) => Filter::Any,
        // Who put the card into exile (`kw/exile_provenance.rs`): also judged as it began.
        Filter::Custom(n) if crate::kw::exile_provenance::is_provenance(n) => Filter::Any,
        Filter::And(v) => Filter::And(v.iter().map(spell_qualities).collect()),
        other => other.clone(),
    }
}

/// Whether an effect's permission (not a rule's) may let `p` play `card` from where it is,
/// whatever it's played as.
pub fn may_be_permitted(g: &Game, p: PlayerId, card: ObjectId) -> bool {
    if own_only() || crate::zones::kept_outside(g, card) {
        return false;
    }
    g.play_grants
        .iter()
        .any(|gr| gr.player == p && gr.object == card)
        || g.statics
            .play_permissions
            .iter()
            .any(|(src, ctl, perm, _, _, _)| {
                g.player_rel_matches(perm.who, p, &Ctx::new(Some(*src), *ctl))
                    && in_permission_zone(g, p, card, perm)
            })
}

/// The cards outside `p`'s hand that effects' permissions may let them play.
pub fn effect_permitted_cards(g: &Game, p: PlayerId) -> Vec<ObjectId> {
    let mut out = Vec::new();
    if own_only() {
        return out;
    }
    for (src, ctl, perm, _, link, _) in &g.statics.play_permissions {
        let mut ctx = Ctx::new(Some(*src), *ctl);
        ctx.link = *link;
        if !g.player_rel_matches(perm.who, p, &ctx) {
            continue;
        }
        let cards: Vec<ObjectId> = match perm.zone {
            ZoneKind::Library if perm.top_only && perm.terms.any_owner => g
                .player_ids()
                .into_iter()
                .filter_map(|q| g.library_top(q))
                .collect(),
            ZoneKind::Library => {
                if perm.top_only {
                    g.library_top(p).into_iter().collect()
                } else {
                    g.player(p).library.clone()
                }
            }
            ZoneKind::Graveyard if perm.terms.any_owner => g
                .players
                .iter()
                .flat_map(|q| q.graveyard.iter().copied())
                .collect(),
            ZoneKind::Graveyard if perm.top_only => {
                g.player(p).graveyard.last().copied().into_iter().collect()
            }
            ZoneKind::Graveyard => {
                let mut cards = g.player(p).graveyard.clone();
                cards.extend(crate::as_though::other_graveyard_cards(g, p));
                cards
            }
            ZoneKind::Exile => g.exile.clone(),
            ZoneKind::Hand if perm.terms.any_owner => g
                .players
                .iter()
                .filter(|q| q.id != p)
                .flat_map(|q| q.hand.iter().copied())
                .collect(),
            ZoneKind::Hand => g.player(p).hand.clone(),
            ZoneKind::Command => g.command.clone(),
            // The cards the player has outside the game (CR 400.11b).
            ZoneKind::Outside => g
                .player(p)
                .sideboard
                .iter()
                .copied()
                .filter(|c| !crate::zones::kept_outside(g, *c))
                .collect(),
            _ => vec![],
        };
        for c in cards {
            if !out.contains(&c) {
                out.push(c);
            }
        }
    }
    for gnt in &g.play_grants {
        if gnt.player == p
            && g.is_live(gnt.object)
            && !out.contains(&gnt.object)
            && !crate::zones::kept_outside(g, gnt.object)
        {
            out.push(gnt.object);
        }
    }
    out
}

/// Two ways of casting a card that are the same, whatever permission they'd use.
pub fn same_way(a: &CastOption, b: &CastOption) -> bool {
    a.method == b.method
        && a.face == b.face
        && a.tag == b.tag
        && a.prototyped == b.prototyped
        && a.flash == b.flash
        && a.any_time == b.any_time
        && a.alt_source == b.alt_source
        && format!("{:?}", a.alt_cost) == format!("{:?}", b.alt_cost)
        && format!("{:?}", a.extra_cost) == format!("{:?}", b.extra_cost)
}

/// The ways `p` may cast `card` from outside their hand: `own`, the ways its own
/// permissions allow, and the others among `all` (the ways any permission allows), once
/// for each permission that allows the spell it would become, with that permission's
/// terms. A way the card's own permission allows is offered with another permission too
/// (the player announces which one they're using, Muldrotha, the Gravetide's ruling;
/// register `permission-choice-always-asked`), unless it's already cast for an alternative
/// cost of its own (flashback's cost comes with flashback's permission) or, outside the
/// hand, with an additional cost of its own (retrace's comes with retrace's permission,
/// CR 702.81a): the total cost is one permission's, not both (CR 601.2f). In the hand an
/// own way's additional cost belongs to a timing permission ("flash if you pay {2} more"),
/// which combines with a grant; and in the player's own hand, where the rules let them
/// cast the card (CR 601.3), an effect's permission is offered with it only if it changes
/// how it's cast (flash, an alternative cost, mana flexibility): Omniscience's permission
/// to cast from the hand stands for the alternative cost it offers, a way of its own.
pub fn attach(
    g: &Game,
    p: PlayerId,
    card: ObjectId,
    own: Vec<CastOption>,
    all: Vec<CastOption>,
) -> Vec<CastOption> {
    let mut out = own.clone();
    for opt in all {
        let is_own = own.iter().any(|o| same_way(o, &opt));
        if is_own
            && (opt.alt_cost.is_some()
                || (opt.extra_cost.is_some() && g.obj(card).zone != Zone::Hand(p)))
        {
            continue;
        }
        let begun = crate::spell_preview::characteristics_as_begun(g, p, card, &opt);
        let spell = crate::spell_preview::characteristics_as_proposed(g, p, card, &opt);
        for perm in allowing(g, p, card, &begun, false) {
            // A cast the proposed spell would make illegal isn't offered (CR 601.2e, 601.6).
            if !could_allow(g, p, &perm, card, &spell) {
                continue;
            }
            // "as an Adventure": only that way (CR 716.3).
            if perm.terms.cast_face.is_some_and(|f| f != opt.face) {
                continue;
            }
            // "using their sneak abilities": only for that keyword's cost.
            if perm
                .terms
                .only_keyword
                .is_some_and(|k| opt.method != CastMethod::Keyword(k))
            {
                continue;
            }
            let changes_the_way = perm.terms.flash
                || perm.requires_cost()
                || perm.terms.cost_reduction > 0
                || perm.terms.cast_face.is_some()
                || perm.terms.spend_type_as_any_color.is_some()
                || perm.terms.snow_as_any_color
                || perm.terms.cost_increase_each.is_some()
                || perm.terms.spend_any_type
                || perm.terms.spend_as_any_color;
            if is_own && !changes_the_way && g.obj(card).zone == Zone::Hand(p) {
                continue;
            }
            if let Some(o) = with_permission(&spell, &opt, perm) {
                out.push(o);
            }
        }
    }
    out
}

/// `opt` cast with the permission `perm`, as the spell with characteristics `chars`: with
/// the alternative cost it requires (none if `opt` already has one, CR 118.9a) and flash
/// if it gives that.
fn with_permission(
    chars: &Characteristics,
    opt: &CastOption,
    perm: CastPermission,
) -> Option<CastOption> {
    let mut o = opt.clone();
    let face_way = matches!(o.method, CastMethod::Normal | CastMethod::Half(_));
    // X is 0 for costs relative to the spell (CR 107.3b).
    let mv = chars
        .mana_cost
        .as_ref()
        .map_or(0, |m| m.mana_value_with_x(0));
    if perm.free {
        if o.alt_cost.is_some() {
            return None;
        }
        if face_way {
            o.method = CastMethod::Free;
        }
        o.alt_cost = Some(Cost::free());
    } else if let Some(c) = &perm.terms.alt_cost {
        if o.alt_cost.is_some() {
            return None;
        }
        o.alt_cost = Some(spell_relative_cost(c, mv));
        if face_way {
            o.method = CastMethod::Alternative(crate::casting::PERMISSION_COST);
        }
    }
    // An additional cost that comes with the permission (CR 601.2f).
    if let Some(e) = &perm.terms.extra_cost {
        let e = spell_relative_cost(e, mv);
        o.extra_cost = Some(match o.extra_cost.take() {
            Some(mut c) => {
                crate::casting::add_cost(&mut c, &e);
                c
            }
            None => e,
        });
    }
    if perm.terms.flash {
        o.flash = true;
    }
    o.permission = Some(perm);
    Some(o)
}

/// `cost` with amounts relative to the spell ("life equal to its mana value") given for a
/// spell with mana value `mv`.
pub fn spell_relative_cost(cost: &Cost, mv: u32) -> Cost {
    let fix = |v: &Value| -> Value {
        match v {
            Value::ManaValueOf(s) if matches!(**s, Sel::This) => Value::c(mv as i32),
            other => other.clone(),
        }
    };
    Cost {
        mana: cost.mana.clone(),
        parts: cost
            .parts
            .iter()
            .map(|part| match part {
                CostPart::PayLife(v) => CostPart::PayLife(fix(v)),
                CostPart::PayEnergy(v) => CostPart::PayEnergy(fix(v)),
                // "{X}, where X is that spell's mana value" (Kentaro, the Smiling Cat).
                CostPart::DefinedX(v) => CostPart::DefinedX(fix(v)),
                // "by waterbending {X} rather than paying its mana cost, where X is its mana
                // value" (Hama, the Bloodbender).
                CostPart::Effect(e) => match &**e {
                    Effect::KeywordAction {
                        action,
                        who,
                        what,
                        n,
                    } => CostPart::Effect(Box::new(Effect::KeywordAction {
                        action: *action,
                        who: who.clone(),
                        what: what.clone(),
                        n: fix(n),
                    })),
                    _ => part.clone(),
                },
                other => other.clone(),
            })
            .collect(),
    }
}

/// The permission `p` uses to play `card` as a land, chosen among those that allow it
/// (CR 305.1): none if it's in their hand, or if they choose the permission of a rule or of
/// its own ability that lets them play it (mayhem; by default, register
/// `permission-choice-always-asked`).
pub fn choose_land_permission(g: &mut Game, p: PlayerId, card: ObjectId) -> Option<CastPermission> {
    if g.obj(card).zone == Zone::Hand(p) {
        return None;
    }
    let own = crate::kw::playable_lands(g, p).contains(&card);
    let chars = g.obj(card).chars.clone();
    let chars = if chars.is_land() {
        chars
    } else {
        g.face_characteristics(card, FaceState::Back)
    };
    let mut perms = allowing(g, p, card, &chars, true);
    if perms.is_empty() {
        return None;
    }
    if own {
        // Its own permission (by default) or an effect's (Muldrotha, the Gravetide's ruling:
        // "you must announce which permission you're using as you begin to play the card").
        let mut labels = vec!["its own permission".to_string()];
        labels.extend(perms.iter().map(|c| label(g, c)));
        let i = g.ask_option(
            p,
            Some(card),
            "Choose the permission you're using to play this land with",
            labels,
        );
        return (i > 0).then(|| perms.swap_remove(i - 1));
    }
    let refs: Vec<&CastPermission> = perms.iter().collect();
    let i = choose(g, p, card, &refs, 0, "play this land with");
    Some(perms.swap_remove(i))
}

/// The way among `ways` (the same way of casting `card`, with different permissions) that
/// `p` uses: the player announces which permission they're using (CR 601.2, 601.3). By
/// default, the card's own permission if it's among them and its costs could be paid,
/// otherwise the first one whose costs could be paid (register
/// `permission-choice-always-asked`).
pub fn choose_cast_permission(
    g: &mut Game,
    p: PlayerId,
    card: ObjectId,
    mut ways: Vec<CastOption>,
) -> CastOption {
    if ways.len() == 1 {
        return ways.swap_remove(0);
    }
    let castable: Vec<bool> = ways.iter().map(|o| g.can_begin_cast(p, card, o)).collect();
    let default = ways
        .iter()
        .zip(&castable)
        .position(|(o, c)| *c && o.permission.is_none())
        .or_else(|| castable.iter().position(|c| *c))
        .unwrap_or(0);
    let i = {
        let perms: Vec<&CastPermission> =
            ways.iter().filter_map(|o| o.permission.as_ref()).collect();
        if perms.len() == ways.len() {
            choose(g, p, card, &perms, default, "cast this card with")
        } else {
            // A way with the card's own permission among them.
            let labels: Vec<String> = ways
                .iter()
                .map(|o| match &o.permission {
                    Some(c) => label(g, c),
                    None => "its own permission".to_string(),
                })
                .collect();
            let n = labels.len();
            match g.ask(
                p,
                crate::decision::Decision::ChooseOption {
                    source: Some(card),
                    prompt: "Choose the permission you're using".to_string(),
                    options: labels,
                },
            ) {
                crate::decision::Answer::Index(i) if i < n => i,
                _ => default,
            }
        }
    };
    ways.swap_remove(i.min(ways.len() - 1))
}

/// Asks `p` which of the permissions `perms` they're using to `what`: by choosing the
/// object each comes from if those differ, otherwise by name. `default` if they don't say.
fn choose(
    g: &mut Game,
    p: PlayerId,
    card: ObjectId,
    perms: &[&CastPermission],
    default: usize,
    what: &str,
) -> usize {
    if perms.len() <= 1 {
        return 0;
    }
    let prompt = format!("Choose the permission you're using to {what}");
    let sources: Vec<ObjectId> = perms.iter().filter_map(|c| c.source).collect();
    let distinct = sources.len() == perms.len()
        && sources
            .iter()
            .enumerate()
            .all(|(i, s)| !sources[..i].contains(s));
    if distinct {
        // The default first: what an agent that doesn't choose gets.
        let mut order: Vec<usize> = (0..perms.len()).collect();
        order.swap(0, default.min(perms.len() - 1));
        let cands = order.iter().map(|i| Entity::Object(sources[*i])).collect();
        let chosen = g.ask_entities(p, Some(card), &prompt, cands, 1, 1);
        return chosen
            .first()
            .and_then(|e| e.object())
            .and_then(|o| sources.iter().position(|s| *s == o))
            .unwrap_or(default);
    }
    let labels: Vec<String> = perms.iter().map(|c| label(g, c)).collect();
    match g.ask(
        p,
        crate::decision::Decision::ChooseOption {
            source: Some(card),
            prompt,
            options: labels,
        },
    ) {
        crate::decision::Answer::Index(i) if i < perms.len() => i,
        _ => default,
    }
}

/// Whether `card` as the proposed spell `chars` has the qualities `f` a permission asks
/// for — for a spell with {X} in its mana cost, with some value of X: the player chooses X
/// as the spell is proposed (CR 601.2b) and its mana value includes that value on the
/// stack (CR 202.3e), so "cast spells with mana value 4 or greater" lets them begin to cast
/// it; the spell as proposed is checked again once X is chosen (see [`still_allows`]).
fn matches_for_some_x(
    g: &Game,
    card: ObjectId,
    chars: &Characteristics,
    f: &Filter,
    ctx: &Ctx,
    land: bool,
) -> bool {
    if matches_with_chars(g, card, chars, f, ctx) {
        return true;
    }
    let Some(cost) = chars.mana_cost.as_ref().filter(|m| m.has_x() && !land) else {
        return false;
    };
    (1..=MAX_X_CONSIDERED).any(|x| {
        let mut c = chars.clone();
        c.mana_cost = Some(cost.with_x(x));
        matches_with_chars(g, card, &c, f, ctx)
    })
}

/// The largest value of X [`matches_for_some_x`] tries.
const MAX_X_CONSIDERED: u32 = 30;

/// Whether the permission `perm` the card `card` is being cast with still allows the
/// spell it became as proposed, which has the characteristics `proposed`, with `x` as the
/// value chosen for the {X} in its mana cost (CR 202.3e): if it doesn't, the player is no
/// longer allowed to cast it (CR 601.2e, 601.6; Lurrus of the Dream-Den ruling, register
/// `permission-judges-defined-power-on-the-stack`). A permission for that card allows it
/// however it's proposed. `p` is the player casting it.
pub fn still_allows(
    g: &Game,
    p: PlayerId,
    perm: &CastPermission,
    card: ObjectId,
    proposed: &Characteristics,
    x: i64,
) -> bool {
    spell_has(perm, p, |f, ctx| {
        let mut chars = proposed.clone();
        if let Some(m) = chars.mana_cost.as_mut() {
            *m = m.with_x(x.max(0) as u32);
        }
        matches_with_chars(g, card, &chars, f, ctx)
    })
}

/// Whether the permission `perm` would still allow the spell `spell` that `p` would propose
/// `card` as ([`still_allows`]), for some value of X.
fn could_allow(
    g: &Game,
    p: PlayerId,
    perm: &CastPermission,
    card: ObjectId,
    spell: &Characteristics,
) -> bool {
    spell_has(perm, p, |f, ctx| {
        matches_for_some_x(g, card, spell, f, ctx, false)
    })
}

/// Whether `has` holds of the qualities `perm` asks of a spell `p` casts, if it asks for any,
/// in the context the permission was judged in (see [`allowing`]).
fn spell_has(perm: &CastPermission, p: PlayerId, has: impl Fn(&Filter, &Ctx) -> bool) -> bool {
    perm.qualities.as_ref().is_none_or(|(f, src, ctl)| {
        let mut ctx = Ctx::new(*src, *ctl);
        ctx.link = perm.link;
        ctx.iter_player = Some(p);
        has(f, &ctx)
    })
}

/// The mana a spell cast with the permission `perm` asks for: "you may spend mana as
/// though it were mana of any color to cast that spell" and "mana of any type can be spent
/// to cast it" apply to spells cast with that permission (CR 609.4b, 118.14).
pub fn spend_terms(g: &Game, p: PlayerId, perm: Option<&CastPermission>, cost: &mut Cost) {
    let Some(c) = perm else {
        return;
    };
    if c.terms.spend_any_type || c.terms.spend_as_any_color {
        crate::cost_rules::pay_with_any_mana(g, p, cost, c.terms.spend_any_type);
    }
}

/// Records that `perm` was used to play a card: a once-each-turn permission is used up;
/// so is one of the cards an effect's permissions with a limit let the player play ("you
/// may cast a spell from among those cards"): once that many are played, the other cards'
/// permissions end.
pub fn record_use(g: &mut Game, perm: Option<&CastPermission>) {
    if let Some((src, slot)) = perm.and_then(|c| c.once.clone()) {
        g.history.once_permissions_used.push((src, slot));
        g.dirty = true;
    }
    if let Some(CastPermission {
        kind: PermissionKind::Grant(_),
        terms,
        ..
    }) = perm
    {
        let group = terms.group;
        if group == 0 {
            return;
        }
        // How many more of those cards may still be played (the group's current count).
        let Some(now) = g
            .play_grants
            .iter()
            .find(|x| x.terms.group == group)
            .map(|x| x.terms.limit.unwrap_or(1))
        else {
            return;
        };
        let left = now.saturating_sub(1);
        if left == 0 {
            g.play_grants.retain(|x| x.terms.group != group);
        } else {
            for x in g.play_grants.iter_mut().filter(|x| x.terms.group == group) {
                x.terms.limit = Some(left);
            }
        }
    }
}

/// The spell `spell` was just put on the stack, cast with the permission `perm`: "If that
/// spell would be put into your graveyard, exile it instead" applies to it (a replacement
/// effect for that object only, CR 614.1a, 400.7).
pub fn spell_cast_with(g: &mut Game, perm: Option<&CastPermission>, spell: ObjectId) {
    let Some(c) = perm else {
        return;
    };
    g.objects[spell.0 as usize].played_with = Some(PermissionUse {
        source: c.source,
        way: c.way,
        link: c.link,
        ability: c.ability,
    });
    // "If you cast a creature spell this way, it gains haste until end of turn."
    if let Some(e) = &c.terms.on_cast {
        // (Its characteristics as a spell, CR 601.2a.)
        g.recompute();
        let mut ctx = Ctx::new(c.source, g.obj(spell).controller);
        ctx.set_var(vars::IT, vec![Entity::Object(spell)]);
        g.exec(e, &mut ctx);
        g.dirty = true;
    }
    // "If that spell would be put into a graveyard, put it on the bottom of its owner's
    // library instead."
    if let Some(d) = &c.terms.graveyard_instead {
        let mut ctx = Ctx::new(c.source, g.obj(spell).controller);
        ctx.set_var(vars::IT, vec![Entity::Object(spell)]);
        g.exec(
            &Effect::AddReplacement {
                def: ReplacementDef {
                    event: ReplacementEvent::ZoneChange {
                        filter: Filter::In(Box::new(Sel::Var(vars::IT))),
                        from: None,
                        to: Some(ZoneKind::Graveyard),
                    },
                    action: ReplacementAction::MoveInstead(d.clone()),
                    self_replacement: false,
                    optional: false,
                },
                duration: Duration::Permanent,
                uses: None,
            },
            &mut ctx,
        );
    }
    if c.terms.exile_instead {
        let mut ctx = Ctx::new(c.source, g.obj(spell).controller);
        ctx.set_var(vars::IT, vec![Entity::Object(spell)]);
        g.exec(
            &Effect::AddReplacement {
                def: ReplacementDef {
                    event: ReplacementEvent::ZoneChange {
                        filter: Filter::In(Box::new(Sel::Var(vars::IT))),
                        from: None,
                        to: Some(ZoneKind::Graveyard),
                    },
                    action: ReplacementAction::MoveInstead(Destination::zone(ZoneKind::Exile)),
                    self_replacement: false,
                    optional: false,
                },
                duration: Duration::Permanent,
                uses: None,
            },
            &mut ctx,
        );
    }
}

/// A permission to play cards from a player's zone the effect names ("you may cast a
/// creature spell from that player's graveyard this turn"): that player is the one the
/// effect means as it begins (CR 608.2h), not whoever "that player" might be later.
pub fn lock_permission_players(g: &Game, effect: &mut PlayerModification, ctx: &Ctx) {
    // "you may look at the top card of their library any time": that player's library.
    if let PlayerModification::LookAtTopCardOf(r) = effect {
        if let Some(p) = g.eval_player(r, ctx) {
            *r = PlayerRef::Player(p);
        }
        return;
    }
    let PlayerModification::PlayPermission(pp) = effect else {
        return;
    };
    fn walk(g: &Game, f: &mut Filter, ctx: &Ctx) {
        match f {
            Filter::OwnedByPlayer(r) => {
                if let Some(p) = g.eval_player(r, ctx) {
                    **r = PlayerRef::Player(p);
                }
            }
            Filter::And(v) | Filter::Or(v) => v.iter_mut().for_each(|x| walk(g, x, ctx)),
            Filter::Not(x) => walk(g, x, ctx),
            _ => {}
        }
    }
    walk(g, &mut pp.what, ctx);
}

/// The permissions `g.play_grants[before..]` were just given by the effect resolving with
/// `ctx`: they share one "way", which the effect's later instructions refer to
/// (`ctx.nums[THIS_WAY]`, kept by the delayed triggers it creates).
pub fn note_way(g: &mut Game, before: usize, ctx: &mut Ctx) {
    if before >= g.play_grants.len() {
        return;
    }
    let way = match ctx.nums.get(&THIS_WAY) {
        Some(w) if *w > 0 => *w as u32,
        _ => g.new_effect_id().max(1),
    };
    for gr in g.play_grants[before..].iter_mut() {
        gr.terms.way = way;
    }
    ctx.nums.insert(THIS_WAY, way as i64);
}

/// The land `land` was just played with the permission `perm` (CR 305.1, 400.7i).
pub fn land_played_with(g: &mut Game, perm: Option<&CastPermission>, land: ObjectId) {
    if let Some(c) = perm {
        g.objects[land.0 as usize].played_with = Some(PermissionUse {
            source: c.source,
            way: c.way,
            link: c.link,
            ability: c.ability,
        });
        // "If you do, it gains \"...\"" (CR 400.7i): the permanent, not a card a replacement
        // effect put into another zone instead.
        let entered = g.obj(land).zone == crate::object::Zone::Battlefield;
        if let Some(e) = c.terms.on_land.as_ref().filter(|_| entered) {
            let mut ctx = Ctx::new(c.source, g.obj(land).controller);
            ctx.set_var(vars::IT, vec![Entity::Object(land)]);
            g.exec(e, &mut ctx);
            g.dirty = true;
        }
    }
}

/// The permissions `g.play_grants[before..]` were just given with their terms: those
/// with a limit ("you may cast a spell from among those cards") share a group, used up
/// together (see [`record_use`]); one given "until you exile another card with ~" ends
/// the earlier such permissions the same ability of its source gave the same player.
pub fn given(g: &mut Game, before: usize) {
    if before >= g.play_grants.len() {
        return;
    }
    if g.play_grants[before..]
        .iter()
        .any(|gr| gr.terms.limit.is_some() && gr.terms.group == 0)
    {
        // Never 0 (no group).
        let id = g.new_effect_id() + 1;
        for gr in g.play_grants[before..].iter_mut() {
            if gr.terms.limit.is_some() && gr.terms.group == 0 {
                gr.terms.group = id;
            }
        }
    }
    // "You" is the player the permission is for (CR 109.5): another player exiling a card
    // with the same source doesn't end it (CR 611.2a). "Another card with ~" is one the same
    // ability exiles, an ability linked to itself (CR 607.1c): one of two instances of it
    // the source gained from different objects (Myr Welder with two Unstable Amulets) is
    // linked only to itself (CR 607.5), so the other's exiling a card doesn't end it.
    type Giver = (Option<ObjectId>, Option<u16>, PlayerId);
    let giver = |gr: &crate::casting::PlayGrant| -> Giver {
        (gr.source, gr.terms.given_by_link, gr.duration_player())
    };
    let newer: Vec<Giver> = g.play_grants[before..]
        .iter()
        .filter(|gr| gr.terms.until_another && gr.source.is_some())
        .map(giver)
        .collect();
    if !newer.is_empty() {
        let mut i = 0;
        g.play_grants.retain(|gr| {
            let keep = i >= before || !(gr.terms.until_another && newer.contains(&giver(gr)));
            i += 1;
            keep
        });
    }
}

/// How a permission is named to the player choosing among them.
pub fn label(g: &Game, perm: &CastPermission) -> String {
    let from = perm
        .source
        .and_then(|s| g.try_obj(s))
        .map(|o| o.chars.name.to_string());
    let mut s = match (perm.kind, from) {
        (PermissionKind::Grant(_), Some(n)) => format!("the permission {n} gave for this card"),
        (PermissionKind::Grant(_), None) => "an effect's permission for this card".to_string(),
        (PermissionKind::Static(_), Some(n)) => format!("{n}'s permission"),
        (PermissionKind::Static(_), None) => "an effect's permission".to_string(),
    };
    if let Some((_, slot)) = &perm.once {
        if let Some(slot) = crate::kw::once_each_turn_cast::slot_label(slot) {
            s.push_str(&format!(" (as your {slot})"));
        }
    }
    // "For each nonland card type, you may cast a spell of that type": which one it is.
    let only = match &perm.terms.what {
        _ if perm.terms.limit != Some(1) => &[],
        Some(Filter::And(v)) => v.as_slice(),
        Some(f) => std::slice::from_ref(f),
        None => &[],
    };
    let ty = only.iter().find_map(|f| match f {
        Filter::Type(t) => Some(t.word()),
        _ => None,
    });
    if let (PermissionKind::Grant(_), Some(t)) = (perm.kind, ty) {
        s.push_str(&format!(" (as your {t} spell)"));
    }
    s
}
