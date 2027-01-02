//! CR 701.20 Reveal: showing cards to all players.
//!
//! * A revealed card stays in its zone (CR 701.20b); it stays revealed only as long as
//!   necessary (CR 701.20a): a card revealed while a spell or ability is being cast,
//!   activated, or resolving (to pay a cost, or by its effect) is revealed until that
//!   spell or ability leaves the stack, and one revealed by what a replacement effect has
//!   happen instead of an event until that's done ([`until_done`]); a card whose revealing
//!   caused a triggered ability to trigger stays revealed until that ability leaves the stack
//!   (or isn't put on the stack). A card that changes zones is a new object and isn't
//!   revealed.
//! * A card revealed from an opening hand remains revealed until the first turn begins (CR
//!   103.6b).
//! * A card that's already revealed may be revealed again (CR 701.20c).
//! * Revealed cards in a library that's shuffled or otherwise reordered stop being
//!   revealed and become new objects (CR 701.20d).
//! * "[Players] play with their hands revealed" (Telepathy) reveals the cards in those
//!   hands for as long as the effect lasts.

use crate::eval::Ctx;
use crate::events::Event;
use crate::game::Game;
use crate::object::*;
use crate::turn::Stage;
use crate::types::*;
use smol_str::SmolStr;

/// `Event::Custom` name: a player revealed a card (`obj`).
pub const REVEALED: &str = "revealed";

/// `StaticEffect::Custom` prefix: "[players] play with their hands revealed" — followed by
/// "you", "opponents", or "each".
pub const HANDS_REVEALED: &str = "hands revealed:";

/// A card that was revealed and how long it stays revealed.
#[derive(Clone, Debug)]
pub struct Revealed {
    pub card: ObjectId,
    pub by: PlayerId,
    /// The spell or ability on the stack for which it was revealed: it stays revealed
    /// until that object leaves the stack (CR 701.20a).
    pub stack_obj: Option<ObjectId>,
    /// It was revealed from an opening hand: it stays revealed until the first turn begins
    /// (CR 103.6b).
    pub opening_hand: bool,
    /// It was revealed by instructions that aren't those of a spell or ability on the stack
    /// ([`until_done`]), and stays revealed until they're done (CR 701.20a): how many such
    /// instructions were being carried out then, each inside the one before.
    pub inside: Option<u32>,
}

#[derive(Clone, Debug, Default)]
pub struct RevealState {
    pub revealed: Vec<Revealed>,
    /// How many instructions are being carried out in [`until_done`], each inside the one
    /// before.
    inside: u32,
}

/// Carries out, with `f`, instructions that aren't those of a spell or ability on the stack:
/// what a replacement effect has happen instead of an event, or after it. The cards they reveal
/// stay revealed until they're done (CR 701.20a), so that the other players see the card they
/// may pay for (Zur's Weirding), and the cards put on the bottom of the library are new objects
/// (CR 701.20d; Abundance).
pub(crate) fn until_done<R>(g: &mut Game, f: impl FnOnce(&mut Game) -> R) -> R {
    g.reveals.inside += 1;
    let done = f(g);
    g.reveals.inside -= 1;
    let outer = g.reveals.inside;
    for r in &mut g.reveals.revealed {
        r.inside = r.inside.filter(|n| *n <= outer);
    }
    done
}

/// The spell or ability being cast, activated, or resolved in `ctx`, if any.
fn stack_object(g: &Game, ctx: Option<&Ctx>) -> Option<ObjectId> {
    let ctx = ctx?;
    ctx.stack_obj
        .or(ctx.source)
        .filter(|o| g.is_live(*o) && g.obj(*o).zone == Zone::Stack)
}

/// `p` reveals `cards` (CR 701.20a). Revealing doesn't move them (CR 701.20b), and a card
/// that's already revealed can be revealed again (CR 701.20c).
pub fn reveal(g: &mut Game, p: PlayerId, cards: &[ObjectId], source: Option<ObjectId>) {
    let ctx = source.map(|s| Ctx::new(Some(s), p));
    reveal_in(g, p, cards, ctx.as_ref());
}

/// Like [`reveal`], for a spell or ability being cast, activated, or resolving in `ctx`.
pub fn reveal_in(g: &mut Game, p: PlayerId, cards: &[ObjectId], ctx: Option<&Ctx>) {
    let stack_obj = stack_object(g, ctx);
    show(g, p, cards, stack_obj, false);
}

