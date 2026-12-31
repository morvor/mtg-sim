//! Rooms: split permanent cards with a shared type line (CR 709.5). Each half ("door",
//! CR 709.5j) is locked unless the permanent has that half's unlocked designation
//! (CR 709.5c); a locked half's name, mana cost and rules text don't exist on the
//! battlefield (CR 709.5). A half cast as a spell enters unlocked (CR 709.5d), a player
//! may pay a locked half's mana cost to unlock it as a special action (CR 116.2m,
//! 709.5e), effects may lock or unlock a door (CR 709.5f, 709.5g), and abilities trigger
//! when a door is unlocked (CR 709.5h) or a Room is fully unlocked (CR 709.5i).
//!
//! The halves and the static abilities of the shared type line are part of the copiable
//! values (CR 709.5, 709.5b): [`Characteristics::printed`] carries the halves, and the locks
//! apply after copy effects according to each permanent's own designations. A merged permanent
//! with a Room beneath its topmost component has those static abilities too (CR 702.140e,
//! [`Characteristics::room_beneath`]): it isn't a Room, but it has the abilities of the
//! unlocked half only, and its locked half can be unlocked (CR 709.5e speaks of permanents with
//! locked halves, not of Rooms).

use crate::card::{CardDef, Layout, PrintedCard};
use crate::casting::Illegal;
use crate::decision::{Action, SpecialAction};
use crate::events::Event;
use crate::game::Game;
use crate::mana::ManaCost;
use crate::object::{Characteristics, EventInfo, FaceState, Zone};
use crate::types::*;
use smol_str::SmolStr;
use std::collections::BTreeMap;
use std::sync::Arc;

/// `Event::Custom` name: a door of a Room was unlocked. `obj` is the Room, `amount` the
/// half (0 = left, 1 = right), `player` the player who unlocked it.
pub const DOOR_UNLOCKED: &str = "door unlocked";
/// `Event::Custom` name: a player fully unlocked a Room (CR 709.5i).
pub const FULLY_UNLOCKED: &str = "fully unlock a room";
/// `SpecialAction::Other` name prefix of paying a door's unlock cost (CR 116.2m); the
/// half's index follows (`"unlock door:0"`).
pub const UNLOCK_ACTION: &str = "unlock door:";
/// `TriggerCond::Custom` name prefix of "When you unlock this door" on half N.
pub const UNLOCK_THIS_DOOR: &str = "door unlocked:";

/// The unlocked designations of Room permanents (CR 709.5c). A new object (after a zone
/// change) has none.
#[derive(Clone, Debug, Default)]
pub struct RoomState {
    pub unlocked: BTreeMap<ObjectId, [bool; 2]>,
    /// When each door of a Room permanent was last unlocked after it entered: that
    /// half's static abilities begin to apply then (`interp!("room-door-unlock-timestamp")`).
    pub unlocked_at: BTreeMap<ObjectId, [Timestamp; 2]>,
}

/// The split card with a shared type line whose halves the characteristics `c` represent
/// ([`Characteristics::printed`], part of the copiable values, CR 709.5b).
fn room_of(c: &Characteristics) -> Option<Arc<CardDef>> {
    c.printed
        .as_ref()
        .filter(|p| is_room_card(&p.0))
        .or(c.room_beneath.as_ref())
        .map(|p| p.0.clone())
}

/// Whether a card is a split card with a shared type line: a permanent card with two
/// halves (CR 709.5).
pub fn is_room_card(card: &CardDef) -> bool {
    card.layout == Layout::Split
        && card.faces.len() == 2
        && card
            .faces
            .iter()
            .all(|f| f.chars.card_types.has_permanent_type())
}

/// The split card with a shared type line whose halves the object `id` has as part of its
/// copiable values: its own card, or the Room it's a copy of (CR 709.5b).
pub fn room_card(g: &Game, id: ObjectId) -> Option<Arc<CardDef>> {
    room_of(&g.obj(id).copiable)
}

