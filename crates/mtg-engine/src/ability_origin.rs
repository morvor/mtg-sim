//! Which ability a count of uses is for ("Activate only once each turn", "This ability triggers
//! only once each turn", boast, exhaust): CR 602.5b–c, registers
//! `once-each-turn-the-same-ability-again` and
//! `once-each-turn-the-same-static-ability-grants-again`.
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
//! * The abilities the static ability of a copy gives are new for each copy effect, as that
//!   static ability is ([`renewed`]).
//!
//! The tables are shared by the whole process, like those the uids come from.

use crate::ability::*;
use crate::object::Characteristics;
use crate::types::ObjectId;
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

/// The cards of the keyword abilities [`of_card`] made.
static OF_CARD: OnceLock<Mutex<HashMap<u64, ObjectId>>> = OnceLock::new();
static ANY_OF_CARD: AtomicBool = AtomicBool::new(false);

/// Ability `a` of the card `card`, as had by an object with that card's full text (CR 612.6):
/// the same each time it has it from that card. Its link is the card's: the abilities had
/// together are linked to each other. (A static ability has no uses to count: it's left as it
/// is.)
fn of_card(a: &Ability, card: ObjectId) -> Ability {
    static CACHE: OnceLock<Mutex<HashMap<(u64, ObjectId), Ability>>> = OnceLock::new();
    if matches!(a.kind, AbilityKind::Static(_)) {
        return a.clone();
    }
    let cache = CACHE.get_or_init(Default::default);
    let mut cache = locked(cache);
    let entry = cache.entry((a.uid, card));
    let made = entry.or_insert_with(|| {
        let new = AbilityDef::with_link(a.kind.clone(), a.text.clone(), a.link);
        given(new.uid, a.uid, Giver::Card(card.0));
        if matches!(new.kind, AbilityKind::Keyword(_)) {
            locked(OF_CARD.get_or_init(Default::default)).insert(new.uid, card);
            ANY_OF_CARD.store(true, Ordering::Release);
        }
        new
    });
    made.clone()
}

/// The abilities in `c`, just taken from the card `card`, are the ones had from that card.
pub(crate) fn abilities_of_card(c: &mut Characteristics, card: ObjectId) {
    for a in c.abilities.iter_mut() {
        *a = of_card(a, card);
    }
}

/// The abilities `derived` that the keyword ability `keyword` stands for: those of the card, if
/// it's had from a card ([`of_card`]), as they're worked out by the keyword's words alone.
pub(crate) fn derived_of_card(keyword: &Ability, derived: Vec<Ability>) -> Vec<Ability> {
    if !ANY_OF_CARD.load(Ordering::Acquire) {
        return derived;
    }
    let card = locked(OF_CARD.get_or_init(Default::default))
        .get(&keyword.uid)
        .copied();
    match card {
        Some(card) => derived.iter().map(|d| of_card(d, card)).collect(),
        None => derived,
    }
}

/// `kind` for a new copy effect: if it's a static ability that gives abilities (Dionus, Elvish
/// Archdruid), it gives new ones, with uids of their own. `uid`: the copied ability's.
pub(crate) fn renewed(uid: u64, kind: &AbilityKind) -> AbilityKind {
    // The static abilities that have abilities in them, as data.
    static WITH_INNER: OnceLock<Mutex<HashMap<u64, Option<J>>>> = OnceLock::new();
    if !matches!(kind, AbilityKind::Static(_)) {
        return kind.clone();
    }
    let table = WITH_INNER.get_or_init(Default::default);
    let data = locked(table)
        .entry(uid)
        .or_insert_with(|| serde_json::to_value(kind).ok().filter(has_uid))
        .clone();
    let Some(mut data) = data else {
        return kind.clone();
    };
    renumber(&mut data, &mut HashMap::new());
    serde_json::from_value(data).unwrap_or_else(|_| kind.clone())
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