/// `p` reveals `card` from their opening hand (CR 103.6b).
pub fn reveal_from_opening_hand(g: &mut Game, p: PlayerId, card: ObjectId) {
    show(g, p, &[card], None, true);
}

fn show(
    g: &mut Game,
    p: PlayerId,
    cards: &[ObjectId],
    stack_obj: Option<ObjectId>,
    opening_hand: bool,
) {
    // Forget reveals that have ended (the new ones may be kept by a triggered ability
    // that's about to trigger on them).
    prune(g);
    let inside = (stack_obj.is_none() && g.reveals.inside > 0).then_some(g.reveals.inside);
    for c in cards {
        if !g.is_live(*c) {
            continue;
        }
        g.log(|g| format!("{p} reveals {}", g.describe(*c)));
        g.reveals.revealed.push(Revealed {
            card: *c,
            by: p,
            stack_obj,
            opening_hand,
            inside,
        });
        g.emit(Event::Custom {
            name: SmolStr::new(REVEALED),
            player: Some(p),
            obj: Some(*c),
            amount: 0,
        });
    }
}

/// Whether `e` is the card `c` being revealed ([`reveal_in`]).
pub fn is_reveal_of(e: &Event, c: ObjectId) -> bool {
    matches!(e, Event::Custom { name, obj, .. } if name == REVEALED && *obj == Some(c))
}

/// Whether a triggered ability that triggered on `card` being revealed is still waiting to
/// be put on the stack or is on the stack.
fn trigger_pending_for(g: &Game, card: ObjectId) -> bool {
    let about = |e: &EventInfo| e.object == Some(card) || e.lki == Some(card);
    g.pending_triggers.iter().any(|t| about(&t.event))
        || g.stack.iter().any(|s| {
            g.obj(*s).stack.as_deref().is_some_and(|si| {
                matches!(si.kind, StackKind::Triggered { .. })
                    && si.event.as_ref().is_some_and(about)
            })
        })
}

fn still_revealed(g: &Game, r: &Revealed) -> bool {
    if !g.is_live(r.card) {
        return false;
    }
    let on_stack = r
        .stack_obj
        .is_some_and(|s| g.is_live(s) && g.obj(s).zone == Zone::Stack);
    let before_the_first_turn = r.opening_hand && g.turn.stage == Stage::PreGame;
    let being_done = r.inside.is_some();
    on_stack || before_the_first_turn || being_done || trigger_pending_for(g, r.card)
}

/// Forgets reveals that have ended.
pub fn prune(g: &mut Game) {
    let keep: Vec<Revealed> = g
        .reveals
        .revealed
        .iter()
        .filter(|r| still_revealed(g, r))
        .cloned()
        .collect();
    g.reveals.revealed = keep;
}

/// `PlayerModification::Custom` name: the player plays with their hand revealed, by an
/// effect of a resolved spell or ability ("defending player plays with their hand revealed
/// for as long as ~ remains on the battlefield", Stromgald Spy).
pub const PLAYS_WITH_HAND_REVEALED: &str = "plays with their hand revealed";

/// Whether an effect makes `p` play with their hand revealed (Telepathy).
pub fn hand_revealed(g: &Game, p: PlayerId) -> bool {
    if g.player(p).has_mod(
        |m| matches!(m, crate::ability::PlayerModification::Custom(n) if n == PLAYS_WITH_HAND_REVEALED),
    ) {
        return true;
    }
    g.statics.customs.iter().any(|(src, ctl, name)| {
        let Some(who) = name.strip_prefix(HANDS_REVEALED) else {
            return false;
        };
        let _ = src;
        match who {
            "you" => p == *ctl,
            "opponents" => g.are_opponents(*ctl, p),
            "each" => true,
            _ => false,
        }
    })
}

/// Whether `card` is currently revealed to all players.
pub fn is_revealed(g: &Game, card: ObjectId) -> bool {
    if !g.is_live(card) {
        return false;
    }
    let o = g.obj(card);
    match o.zone {
        Zone::Hand(p) if hand_revealed(g, p) => return true,
        Zone::Library(p) if crate::zones::revealed_top(g, p) == Some(card) => return true,
        _ => {}
    }
    if crate::kw::card_revealed(g, card) {
        return true;
    }
    g.reveals
        .revealed
        .iter()
        .any(|r| r.card == card && still_revealed(g, r))
}

