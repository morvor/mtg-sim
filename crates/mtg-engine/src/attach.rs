//! Attaching Auras, Equipment, and Fortifications (CR 301.5, 301.6, 303.4, 701.3).

use crate::ability::*;
use crate::eval::Ctx;
use crate::events::MoveCause;
use crate::game::Game;
use crate::keywords::KeywordKind;
use crate::object::*;
use crate::replacement::{MoveEv, ReplEvent};
use crate::types::*;

/// `Filter::Custom` name: an object the source could legally be attached to right now
/// (CR 301.5c, 303.4k, 701.3).
pub const SOURCE_CAN_ATTACH: &str = "source_can_attach";

/// `Filter::Custom` name: an object enchanted by an Aura the evaluating player controls
/// ("creatures you control that are enchanted by Auras you control", CR 303.4b).
pub const ENCHANTED_BY_YOUR_AURA: &str = "enchanted_by_your_aura";

/// Custom filters about attaching. Returns `None` if `name` isn't one.
pub fn custom_filter(g: &Game, name: &str, id: ObjectId, ctx: &Ctx) -> Option<bool> {
    match name {
        SOURCE_CAN_ATTACH => Some(
            ctx.source
                .is_some_and(|s| can_attach(g, s, Entity::Object(id))),
        ),
        ENCHANTED_BY_YOUR_AURA => Some(g.attachments_of(Entity::Object(id)).iter().any(|a| {
            let a = g.obj(*a);
            a.controller == ctx.controller && a.chars.has_subtype("Aura")
        })),
        _ => None,
    }
}

/// Whether `t` has protection that keeps the Aura from enchanting it (CR 702.16c),
/// ignoring protection from effects that say they don't remove it (CR 702.16n, 702.16p).
fn aura_protection_applies(g: &Game, t: ObjectId, aura: ObjectId) -> bool {
    crate::kw::protection::prevents_attachment(g, t, aura)
}

/// What one enchant ability allows enchanting players, if it's "Enchant player" or
/// "Enchant opponent" (CR 702.5d).
fn enchant_kw_player(k: &crate::keywords::Keyword) -> Option<PlayerFilter> {
    match k.text.as_deref().map(|t| t.to_lowercase()) {
        Some(t) if t.ends_with("player") => Some(PlayerFilter::Any),
        Some(t) if t.ends_with("opponent") => Some(PlayerFilter::Opponent),
        _ => None,
    }
}

/// The "enchant" restriction of an Aura as a filter over objects (None = it can't enchant
/// objects: it has no enchant ability, or one of them enchants players, handled via
/// `enchant_player`). With several enchant abilities, the Aura can enchant only objects
/// that match all of them (CR 702.5c).
pub fn enchant_filter(chars: &Characteristics) -> Option<Filter> {
    let mut fs = Vec::new();
    for k in chars.keywords_of(KeywordKind::Enchant) {
        if enchant_kw_player(k).is_some() {
            return None; // CR 702.5d: can't enchant permanents.
        }
        fs.push(k.filter.clone()?);
    }
    if fs.is_empty() {
        return None;
    }
    Some(Filter::and(fs))
}

/// Whether the enchant abilities of the Aura `obj` allow it to enchant the object `to` (CR
/// 303.4c): all of them (CR 702.5c), each with the objects linked to it ("enchant creature put
/// onto the battlefield with this Aura", which a copy of Animate Dead gains linked to the copy's
/// own abilities, CR 607.5).
pub fn enchants_object(g: &Game, obj: ObjectId, to: ObjectId) -> bool {
    let o = g.obj(obj);
    let mut ctx = Ctx::new(Some(obj), o.controller);
    let mut any = false;
    for a in &o.chars.abilities {
        let Some(k) = a.keyword().filter(|k| k.kind == KeywordKind::Enchant) else {
            continue;
        };
        any = true;
        // The keyword is consulted: it's exercised (see `structure`).
        crate::structure::record(a, &o.chars.name, "keyword");
        ctx.link = a.link;
        let allowed = enchant_kw_player(k).is_none()
            && k.filter.as_ref().is_some_and(|f| g.matches(to, f, &ctx));
        if !allowed {
            return false;
        }
    }
    any
}

/// Whether the Aura's enchant abilities allow enchanting players ("Enchant player",
/// "Enchant opponent"). Every instance must allow it (CR 702.5c, 702.5d).
pub fn enchant_player(chars: &Characteristics) -> Option<PlayerFilter> {
    let mut out: Option<PlayerFilter> = None;
    for k in chars.keywords_of(KeywordKind::Enchant) {
        let pf = enchant_kw_player(k)?;
        out = Some(match (out, pf) {
            (Some(PlayerFilter::Opponent), _) | (_, PlayerFilter::Opponent) => {
                PlayerFilter::Opponent
            }
            _ => PlayerFilter::Any,
        });
    }
    out
}

