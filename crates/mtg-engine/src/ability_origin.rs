//! Which ability a count of uses is for ("Activate only once each turn", "This ability triggers
//! only once each turn", boast, exhaust): CR 602.5b–c, registers
//! `once-each-turn-the-same-ability-again`, `once-each-turn-the-same-static-ability-grants-again`
//! and `ability-with-changed-text-is-the-same-ability`.
//!
//! An object counts the uses of each of its abilities by the ability's uid
//! ([`crate::object::GameObject::activations_this_turn`] and the maps beside it), which stays
//! the same while the ability is gone and comes back: a printed ability keeps its own, one an
//! effect gives has one for each giver and origin (`layers::acquired_ability`,
//! `ability_grants`), one of a copy effect one for each copy effect (`layers::copied_ability`).
//! Where a uid alone would say something else, this module does:
//!
//! * An ability whose text is changed (CR 612) has another uid, but is the same ability: its
//!   uses are counted under the uid it had before ([`counted_as`]). So are those of the ability
//!   a static ability gives with its text changed.
//! * The abilities an object has with "the full text of" a card are that card's
//!   ([`of_card`]): another card with the same name gives others.
//! * An exchange of text boxes gives each object new abilities ([`acquired_text`]).
//! * What the static ability of a copy, or one had with a card's text, gives is new for each copy
//!   effect or card, as that static ability is ([`renewed`]): the abilities it gives (Dionus,
//!   Elvish Archdruid), and what it lets a player do once each turn (Gisa and Geralf).
//!
//! So is everything else that's kept for an ability while its object has it: the modes chosen for
//! it (`modal_history`), its activations (exhaust, power-up), and that it has triggered on a
//! state (CR 603.8). The tables are shared by the whole process, like those the uids come from.

use crate::ability::*;
use crate::object::Characteristics;
use crate::types::{ObjectId, Timestamp};
use serde_json::Value as J;
use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Mutex, MutexGuard, OnceLock, RwLock};

/// The uids counted as another ability's: those of abilities with changed text.
static CHANGED: OnceLock<RwLock<HashMap<u64, u64>>> = OnceLock::new();
/// Whether there are any (there are none in most games).
static ANY_CHANGED: AtomicBool = AtomicBool::new(false);

/// A lock whatever happened to its last holder (the tables are never left half changed).
fn locked<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(|e| e.into_inner())
}

/// The uid under which the uses of the ability `uid` are counted.
pub fn counted_as(uid: u64) -> u64 {
    if !ANY_CHANGED.load(Ordering::Acquire) {
        return uid;
    }
    let table = CHANGED.get_or_init(Default::default);
    let table = table.read().unwrap_or_else(|e| e.into_inner());
    table.get(&uid).copied().unwrap_or(uid)
}

/// The ability `new` is the ability `old` with its text changed.
pub(crate) fn changed_text(new: u64, old: u64) {
    same_as(new, counted_as(old));
}

fn same_as(new: u64, first: u64) {
    if new == first {
        return;
    }
    let table = CHANGED.get_or_init(Default::default);
    let mut table = table.write().unwrap_or_else(|e| e.into_inner());
    table.insert(new, first);
    ANY_CHANGED.store(true, Ordering::Release);
}

/// What gives an object an ability made of another ([`given`]).
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) enum Giver {
    /// `layers::acquired_ability`: the object whose effect gives it, and its link.
    Effect(u32, u16),
    /// `ability_grants`: the object whose effect gives it, the object it's from, its link, and
    /// how often it may be activated.
    AbilitiesOf(u32, u32, u16, Option<u32>),
    /// [`of_card`].
    Card(u32),
}

/// The ability `new` has just been made of the ability `of` for `giver`: it's the one this giver
/// makes of the same ability with other text, if it made that before.
pub(crate) fn given(new: u64, of: u64, giver: Giver) {
    static FIRST: OnceLock<Mutex<HashMap<(u64, Giver), u64>>> = OnceLock::new();
    let first = FIRST.get_or_init(Default::default);
    let first = *locked(first).entry((counted_as(of), giver)).or_insert(new);
    same_as(new, first);
}