/// Whether `id` is a face-up permanent with a shared type line, and so with halves (it need not
/// be a Room: Machine God's Effigy as a copy of one is only an artifact, a creature merged
/// with one only a creature).
pub fn has_halves(g: &Game, id: ObjectId) -> bool {
    let o = g.obj(id);
    o.zone == Zone::Battlefield && !o.face_down && room_card(g, id).is_some()
}

/// Whether `id` is a Room permanent with halves.
pub fn is_room(g: &Game, id: ObjectId) -> bool {
    has_halves(g, id) && g.obj(id).chars.has_subtype("Room")
}

/// The unlocked designations of `id` (left, right).
pub fn unlocked(g: &Game, id: ObjectId) -> [bool; 2] {
    g.special
        .rooms
        .unlocked
        .get(&id)
        .copied()
        .unwrap_or_default()
}

/// The locked halves of a permanent with a shared type line.
pub fn locked_halves(g: &Game, id: ObjectId) -> Vec<usize> {
    if !has_halves(g, id) {
        return vec![];
    }
    let u = unlocked(g, id);
    (0..2).filter(|i| !u[*i]).collect()
}

/// The copiable values `values` are those of a copy "except ..." of a Room (`copied` gives the
/// copy's values from those copied): colors the exceptions give it aren't of either half's mana
/// cost, so it has them whichever halves are locked (CR 707.9b, 709.5; Anikthea's black Zombie
/// copy of a Room). They're kept as its color indicator, and its halves add their own only if
/// the exceptions leave it "its other colors". Does nothing for another card.
pub fn except_colors(
    values: &mut Characteristics,
    copied: impl Fn(Characteristics) -> Characteristics,
) {
    let Some(card) = room_of(values) else {
        return;
    };
    let with = |colors| {
        let c = Characteristics::default();
        copied(Characteristics { colors, ..c }).colors
    };
    let (given, keeps_others) = (with(ColorSet::NONE), with(ColorSet::ALL) == ColorSet::ALL);
    if keeps_others {
        if !given.is_colorless() {
            let own = values.color_indicator.unwrap_or(ColorSet::NONE);
            values.color_indicator = Some(own.union(given));
        }
        return;
    }
    values.color_indicator = Some(given);
    let mut card = CardDef::clone(&card);
    for half in &mut card.faces {
        half.chars.colors = ColorSet::NONE;
    }
    values.printed = Some(PrintedCard(Arc::new(card)));
}

/// Removes from the characteristics `c` of a Room permanent the name, mana cost and rules
/// text of each locked half (CR 709.5): it has the combined characteristics of its
/// unlocked halves. Its types are the shared type line (CR 709.5a). What it has from
/// elsewhere, a copy effect's exceptions, is kept: abilities, a name of its own (Absorbing Man
/// as a copy of a Room) and colors ([`except_colors`]).
fn remove_locked_halves(c: &mut Characteristics, card: &CardDef, u: [bool; 2]) {
    if card.faces.len() != 2 {
        return;
    }
    let halves: Vec<&Characteristics> = (0..2)
        .filter(|i| u[*i])
        .map(|i| &card.faces[i].chars)
        .collect();
    let names = card.faces.iter().map(|f| f.chars.name.as_str());
    if c.name.split(" // ").eq(names) {
        c.name = SmolStr::new(
            halves
                .iter()
                .map(|h| h.name.as_str())
                .collect::<Vec<_>>()
                .join(" // "),
        );
    }
    c.mana_cost = if halves.is_empty() {
        None
    } else {
        let mut cost = ManaCost::default();
        for h in &halves {
            if let Some(m) = &h.mana_cost {
                cost.symbols.extend(m.symbols.iter().copied());
            }
        }
        Some(cost)
    };
    // Its colors come from its (remaining) mana cost (CR 202.2) and the exceptions.
    c.colors = halves
        .iter()
        .fold(c.color_indicator.unwrap_or(ColorSet::NONE), |acc, h| {
            acc.union(h.colors)
        });
    // The halves' abilities come first, the left half's then the right half's (as in the
    // combined characteristics, CR 709.4c), in the same order when copied.
    let n = [
        card.faces[0].chars.abilities.len(),
        card.faces[1].chars.abilities.len(),
    ];
    if c.abilities.len() >= n[0] + n[1] {
        let rest = c.abilities.split_off(n[0] + n[1]);
        let right = c.abilities.split_off(n[0]);
        let left = std::mem::take(&mut c.abilities);
        if u[0] {
            c.abilities.extend(left);
        }
        if u[1] {
            c.abilities.extend(right);
        }
        c.abilities.extend(rest);
    }
    c.rules_text = Arc::from(
        halves
            .iter()
            .map(|h| &*h.rules_text)
            .collect::<Vec<_>>()
            .join("\n//\n")
            .as_str(),
    );
}

