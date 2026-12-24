//! Players and objects an ability notes for the abilities linked to it (CR 607.1,
//! 607.2e): what the first ability affected, which the second refers to ("When ~ enters,
//! target player loses 6 life. When ~ leaves the battlefield, that player gains 6 life.",
//! Laquatus's Champion), or what a player chose ("Pay 1 life: Choose a creature card exiled
//! with ~. ~ has all activated and triggered abilities of the last chosen card.", Koh, the
//! Face Stealer).
//!
//! * [`Effect::NoteLinked`] records the selected players and objects for the source and
//!   the link id of the resolving ability, as it resolves: an ability that never resolves
//!   (countered, or all its targets illegal) affected no one (CR 607.1).
//! * [`PlayerRef::LinkedNoted`] and [`Sel::LinkedNoted`] read them for the source and link
//!   of the ability being evaluated. The players of a linked noting ability that is still
//!   on the stack are its current targets ("the player who gains 6 life is the player who
//!   was the target of the first ability (or, if that ability is still on the stack, the
//!   player who is its target)").
//! * The notes belong to the object (CR 400.7): a permanent that leaves the battlefield and
//!   returns is a new object with no notes. A noted object that has since changed zones is
//!   a new object the note doesn't find.
//!
//! # The linked-object store
//!
//! Besides those notes, [`LinkedNotes`] keeps **records**: rows of [`Noted`] items
//! (objects, players, numbers, turns, names, counters) under a [`LinkKey`], the memory
//! of an ability's linked abilities (CR 607.1, 607.2e: "the noted number and kind of
//! counters", "the card with the noted name", "a land that a mire counter was put onto
//! with ~") or of a named rule implemented in code that must remember what happened
//! earlier in the game ("creatures that could have attacked this turn"). Records keyed by
//! an ability belong to that object and move with it only as notes do ([`carry`]); a
//! noted object is the object it was (CR 400.7), and [`followed`] finds the permanent a
//! noted spell became (CR 400.7a–d), the one zone change after which a noted object is
//! still found.

use crate::ability::*;
use crate::eval::Ctx;
use crate::game::Game;
use crate::object::StackKind;
use crate::types::*;
use std::collections::BTreeMap;

/// Whose memory a record of the linked-object store is.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum LinkKey {
    /// The linked abilities of an object (CR 607.1): the source and the link id.
    Ability(ObjectId, u16),
    /// A rule implemented in code under this name (a named custom behavior, a keyword's
    /// rule): what it must remember of the game so far.
    Rule(smol_str::SmolStr),
}

impl LinkKey {
    /// [`LinkKey::Rule`] for `name`.
    pub fn rule(name: &str) -> Self {
        LinkKey::Rule(name.into())
    }
}

/// One item of a record (CR 607.2e: what an ability noted).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Noted {
    Object(ObjectId),
    Player(PlayerId),
    Number(i64),
    /// A turn number.
    Turn(u32),
    /// An ability.
    Ability {
        uid: u64,
    },
    Name(smol_str::SmolStr),
    /// The number and kind of counters (CR 122).
    Counters(Vec<(CounterKind, u32)>),
}

impl Noted {
    pub fn object(&self) -> Option<ObjectId> {
        match self {
            Noted::Object(o) => Some(*o),
            _ => None,
        }
    }
    pub fn player(&self) -> Option<PlayerId> {
        match self {
            Noted::Player(p) => Some(*p),
            _ => None,
        }
    }
    pub fn number(&self) -> Option<i64> {
        match self {
            Noted::Number(n) => Some(*n),
            _ => None,
        }
    }
    pub fn ability(&self) -> Option<u64> {
        match self {
            Noted::Ability { uid } => Some(*uid),
            _ => None,
        }
    }
    pub fn turn(&self) -> Option<u32> {
        match self {
            Noted::Turn(t) => Some(*t),
            _ => None,
        }
    }
    pub fn name(&self) -> Option<&str> {
        match self {
            Noted::Name(n) => Some(n),
            _ => None,
        }
    }
    pub fn counters(&self) -> Option<&[(CounterKind, u32)]> {
        match self {
            Noted::Counters(c) => Some(c),
            _ => None,
        }
    }
}

/// A row of noted items.
pub type Record = Vec<Noted>;