/// Ability `a` of the card `card`, as had by an object with that card's full text (CR 612.6):
/// the same each time it has it from that card. Its link is the card's: the abilities had
/// together are linked to each other. (A keyword has no uses to count, nor has a static ability
/// in which nothing is counted: they're left as they are.)
fn of_card(a: &Ability, card: ObjectId) -> Ability {
    static CACHE: OnceLock<Mutex<HashMap<(u64, ObjectId), Ability>>> = OnceLock::new();
    let cache = CACHE.get_or_init(Default::default);
    if let Some(made) = locked(cache).get(&(a.uid, card)) {
        return made.clone();
    }
    let kind = match &a.kind {
        AbilityKind::Keyword(_) => None,
        AbilityKind::Static(_) => renewed_static(a, &format!("card {}", card.0)),
        kind => Some(kind.clone()),
    };
    let made = kind.map_or_else(
        || a.clone(),
        |kind| {
            let new = AbilityDef::with_link(kind, a.text.clone(), a.link);
            given(new.uid, a.uid, Giver::Card(card.0));
            new
        },
    );
    // (The first one made, if another thread made one meanwhile.)
    let mut cache = locked(cache);
    cache.entry((a.uid, card)).or_insert(made).clone()
}

/// The abilities in `c`, just taken from the card `card`, are the ones had from that card.
pub(crate) fn abilities_of_card(c: &mut Characteristics, card: ObjectId) {
    for a in c.abilities.iter_mut() {
        *a = of_card(a, card);
    }
}

/// The abilities of an object's rules text, as another object gets them from the effect that began
/// at `began` and exchanges their text boxes (CR 612.5): acquired from it, they're others than
/// those it has with the same words (CR 602.5c).
pub(crate) fn acquired_text(abilities: &[Ability], began: Timestamp) -> Vec<Ability> {
    let acquired = |a: &Ability| {
        let kind = match &a.kind {
            AbilityKind::Keyword(_) => None,
            AbilityKind::Static(_) => renewed_static(a, &format!("text {began:?}")),
            kind => Some(kind.clone()),
        };
        kind.map_or_else(
            || a.clone(),
            |kind| AbilityDef::with_link(kind, a.text.clone(), a.link),
        )
    };
    abilities.iter().map(acquired).collect()
}

/// The kind of the ability `a` for the copy effect numbered `effect`: what's counted in a static
/// ability is counted anew ([`renewed_static`]).
pub(crate) fn renewed(a: &AbilityDef, effect: u32) -> AbilityKind {
    renewed_static(a, &format!("copy {effect}")).unwrap_or_else(|| a.kind.clone())
}

/// The kind of the static ability `a` for an object that has it anew, by `what`: the abilities
/// it gives (Dionus, Elvish Archdruid) are new ones, with uids of their own, and what it lets a
/// player do once each turn (Gisa and Geralf) hasn't been done. None if there's neither in it.
fn renewed_static(a: &AbilityDef, what: &str) -> Option<AbilityKind> {
    // The static abilities that have abilities in them, as data.
    static WITH_INNER: OnceLock<Mutex<HashMap<u64, Option<J>>>> = OnceLock::new();
    let AbilityKind::Static(s) = &a.kind else {
        return None;
    };
    let data = locked(WITH_INNER.get_or_init(Default::default))
        .entry(a.uid)
        .or_insert_with(|| serde_json::to_value(&a.kind).ok().filter(has_uid))
        .clone();
    let given_anew = data.and_then(|mut data| {
        renumber(&mut data, &mut HashMap::new());
        serde_json::from_value(data).ok()
    });
    let once = crate::kw::once_each_turn_cast::of_its_own(s, what);
    match (given_anew, once) {
        (None, None) => None,
        (Some(kind), None) => Some(kind),
        (None, Some(condition)) => {
            let mut s = s.clone();
            s.condition = Some(condition);
            Some(AbilityKind::Static(s))
        }
        (Some(AbilityKind::Static(mut s)), Some(condition)) => {
            s.condition = Some(condition);
            Some(AbilityKind::Static(s))
        }
        (Some(kind), Some(_)) => Some(kind),
    }
}

fn has_uid(v: &J) -> bool {
    match v {
        J::Object(m) => m.contains_key("uid") || m.values().any(has_uid),
        J::Array(a) => a.iter().any(has_uid),
        _ => false,
    }
}

/// Gives each ability in `v` a new uid.
fn renumber(v: &mut J, new: &mut HashMap<u64, u64>) {
    match v {
        J::Object(m) => {
            for (k, v) in m.iter_mut() {
                match v.as_u64().filter(|_| k == "uid") {
                    Some(old) => *v = J::from(*new.entry(old).or_insert_with(next_ability_uid)),
                    None => renumber(v, new),
                }
            }
        }
        J::Array(a) => a.iter_mut().for_each(|v| renumber(v, new)),
        _ => {}
    }
}