/// The target an Aura spell requires (CR 303.4a, 702.5a).
pub fn aura_target_spec(chars: &Characteristics) -> Option<TargetSpec> {
    if let Some(pf) = enchant_player(chars) {
        return Some(TargetSpec::player(pf, "player to enchant"));
    }
    let f = enchant_filter(chars)?;
    let f = match f.zone() {
        Some(_) => f,
        None => Filter::and(vec![f, Filter::InZone(ZoneKind::Battlefield)]),
    };
    Some(TargetSpec::object(f, "object to enchant"))
}

/// The target of an Aura spell with the characteristics `chars` as it's cast (CR 601.2c):
/// [`aura_target_spec`] without what its text forbids then ("You can't choose an untapped
/// creature as this spell's target as you cast it.").
pub(crate) fn aura_target_as_cast(chars: &Characteristics) -> Option<TargetSpec> {
    let mut spec = aura_target_spec(chars)?;
    let forbidden = crate::oracle::patterns::targets_grammar_2::cast_target_forbidden(chars);
    if let (Some(no), TargetKind::Object(f)) = (forbidden, &mut spec.what) {
        *f = Filter::and(vec![f.clone(), Filter::not(no)]);
    }
    Some(spec)
}

/// Whether `obj` could legally be attached to `to` right now (CR 301.5c, 303.4d, 701.3).
/// An Aura, Equipment or Fortification that was attached to nothing as it last existed on
/// the battlefield (or is attached to nothing now), although it still records what it was
/// attached to: that object left the battlefield before it did (CR 608.2h, 704.5m). Effects
/// of its abilities that have that object do something still find it (CR 113.7a), but a
/// condition about "enchanted [permanent]" is false.
pub fn attached_to_nothing(g: &Game, obj: ObjectId) -> bool {
    let o = g.obj(obj);
    let Some(to) = o.attached_to else {
        // It became unattached as what it was attached to left (CR 701.3d), then left the
        // battlefield itself (an Aura put into the graveyard, 704.5m): attached to nothing as
        // it last existed. (`Sel::AttachedTo` still finds that object for its effects.)
        return !g.is_live(obj) && o.last_attached_to.is_some();
    };
    if g.is_live(obj) {
        o.zone == Zone::Battlefield
            && match to {
                Entity::Object(x) => !(g.is_live(x) && can_be_attached_where_it_is(g, obj, x)),
                Entity::Player(_) => false,
            }
    } else {
        o.left_battlefield.as_ref().is_some_and(|l| !l.attached)
    }
}

/// The zone other than the battlefield whose cards the Aura's enchant ability lets it
/// enchant ("Enchant creature card in a graveyard", "Enchant instant card in a graveyard":
/// CR 303.4a, 702.5a), if any.
pub fn enchant_zone_outside_battlefield(chars: &Characteristics) -> Option<ZoneKind> {
    if !chars.has_subtype("Aura") {
        return None;
    }
    enchant_filter(chars)?
        .zone()
        .filter(|z| *z != ZoneKind::Battlefield)
}

/// Whether `x` is somewhere `obj` can be attached to it: on the battlefield, or in the zone
/// an Aura's enchant ability names (the Aura is then on the battlefield attached to a card
/// in another zone, Spellweaver Volute's rulings).
pub fn can_be_attached_where_it_is(g: &Game, obj: ObjectId, x: ObjectId) -> bool {
    let z = g.obj(x).zone;
    z == Zone::Battlefield
        || enchant_zone_outside_battlefield(&g.obj(obj).chars).is_some_and(|k| z.kind() == Some(k))
}

/// The recipient of "attach them to a creature" when it's chosen as the instruction is
/// performed: one that every object being attached can legally be attached to. If there's
/// no such object, none is chosen and nothing becomes attached (CR 701.3b; Fumble's
/// ruling: "they all remain on the battlefield unattached").
pub fn recipient_for_all(g: &Game, to: &Sel, objs: &[ObjectId], ctx: &Ctx) -> Sel {
    match to {
        Sel::Choose {
            chooser,
            filter,
            count,
            up_to,
            store,
        } if !objs.is_empty() => {
            let ok: Vec<ObjectId> = g
                .objects_matching(filter, ctx)
                .into_iter()
                .filter(|c| objs.iter().all(|o| can_attach(g, *o, Entity::Object(*c))))
                .collect();
            Sel::Choose {
                chooser: chooser.clone(),
                filter: Filter::and(vec![filter.clone(), Filter::Objects(ok)]),
                count: count.clone(),
                up_to: *up_to,
                store: *store,
            }
        }
        other => other.clone(),
    }
}

