//! One-shot effects that last "until" an event (CR 610.3, 610.4): "exile target creature
//! until this creature leaves the battlefield", "target creature phases out until this
//! leaves the battlefield", "exile target creature an opponent controls until an opponent
//! becomes the monarch".
//!
//! The initial one-shot effect exiles (or phases out) the objects and records what's
//! waiting. Immediately after the specified event, a second one-shot effect returns them
//! (it isn't a triggered ability and doesn't use the stack). Returns created by the same
//! events are performed simultaneously (CR 610.3d, 610.4d).

use crate::ability::*;
use crate::eval::Ctx;
use crate::events::{Event, MoveCause};
use crate::game::Game;
use crate::object::*;
use crate::replacement::{EtbInfo, MoveEv};
use crate::types::*;

/// What an "until" effect will undo.
#[derive(Clone, Debug)]
pub enum UntilKind {
    /// Exiled objects (their ids in exile) and the zones they came from.
    Exiled(Vec<(ObjectId, Zone)>),
    /// Permanents phased out this way.
    PhasedOut(Vec<ObjectId>),
    /// Permanents phased out this way that couldn't phase in when the event happened
    /// ("Permanents can't phase in."): the second one-shot effect is over, and they
    /// still don't phase in during their controller's untap step (CR 610.4a), so they
    /// stay phased out unless another effect phases them in.
    HeldPhasedOut(Vec<ObjectId>),
}

/// A pending "until" effect.
#[derive(Clone, Debug)]
pub struct UntilEffect {
    pub id: u32,
    /// The object whose leaving the battlefield ends the effect.
    pub source: ObjectId,
    pub controller: PlayerId,
    pub until: UntilEvent,
    pub kind: UntilKind,
    /// Permanents phased out this way are tapped as they phase in this way.
    pub phase_in_tapped: bool,
}

/// Whether a permanent has left the battlefield: it was moved to another zone, or it was
/// phased in as it left the game with its owner (CR 603.6c; glossary, "Leaves the
/// Battlefield"). One that left the game phased out (CR 702.26k) hasn't, and never will, so
/// what lasts "until it leaves the battlefield" doesn't end
/// (`exiled-until-a-phased-out-permanent-leaves-the-game`).
pub(crate) fn has_left_battlefield(g: &Game, id: ObjectId) -> bool {
    let o = g.obj(id);
    match o.next {
        None if o.zone == Zone::Nowhere => !o.phased_out,
        None => o.zone != Zone::Battlefield,
        Some(_) => true,
    }
}

/// Whether the event an "until" effect waits for has happened (or had already happened
/// when the effect would start, CR 610.3a–b, 610.4b–c).
fn ended(g: &Game, source: Option<ObjectId>, controller: PlayerId, until: &UntilEvent) -> bool {
    match until {
        UntilEvent::SourceLeavesBattlefield | UntilEvent::TargetLeavesBattlefield(_) => {
            source.is_none_or(|s| has_left_battlefield(g, s))
        }
        // The events not yet processed (`check_untils` runs as they're flushed).
        // "until you roll a 3 or less while rolling to visit your Attractions".
        UntilEvent::YouRollToVisitAtMost(n) => g.events.iter().any(|e| {
            matches!(e, crate::events::Event::Custom { name, player: Some(p), amount, .. }
                if name == crate::variants::ROLLED_TO_VISIT && *p == controller && *amount <= *n as i32)
        }),
        UntilEvent::OpponentBecomesMonarch => {
            let opponents = g.opponents(controller);
            g.events.iter().any(|e| {
                matches!(e, crate::events::Event::BecameMonarch { player } if opponents.contains(player))
            })
        }
    }
}

/// The object whose leaving the battlefield ends the effect: the source, or the object
/// the effect names (as it begins); `None` if there's none (an illegal target), which
/// counts as having left.
fn watched_object(g: &mut Game, until: &UntilEvent, ctx: &mut Ctx) -> Option<ObjectId> {
    match until {
        UntilEvent::TargetLeavesBattlefield(slot) => g
            .resolve_objects(&Sel::Target(*slot), ctx)
            .into_iter()
            .next(),
        _ => ctx.source,
    }
}

/// Whether what "until this creature leaves the battlefield" would exile can't move any more:
/// its source has already left (CR 610.3a–b).
pub(crate) fn source_has_left(g: &Game, until: &UntilEvent, ctx: &Ctx) -> bool {
    matches!(until, UntilEvent::SourceLeavesBattlefield)
        && ended(g, ctx.source, ctx.controller, until)
}