/// `p`'s library is shuffled, from the order it has now: every card in it is reordered
/// (CR 701.20d), see [`reordered`]. ([`Game::shuffle_library_by`] takes the revealed cards
/// before it shuffles, [`revealed_library_cards`], and makes them new objects after.)
pub fn library_reordered(g: &mut Game, p: PlayerId) {
    let revealed = revealed_library_cards(g, p);
    reordered(g, p, &revealed);
}

/// The cards of `p`'s library revealed now ([`revealed_in_library`]) among those that can
/// be revealed there: the cards an effect revealed, and the top card (revealed as the top
/// card, or while a permission to play it lasts).
pub fn revealed_library_cards(g: &mut Game, p: PlayerId) -> Vec<ObjectId> {
    let mut cards: Vec<ObjectId> = g.reveals.revealed.iter().map(|r| r.card).collect();
    cards.extend(crate::zones::last_revealed_top(g, p));
    cards.extend(g.library_top(p));
    revealed_in_library(g, p, &cards)
}

/// The cards of `cards` (each as the object it is now) in `p`'s library that are revealed
/// now: by an effect that still needs them (CR 701.20a; reveals that have ended are
/// forgotten first), as the revealed top card of the library (CR 401.6), or while a
/// permission to play them lasts. A reorder takes them before it moves the cards: a card
/// revealed only while it's on top isn't revealed any more once it's been moved, but it
/// was revealed as it was reordered.
pub fn revealed_in_library(g: &mut Game, p: PlayerId, cards: &[ObjectId]) -> Vec<ObjectId> {
    prune(g);
    // A card revealed more than once (CR 701.20c: by two reveal-until loops of one
    // effect, Indomitable Creativity) becomes one new object.
    let mut revealed: Vec<ObjectId> = Vec::new();
    for c in cards {
        let c = g.current(*c);
        if g.is_live(c)
            && g.obj(c).zone == Zone::Library(p)
            && !revealed.contains(&c)
            && (is_revealed(g, c) || crate::zones::last_revealed_top(g, p) == Some(c))
        {
            revealed.push(c);
        }
    }
    revealed
}

/// The hook every reordering of a library goes through (CR 701.20d: "If cards in a
/// player's library are shuffled or otherwise reordered, any revealed cards that are
/// reordered stop being revealed and become new objects."): `revealed`, in `p`'s library,
/// were revealed ([`revealed_in_library`], taken before the cards moved) and reordered —
/// shuffled, or put in a position of the library by an instruction (`library::rearranged`
/// says which cards such an instruction reorders, register `library-reorder-which-cards`).
/// They stop being revealed and become new objects in the same library (no zone change).
/// Returns the new objects, as (old, new) pairs.
pub fn reordered(g: &mut Game, p: PlayerId, revealed: &[ObjectId]) -> Vec<(ObjectId, ObjectId)> {
    // In the order of their old objects, not of their new places: the new objects' ids
    // don't tell the order no other player learns (CR 401.4).
    let mut revealed = revealed.to_vec();
    revealed.sort_unstable();
    let mut out = Vec::new();
    for c in revealed {
        if !g.is_live(c) || g.obj(c).zone != Zone::Library(p) {
            continue;
        }
        g.reveals.revealed.retain(|r| r.card != c);
        // A revealed top card stops being revealed: the top card is revealed anew (a new
        // object already, so not again a new one, CR 401.6).
        g.zones.revealed_top.retain(|(q, t)| !(*q == p && *t == c));
        let new = g.create_incarnation(c, Zone::Library(p));
        if let Some(slot) = g.players[p.idx()].library.iter_mut().find(|x| **x == c) {
            *slot = new;
        }
        for (_, t) in g.zones.looked_top.iter_mut().filter(|(_, t)| *t == c) {
            *t = new;
        }
        for (_, t) in g.zones.looked_top_by.iter_mut().filter(|(_, t)| *t == c) {
            *t = new;
        }
        g.log(|g| {
            format!(
                "{} is reordered in its library: a new object",
                g.describe(new)
            )
        });
        out.push((c, new));
    }
    if !out.is_empty() {
        g.dirty = true;
    }
    out
}