/// What each of `objs` becomes attached to by an effect that names `named`. A single object or
/// player is used as named: if it's an illegal one, the objects stay where they are (CR 701.3b).
/// If the effect would attach an object to more than one ("create a token, then attach this
/// Equipment to it" with the token created twice, as with Doubling Season), that object's
/// controller, whoever controls the effect, chooses which one it becomes attached to
/// (CR 301.5c, 301.6, 303.4d), among those it can be attached to. So several objects can each
/// become attached to another one; players choose in APNAP order (CR 101.4).
pub fn choose_recipients(
    g: &mut Game,
    named: Vec<Entity>,
    objs: &[ObjectId],
    ctx: &Ctx,
) -> Vec<(ObjectId, Entity)> {
    let first = match named.as_slice() {
        [] => return Vec::new(),
        [only] => return objs.iter().map(|o| (*o, *only)).collect(),
        [first, ..] => *first,
    };
    let mut pairs = Vec::new();
    for p in g.apnap() {
        let theirs = |o: &ObjectId| g.is_live(*o) && g.obj(*o).controller == p;
        for o in objs.iter().copied().filter(theirs).collect::<Vec<_>>() {
            let legal: Vec<Entity> = named
                .iter()
                .copied()
                .filter(|c| can_attach(g, o, *c))
                .collect();
            let prompt = match objs {
                [_] => "Choose what to attach it to".to_string(),
                _ => format!("Choose what to attach {} to", g.describe(o)),
            };
            let chosen = one_recipient(g, p, ctx.source, &prompt, legal);
            pairs.push((o, chosen.unwrap_or(first)));
        }
    }
    pairs
}

/// The one of `legal`, what an effect would attach an object to, that it's attached to: it can't
/// be attached to more than one, and `p`, who controls it, chooses (CR 301.5c, 303.4d).
fn one_recipient(
    g: &mut Game,
    p: PlayerId,
    source: Option<ObjectId>,
    prompt: &str,
    legal: Vec<Entity>,
) -> Option<Entity> {
    let chosen = g.ask_entities(p, source, prompt, legal.clone(), 1, 1);
    let mut chosen = chosen.into_iter().filter(|c| legal.contains(c));
    chosen.next().or(legal.first().copied())
}

/// Those of `pairs` whose objects are still where they were: an object that has left the
/// battlefield isn't attached, and nothing is attached to one (CR 400.7, 701.3b).
pub fn present_pairs(g: &Game, pairs: &[(ObjectId, Entity)]) -> Vec<(ObjectId, Entity)> {
    let here = |(o, to): &&(ObjectId, Entity)| g.is_live(*o) && g.present_entity(*to).is_some();
    pairs.iter().filter(here).copied().collect()
}

/// Whether `obj` (an Aura card) could enchant `to` as `to` most recently existed, for an
/// object that has left the battlefield ("search your library for an Aura card that could
/// enchant it" after it left: Auratouched Mage's ruling): its enchant ability and the
/// object's last known protection (CR 303.4, 702.16c).
pub fn could_have_enchanted(g: &Game, obj: ObjectId, to: ObjectId) -> bool {
    let o = g.obj(obj);
    if !o.chars.has_subtype("Aura") || o.is_creature() || obj == to {
        return false;
    }
    enchants_object(g, obj, to) && !aura_protection_applies(g, to, obj)
}

/// Whether `obj` could be attached to `to` now (CR 701.3a): legal as each of its attachment
/// subtypes.
pub fn can_attach(g: &Game, obj: ObjectId, to: Entity) -> bool {
    can_attach_as(g, obj, to, false)
}

/// [`can_attach`], optionally treating `to` as though it were a creature ("equip
/// planeswalker", CR 702.6e).
pub fn can_attach_as(g: &Game, obj: ObjectId, to: Entity, as_creature: bool) -> bool {
    can_attach_by(g, obj, to, as_creature, false)
}