/// "Exile [objects] until [event]" (CR 610.3). If the event already happened after the
/// spell or ability was put on the stack (or triggered), nothing is exiled
/// (CR 610.3a–b).
pub fn exec_exile_until(g: &mut Game, objs: Vec<ObjectId>, until: &UntilEvent, ctx: &mut Ctx) {
    let watched = watched_object(g, until, ctx);
    if ended(g, watched, ctx.controller, until) {
        ctx.prev_affected.clear();
        ctx.prev_happened = false;
        return;
    }
    let moves: Vec<MoveEv> = objs
        .iter()
        .filter(|o| g.is_live(**o))
        .map(|o| MoveEv {
            obj: *o,
            to: Zone::Exile,
            pos: LibraryPosition::Top,
            cause: MoveCause::Exile,
            by: Some(ctx.controller),
            etb: EtbInfo::default(),
            source: ctx.source,
        })
        .collect();
    let from: Vec<Zone> = moves.iter().map(|m| g.obj(m.obj).zone).collect();
    let prev_link = g.current_link;
    g.current_link = ctx.link;
    let res = g.move_objects(moves);
    g.current_link = prev_link;
    let mut exiled = Vec::new();
    for (new, zone) in res.into_iter().zip(from) {
        // Each of the cards a melded or merged permanent became (CR 713.8c, 731.3c).
        for n in crate::merge::found_moved(g, new.into_iter().collect(), ctx) {
            if g.obj(n).zone == Zone::Exile {
                exiled.push((n, zone));
            }
        }
    }
    ctx.prev_affected = exiled.iter().map(|(o, _)| Entity::Object(*o)).collect();
    ctx.set_var(vars::IT, ctx.prev_affected.clone());
    // "Exile ... until ~ leaves the battlefield. When you do, ..." (CR 603.12).
    ctx.prev_happened = !exiled.is_empty();
    if exiled.is_empty() {
        return;
    }
    let id = g.new_effect_id();
    g.untils.push(UntilEffect {
        id,
        source: watched.unwrap_or(ObjectId(0)),
        controller: ctx.controller,
        until: until.clone(),
        kind: UntilKind::Exiled(exiled),
        phase_in_tapped: false,
    });
}

/// "[Permanents] phase out until [event]" (CR 610.4).
pub fn exec_phase_out_until(
    g: &mut Game,
    objs: Vec<ObjectId>,
    until: &UntilEvent,
    phase_in_tapped: bool,
    ctx: &mut Ctx,
) {
    let watched = watched_object(g, until, ctx);
    if ended(g, watched, ctx.controller, until) {
        return;
    }
    let objs: Vec<ObjectId> = objs
        .into_iter()
        .filter(|o| g.is_live(*o) && g.obj(*o).zone == Zone::Battlefield && !g.obj(*o).phased_out)
        .collect();
    if objs.is_empty() {
        return;
    }
    crate::keyword_impls::phase_out(g, objs.clone());
    if let Some(src) = ctx.source {
        g.dice.phased_out_by.extend(objs.iter().map(|o| (src, *o)));
    }
    let id = g.new_effect_id();
    g.untils.push(UntilEffect {
        id,
        source: watched.unwrap_or(ObjectId(0)),
        controller: ctx.controller,
        until: until.clone(),
        kind: UntilKind::PhasedOut(objs),
        phase_in_tapped,
    });
}

/// A permanent phased out by an "until" effect doesn't phase in during its controller's
/// untap step (CR 610.4a).
pub fn held_phased_out(g: &Game, id: ObjectId) -> bool {
    g.untils.iter().any(|u| {
        matches!(&u.kind, UntilKind::PhasedOut(v) | UntilKind::HeldPhasedOut(v) if v.contains(&id))
    })
}

/// A permanent that phases in because of another effect is no longer waiting: the second
/// one-shot effect won't happen, even if it phases out again (CR 610.4a).
pub fn phased_in_otherwise(g: &mut Game, id: ObjectId) {
    for u in g.untils.iter_mut() {
        if let UntilKind::PhasedOut(v) | UntilKind::HeldPhasedOut(v) = &mut u.kind {
            v.retain(|o| *o != id);
        }
    }
    g.untils.retain(|u| {
        !matches!(&u.kind, UntilKind::PhasedOut(v) | UntilKind::HeldPhasedOut(v) if v.is_empty())
    });
}

/// The linked-object store's rule ([`crate::linked_notes::LinkKey::Rule`]) recording the
/// exiled cards an "until" effect returned: records `[card in exile, until effect id,
/// until effect's source]`. The filter of the same name ([`Filter::Custom`]) matches such
/// a card (as it last existed in exile), so "when an exiled card enters ... this way"
/// tells the return from another effect putting the card onto the battlefield.
pub const RETURNED_BY_UNTIL: &str = "returned by the until effect that exiled it";

