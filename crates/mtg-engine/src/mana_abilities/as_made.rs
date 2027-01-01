//! What a payment costs the player who makes it, as making it on a copy of the game shows: what
//! each option of the question which payment is made ([`super::payments`]) says, and how dear it
//! is ([`super::price`]). So an option can be made, and does what it says: what one mana ability
//! takes may be what another planned with it counts, taps or needs.
//!
//! The player makes the default choices on the copy. Where they choose which of several objects
//! are taken, that's what's said ("sacrifice one of Blood Pet and Memnite"): they're asked the
//! same once the payment is really made.
//!
//! A payment costs the life paid and lost and the damage dealt to the player, energy, the counters
//! that costs remove and put, what's sacrificed, exiled and discarded, what's tapped and untapped
//! other than for its own mana, and what comes later of activating a mana ability
//! ([`super::later`]): what becomes of its permanent, unless that's given up too, and a token an
//! opponent gets. What the effects of mana abilities do besides isn't a cost: the counters they put
//! or remove, cards milled later, life others gain.

use super::later::{self, Later};
use super::*;
use crate::decision::{Answer, Decision};
use crate::events::{CounterOrigin, Event, MoveCause};
use crate::game::PendingTrigger;
use std::collections::BTreeSet;
use std::sync::mpsc::{channel, Sender};
use std::sync::{Arc, Mutex};

/// An object as far as a payment that takes it is concerned: two with the same characteristics
/// and state are the same.
#[derive(Clone, Debug)]
pub struct Thing {
    pub(super) key: Arc<str>,
    /// The object, as it was before the payment (`None` if it came to be meanwhile).
    pub(super) id: Option<ObjectId>,
    pub(super) name: String,
    pub(super) controller: PlayerId,
    /// Where it's taken from.
    pub(super) from: Zone,
    /// How many of these there are to choose from.
    pub(super) many: usize,
}

impl PartialEq for Thing {
    fn eq(&self, other: &Thing) -> bool {
        self.key == other.key
    }
}

/// What a payment does with an object.
#[derive(Clone, Debug, PartialEq)]
pub(super) enum How {
    Sacrifice,
    Exile,
    Discard,
    Tap,
    Untap,
    Remove(CounterKind),
    Put(CounterKind),
    Later(Later),
}

impl How {
    /// Whether the object is gone then.
    fn is_gone(&self) -> bool {
        matches!(self, How::Sacrifice | How::Exile | How::Discard)
    }

    /// Whether the object is the one it's done to, not what does something else.
    pub(super) fn is_done_to_it(&self) -> bool {
        *self != How::Later(Later::HelpsOpponent)
    }

    /// Whether that's nothing more for an object that's gone too.
    fn is_moot(&self) -> bool {
        self.is_done_to_it() && matches!(self, How::Tap | How::Later(_))
    }
}

/// A kind of thing a payment can cost.
#[derive(Clone, Debug, PartialEq)]
pub(super) enum What {
    /// Damage dealt (`damage`), or life lost, by the object of that name.
    Harm {
        by: Option<String>,
        damage: bool,
    },
    /// Life paid.
    Life,
    Energy,
    /// Cards exiled from the top of the library instead of life paid (Ashiok, Wicked Manipulator):
    /// not which.
    FromLibrary,
    /// Evidence that much collected (CR 701.59a): the player chooses the cards.
    Evidence(u32),
    /// Something done to one of these objects: the player chooses which.
    Does {
        how: How,
        to: Vec<Thing>,
    },
}

/// One of the things a payment costs, and how much of it.
#[derive(Clone, Debug, PartialEq)]
pub struct Part {
    pub(super) what: What,
    pub(super) n: u32,
}

/// The parts of a cost, each kind of thing once.
#[derive(Default)]
struct Parts(Vec<Part>);