/// Whether the Aura `obj` could legally enchant `to` (a new attachment): [`can_attach`] by
/// the Aura rules alone, whatever other attachment subtypes it has. An Aura entering the
/// battlefield enchants "a legal object or player according to the Aura's enchant ability
/// and any other applicable effects" (CR 303.4f), or stays where it is if it "can't legally
/// enchant" the one it would enter attached to (CR 303.4i, which 301.5e names for an
/// Equipment that's also an Aura); an Aura Equipment that can't equip it then becomes
/// unattached (CR 704.5n; register `aura-equipment-legal-as-each-subtype`). For an object
/// that isn't an Aura, the same as [`can_attach`].
pub fn can_enchant(g: &Game, obj: ObjectId, to: Entity) -> bool {
    can_attach_by(g, obj, to, false, true)
}

fn can_attach_by(g: &Game, obj: ObjectId, to: Entity, as_creature: bool, aura_only: bool) -> bool {
    if Entity::Object(obj) == to {
        return false; // an object can't be attached to itself
    }
    // "can't be enchanted. This effect doesn't remove Auras already attached": only
    // new attachments (Guardian Beast).
    if let Entity::Object(t) = to {
        if g.obj(obj).chars.has_subtype("Aura")
            && g.obj(obj).attached_to != Some(Entity::Object(t))
            && crate::prohibitions::cant_be_enchanted(g, t, true)
        {
            return false;
        }
    }
    legal_attachment_by(g, obj, to, as_creature, aura_only)
}

/// CR 701.3d: "If an Aura, Equipment, or Fortification that was attached to an object or
/// player ceases to be attached to it, that counts as “becoming unattached [from that object
/// or player]”; this includes if that Aura, Equipment, or Fortification leaves the
/// battlefield, the object leaves the zone it was in, or that player leaves the game." A
/// permanent attached to an object that has left its zone (a new object now, CR 400.7, or
/// out of the game with its owner) or to a player who has left the game has become
/// unattached as part of that event — not by a state-based action of a later check (CR
/// 301.5c's "nonexistent permanent" then never arises): its "becomes unattached" abilities
/// trigger with it (603.2e, 603.10c), a bestowed Aura ceases to be bestowed (702.103f), an
/// Equipment with reconfigure is a creature again (702.151b), and an Aura is then put into
/// its owner's graveyard by the next check for being attached to nothing (704.5m). The
/// engine performs it as soon as anything looks: in a check of state-based actions, after
/// its zone changes and after players leave (800.4a); after each instruction of a resolving
/// spell or ability (`resolve.rs`), as any other action is complete ([`Game::momentary_state`])
/// and as the settle loop starts, each time before state triggers are looked for; and as any
/// check begins, before its state-based actions are
/// found. A phased-out permanent keeps its attachment until it phases in, then unattached
/// without having become so (CR 702.26i-j, `kw::phasing::phase_in`).
/// Returns whether anything became unattached.
pub fn detach_orphans(g: &mut Game) -> bool {
    let orphans: Vec<ObjectId> = g
        .battlefield
        .iter()
        .copied()
        .filter(|id| !g.obj(*id).phased_out)
        .filter(|id| is_orphan(g, *id))
        .collect();
    for id in &orphans {
        g.unattach(*id);
    }
    !orphans.is_empty()
}

/// Whether `id` is recorded as attached to an object that has left the zone it was in, or
/// to a player who has left the game (CR 701.3d, 702.26i).
pub(crate) fn is_orphan(g: &Game, id: ObjectId) -> bool {
    match g.obj(id).attached_to {
        Some(Entity::Object(h)) => !g.is_live(h),
        Some(Entity::Player(p)) => !g.player(p).in_game(),
        None => false,
    }
}

/// Records that those of `ids` that are attached became so at the same moment
/// ([`GameObject::attached_since`]): permanents that entered together, or that one effect
/// attached. "Already attached to it" (CR 702.16p) counts them whichever is the older.
pub(crate) fn attached_simultaneously(g: &mut Game, ids: &[ObjectId]) {
    let attached: Vec<ObjectId> = ids
        .iter()
        .copied()
        .filter(|id| g.obj(*id).zone == Zone::Battlefield && g.obj(*id).attached_to.is_some())
        .collect();
    let Some(first) = attached.iter().map(|id| g.obj(*id).attached_since).min() else {
        return;
    };
    for id in attached {
        g.objects[id.0 as usize].attached_since = first;
    }
}

/// Whether `obj` attached to `to` is legal (used by SBAs 704.5m/n): legal as each of its
/// attachment subtypes.
pub fn legal_attachment(g: &Game, obj: ObjectId, to: Entity) -> bool {
    legal_attachment_by(g, obj, to, false, false)
}