/// Removes from the characteristics `c` of a merged permanent the abilities of each locked half
/// of the Room `card` beneath its topmost component; its name, mana cost and types are the
/// topmost component's (CR 731.2a).
fn remove_locked_halves_beneath(c: &mut Characteristics, card: &CardDef, u: [bool; 2]) {
    for (face, _) in card.faces.iter().zip(u).filter(|(_, unlocked)| !unlocked) {
        for a in &face.chars.abilities {
            // By its text: a copy of the merged permanent has copies of the abilities.
            if let Some(i) = c.abilities.iter().rposition(|b| b.text == a.text) {
                c.abilities.remove(i);
            }
        }
    }
}

/// The shared type line's static abilities remove the name, mana cost and rules text of
/// each locked half of a Room permanent (CR 709.5). They're part of its copiable values,
/// so they apply to a copy of a Room according to the copy's own unlocked designations
/// (CR 709.5b). Called as characteristics are computed, after copy effects.
pub fn apply_locks(g: &mut Game, live: &[ObjectId]) {
    for id in live {
        let o = &g.objects[id.0 as usize];
        if o.zone != Zone::Battlefield || o.face_down {
            continue;
        }
        let room = |p: &crate::card::PrintedCard| is_room_card(&p.0).then(|| p.0.clone());
        let on_top = o.chars.printed.as_ref().and_then(room);
        let beneath = o.chars.room_beneath.as_ref().and_then(room);
        if on_top.is_none() && beneath.is_none() {
            continue;
        }
        let u = unlocked(g, *id);
        let mut c = std::mem::take(&mut g.objects[id.0 as usize].chars);
        if let Some(card) = beneath {
            remove_locked_halves_beneath(&mut c, &card, u);
        }
        if let Some(card) = on_top {
            remove_locked_halves(&mut c, &card, u);
        }
        g.objects[id.0 as usize].chars = c;
    }
}

/// Gives a Room permanent the unlocked designation of `half`, as `by` unlocks it
/// (CR 709.5e, 709.5f). Emits the events for "when you unlock this door" (CR 709.5h)
/// and "whenever you fully unlock a Room" (CR 709.5i). Returns false if that half
/// wasn't locked.
pub fn unlock(g: &mut Game, id: ObjectId, half: usize, by: PlayerId) -> bool {
    if half > 1 || !locked_halves(g, id).contains(&half) {
        return false;
    }
    let entry = g.special.rooms.unlocked.entry(id).or_default();
    entry[half] = true;
    let fully = entry[0] && entry[1];
    let ts = g.new_timestamp();
    g.special.rooms.unlocked_at.entry(id).or_default()[half] = ts;
    g.dirty = true;
    g.log(|g| format!("{} unlocks a door of {}", by, g.describe(id)));
    g.emit(Event::Custom {
        name: SmolStr::new(DOOR_UNLOCKED),
        player: Some(by),
        obj: Some(id),
        amount: half as i32,
    });
    // ("Whenever you fully unlock a Room", not another permanent with a shared type line.)
    if fully && is_room(g, id) {
        g.emit(Event::Custom {
            name: SmolStr::new(FULLY_UNLOCKED),
            player: Some(by),
            obj: Some(id),
            amount: 0,
        });
    }
    true
}