/// The notes, by source object and link id, and the records of the linked-object store.
#[derive(Clone, Debug, Default)]
pub struct LinkedNotes {
    notes: BTreeMap<(ObjectId, u16), Vec<Entity>>,
    records: BTreeMap<LinkKey, Vec<Record>>,
    /// The copiable values a static copy effect of a source locked in for an object it
    /// copies ("Enchanted creature is a copy of the chosen creature", CR 707.2; see
    /// `static_copy.rs`), by source and copied object.
    pub(crate) copy_values:
        BTreeMap<(ObjectId, ObjectId), std::sync::Arc<crate::object::Characteristics>>,
}

impl LinkedNotes {
    /// The links notes are kept for (on any object).
    pub(crate) fn links(&self) -> impl Iterator<Item = u16> + '_ {
        self.notes
            .keys()
            .map(|(_, l)| *l)
            .chain(self.records.keys().filter_map(|k| match k {
                LinkKey::Ability(_, l) => Some(*l),
                LinkKey::Rule(_) => None,
            }))
    }

    /// The records kept under `key`, oldest first.
    pub fn records(&self, key: &LinkKey) -> &[Record] {
        self.records.get(key).map_or(&[], Vec::as_slice)
    }

    /// Every key with records, with its records.
    pub fn all_records(&self) -> impl Iterator<Item = (&LinkKey, &[Record])> {
        self.records.iter().map(|(k, v)| (k, v.as_slice()))
    }

    /// Adds `rec` under `key` (after the others).
    pub fn push(&mut self, key: LinkKey, rec: Record) {
        self.records.entry(key).or_default().push(rec);
    }

    /// Adds `rec` under `key` unless an equal record is kept there already.
    pub fn insert(&mut self, key: LinkKey, rec: Record) {
        let v = self.records.entry(key).or_default();
        if !v.contains(&rec) {
            v.push(rec);
        }
    }

    /// Keeps only the records under `key` for which `f` is true.
    pub fn retain(&mut self, key: &LinkKey, f: impl FnMut(&Record) -> bool) {
        if let Some(v) = self.records.get_mut(key) {
            v.retain(f);
            if v.is_empty() {
                self.records.remove(key);
            }
        }
    }

    /// Whether `rec` is kept under `key`.
    pub fn contains(&self, key: &LinkKey, rec: &[Noted]) -> bool {
        self.records(key).iter().any(|r| r.as_slice() == rec)
    }
}

/// The object `id` (a noted object) is now, for an effect that noted it: `id` itself while
/// it hasn't moved, or the permanent a noted permanent spell became as it resolved
/// (CR 400.7a–d: effects that applied to the spell continue to apply to that permanent,
/// and its abilities can refer to the spell). `None` once it has moved anywhere else, or
/// moved again since: a new object the note doesn't find (CR 400.7). (An effect that moved
/// an object to a public zone can find it there, CR 400.7j, but only that effect, which
/// keeps the new object itself; this doesn't follow such moves for anyone else.)
pub fn followed(g: &Game, id: ObjectId) -> Option<ObjectId> {
    let o = g.try_obj(id)?;
    let Some(next) = o.next else {
        return Some(id);
    };
    let n = g.try_obj(next)?;
    let became_permanent =
        o.zone == crate::object::Zone::Stack && n.zone == crate::object::Zone::Battlefield;
    (n.next.is_none() && became_permanent).then_some(next)
}

/// [`Effect::NoteLinked`]: notes what `what` selects for the abilities linked to the
/// resolving one.
pub fn exec(g: &mut Game, what: &Sel, replace: bool, ctx: &mut Ctx) {
    let Some(src) = ctx.source else {
        return;
    };
    let found = g.resolve_sel(what, ctx);
    let notes = g.linked_notes.notes.entry((src, ctx.link)).or_default();
    if replace {
        notes.clear();
    }
    for e in found {
        if !notes.contains(&e) {
            notes.push(e);
        }
    }
}

/// The notes made for `old` (an object about to enter the battlefield, as replacement
/// effects modify how it enters, CR 614.12a) become the notes of `new`, the permanent.
pub fn carry(g: &mut Game, old: ObjectId, new: ObjectId) {
    let keys: Vec<(ObjectId, u16)> = g
        .linked_notes
        .notes
        .keys()
        .filter(|(o, _)| *o == old)
        .copied()
        .collect();
    for k in keys {
        if let Some(v) = g.linked_notes.notes.remove(&k) {
            g.linked_notes.notes.insert((new, k.1), v);
        }
    }
    let keys: Vec<LinkKey> = g
        .linked_notes
        .records
        .keys()
        .filter(|k| matches!(k, LinkKey::Ability(o, _) if *o == old))
        .cloned()
        .collect();
    for k in keys {
        if let (Some(v), LinkKey::Ability(_, l)) = (g.linked_notes.records.remove(&k), &k) {
            g.linked_notes.records.insert(LinkKey::Ability(new, *l), v);
        }
    }
}