/// Whether `obj`, an Aura, attached to `to` is legal as an Aura, "as defined by its enchant
/// ability and other applicable effects" (CR 303.4c, 704.5m), whatever other attachment
/// subtypes it has: an Aura that's also an Equipment or Fortification legal as an Aura but
/// not as the other becomes unattached instead (CR 704.5n), then is put into its owner's
/// graveyard (register `aura-equipment-legal-as-each-subtype`).
pub fn legal_aura_attachment(g: &Game, obj: ObjectId, to: Entity) -> bool {
    legal_attachment_by(g, obj, to, false, true)
}

/// CR 701.3a: "An Aura, Equipment, or Fortification can't be attached to an object or player
/// it couldn't enchant, equip, or fortify, respectively": a permanent with several of those
/// subtypes (an Aura under Bludgeon Brawl, a Fortification under Dan Lewis) must be legal
/// as each. `aura_only` checks an Aura only as an Aura.
fn legal_attachment_by(
    g: &Game,
    obj: ObjectId,
    to: Entity,
    as_creature: bool,
    aura_only: bool,
) -> bool {
    let o = g.obj(obj);
    let chars = &o.chars;
    if Entity::Object(obj) == to {
        return false;
    }
    // CR 310.10: a battle can't be attached to players or permanents, even if it's also an
    // Aura, Equipment, or Fortification.
    if chars.is(CardType::Battle) {
        return false;
    }
    // CR 801.8, 801.9: not to an object or player outside its controller's range of
    // influence.
    if !crate::multiplayer::range::attachment_in_range(g, obj, to) {
        return false;
    }
    let is_aura = chars.has_subtype("Aura");
    let others = !(aura_only && is_aura);
    let is_equipment = others && chars.has_subtype("Equipment");
    let is_fortification = others && chars.has_subtype("Fortification");
    match to {
        Entity::Player(p) => {
            if !g.player(p).in_game() {
                return false;
            }
            // CR 301.5, 301.6, 704.5n: Equipment and Fortifications attach only to
            // permanents.
            if is_aura && !o.is_creature() && !is_equipment && !is_fortification {
                let ok = enchant_player(chars).is_some_and(|pf| {
                    g.player_filter_matches(&pf, p, &Ctx::new(Some(obj), o.controller))
                });
                // Player protection from the Aura (CR 702.16c) handled through player mods.
                ok && !g.player(p).mods.iter().any(|m| matches!(m, PlayerModification::ProtectionFrom(f) if g.matches(obj, f, &Ctx::new(None, p))))
            } else {
                false
            }
        }
        Entity::Object(t) => {
            // A permanent, or a card in the zone the Aura's enchant ability names.
            if !g.is_live(t) || !can_be_attached_where_it_is(g, obj, t) {
                return false;
            }
            let target = g.obj(t);
            let on_battlefield = target.zone == Zone::Battlefield;
            if target.phased_out && !o.phased_out {
                return false;
            }
            if !(is_aura || is_equipment || is_fortification) {
                return false;
            }
            if is_aura {
                // CR 303.4d: an Aura that's also a creature can't enchant anything.
                if o.is_creature() {
                    return false;
                }
                if !enchants_object(g, obj, t) {
                    return false;
                }
                // "can't be enchanted by other Auras", "can't be enchanted" (CR 303.4c).
                if crate::prohibitions::aura_prohibited(g, obj, t)
                    || crate::prohibitions::cant_be_enchanted(g, t, false)
                {
                    return false;
                }
                // CR 702.16c: can't be enchanted by Auras with the protected quality —
                // protection functions only on the battlefield (Animate Dead's rulings).
                if on_battlefield && aura_protection_applies(g, t, obj) {
                    return false;
                }
            }
            if (is_equipment || is_fortification) && !on_battlefield {
                return false;
            }
            // CR 301.5c: Equipment can be attached only to creatures, and an Equipment
            // that's also a creature can't equip one unless it has reconfigure; 702.16d
            // protection.
            if is_equipment
                && !((target.is_creature() || as_creature)
                    && (!o.is_creature() || o.has_keyword(KeywordKind::Reconfigure))
                    && !crate::kw::protection::prevents_attachment(g, t, obj)
                    && crate::keyword_impls::equip_restriction_ok(g, obj, t)
                    && !crate::prohibitions::object_cant(g, t, ObjectAction::Equipped))
            {
                return false;
            }
            // CR 301.6: Fortifications attach to lands; one that's also a creature can't
            // fortify a land.
            !is_fortification
                || (target.chars.is_land()
                    && !o.is_creature()
                    && !crate::kw::protection::prevents_attachment(g, t, obj))
        }
    }
}

/// What kind of attachment a permanent entering the battlefield can have.
#[derive(Clone, Copy, PartialEq, Eq)]
enum EntryKind {
    Aura,
    /// Equipment or Fortification.
    Equipment,
    Other,
}