impl Parts {
    fn add(&mut self, what: What, n: u32) {
        if n == 0 {
            return;
        }
        match self.0.iter_mut().find(|x| x.what == what) {
            Some(x) => x.n += n,
            None => self.0.push(Part { what, n }),
        }
    }
}

/// Whether a payment that costs `a` costs nothing that one that costs `b` doesn't: whatever the
/// player gives up for the second, they can choose to for the first.
pub(super) fn no_more(a: &[Part], b: &[Part]) -> bool {
    let within = |x: &Part| b.iter().any(|y| x.what == y.what && x.n <= y.n);
    let counted = |x: &&Part| !matches!(x.what, What::Does { .. });
    if !a.iter().filter(counted).all(within) {
        return false;
    }
    let (a, b) = (each_done(a), each_done(b));
    let fits = |i: usize, j: usize| {
        let ((how, one_of), (as_how, among)) = (a[i], b[j]);
        how == as_how && among.iter().all(|t| one_of.contains(t))
    };
    // (Each of the first's has one of the second's of its own: `whose` it is.)
    let mut whose = vec![None; b.len()];
    a.len() <= b.len()
        && (0..a.len()).all(|i| matched(i, &fits, &mut vec![false; b.len()], &mut whose))
}

/// What's done to objects, once for each.
fn each_done(parts: &[Part]) -> Vec<(&How, &Vec<Thing>)> {
    let done = parts.iter().filter_map(|x| match &x.what {
        What::Does { how, to } => Some(std::iter::repeat_n((how, to), x.n as usize)),
        _ => None,
    });
    done.flatten().collect()
}

/// Finds one that `fits` `i`, among those not `seen`, making room for it if need be.
fn matched(
    i: usize,
    fits: &dyn Fn(usize, usize) -> bool,
    seen: &mut [bool],
    whose: &mut [Option<usize>],
) -> bool {
    for j in 0..whose.len() {
        if !seen[j] && fits(i, j) {
            seen[j] = true;
            if whose[j].is_none_or(|k| matched(k, fits, seen, whose)) {
                whose[j] = Some(i);
                return true;
            }
        }
    }
    false
}

/// What matters of the object `id` to a player who would give it up: its characteristics and its
/// state.
fn key_of(g: &Game, id: ObjectId) -> String {
    let o = g.obj(id);
    let mut attached: Vec<&str> = attached(g, id).map(|a| a.chars.name.as_str()).collect();
    attached.sort_unstable();
    crate::ability::without_ability_uids(|| {
        format!(
            "{:?}",
            (
                (&o.chars, o.zone, o.is_token(), o.owner, o.controller),
                (&o.counters, o.tapped, o.face_down, o.damage, &attached),
                (
                    o.attached_to,
                    o.is_commander,
                    &o.choices,
                    combat_role(g, id)
                ),
                (o.is_creature() && o.summoning_sick, &o.goaded_by),
            )
        )
    })
}

/// What a player calls the object `id`.
fn plain_name(g: &Game, id: ObjectId) -> String {
    let o = g.obj(id);
    match (o.face_down, o.chars.name.is_empty()) {
        (false, false) => o.chars.name.to_string(),
        _ if o.is_creature() => "a face-down creature".into(),
        _ => "a face-down permanent".into(),
    }
}

/// The permanents attached to `id`.
pub(super) fn attached(g: &Game, id: ObjectId) -> impl Iterator<Item = &GameObject> {
    g.permanents()
        .filter(move |o| o.attached_to == Some(Entity::Object(id)))
}

/// Whether the creature `id` is attacking (`true`) or blocking.
pub(super) fn combat_role(g: &Game, id: ObjectId) -> Option<bool> {
    match g.is_attacking(id) {
        true => Some(true),
        false => g.is_blocking(id).then_some(false),
    }
}

/// A choice among objects made as a payment is: after how many events of the turn, the objects, and
/// how many of them are taken.
struct Choice {
    after: usize,
    of: Vec<ObjectId>,
    n: usize,
}