/// The selections of the [`Effect::NoteLinked`] instructions of an effect that refer only
/// to its targets (and so are known while it waits on the stack).
fn target_notes(e: &Effect, out: &mut Vec<Sel>) {
    match e {
        Effect::NoteLinked { what, .. } if refers_to_targets(what) => out.push(what.clone()),
        Effect::Seq(v) => v.iter().for_each(|x| target_notes(x, out)),
        _ => {}
    }
}

fn refers_to_targets(s: &Sel) -> bool {
    match s {
        Sel::Target(_) | Sel::AllTargets => true,
        Sel::Players(PlayerRef::Target(_)) => true,
        Sel::Union(v) => v.iter().all(refers_to_targets),
        _ => false,
    }
}

/// What the linked abilities of the ability being evaluated (`ctx`'s source and link)
/// noted, and the targets of such abilities still on the stack.
pub fn noted(g: &Game, ctx: &Ctx) -> Vec<Entity> {
    let Some(src) = ctx.source else {
        return vec![];
    };
    let mut out = g
        .linked_notes
        .notes
        .get(&(src, ctx.link))
        .cloned()
        .unwrap_or_default();
    for &id in &g.stack {
        if Some(id) == ctx.stack_obj {
            continue;
        }
        let Some(si) = g.obj(id).stack.as_deref() else {
            continue;
        };
        let (source, ability) = match &si.kind {
            StackKind::Activated { source, ability } | StackKind::Triggered { source, ability } => {
                (*source, ability)
            }
            StackKind::Spell => continue,
        };
        if source != src || ability.link != ctx.link {
            continue;
        }
        let body = match &ability.kind {
            AbilityKind::Activated(a) => &a.body,
            AbilityKind::Triggered(t) => &t.body,
            _ => continue,
        };
        let mut sels = Vec::new();
        target_notes(&body.effect, &mut sels);
        if sels.is_empty() || body.modal.is_some() {
            continue;
        }
        let mut c = g.stack_ctx(id);
        c.targets = si
            .chosen
            .first()
            .map(|cm| cm.targets.clone())
            .unwrap_or_default();
        for s in sels {
            for e in g.eval_sel(&s, &c) {
                if !out.contains(&e) {
                    out.push(e);
                }
            }
        }
    }
    out
}

/// The objects noted for `src`'s abilities with link `link`, including those that have
/// since changed zones (their last known information).
pub fn noted_objects(g: &Game, src: ObjectId, link: u16) -> Vec<ObjectId> {
    g.linked_notes
        .notes
        .get(&(src, link))
        .map(|v| v.iter().filter_map(|e| e.object()).collect())
        .unwrap_or_default()
}

/// [`PlayerRef::LinkedNoted`]: the noted players.
pub fn players(g: &Game, ctx: &Ctx) -> Vec<PlayerId> {
    noted(g, ctx)
        .into_iter()
        .filter_map(|e| match e {
            Entity::Player(p) => Some(p),
            Entity::Object(_) => None,
        })
        .collect()
}

/// [`Sel::LinkedNoted`]: the noted players, and the noted objects that are still the same
/// objects (CR 400.7).
pub fn entities(g: &Game, ctx: &Ctx) -> Vec<Entity> {
    noted(g, ctx)
        .into_iter()
        .filter(|e| match e {
            Entity::Object(o) => g.obj(*o).next.is_none(),
            Entity::Player(_) => true,
        })
        .collect()
}

/// The linked-object store's rule recording the cards "note the name of [card]" noted
/// (records `[card as it was noted]`), read by [`Sel::NotedCard`] for the object each
/// became.
pub const NOTED_CARDS: &str = "noted cards";

/// [`Sel::NotedCard`]: the noted cards (as they were noted) that became the source by
/// their next zone change.
pub fn noted_card(g: &Game, ctx: &Ctx) -> Vec<Entity> {
    let Some(src) = ctx.source else {
        return vec![];
    };
    g.linked_notes
        .records(&LinkKey::rule(NOTED_CARDS))
        .iter()
        .filter_map(|r| r.first().and_then(Noted::object))
        .filter(|o| g.try_obj(*o).is_some_and(|x| x.next == Some(src)))
        .map(Entity::Object)
        .collect()
}