/// Whether the object could be an Aura as it enters (a cheap check before computing it as
/// it would exist on the battlefield): any face of its card, what it's entering as a copy
/// of, or its current characteristics.
fn might_enter_as_aura(g: &Game, mv: &MoveEv) -> bool {
    let o = g.obj(mv.obj);
    o.chars.has_subtype("Aura")
        || o.card
            .as_ref()
            .is_some_and(|c| c.faces.iter().any(|f| f.chars.has_subtype("Aura")))
        || mv
            .etb
            .copy_of
            .is_some_and(|s| g.obj(s).copiable.has_subtype("Aura"))
        // "It's an Aura enchantment with enchant creature you control ..." (Bronzehide
        // Lion): what an effect says it is as it enters.
        || mv.etb.with_mods.as_ref().is_some_and(|said| {
            said.mods.iter().any(|m| match m {
                Modification::SetTypes { subtypes, .. }
                | Modification::AddSubtypes(subtypes)
                | Modification::SetSubtypes(subtypes) => {
                    subtypes.iter().any(|s| s == "Aura")
                }
                _ => false,
            })
        })
}

/// What the Aura `id` (as it would exist on the battlefield) could enter attached to:
/// permanents, the cards in the zone its enchant ability names, and players it can
/// legally enchant (CR 303.4f), judged as an Aura alone ([`can_enchant`]).
fn aura_entry_hosts(g: &Game, id: ObjectId) -> Vec<Entity> {
    let elsewhere: Vec<ObjectId> = match enchant_zone_outside_battlefield(&g.obj(id).chars) {
        Some(z) => g.objects_in_zone_kind(z),
        None => vec![],
    };
    g.permanent_ids()
        .into_iter()
        .chain(elsewhere)
        .map(Entity::Object)
        .chain(g.players_in_game().into_iter().map(Entity::Player))
        .filter(|e| can_enchant(g, id, *e))
        .collect()
}

/// Whether the card `id` could be put onto the battlefield as `to` says ([`can_go`]), as far as
/// that's settled. A card an effect says can't enter the battlefield (a land with Worms of the
/// Earth, CR 101.2, 614.17d) can't, nor can an Aura with nothing it could legally enchant (CR
/// 303.4g) or that can't enchant what it would be attached to (CR 303.4i). A player can't choose an
/// impossible option (CR 608.2d), so an effect offering a choice of cards to put onto the
/// battlefield doesn't offer it ("you can't choose to put it onto the battlefield at all").
///
/// [`can_go`]: crate::one_move::can_go
pub(crate) fn could_be_put(g: &mut Game, id: ObjectId, to: &Destination, ctx: &Ctx) -> bool {
    let controller = match &to.controller {
        Some(PlayerRef::OwnerOf(_)) => Some(g.obj(id).owner),
        Some(p) => g.eval_player(p, ctx),
        None => None,
    };
    let controller = controller.unwrap_or(ctx.controller);
    let mut mv = MoveEv {
        obj: id,
        to: Zone::Battlefield,
        pos: LibraryPosition::Top,
        cause: MoveCause::Effect,
        by: Some(controller),
        etb: Default::default(),
        source: None,
    };
    mv.etb.controller = Some(controller);
    mv.etb.transformed = to.transformed;
    mv.etb.face = to.flipped.then_some(crate::object::FaceState::Flipped);
    mv.etb.face_down = to.face_down.then_some(KeywordKind::Morph);
    mv.etb.with_mods = (!to.with_mods.is_empty()).then(|| crate::replacement::EntersAs {
        source: ctx.source,
        controller: ctx.controller,
        mods: to.with_mods.clone(),
        only_if: to.with_mods_if.clone(),
    });
    let hosts = match (&to.attached_to, crate::draw_rules::entry_hosts(g, to, ctx)) {
        (None, _) => return crate::one_move::can_go(g, &mv),
        (Some(_), None) => return true,
        (Some(_), Some(hosts)) => hosts,
    };
    // (Attached to nothing, an Equipment enters all the same, and an Aura doesn't.)
    mv.etb.attach_specified = true;
    hosts.into_iter().map(Some).chain([None]).any(|host| {
        mv.etb.attach_to = host;
        crate::one_move::can_go(g, &mv)
    })
}