/// Makes the default choices, and tells of those among objects.
struct Telling(Sender<Choice>);

impl Agent for Telling {
    fn decide(&mut self, g: &Game, p: PlayerId, d: &Decision) -> Answer {
        if let Decision::ChooseEntities {
            candidates, min, ..
        } = d
        {
            let choice = Choice {
                after: events_so_far(g),
                of: candidates.iter().filter_map(|e| e.object()).collect(),
                n: *min as usize,
            };
            self.0.send(choice).ok();
        }
        PassiveAgent.decide(g, p, d)
    }
}

/// How many events there have been this turn, those not yet checked for triggers included.
fn events_so_far(g: &Game) -> usize {
    let new = g.events.iter();
    g.turn_events.len() + new.filter(|e| !matches!(e, Event::BatchBoundary)).count()
}

/// The mana ability `uid` of `source`, if it still has it.
fn mana_ability(g: &Game, (source, uid): (ObjectId, u64)) -> Option<&ActivatedAbility> {
    let of = g.obj(source).chars.abilities.iter().find(|a| a.uid == uid);
    match &of?.kind {
        AbilityKind::Activated(act) => Some(act),
        _ => None,
    }
}

/// The parts of its cost.
fn cost_parts(g: &Game, ability: (ObjectId, u64)) -> &[CostPart] {
    mana_ability(g, ability).map_or(&[], |act| &act.cost.parts)
}

/// How many events of the turn there had been, activations and triggers waiting, as a payment began
/// to be made.
struct Begun {
    events: usize,
    activated: usize,
    pending: usize,
}

/// A triggered ability that costs the player life ([`costs_life`]) resolves after so many events of
/// the turn, and its source.
type Harmed = (usize, ObjectId);

/// Something done to an object: `n` counters, or else once.
struct Done {
    how: How,
    id: ObjectId,
    from: Zone,
    n: u32,
    /// How many events of the turn there were before it.
    after: usize,
    /// The mana ability it was a cost of, and its source.
    cost_of: Option<(ObjectId, u64)>,
}

/// Something done to `n` of the objects `of`, which the player chooses: `chosen` by default, the
/// last of them for the choice `by`.
struct Chosen {
    how: How,
    from: Zone,
    by: Option<usize>,
    of: BTreeSet<ObjectId>,
    n: usize,
    chosen: Vec<ObjectId>,
}

impl Chosen {
    /// Whether whatever is chosen for this could be chosen for `other` too.
    fn within(&self, other: &Chosen) -> bool {
        (&self.how, self.from) == (&other.how, other.from) && self.of.is_subset(&other.of)
    }
}

/// What each object is to a player who would give it up ([`key_of`]) as a cost begins to be paid,
/// looked at once.
#[derive(Clone, Debug, Default)]
pub(super) struct Kinds(Arc<Mutex<HashMap<ObjectId, Arc<str>>>>);

impl Kinds {
    pub fn of(&self, g: &Game, id: ObjectId) -> Arc<str> {
        let mut known = self.0.lock().expect("not poisoned");
        let kind = known.entry(id).or_insert_with(|| key_of(g, id).into());
        kind.clone()
    }
}

/// The game that payments `p` could make are made on copies of.
pub(super) struct Before<'a> {
    g: &'a Game,
    p: PlayerId,
    harms: Vec<TapHarm<'a>>,
    kinds: Kinds,
}