/// Performs the second one-shot effects of every "until" effect whose event has
/// happened. All returns are performed simultaneously (CR 610.3d, 610.4d). Returned
/// objects come back under their owners' control (CR 610.3c).
pub fn check_untils(g: &mut Game) {
    if g.untils.is_empty() {
        return;
    }
    let (done, keep): (Vec<UntilEffect>, Vec<UntilEffect>) =
        std::mem::take(&mut g.untils).into_iter().partition(|u| {
            !matches!(u.kind, UntilKind::HeldPhasedOut(_))
                && ended(g, Some(u.source), u.controller, &u.until)
        });
    g.untils = keep;
    if done.is_empty() {
        return;
    }
    // CR 603.8: the return comes "immediately after" the event (CR 610.3, 610.4), so the
    // game state between the two is one that state triggers see (Porphyry Nodes, when
    // Banisher Priest, holding a creature, is the last one to leave).
    g.momentary_state();
    let mut moves: Vec<MoveEv> = Vec::new();
    let mut phase_in: Vec<(ObjectId, UntilEffect)> = Vec::new();
    for u in done {
        match u.kind {
            UntilKind::Exiled(v) => {
                for (o, zone) in v {
                    // The card must still be the same object in exile.
                    if !g.is_in_zone(o, Zone::Exile) {
                        continue;
                    }
                    let owner = g.obj(o).owner;
                    g.linked_notes.insert(
                        crate::linked_notes::LinkKey::rule(RETURNED_BY_UNTIL),
                        vec![
                            crate::linked_notes::Noted::Object(o),
                            crate::linked_notes::Noted::Number(i64::from(u.id)),
                            crate::linked_notes::Noted::Object(u.source),
                        ],
                    );
                    let to = match zone {
                        Zone::Battlefield => Zone::Battlefield,
                        Zone::Hand(_) => Zone::Hand(owner),
                        Zone::Graveyard(_) => Zone::Graveyard(owner),
                        Zone::Library(_) => Zone::Library(owner),
                        other => other,
                    };
                    moves.push(MoveEv {
                        obj: o,
                        to,
                        pos: LibraryPosition::Top,
                        cause: MoveCause::Return,
                        by: Some(owner),
                        etb: EtbInfo {
                            controller: if to == Zone::Battlefield {
                                Some(owner)
                            } else {
                                None
                            },
                            ..Default::default()
                        },
                        source: None,
                    });
                }
            }
            UntilKind::PhasedOut(ref v) => {
                for o in v.iter().copied() {
                    if g.is_live(o) && g.obj(o).phased_out {
                        phase_in.push((o, u.clone()));
                    }
                }
            }
            UntilKind::HeldPhasedOut(_) => {}
        }
    }
    let mut held: Vec<UntilEffect> = Vec::new();
    for (o, u) in phase_in {
        crate::keyword_impls::phase_in(g, o);
        // "Tap that creature as it phases in this way" (Oubliette): it phases in tapped; it
        // doesn't become tapped (its rulings).
        if u.phase_in_tapped && !g.obj(o).phased_out {
            g.objects[o.0 as usize].tapped = true;
            g.dirty = true;
        }
        if g.obj(o).phased_out {
            // It can't phase in (CR 610.4a).
            match held.iter_mut().find(|h| h.id == u.id) {
                Some(h) => {
                    if let UntilKind::HeldPhasedOut(v) = &mut h.kind {
                        v.push(o);
                    }
                }
                None => held.push(UntilEffect {
                    kind: UntilKind::HeldPhasedOut(vec![o]),
                    ..u
                }),
            }
        }
    }
    g.untils.extend(held);
    if !moves.is_empty() {
        g.move_objects(moves);
    }
    // The state the return makes is one too, whatever the next instruction or state-based
    // action does to what came back.
    g.momentary_state();
}

/// [`Duration::UntilSpellCast`]: effects that last "until a player casts a creature spell"
/// (Soul Sculptor) end as a matching spell becomes cast (CR 601.2i), the event `ev`. They
/// end before abilities triggering on it are looked for: those are checked against the game
/// immediately after the event (CR 603.10), when an ability the effect had taken away is
/// back. (What happened earlier, as the spell's costs were paid, was checked without it.)
pub fn end_until_spell_cast(g: &mut Game, ev: &Event) {
    let Event::SpellCast { spell, player, .. } = ev else {
        return;
    };
    let mut filters: Vec<Filter> = Vec::new();
    for d in g
        .effects
        .iter()
        .map(|e| &e.duration)
        .chain(g.rule_effects.iter().map(|e| &e.duration))
        .chain(g.player_effects.iter().map(|e| &e.duration))
        .chain(g.replacements.iter().map(|e| &e.duration))
    {
        if let Duration::UntilSpellCast(f) = d {
            if !filters.iter().any(|x| format!("{x:?}") == format!("{f:?}")) {
                filters.push(f.clone());
            }
        }
    }
    let ctx = Ctx::new(None, *player);
    let ended: Vec<String> = filters
        .iter()
        .filter(|f| g.matches(*spell, f, &ctx))
        .map(|f| format!("{f:?}"))
        .collect();
    if ended.is_empty() {
        return;
    }
    g.expire_effects(
        |d| matches!(d, Duration::UntilSpellCast(f) if ended.contains(&format!("{f:?}"))),
    );
    g.recompute();
}