/// Whether what would enter with `mv` is an Aura that has nothing it could legally enchant,
/// or that would enter attached to something it can't: it stays where it is (CR 303.4g,
/// 303.4i). (What replacement effects make of it as it enters isn't considered.)
pub(crate) fn aura_cant_enter(g: &mut Game, mv: &MoveEv) -> bool {
    let specified = mv.etb.attach_specified || mv.etb.attach_to.is_some();
    if !might_enter_as_aura(g, mv) {
        return false;
    }
    let id = mv.obj;
    let mut hosts = mv.etb.attach_options.clone();
    if hosts.is_empty() {
        hosts.extend(mv.etb.attach_to);
    }
    g.with_hypothetical_entry(mv, |g| {
        let o = g.obj(id);
        o.chars.has_subtype("Aura")
            && o.is(CardType::Enchantment)
            && !o.is(CardType::Battle)
            && if specified {
                !hosts.iter().any(|t| can_enchant(g, id, *t))
            } else {
                aura_entry_hosts(g, id).is_empty()
            }
    })
}

/// Keeps among `cards`, offered for a choice of what to put where `to` says, only those
/// that can be put there ([`could_be_put`]): not one an effect says can't enter (a land
/// with Worms of the Earth), nor an Aura with nothing it could legally enchant when nothing
/// says what it's attached to (CR 303.4g, 608.2d; Genesis Ultimatum's ruling: "If the Aura
/// can't legally be attached to anything, you can't choose to put it onto the battlefield";
/// register `unenterable-aura-not-chosen`), nor one that can't enchant what it would be
/// attached to (Evershrike's ruling: "You can't put an Aura onto the battlefield this way
/// unless that Aura can legally be attached to Evershrike"). One put onto the battlefield
/// face down isn't an Aura as it enters (CR 708.2, 708.3; Tezzeret, Cruel Machinist).
pub(crate) fn retain_enterable(
    g: &mut Game,
    cards: &mut Vec<ObjectId>,
    to: &Destination,
    ctx: &Ctx,
) {
    if to.zone == ZoneKind::Battlefield {
        cards.retain(|c| could_be_put(g, *c, to, ctx));
    }
}

/// A choice of cards to put onto the battlefield ("each player may put a permanent card
/// from their hand onto the battlefield", "return any number of permanent cards ... to the
/// battlefield", "for each permanent type, return up to one card of that type"), offering
/// only those that can enter ([`retain_enterable`]), however many are chosen. Other
/// selections are returned as they are.
pub fn only_enterable(g: &mut Game, what: &Sel, to: &Destination, ctx: &Ctx) -> Sel {
    if to.zone != ZoneKind::Battlefield {
        return what.clone();
    }
    match what {
        Sel::Choose {
            chooser,
            filter,
            count,
            up_to,
            store,
        } => {
            let mut ok = g.objects_matching(filter, ctx);
            retain_enterable(g, &mut ok, to, ctx);
            Sel::Choose {
                chooser: chooser.clone(),
                filter: Filter::and(vec![filter.clone(), Filter::Objects(ok)]),
                count: count.clone(),
                up_to: *up_to,
                store: *store,
            }
        }
        Sel::Union(parts) => Sel::Union(
            parts
                .iter()
                .map(|s| only_enterable(g, s, to, ctx))
                .collect(),
        ),
        _ => what.clone(),
    }
}