impl<'a> Before<'a> {
    pub fn new(g: &'a Game, p: PlayerId, kinds: Kinds) -> Before<'a> {
        let harms = tap_harms(g);
        Before { g, p, harms, kinds }
    }

    /// What it costs to `make` a payment for a cost whose other parts take `life_needed`, and the
    /// price of that; `None` if it can't be made.
    pub fn cost_of(
        &self,
        life_needed: u32,
        make: impl FnOnce(&mut Game) -> Option<()>,
    ) -> Option<(Vec<Part>, Price)> {
        let (tell, told) = channel();
        let mut then = looking_ahead(self.g);
        let agent = |_| Box::new(Telling(tell.clone())) as Box<dyn Agent>;
        then.set_agents((0..then.players.len()).map(agent).collect());
        then.flush_events();
        let begun = Begun {
            events: then.turn_events.len(),
            activated: then.history.activated.len(),
            pending: then.pending_triggers.len(),
        };
        crate::costs_export::untracked(|| make(&mut then))?;
        then.flush_events();
        let choices: Vec<Choice> = told.try_iter().collect();
        let harmed = self.once_harmed(&mut then, begun.pending);
        Some(self.seen(&then, begun, choices, harmed, life_needed))
    }

    /// What has triggered as permanents were tapped, besides so many triggers `pending` before, and
    /// costs the player life resolves (City of Brass).
    fn once_harmed(&self, then: &mut Game, pending: usize) -> Vec<Harmed> {
        let harms = |t: &PendingTrigger| {
            let is_it = |(s, _, a, t2): &TapHarm| {
                (*s, a.uid) == (t.source, t.ability.uid) && costs_life(&t2.body.effect)
            };
            self.harms.iter().any(is_it)
        };
        let new = then.pending_triggers.split_off(pending);
        let mut harmed = Vec::new();
        for t in new.into_iter().filter(harms) {
            harmed.push((then.turn_events.len(), t.source));
            then.resolve_trigger_immediately(t);
            then.flush_events();
        }
        harmed
    }

    /// The object as it was before the payment: a card sacrificed for one of its costs is exiled
    /// from the graveyard for another. (Itself, if it came to be meanwhile.)
    fn before(&self, then: &Game, mut id: ObjectId) -> ObjectId {
        while !self.was_there(id) {
            match then.obj(id).prev {
                Some(prev) => id = prev,
                None => break,
            }
        }
        id
    }

    /// What has happened since it had `begun` costs the player.
    fn seen(
        &self,
        then: &Game,
        begun: Begun,
        mut choices: Vec<Choice>,
        harmed: Vec<Harmed>,
        life_needed: u32,
    ) -> (Vec<Part>, Price) {
        let (g, p) = (self.g, self.p);
        let name = |o: ObjectId| Some(then.obj(o).chars.name.to_string());
        let mut parts = Parts::default();
        let mut price = Price::default();
        let mut done: Vec<Done> = Vec::new();
        // The life lost otherwise than to damage or as it's paid, by which mana ability's effect.
        let mut lost: Vec<(Option<ObjectId>, i64)> = Vec::new();
        let mut gained = 0;
        let mut activated = then.history.activated.iter().skip(begun.activated);
        // Whose ability is resolving.
        let mut resolving = None;
        for (after, ev) in then.turn_events.iter().enumerate().skip(begun.events) {
            if let Some((_, by)) = harmed.iter().rfind(|(at, _)| *at == after) {
                resolving = Some(*by);
            }
            let mut lose = |n: i64| lost.push((resolving, n));
            let mut does = |how: How, id: ObjectId, from: Zone, n: u32| {
                done.push(Done {
                    how,
                    id,
                    from,
                    n,
                    after,
                    cost_of: None,
                })
            };
            let there = Zone::Battlefield;
            match ev {
                Event::AbilityActivated {
                    source,
                    is_mana: true,
                    ..
                } => {
                    let ability = activated.next().map(|(_, src, uid)| (*src, *uid));
                    let paid = done.iter_mut().rev().take_while(|d| d.cost_of.is_none());
                    paid.for_each(|d| d.cost_of = ability);
                    // (It's tapped or untapped for its own mana, if its cost has {T} or {Q}:
                    // Grand Architect's "Tap an untapped blue creature you control: Add
                    // {C}{C}." may take itself.)
                    let itself = |c: &CostPart| matches!(c, CostPart::Tap | CostPart::Untap);
                    if ability.is_some_and(|a| cost_parts(then, a).iter().any(itself)) {
                        let own =
                            |d: &Done| d.id == *source && matches!(d.how, How::Tap | How::Untap);
                        if let Some(k) = done.iter().rposition(own) {
                            let taps = done.remove(k).how == How::Tap;
                            let creature = then.obj(*source).is_creature();
                            price.creatures += usize::from(taps && creature);
                        }
                    }
                    let effect = ability.and_then(|a| mana_ability(then, a));
                    let o = then.obj(*source);
                    let later =
                        effect.map_or(Vec::new(), |a| later::of(then, p, o, a, &self.harms));
                    done.extend(later.into_iter().map(|later| Done {
                        how: How::Later(later),
                        id: *source,
                        from: there,
                        n: 1,
                        after,
                        cost_of: ability,
                    }));
                    resolving = Some(*source);
                }
                Event::Custom { name, .. } if name == crate::casting::MANA_ABILITY_RESOLVED => {
                    resolving = None;
                }
                Event::Custom {
                    name,
                    player: Some(q),
                    amount,
                    ..
                } if name == crate::life_totals::PAID_LIFE && *q == p => {
                    parts.add(What::Life, *amount as u32);
                    lose(-i64::from(*amount));
                }
                Event::LifeLost { player, amount } if *player == p => lose(i64::from(*amount)),
                Event::LifeGained { player, amount } if *player == p => gained += amount,
                Event::Damage {
                    source,
                    target: Entity::Player(q),
                    amount,
                    ..
                } if *q == p => {
                    let (by, damage) = (name(*source), true);
                    parts.add(What::Harm { by, damage }, *amount);
                    lose(-i64::from(*amount));
                }
                Event::Sacrificed { obj, player } if *player == p => {
                    does(How::Sacrifice, *obj, there, 1);
                }
                Event::Discarded { player, card, .. } if *player == p => {
                    does(How::Discard, *card, Zone::Hand(p), 1);
                }
                Event::ZoneChange {
                    old,
                    from,
                    to: Zone::Exile,
                    cause,
                    ..
                } if !matches!(cause, MoveCause::Sacrifice | MoveCause::Discard)
                    && [there, Zone::Hand(p), Zone::Graveyard(p)].contains(from) =>
                {
                    does(How::Exile, *old, *from, 1);
                }
                Event::ZoneChange {
                    from: Zone::Library(q),
                    to: Zone::Exile,
                    ..
                } if *q == p => parts.add(What::FromLibrary, 1),
                Event::Tapped { obj, .. } => does(How::Tap, *obj, there, 1),
                Event::Untapped { obj } if resolving.is_none() => does(How::Untap, *obj, there, 1),
                Event::CountersRemoved {
                    target, kind, n, ..
                } if resolving.is_none() => match target {
                    Entity::Object(o) => does(How::Remove(kind.clone()), *o, there, *n),
                    Entity::Player(q) if *q == p && kind == counters::ENERGY => {
                        parts.add(What::Energy, *n);
                    }
                    _ => {}
                },
                Event::CountersAdded {
                    target: Entity::Object(o),
                    kind,
                    n,
                    origin: CounterOrigin::Cost,
                    ..
                } => does(How::Put(kind.clone()), *o, there, *n),
                _ => {}
            }
        }
        while let Some(&(by, _)) = lost.first() {
            let (these, rest) = lost.into_iter().partition(|(x, _)| *x == by);
            lost = rest;
            let n: i64 = <Vec<(_, i64)>>::into_iter(these).map(|(_, n)| n).sum();
            let (by, damage) = (by.and_then(name), false);
            parts.add(What::Harm { by, damage }, n.max(0) as u32);
        }
        for x in &parts.0 {
            match x.what {
                What::Energy => price.otherwise += 1,
                _ => price.life += x.n,
            }
        }
        let instead = parts.0.iter().filter(|x| x.what == What::FromLibrary);
        let lost = price.life - instead.map(|x| x.n).sum::<u32>();
        price.lethal = lost > 0
            && i64::from(lost) + i64::from(life_needed)
                >= i64::from(g.player(p).life) + i64::from(gained);
        self.taken(then, done, &mut choices, &mut parts, &mut price);
        (parts.0, price)
    }

    /// What's `done` to objects, with the `choices` made: added to what a payment costs.
    fn taken(
        &self,
        then: &Game,
        done: Vec<Done>,
        choices: &mut [Choice],
        parts: &mut Parts,
        price: &mut Price,
    ) {
        let g = self.g;
        let is_gone = |o: ObjectId| {
            let gone = |d: &Done| d.how.is_gone() && self.before(then, d.id) == o;
            done.iter().any(gone)
        };
        for d in &done {
            let o = self.before(then, d.id);
            let there = d.from == Zone::Battlefield && self.was_there(o);
            match &d.how {
                how if how.is_moot() && is_gone(o) => {}
                How::Later(later) => price.add(Price::with(0, later.rank())),
                how if !how.is_gone() => price.otherwise += 1,
                _ if there && price::of_itself(g.obj(o)) == price::USES_UP => price.used_up += 1,
                _ => price.given_up += 1,
            }
        }
        let evidence: Vec<_> = done
            .iter()
            .filter(|d| self.evidence(then, d).is_some())
            .map(|d| (d.id, d.cost_of))
            .collect();
        // Which abilities the player chooses the evidence for, and the cards it may be.
        let (mut collected, mut from) = (Vec::new(), BTreeSet::new());
        // Each with those the player could choose for it, whatever they choose before.
        let mut some: Vec<Chosen> = Vec::new();
        let mut all: Vec<(How, ObjectId, Zone, u32)> = Vec::new();
        for d in done {
            let o = self.before(then, d.id);
            // (A card discarded is a new object by then.)
            let is_it = |x: &ObjectId| *x == d.id || Some(*x) == then.obj(d.id).prev;
            let by = |c: &Choice| c.after <= d.after && c.n > 0 && c.of.iter().any(is_it);
            let by = choices.iter().rposition(by);
            // (All of the cards that evidence may be collected from may be needed for it.)
            if let Some(n) = self.evidence(then, &d) {
                let among = |c: &&Choice| c.after <= d.after && c.of.iter().any(is_it);
                let cards = choices.iter().rfind(among).map_or(&[][..], |c| &c.of);
                let taken = |x: &&(ObjectId, Option<(ObjectId, u64)>)| x.1 == d.cost_of;
                if evidence.iter().filter(taken).count() >= cards.len() {
                    all.push((d.how, o, d.from, d.n));
                } else if collected.last() != Some(&d.cost_of) {
                    collected.push(d.cost_of);
                    from.extend(cards.iter().map(|x| self.before(then, *x)));
                    parts.add(What::Evidence(n), 1);
                }
                continue;
            }
            let mut of = BTreeSet::from([o]);
            if let Some(by) = by {
                choices[by].n -= 1;
                of.extend(choices[by].of.iter().map(|x| self.before(then, *x)));
            }
            if d.how == How::Exile && d.from != Zone::Battlefield {
                of.extend(from.iter().filter(|x| self.could_be(then, &d, **x)));
            }
            for s in &some {
                let other = by.is_none() || s.by != by;
                if other && (&s.how, s.from) == (&d.how, d.from) && s.of.len() > s.chosen.len() {
                    of.extend(s.chosen.iter().filter(|x| self.could_be(then, &d, **x)));
                }
            }
            if of.len() == 1 {
                all.push((d.how, o, d.from, d.n));
                continue;
            }
            let mut now = Chosen {
                how: d.how,
                from: d.from,
                by,
                of,
                n: 1,
                chosen: vec![o],
            };
            let same = |s: &&mut Chosen| {
                let once = by.is_some() && s.by == by && s.how == now.how;
                once || s.within(&now) && now.within(s)
            };
            match some.iter_mut().find(same) {
                Some(s) => {
                    s.by = by;
                    s.n += 1;
                    s.chosen.append(&mut now.chosen);
                }
                None => some.push(now),
            }
        }
        // Where there are no more of them than are taken, all are, whichever is chosen first.
        let as_many = |s: &Chosen, some: &[Chosen]| {
            let taken = some.iter().filter(|x| x.within(s)).map(|x| x.n);
            taken.sum::<usize>() >= s.of.len()
        };
        while let Some(k) = some.iter().position(|s| as_many(s, &some)) {
            let s = some.swap_remove(k);
            some.retain(|x| !x.within(&s));
            for x in some
                .iter_mut()
                .filter(|x| (&x.how, x.from) == (&s.how, s.from))
            {
                x.of.retain(|o| !s.of.contains(o));
            }
            all.extend(s.of.into_iter().map(|o| (s.how.clone(), o, s.from, 1)));
        }
        let is_gone = |o: ObjectId| all.iter().any(|(h, x, ..)| *x == o && h.is_gone());
        for (how, o, from, n) in &all {
            if how.is_moot() && is_gone(*o) {
                continue;
            }
            let to = vec![self.thing(then, *o, *from)];
            let how = how.clone();
            parts.add(What::Does { how, to }, *n);
        }
        for s in some {
            let mut to: Vec<Thing> = Vec::new();
            for o in s.of {
                let t = self.thing(then, o, s.from);
                match to.iter_mut().find(|x| **x == t) {
                    Some(x) => x.many += 1,
                    None => to.push(t),
                }
            }
            to.sort_by(|a, b| a.key.cmp(&b.key));
            let how = s.how;
            parts.add(What::Does { how, to }, s.n as u32);
        }
    }

    /// How much evidence the card exiled as `done` says is part of, if it is.
    fn evidence(&self, then: &Game, done: &Done) -> Option<u32> {
        let ability = done.cost_of.filter(|_| done.how == How::Exile)?;
        cost_parts(then, ability).iter().find_map(|c| match c {
            CostPart::CollectEvidence(n) => Some(*n),
            _ => None,
        })
    }

    /// Whether what's `done` for a mana ability's cost could have been done to `o` instead: "Sacrifice
    /// an artifact" to a Memnite that was sacrificed as a creature before.
    fn could_be(&self, then: &Game, done: &Done, o: ObjectId) -> bool {
        let Some(ability) = done.cost_of.filter(|_| self.was_there(o)) else {
            return false;
        };
        let ctx = Ctx::new(Some(self.before(then, ability.0)), self.p);
        cost_parts(then, ability).iter().any(|c| {
            let filter = match (c, &done.how) {
                (CostPart::Sacrifice { filter, .. }, How::Sacrifice)
                | (CostPart::Exile { filter, .. }, How::Exile)
                | (CostPart::Discard { filter, .. }, How::Discard)
                | (CostPart::TapUntapped { filter, .. }, How::Tap)
                | (CostPart::UntapTapped { filter, .. }, How::Untap) => filter,
                _ => return false,
            };
            self.g
                .matches(o, &crate::cost_order::anywhere(filter), &ctx)
        })
    }

    fn thing(&self, then: &Game, id: ObjectId, from: Zone) -> Thing {
        let there = self.was_there(id);
        let g = if there { self.g } else { then };
        let mut key = self.kinds.of(g, id);
        let o = g.obj(id);
        if o.zone != from {
            key = format!("{from:?} {key}").into();
        }
        Thing {
            key,
            id: there.then_some(id),
            name: plain_name(g, id),
            controller: o.controller,
            from,
            many: 1,
        }
    }

    fn was_there(&self, id: ObjectId) -> bool {
        (id.0 as usize) < self.g.objects.len()
    }
}