/// The timestamp of a static ability `uid` of a Room permanent's half that was unlocked
/// after the permanent entered: the half's abilities begin to apply as it's unlocked, so
/// their effects are ordered from then (Roaring Furnace // Steaming Sauna's ruling;
/// `interp!("room-door-unlock-timestamp")`). `None` for other abilities.
pub fn door_timestamp(g: &Game, id: ObjectId, uid: u64) -> Option<Timestamp> {
    let at = g.special.rooms.unlocked_at.get(&id)?;
    let card = room_card(g, id)?;
    let half = card
        .faces
        .iter()
        .take(2)
        .position(|f| f.chars.abilities.iter().any(|a| a.uid == uid))?;
    Some(at[half]).filter(|ts| *ts > 0)
}

/// Removes the unlocked designation of `half` (CR 709.5g). Returns false if that half
/// wasn't unlocked.
pub fn lock(g: &mut Game, id: ObjectId, half: usize) -> bool {
    if half > 1 || !has_halves(g, id) || !unlocked(g, id)[half] {
        return false;
    }
    if let Some(u) = g.special.rooms.unlocked.get_mut(&id) {
        u[half] = false;
    }
    g.dirty = true;
    true
}

/// CR 709.5d: a Room permanent entering the battlefield from a half cast as a spell is
/// given that half's unlocked designation. Called as the new object is created.
pub fn entering(g: &mut Game, old: ObjectId, new: ObjectId, to: Zone) {
    if to != Zone::Battlefield {
        return;
    }
    let o = g.obj(old);
    let FaceState::Half(i) = o.face else {
        return;
    };
    if o.zone != Zone::Stack || !o.card.as_deref().is_some_and(is_room_card) || i > 1 {
        return;
    }
    let by = o.controller;
    let entry = g.special.rooms.unlocked.entry(new).or_default();
    entry[i as usize] = true;
    g.emit(Event::Custom {
        name: SmolStr::new(DOOR_UNLOCKED),
        player: Some(by),
        obj: Some(new),
        amount: i as i32,
    });
}

/// The unlock costs `p` could pay now (CR 116.2m): locked halves of Rooms they control,
/// any time they have priority and the stack is empty during a main phase of their turn.
pub fn unlock_actions(g: &Game, p: PlayerId) -> Vec<Action> {
    if !g.has_priority(p) || !g.is_sorcery_timing(p) {
        return vec![];
    }
    let mut out = Vec::new();
    for id in g.battlefield.iter().copied() {
        if g.obj(id).controller != p {
            continue;
        }
        for half in locked_halves(g, id) {
            let Some(cost) = unlock_cost(g, id, half) else {
                continue;
            };
            let ctx = crate::eval::Ctx::new(Some(id), p);
            if g.can_pay_cost_keeping_source(p, &cost, Some(id), &ctx) {
                out.push(Action::Special(SpecialAction::Other {
                    name: format!("{UNLOCK_ACTION}{half}"),
                    obj: Some(id),
                }));
            }
        }
    }
    out
}

/// A half's unlock cost: its mana cost (CR 116.2m).
fn unlock_cost(g: &Game, id: ObjectId, half: usize) -> Option<crate::ability::Cost> {
    let card = room_card(g, id)?;
    let m = card
        .faces
        .get(half)?
        .chars
        .mana_cost
        .clone()
        .unwrap_or_default();
    // "Unlock costs you pay cost {1} less" (CR 601.2f, 118.7a).
    let mut m = m;
    let less = crate::kw::spell_cost_grammar::unlock_cost_reduction(g, g.obj(id).controller);
    crate::hybrid_halves::reduce_generic(&mut m, less);
    Some(crate::ability::Cost::mana(m))
}