/// Decides what a permanent entering the battlefield is attached to, adjusting the move
/// (CR 301.5e, 303.4f–i, 310.10). Returns false if it can't enter: an Aura with no legal
/// object or player to enchant, or one put onto the battlefield attached to something it
/// can't legally enchant or that's undefined, stays in its current zone (CR 303.4g,
/// 303.4i). An Aura spell resolving is attached to its target (CR 303.4a, 608.3).
pub(crate) fn entry_attachment(g: &mut Game, mv: &mut MoveEv) -> bool {
    let specified = mv.etb.attach_specified || mv.etb.attach_to.is_some();
    if !specified && !might_enter_as_aura(g, mv) {
        return true;
    }
    let o = g.obj(mv.obj);
    let aura_spell = o.zone == Zone::Stack
        && mv.cause == MoveCause::Resolve
        && o.chars.has_subtype("Aura")
        && !o.face_down;
    if aura_spell {
        // An Aura spell whose target "can't be enchanted" (CR 303.4), or can't be by the Aura
        // it would be on the battlefield (one that's colorless there because of Thran Lens, a
        // creature with protection from colorless, CR 702.16c), can't be attached to it. Its
        // target is still legal (CR 702.5a), so it resolves and is put into its owner's
        // graveyard instead (CR 303.4i, 608.3e; register
        // `aura-judged-as-it-would-be-on-the-battlefield`).
        let Some(t) = mv.etb.attach_to else {
            return true;
        };
        if matches!(t, Entity::Object(o) if crate::prohibitions::cant_be_enchanted(g, o, true)) {
            return false;
        }
        let id = mv.obj;
        return g.with_hypothetical_entry(mv, |g| {
            // (What replacement effects make of it, a copy of something else, isn't judged.)
            !g.obj(id).chars.has_subtype("Aura") || can_enchant(g, id, t)
        });
    }
    let id = mv.obj;
    let options = std::mem::take(&mut mv.etb.attach_options);
    if !options.is_empty() {
        mv.etb.attach_to = entry_recipient(g, mv, options);
    }
    let target = mv.etb.attach_to;
    let (kind, legal, candidates) = g.with_hypothetical_entry(mv, |g| {
        let o = g.obj(id);
        let kind = if o.is(CardType::Battle) {
            EntryKind::Other
        } else if o.chars.has_subtype("Aura") && o.is(CardType::Enchantment) {
            EntryKind::Aura
        } else if o.chars.has_subtype("Equipment") || o.chars.has_subtype("Fortification") {
            EntryKind::Equipment
        } else {
            EntryKind::Other
        };
        // CR 303.4i, 301.5e: an Aura (even one that's also an Equipment or Fortification)
        // by the Aura rules; an Equipment or Fortification as each subtype it has.
        let legal = target.is_some_and(|t| match kind {
            EntryKind::Aura => can_enchant(g, id, t),
            _ => can_attach(g, id, t),
        });
        let candidates: Vec<Entity> = if kind == EntryKind::Aura && !specified {
            aura_entry_hosts(g, id)
        } else {
            vec![]
        };
        (kind, legal, candidates)
    });
    match kind {
        // CR 303.4i: attached to something it can't enchant, or to something undefined.
        EntryKind::Aura if specified => legal,
        EntryKind::Aura => {
            // CR 303.4f: the player it enters under the control of chooses a legal object
            // or player to enchant; CR 303.4g: with none, it can't enter.
            let Some(first) = candidates.first().copied() else {
                return false;
            };
            let controller = g.entering_controller(mv);
            let chosen = g.ask_entities(
                controller,
                Some(id),
                "Choose what the Aura will enchant",
                candidates,
                1,
                1,
            );
            mv.etb.attach_to = Some(chosen.first().copied().unwrap_or(first));
            mv.etb.attach_specified = true;
            true
        }
        // CR 301.5e: an Equipment or Fortification that can't be attached to it enters
        // unattached.
        EntryKind::Equipment => {
            if !legal {
                mv.etb.attach_to = None;
            }
            true
        }
        // CR 303.4h, 310.10: other permanents (and battles) enter unattached.
        EntryKind::Other => {
            mv.etb.attach_to = None;
            true
        }
    }
}

/// Which of `named`, the several objects or players an effect puts a permanent onto the
/// battlefield attached to, it enters attached to: one it can be attached to, which the player
/// it enters under the control of chooses (CR 301.5c, 303.4d). ("Return that card to the
/// battlefield ... Return the other cards exiled this way ... attached to that creature", of
/// both cards of a melded permanent, CR 713.8c.) If it can't be attached to any of them, the
/// first: an Aura then can't enter, and an Equipment enters unattached (CR 301.5e, 303.4i).
fn entry_recipient(g: &mut Game, mv: &MoveEv, named: Vec<Entity>) -> Option<Entity> {
    let id = mv.obj;
    let legal: Vec<Entity> = g.with_hypothetical_entry(mv, |g| {
        let can = |t: &Entity| can_enchant(g, id, *t);
        named.iter().copied().filter(can).collect()
    });
    let controller = g.entering_controller(mv);
    let prompt = "Choose what to attach it to";
    one_recipient(g, controller, Some(id), prompt, legal).or(named.first().copied())
}

/// CR 303.4g, 303.4i: an Aura that can't enter the battlefield stays in its current zone,
/// unless that zone is the stack: then it's put into its owner's graveyard instead. (A
/// resolving spell is put there by its resolution, CR 608.3e.) Returns the replaced events
/// of that move to the graveyard, if any.
pub(crate) fn aura_left_on_stack(g: &mut Game, mv: &MoveEv) -> Vec<ReplEvent> {
    let o = g.obj(mv.obj);
    if o.zone != Zone::Stack || mv.cause == MoveCause::Resolve {
        return vec![];
    }
    let owner = o.owner;
    g.replace(ReplEvent::Move(MoveEv {
        obj: mv.obj,
        to: Zone::Graveyard(owner),
        pos: LibraryPosition::Top,
        cause: mv.cause,
        by: mv.by,
        etb: Default::default(),
        source: mv.source,
    }))
}