/// Takes the unlock special action. Returns None if `sa` isn't one.
pub fn perform(g: &mut Game, p: PlayerId, sa: &SpecialAction) -> Option<Result<(), Illegal>> {
    let SpecialAction::Other { name, obj } = sa else {
        return None;
    };
    let half: usize = name.strip_prefix(UNLOCK_ACTION)?.parse().ok()?;
    let bad = |s: &str| Some(Err(Illegal(s.into())));
    let Some(id) = *obj else {
        return bad("no Room");
    };
    if !g.is_live(id) || g.obj(id).controller != p || !locked_halves(g, id).contains(&half) {
        return bad("no locked door to unlock");
    }
    if !g.is_sorcery_timing(p) {
        return bad("unlock only in a main phase of your turn with an empty stack");
    }
    let Some(cost) = unlock_cost(g, id, half) else {
        return bad("no unlock cost");
    };
    let ctx = crate::eval::Ctx::new(Some(id), p);
    if !crate::special_actions::pay_keeping_source(
        g,
        p,
        &cost,
        id,
        &ctx,
        Some(crate::mana::SpendPurpose::UnlockDoor),
    ) {
        return bad("can't pay the unlock cost");
    }
    unlock(g, id, half, p);
    Some(Ok(()))
}

/// "When you unlock this door" on half N (`door unlocked:N`): triggers when that half of
/// this Room is unlocked (CR 709.5h).
pub fn custom_trigger(name: &str, src: ObjectId, ev: &Event) -> Option<Vec<EventInfo>> {
    let half: i32 = name.strip_prefix(UNLOCK_THIS_DOOR)?.parse().ok()?;
    Some(match ev {
        Event::Custom {
            name: n,
            player,
            obj: Some(o),
            amount,
        } if n == DOOR_UNLOCKED && *o == src && *amount == half => vec![EventInfo {
            object: Some(src),
            player: *player,
            amount: half,
            ..Default::default()
        }],
        _ => vec![],
    })
}

/// `Effect::Custom` name: "lock or unlock a door of [the Room bound to
/// `vars::AFFECTED`]" (CR 709.5f, 709.5g).
pub const LOCK_OR_UNLOCK_EFFECT: &str = "room: lock or unlock a door";
/// `Effect::Custom` name: "unlock a locked door of [the Room]" (CR 709.5f).
pub const UNLOCK_EFFECT: &str = "room: unlock a locked door";
/// `Effect::Custom` name: "lock an unlocked door of [the Room]" (CR 709.5g).
pub const LOCK_EFFECT: &str = "room: lock an unlocked door";

/// "Lock or unlock a door of [a Room]", "unlock a locked door of ...", "lock an unlocked
/// door of ...": the player chooses a locked half to unlock (CR 709.5f) or an unlocked
/// half to lock (CR 709.5g) of each Room bound to `vars::AFFECTED`. A door that is
/// already unlocked can't be chosen to unlock, nor a locked one to lock. Returns false if
/// `name` isn't one of these effects.
pub fn custom_effect(g: &mut Game, name: &str, ctx: &crate::eval::Ctx) -> bool {
    let (may_lock, may_unlock) = match name {
        LOCK_OR_UNLOCK_EFFECT => (true, true),
        UNLOCK_EFFECT => (false, true),
        LOCK_EFFECT => (true, false),
        _ => return false,
    };
    if g.dirty {
        g.recompute();
    }
    let p = ctx.controller;
    let rooms: Vec<ObjectId> = ctx
        .vars
        .get(&crate::ability::vars::AFFECTED)
        .map(|v| v.iter().filter_map(|e| e.object()).collect())
        .unwrap_or_default();
    for id in rooms {
        if !g.is_live(id) || !has_halves(g, id) {
            continue;
        }
        let Some(card) = room_card(g, id) else {
            continue;
        };
        let u = unlocked(g, id);
        // (unlock?, half)
        let options: Vec<(bool, usize)> = (0..2)
            .filter_map(|h| match u[h] {
                false if may_unlock => Some((true, h)),
                true if may_lock => Some((false, h)),
                _ => None,
            })
            .collect();
        if options.is_empty() {
            continue;
        }
        let labels = options
            .iter()
            .map(|(un, h)| {
                let door = card.faces.get(*h).map_or("", |f| f.chars.name.as_str());
                format!("{} {door}", if *un { "Unlock" } else { "Lock" })
            })
            .collect();
        let k = g.ask_option(p, Some(id), "Choose a door", labels);
        let (un, h) = options[k.min(options.len() - 1)];
        if un {
            unlock(g, id, h, p);
        } else {
            lock(g, id, h);
        }
    }
    true
}
