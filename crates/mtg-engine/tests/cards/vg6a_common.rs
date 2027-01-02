//! Helpers for the `vg6a_*` structure-coverage tests (item `verified-gap-6`): triggered
//! abilities that return things, or put or remove counters other than +1/+1 counters. Most
//! cases count the abilities that trigger for an event exactly (a near miss: none), check
//! exactly what was offered, and then compare the whole game before and after the ability
//! resolves with [`does`]: every object and player it changed, and none it didn't.

#![allow(dead_code)]

pub use super::vg4a_common::{fork, last_modes, left_to, modes, modes_asked};
pub use super::vg4f_common::crown;
pub use super::vg4i_common::{clear_stack, counter_it};
pub use super::vg6_common::*;
use std::collections::BTreeMap;

/// A difference between two moments of a game.
#[derive(Clone, Debug, PartialEq)]
pub enum Ch {
    /// The object went to that zone (back to the same zone, too).
    To(ObjectId, Zone),
    /// That many more counters of that kind on it; on what entered the battlefield, all.
    Ctr(ObjectId, &'static str, i32),
    /// It's tapped now (what entered: it entered tapped).
    Taps(ObjectId),
    Untaps(ObjectId),
    /// That player controls it now (what entered: not its owner).
    Under(ObjectId, PlayerId),
    /// Its power and toughness now.
    Pt(ObjectId, i32, i32),
    /// It has that keyword now.
    Gains(ObjectId, K),
    Loses(ObjectId, K),
    /// It's attached to that object now, or to nothing.
    On(ObjectId, Option<ObjectId>),
    /// That much more damage is marked on it.
    Dmg(ObjectId, i32),
    /// The player's life total changed by that much.
    Life(PlayerId, i32),
    /// The player got that many counters of that kind.
    Has(PlayerId, &'static str, i32),
    /// The player tapped that many lands for mana.
    Paid(PlayerId, i32),
    /// The player drew that many cards of no name (the library's filler).
    Draws(PlayerId, i32),
    /// The player milled that many cards of no name (the library's filler).
    Mills(PlayerId, i32),
    /// The player shuffled their library.
    Shuffles(PlayerId),
    /// The player's library is in another order.
    Reorders(PlayerId),
    /// The card was revealed.
    Shows(ObjectId),
    /// The player got that many new tokens.
    Tokens(PlayerId, i32),
    /// The player was asked a yes/no question ("you may", "unless").
    Asks(PlayerId),
    /// A player other than P0 chose among objects or options.
    Picks(PlayerId),
    /// The player looked at that many cards to scry or surveil.
    Scries(PlayerId, usize),
    Surveils(PlayerId, usize),
    /// It entered attacking.
    Attacks(ObjectId),
    /// The Ring tempted the player.
    Tempts(PlayerId),
}
pub use Ch::*;

const KINDS: [&str; 47] = [
    "+1/+1",
    "-1/-1",
    "loyalty",
    "lore",
    "time",
    "charge",
    "finality",
    "burden",
    "stun",
    "slime",
    "oil",
    "flying",
    "menace",
    "indestructible",
    "trample",
    "lifelink",
    "vigilance",
    "first strike",
    "double strike",
    "deathtouch",
    "hexproof",
    "reach",
    "haste",
    "shield",
    "acorn",
    "blaze",
    "doom",
    "delay",
    "charge",
    "unity",
    "force",
    "bounty",
    "spite",
    "poison",
    "energy",
    "experience",
    "rad",
    "defense",
    "verse",
    "age",
    "page",
    "depletion",
    "pain",
    "shred",
    "fuse",
    "rejection",
    "+0/+1",
];

/// The kind of counter as a text of the list above.
fn kind(k: &str) -> &'static str {
    let known = KINDS.into_iter().find(|x| *x == k);
    known.unwrap_or_else(|| panic!("add {k:?} to KINDS"))
}

#[derive(Clone)]
struct Was {
    id: ObjectId,
    zone: Zone,
    filler: bool,
    land: bool,
    controller: PlayerId,
    tapped: bool,
    attached: Option<ObjectId>,
    damage: i32,
    pt: (i32, i32),
    kws: Vec<K>,
    counters: BTreeMap<String, u32>,
}

/// A moment of a game, to compare a later one with.
pub struct Snap {
    objs: Vec<Was>,
    lives: Vec<i32>,
    counters: Vec<BTreeMap<String, u32>>,
    libraries: Vec<Vec<ObjectId>>,
    events: usize,
    asked: usize,
    turn: u32,
    ring: Vec<u32>,
}

fn kws(o: &mtg_engine::object::GameObject) -> Vec<K> {
    let mut v: Vec<K> = o.chars.keywords().map(|k| k.kind).collect();
    v.sort();
    v.dedup();
    v
}

fn strings<X: ToString>(m: &BTreeMap<X, u32>) -> BTreeMap<String, u32> {
    m.iter()
        .filter(|(_, n)| **n > 0)
        .map(|(k, n)| (k.to_string(), *n))
        .collect()
}

fn was(t: &TestGame, id: ObjectId) -> Was {
    let o = t.g.obj(id);
    Was {
        id,
        zone: o.zone,
        filler: o.chars.name == "Filler",
        land: o.is(CardType::Land),
        controller: o.controller,
        tapped: o.tapped,
        attached: match o.attached_to {
            Some(Entity::Object(x)) => Some(x),
            _ => None,
        },
        damage: o.damage as i32,
        pt: (o.power(), o.toughness()),
        kws: kws(o),
        counters: strings(&o.counters),
    }
}

/// Every counter kind of either, with how many more there are in `b`.
fn more(a: &BTreeMap<String, u32>, b: &BTreeMap<String, u32>) -> Vec<(&'static str, i32)> {
    let n = |m: &BTreeMap<String, u32>, k: &str| m.get(k).copied().unwrap_or(0) as i32;
    let mut all: Vec<&String> = a.keys().chain(b.keys()).collect();
    all.sort();
    all.dedup();
    all.into_iter()
        .map(|k| (kind(k), n(b, k) - n(a, k)))
        .filter(|(_, d)| *d != 0)
        .collect()
}

impl Snap {
    pub fn of(t: &mut TestGame) -> Snap {
        t.g.recompute();
        let mut ids: Vec<ObjectId> = vec![];
        for p in &t.g.players {
            ids.extend(p.library.iter().chain(&p.hand).chain(&p.graveyard));
        }
        ids.extend(t.g.battlefield.iter().chain(&t.g.exile).chain(&t.g.command));
        let spell = |id: &&ObjectId| t.g.obj(**id).card.is_some();
        ids.extend(t.g.stack.iter().filter(spell));
        Snap {
            objs: ids.into_iter().map(|id| was(t, id)).collect(),
            lives: t.g.players.iter().map(|p| p.life).collect(),
            counters: t.g.players.iter().map(|p| strings(&p.counters)).collect(),
            libraries: t.g.players.iter().map(|p| p.library.clone()).collect(),
            events: t.g.turn_events.len(),
            asked: t.asked().len(),
            turn: t.g.turn.number,
            ring: t.g.players.iter().map(|p| p.ring_level as u32).collect(),
        }
    }

    /// What is different now.
    fn changes(&self, t: &mut TestGame) -> Vec<Ch> {
        t.g.recompute();
        let mut out = vec![];
        let n = t.g.players.len();
        let ps: Vec<PlayerId> = (0..n as u8).map(PlayerId).collect();
        let (mut paid, mut drew, mut milled) = (vec![0; n], vec![0; n], vec![0; n]);
        for w in &self.objs {
            let id = t.g.current(w.id);
            let o = t.g.obj(id);
            let now = was(t, id);
            let (on, bf) = (w.zone == Zone::Battlefield, now.zone == Zone::Battlefield);
            let library = matches!(w.zone, Zone::Library(_));
            let moved = now.zone != w.zone || id != w.id && !library;
            match (w.zone, now.zone) {
                (Zone::Library(p), Zone::Hand(q)) if w.filler && p == q => drew[p.idx()] += 1,
                (Zone::Library(p), Zone::Graveyard(q)) if w.filler && p == q => {
                    milled[p.idx()] += 1
                }
                _ if moved => out.push(To(w.id, now.zone)),
                _ => {}
            }
            if !bf || o.is_token() && !t.g.is_live(id) {
                if !moved && (w.zone == Zone::Exile || w.zone == Zone::Command) {
                    out.extend(
                        more(&w.counters, &now.counters)
                            .into_iter()
                            .map(|(k, d)| Ctr(w.id, k, d)),
                    );
                }
                if now.zone == Zone::Exile && moved {
                    assert!(!o.face_down, "it was exiled face up");
                    out.extend(
                        more(&BTreeMap::new(), &now.counters)
                            .into_iter()
                            .map(|(k, d)| Ctr(w.id, k, d)),
                    );
                }
                continue;
            }
            let fresh = moved || !on;
            let none = BTreeMap::new();
            let had = if fresh { &none } else { &w.counters };
            out.extend(
                more(had, &now.counters)
                    .into_iter()
                    .map(|(k, d)| Ctr(w.id, k, d)),
            );
            let (tapped, ctl) = if fresh {
                (false, o.owner)
            } else {
                (w.tapped, w.controller)
            };
            match (tapped, now.tapped) {
                (false, true) if now.land && !fresh => paid[now.controller.idx()] += 1,
                (false, true) => out.push(Taps(w.id)),
                (true, false) => out.push(Untaps(w.id)),
                _ => {}
            }
            if now.controller != ctl {
                out.push(Under(w.id, now.controller));
            }
            let before = if fresh { None } else { w.attached };
            let cur = |x: Option<ObjectId>| x.map(|x| t.g.current(x));
            if cur(before) != cur(now.attached) {
                out.push(On(w.id, now.attached));
            }
            if fresh {
                assert!(!o.face_down, "it entered face up");
                if t.g.is_attacking(id) {
                    out.push(Attacks(w.id));
                }
                continue;
            }
            if now.pt != w.pt {
                out.push(Pt(w.id, now.pt.0, now.pt.1));
            }
            if now.damage != w.damage {
                out.push(Dmg(w.id, now.damage - w.damage));
            }
            let gained = now.kws.iter().filter(|k| !w.kws.contains(k));
            out.extend(gained.map(|k| Gains(w.id, *k)));
            let lost = w.kws.iter().filter(|k| !now.kws.contains(k));
            out.extend(lost.map(|k| Loses(w.id, *k)));
        }
        let same_turn = t.g.turn.number == self.turn;
        let from = if same_turn { self.events } else { 0 };
        for p in ps {
            let i = p.idx();
            let pl = &t.g.players[i];
            for _ in self.ring[i]..pl.ring_level as u32 {
                out.push(Tempts(p));
            }
            let mut push = |n: i32, c: fn(PlayerId, i32) -> Ch| {
                if n != 0 {
                    out.push(c(p, n));
                }
            };
            push(pl.life - self.lives[i], Life);
            push(paid[i], Paid);
            push(drew[i], Draws);
            push(milled[i], Mills);
            let known = |x: &&ObjectId| self.objs.iter().any(|w| t.g.current(w.id) == **x);
            let new =
                t.g.battlefield
                    .iter()
                    .filter(|x| t.g.obj(**x).is_token() && !known(x));
            push(
                new.filter(|x| t.g.obj(**x).controller == p).count() as i32,
                Tokens,
            );
            let c = more(&self.counters[i], &strings(&pl.counters));
            out.extend(c.into_iter().map(|(k, d)| Has(p, k, d)));
            let is = |e: &&Event| matches!(e, Event::Shuffled { player } if *player == p);
            let n = t.g.turn_events[from..].iter().filter(is).count();
            out.extend((0..n).map(|_| Shuffles(p)));
            let here = |x: &ObjectId| t.g.obj(*x).zone == Zone::Library(p);
            let old: Vec<_> = self.libraries[i]
                .iter()
                .map(|x| t.g.current(*x))
                .filter(here)
                .collect();
            let now: Vec<_> = pl
                .library
                .iter()
                .copied()
                .filter(|x| old.contains(x))
                .collect();
            if n == 0 && old != now {
                out.push(Reorders(p));
            }
        }
        let mut shown = vec![];
        for e in &t.g.turn_events[from..] {
            if let Event::Custom {
                name, obj: Some(o), ..
            } = e
            {
                if name == mtg_engine::reveal::REVEALED && !shown.contains(o) {
                    shown.push(*o);
                }
            }
        }
        out.extend(shown.into_iter().map(Shows));
        for (p, d) in &t.asked()[self.asked..] {
            match d {
                Decision::YesNo { .. } => out.push(Asks(*p)),
                Decision::Scry { cards } => out.push(Scries(*p, cards.len())),
                Decision::Surveil { cards } => out.push(Surveils(*p, cards.len())),
                Decision::ChooseEntities { .. } | Decision::ChooseOption { .. } if *p != P0 => {
                    out.push(Picks(*p))
                }
                _ => {}
            }
        }
        out
    }

    /// Asserts that exactly `want` is different now, in any order.
    #[track_caller]
    pub fn now(&self, t: &mut TestGame, want: &[Ch]) {
        let have = self.changes(t);
        let cur = |c: &Ch| {
            let f = |x: &ObjectId| t.g.current(*x);
            match c {
                To(x, z) => To(f(x), *z),
                Ctr(x, k, n) => Ctr(f(x), kind(k), *n),
                Taps(x) => Taps(f(x)),
                Untaps(x) => Untaps(f(x)),
                Under(x, p) => Under(f(x), *p),
                Pt(x, a, b) => Pt(f(x), *a, *b),
                Gains(x, k) => Gains(f(x), *k),
                Loses(x, k) => Loses(f(x), *k),
                On(x, y) => On(f(x), y.as_ref().map(f)),
                Dmg(x, n) => Dmg(f(x), *n),
                Shows(x) => Shows(f(x)),
                Attacks(x) => Attacks(f(x)),
                c => c.clone(),
            }
        };
        let (mut a, mut b): (Vec<Ch>, Vec<Ch>) = (have.iter().map(cur).collect(), vec![]);
        for w in want.iter().map(cur) {
            match a.iter().position(|x| *x == w) {
                Some(i) => drop(a.remove(i)),
                None => b.push(w),
            }
        }
        let text = |v: &[Ch]| {
            let named = |c: &Ch| {
                let mut s = format!("{c:?}");
                for w in &self.objs {
                    let id = t.g.current(w.id);
                    let mut name = t.g.obj(id).chars.name.to_string();
                    if name.is_empty() {
                        name = "?".into();
                    }
                    s = s.replace(&format!("{id:?}"), &name);
                }
                s
            };
            v.iter().map(named).collect::<Vec<_>>().join(", ")
        };
        assert!(
            a.is_empty() && b.is_empty(),
            "also happened: [{}]; didn't happen: [{}]",
            text(&a),
            text(&b)
        );
        let left: Vec<_> = t
            .script
            .lock()
            .unwrap()
            .queues
            .iter()
            .flatten()
            .cloned()
            .collect();
        assert!(left.is_empty(), "answers nobody asked for: {left:?}");
    }
}

/// The top object of the stack resolves, and exactly `want` changes (nothing new triggers).
#[track_caller]
pub fn top_does(t: &mut TestGame, want: &[Ch]) {
    let before = t.g.stack.clone();
    let s = Snap::of(t);
    t.resolve();
    let new = t.g.stack.iter().filter(|x| !before.contains(x)).count();
    assert_eq!(new, 0, "nothing triggers as it resolves");
    s.now(t, want);
}

/// The top object of the stack resolves, exactly `want` changes, and exactly `k` abilities
/// trigger.
#[track_caller]
pub fn top_with(t: &mut TestGame, want: &[Ch], k: usize) {
    let before = t.g.stack.clone();
    let s = Snap::of(t);
    t.resolve();
    let new = t.g.stack.iter().filter(|x| !before.contains(x)).count();
    assert_eq!(new, k, "abilities triggered as it resolved");
    s.now(t, want);
}

/// The one ability on the stack resolves, and exactly `want` changes (nothing new triggers).
#[track_caller]
pub fn does(t: &mut TestGame, want: &[Ch]) {
    assert_eq!(t.stack_len(), 1, "one ability is on the stack");
    top_does(t, want);
}

/// In P1's main phase, another creature of P0's enters while `n` is there and nothing
/// triggers; then `n` enters, not cast, and exactly one ability triggers. It stays on the
/// stack. (Its targets and modes are queued.) Everything else has been there since an earlier
/// turn; the card is P1's, and the permanent too once the ability has triggered (see [`comes`]).
#[track_caller]
pub fn arrives(t: &mut TestGame, n: &str) -> ObjectId {
    others_first(t, n);
    comes(t, n)
}

/// As [`arrives`], when P0 keeps the permanent (P1 owns the card).
#[track_caller]
pub fn arrives_on_loan(t: &mut TestGame, n: &str) -> ObjectId {
    others_first(t, n);
    comes_on_loan(t, n)
}

/// In P1's main phase, other creatures of P0's enter while `n` is there and nothing triggers.
#[track_caller]
fn others_first(t: &mut TestGame, n: &str) {
    aside(t, |t| {
        if t.g.turn.active != P1 {
            jump(t, P1);
        }
        let c = t.battlefield(P0, n);
        for o in ["Savannah Lions", "Memnite", "Watchwolf"] {
            let m = enters(t, P0, o, 0);
            vanish(t, m);
        }
        vanish(t, c);
    });
}

/// P1's card named `n` enters under P0's control, not cast, and exactly one ability triggers. It
/// stays on the stack. P1 gains control of the permanent then: "you" is P0 all the same, who
/// controlled it as it triggered, and neither its owner nor its controller now (CR 109.5, 603.3a).
#[track_caller]
pub fn comes(t: &mut TestGame, n: &str) -> ObjectId {
    let c = comes_on_loan(t, n);
    give(t, c, P1);
    c
}

/// As [`comes`], when P0 keeps the permanent.
#[track_caller]
pub fn comes_on_loan(t: &mut TestGame, n: &str) -> ObjectId {
    age(t);
    let c = enters_on_loan(t, n);
    stacked(t, 1, &format!("{n} entered"));
    c
}

/// P1's card named `n` enters under P0's control, not cast.
pub fn enters_on_loan(t: &mut TestGame, n: &str) -> ObjectId {
    let id =
        t.g.create_card_object(mtg_engine::card::card(n), P1, Zone::Nowhere);
    enters_under(t, id, P0)
}

/// The card `id` enters the battlefield under `p`'s control, not cast.
pub fn enters_under(t: &mut TestGame, id: ObjectId, p: PlayerId) -> ObjectId {
    use mtg_engine::replacement::{EtbInfo, MoveEv};
    t.g.move_object_ev(MoveEv {
        obj: t.g.current(id),
        to: Zone::Battlefield,
        pos: mtg_engine::ability::LibraryPosition::Top,
        cause: MoveCause::Effect,
        by: Some(p),
        etb: EtbInfo {
            controller: Some(p),
            ..Default::default()
        },
        source: None,
    })
    .expect("it enters")
}

/// P1's card named `n` is on the battlefield under P0's control (setup).
pub fn on_loan(t: &mut TestGame, n: &str) -> ObjectId {
    let c = t.battlefield(P1, n);
    give(t, c, P0);
    c
}

/// Everything on the battlefield has been there since an earlier turn (setup).
pub fn age(t: &mut TestGame) {
    for i in t.g.battlefield.clone() {
        t.g.objects[i.0 as usize].entered_turn = 0;
    }
}

/// Asserts that `p`'s last target choice was of `n.0` to `n.1` targets and offered exactly
/// `want`. (A choice with one possible answer counts too.)
#[track_caller]
pub fn could_target(t: &TestGame, p: PlayerId, n: (u32, u32), want: &[Entity]) {
    let last = t.offered().into_iter().rev().find_map(|(q, d)| match d {
        Decision::ChooseTargets {
            candidates,
            min,
            max,
            ..
        } if q == p => Some((candidates, min, max)),
        _ => None,
    });
    let (c, min, max) = last.expect("no target was chosen");
    let v: Vec<String> = c.iter().map(|e| label(t, e)).collect();
    let now = |e: &Entity| match e {
        Entity::Object(o) => obj(t.g.current(*o)),
        e => *e,
    };
    let (c, want): (Vec<_>, Vec<_>) = (c.iter().map(now).collect(), want.iter().map(now).collect());
    assert!(exactly(&c, &want), "offered as targets: {v:?}");
    assert_eq!((min, max), n, "how many targets");
}

/// P0's last target choice was of one target and offered exactly the objects `ids`.
#[track_caller]
pub fn tgt(t: &TestGame, ids: &[ObjectId]) {
    tgt_n(t, (1, 1), ids);
}

/// As [`tgt`], for `n.0` to `n.1` targets.
#[track_caller]
pub fn tgt_n(t: &TestGame, n: (u32, u32), ids: &[ObjectId]) {
    let v: Vec<Entity> = ids.iter().map(|i| obj(*i)).collect();
    could_target(t, P0, n, &v);
}

fn label(t: &TestGame, e: &Entity) -> String {
    match e {
        Entity::Object(o) => format!("{} {o:?}", t.g.obj(*o).chars.name),
        e => format!("{e:?}"),
    }
}

/// Asserts that the last choice among objects (not targets) was `p`'s, of `n.0` to `n.1` of
/// exactly `ids`, named as they were when offered or are now.
#[track_caller]
pub fn picked_from(t: &TestGame, p: PlayerId, n: (u32, u32), ids: &[ObjectId]) {
    let last = t.offered().into_iter().rev().find_map(|(q, d)| match d {
        Decision::ChooseEntities {
            candidates,
            min,
            max,
            ..
        } => Some((q, candidates, min, max)),
        _ => None,
    });
    let (q, c, min, max) = last.expect("no choice was made");
    let v: Vec<String> = c.iter().map(|e| label(t, e)).collect();
    let now = |e: &Entity| match e {
        Entity::Object(o) => obj(t.g.current(*o)),
        e => *e,
    };
    let (c, want): (Vec<_>, Vec<_>) = (
        c.iter().map(now).collect(),
        ids.iter().map(|i| obj(t.g.current(*i))).collect(),
    );
    assert!(exactly(&c, &want), "offered: {v:?}");
    assert_eq!((q, min, max), (p, n.0, n.1), "who chose, and how many");
}

/// How many choices among objects (not targets) there were so far.
pub fn picks(t: &TestGame) -> usize {
    let is = |d: &Decision| matches!(d, Decision::ChooseEntities { .. });
    t.offered().iter().filter(|(_, d)| is(d)).count()
}

/// Queues `p`'s choice among objects.
pub fn take(t: &mut TestGame, p: PlayerId, ids: &[ObjectId]) {
    let v: Vec<Entity> = ids.iter().map(|i| obj(*i)).collect();
    t.answer_choose_moved(p, &v);
}

/// Queues P0's next target choice: that object, as it is now.
pub fn aim(t: &mut TestGame, id: ObjectId) {
    aims(t, &[id]);
}

/// Queues P0's next target choice of several objects (or none).
pub fn aims(t: &mut TestGame, ids: &[ObjectId]) {
    let v: Vec<Entity> = ids.iter().map(|i| obj(t.g.current(*i))).collect();
    t.answer_targets(P0, &v);
}

/// `id` leaves for exile in response: nothing on the stack resolves for it.
pub fn gone(t: &mut TestGame, id: ObjectId) {
    vanish(t, id);
}

/// Puts `n` `kind` counters on `id` (setup).
pub fn put(t: &mut TestGame, id: ObjectId, kind: &str, n: u32) {
    let o = &mut t.g.objects[id.0 as usize];
    *o.counters.entry(kind.into()).or_insert(0) += n;
    t.g.recompute();
}

/// The hand, graveyard and battlefield as short names.
pub const HAND: Zone = Zone::Hand(P0);
pub const GRAVE: Zone = Zone::Graveyard(P0);
pub const LIB: Zone = Zone::Library(P0);
pub const FIELD: Zone = Zone::Battlefield;

/// Everything on the stack resolves (with what that triggers), and exactly `want` changes.
#[track_caller]
pub fn all_do(t: &mut TestGame, want: &[Ch]) {
    let s = Snap::of(t);
    t.resolve_all();
    s.now(t, want);
}

/// P0's last target choice was of any number of targets, among exactly `ids`.
#[track_caller]
pub fn tgt_any(t: &TestGame, ids: &[ObjectId]) {
    let last = t.offered().into_iter().rev().find_map(|(q, d)| match d {
        Decision::ChooseTargets { min, max, .. } if q == P0 => Some((min, max)),
        _ => None,
    });
    let (min, max) = last.expect("no target was chosen");
    assert!(
        min == 0 && max as usize >= ids.len(),
        "any number: {min}-{max}"
    );
    tgt_n(t, (min, max), ids);
}

/// Queues P0's answer to a scry or surveil: these on top (the first on top), those away.
pub fn keep(t: &mut TestGame, scry: bool, up: &[ObjectId], away: &[ObjectId]) {
    let k = if scry {
        DecisionKind::Scry
    } else {
        DecisionKind::Surveil
    };
    t.answer(P0, k, Answer::Split(up.to_vec(), away.to_vec()));
}

/// The top cards of `p`'s library, the top one first.
pub fn tops(t: &TestGame, p: PlayerId, n: usize) -> Vec<ObjectId> {
    t.g.player(p)
        .library
        .iter()
        .rev()
        .take(n)
        .copied()
        .collect()
}

/// Puts new cards on top of P0's library, the first one on top.
pub fn stack_lib<const N: usize>(t: &mut TestGame, names: [&str; N]) -> [ObjectId; N] {
    let mut v = names.map(|_| ObjectId(0));
    for i in (0..N).rev() {
        v[i] = t.library_top(P0, names[i]);
    }
    v
}

/// New cards in P0's graveyard.
pub fn bury<const N: usize>(t: &mut TestGame, names: [&str; N]) -> [ObjectId; N] {
    names.map(|n| t.graveyard(P0, n))
}

/// Exactly `theirs` abilities trigger at the beginning of P1's next upkeep, and exactly `mine`
/// at the beginning of P0's upkeep after it, where the game stops with them on the stack.
#[track_caller]
pub fn upkeeps(t: &mut TestGame, theirs: usize, mine: usize) {
    let q = std::mem::take(&mut t.script.lock().unwrap().queues[0]);
    trigger_at(t, P1, Step::Upkeep, theirs);
    t.resolve_all();
    t.script.lock().unwrap().queues[0] = q;
    trigger_at(t, P0, Step::Upkeep, mine);
}

/// As [`upkeeps`], for end steps (of P1's turn first).
#[track_caller]
pub fn ends(t: &mut TestGame, theirs: usize, mine: usize) {
    let q = std::mem::take(&mut t.script.lock().unwrap().queues[0]);
    trigger_at(t, P1, Step::End, theirs);
    t.resolve_all();
    t.script.lock().unwrap().queues[0] = q;
    trigger_at(t, P0, Step::End, mine);
}

/// P0's last mode choice offered exactly `modes`, `n.0` to `n.1` of them, each once.
#[track_caller]
pub fn could_choose(t: &TestGame, n: (u32, u32), modes: &[usize]) {
    let last = t.offered().into_iter().rev().find_map(|(p, d)| match d {
        Decision::ChooseModes {
            available,
            min,
            max,
            allow_repeat,
            ..
        } if p == P0 => Some((available, min, max, allow_repeat)),
        _ => None,
    });
    let last = last.expect("no mode was chosen");
    assert_eq!(last, (modes.to_vec(), n.0, n.1, false));
}

/// The target choice of P0's `i` choices before the last was of one target, among exactly
/// `ids`.
#[track_caller]
pub fn tgt_back(t: &TestGame, i: usize, ids: &[ObjectId]) {
    tgt_n_back(t, i, (1, 1), ids);
}

/// The same for `n` targets.
#[track_caller]
pub fn tgt_n_back(t: &TestGame, i: usize, n: (u32, u32), ids: &[ObjectId]) {
    let all = t.offered().into_iter().rev().filter_map(|(q, d)| match d {
        Decision::ChooseTargets {
            candidates,
            min,
            max,
            ..
        } if q == P0 => Some((candidates, min, max)),
        _ => None,
    });
    let (c, min, max) = all.skip(i).next().expect("so many target choices");
    let v: Vec<String> = c.iter().map(|e| label(t, e)).collect();
    let want: Vec<Entity> = ids.iter().map(|i| obj(*i)).collect();
    assert!(exactly(&c, &want), "offered as targets: {v:?}");
    assert_eq!((min, max), n, "how many targets");
}

/// Runs `f` with P0's queued answers put aside.
pub fn aside<R>(t: &mut TestGame, f: impl FnOnce(&mut TestGame) -> R) -> R {
    let q = std::mem::take(&mut t.script.lock().unwrap().queues[0]);
    let r = f(t);
    t.script.lock().unwrap().queues[0] = q;
    r
}

/// In P1's main phase, two other creatures of P0's die and nothing triggers; then `id` is
/// destroyed and exactly one ability triggers. It stays on the stack.
#[track_caller]
pub fn falls(t: &mut TestGame, id: ObjectId) {
    aside(t, |t| {
        if t.g.turn.active != P1 {
            jump(t, P1);
        }
        for o in ["Savannah Lions", "Memnite", "Watchwolf"] {
            let m = t.battlefield(P0, o);
            if o == "Watchwolf" {
                with_p1p1_on(t, m, 1);
            }
            dying(t, m, 0);
            let m = t.g.current(m);
            vanish(t, m);
        }
        age(t);
    });
    t.g.destroy(id, None);
    stacked(t, 1, "it died");
}

/// P1's card `n`, which P0 may cast now ([`theirs_to_cast`]), and lands for its mana cost. The
/// answers queued are for what it does later.
#[track_caller]
fn pay_for_theirs(t: &mut TestGame, n: &str) -> ObjectId {
    let q = std::mem::take(&mut t.script.lock().unwrap().queues[0]);
    let c = theirs_to_cast(t, P0, n, lands_for(n).len());
    t.script.lock().unwrap().queues[0] = q;
    c
}

/// The creature whose ability let P0 cast P1's card ([`pay_for_theirs`]) leaves.
fn lender_leaves(t: &mut TestGame) {
    for by in ["Hostage Taker", "Gonti, Lord of Luxury"] {
        for x in t.named_on_battlefield(by) {
            vanish(t, x);
        }
    }
}

/// P0 casts a new `n`, a card P1 owns, kicked or not (`extra`: the lands that pay the kicker
/// cost), and it resolves in P1's main phase; exactly one ability triggers if it was kicked,
/// otherwise none. It stays on the stack, and P1 gains control of the permanent ("you" is P0 all
/// the same, CR 109.5).
#[track_caller]
pub fn cast_kicked(t: &mut TestGame, n: &str, extra: &[&str], kicked: bool) -> ObjectId {
    let c = pay_for_theirs(t, n);
    for l in extra {
        t.battlefield(P0, l);
    }
    jump(t, P0);
    let was = t.stack_len();
    t.cast(P0, c).kicked(kicked).go();
    assert_eq!(t.stack_len(), was + 1, "{n} was cast");
    lender_leaves(t);
    jump(t, P1);
    age(t);
    t.resolve();
    stacked(t, usize::from(kicked), &format!("kicked: {kicked}"));
    let c = t.g.current(c);
    give(t, c, P1);
    c
}

/// `n` enters without having been cast, and is cast without being kicked: nothing triggers.
/// Then it is kicked, and one ability is on the stack.
#[track_caller]
pub fn only_kicked(t: &mut TestGame, n: &str, extra: &[&str]) -> ObjectId {
    aside(t, |t| {
        let a = enters(t, P0, n, 0);
        let b = cast_kicked(t, n, extra, false);
        vanish(t, a);
        vanish(t, b);
    });
    cast_kicked(t, n, extra, true)
}

/// P0 casts a new `n`, a card P1 owns, and it resolves in P1's main phase (or P0's `own`, and in
/// their own); exactly one ability triggers as it enters. It stays on the stack, and P1 gains
/// control of the permanent.
#[track_caller]
pub fn cast_and_enters(t: &mut TestGame, n: &str, own: bool) -> ObjectId {
    let c = if own {
        pay(t, P0, n)
    } else {
        pay_for_theirs(t, n)
    };
    jump(t, P0);
    t.cast(P0, c).go();
    lender_leaves(t);
    if !own {
        jump(t, P1);
    }
    age(t);
    t.resolve();
    stacked(t, 1, &format!("{n} was cast and entered"));
    let c = t.g.current(c);
    give(t, c, P1);
    c
}

/// `p` rolls to visit their Attractions with that result; exactly `n` abilities trigger.
/// They stay on the stack.
#[track_caller]
pub fn rolls_to_visit(t: &mut TestGame, p: PlayerId, result: u32, n: usize) {
    t.g.dice.loaded.push_back(result);
    mtg_engine::variants::roll_to_visit(&mut t.g, p);
    t.g.flush_events();
    stacked(t, n, &format!("{p:?} rolled {result} to visit"));
}

/// P0 unlocks the door `half` of `room`, paying its cost with `lands`; exactly `n` abilities
/// trigger. They stay on the stack.
#[track_caller]
pub fn open_door(t: &mut TestGame, room: ObjectId, half: usize, lands: &[&str], n: usize) {
    for l in lands {
        t.battlefield(P0, l);
    }
    let a = SpecialAction::Other {
        name: format!("{}{half}", mtg_engine::rooms::UNLOCK_ACTION),
        obj: Some(room),
    };
    jump(t, P0);
    t.g.perform_action(P0, Action::Special(a))
        .expect("unlocking the door");
    // (Nothing refers to the active player.)
    jump(t, P1);
    t.g.flush_events();
    stacked(t, n, "a door was unlocked");
    assert!(mtg_engine::rooms::unlocked(&t.g, room)[half]);
}

/// The Saga `id` gets a lore counter; exactly `n` abilities trigger. They stay on the stack.
#[track_caller]
pub fn next_chapter(t: &mut TestGame, id: ObjectId, n: usize) {
    t.g.add_counters(obj(id), "lore", 1, None);
    stacked(t, n, "a lore counter was put on it");
}

/// The active player attacks as told, with those blocks; nothing triggers for the attack, the
/// blocks or the combat damage. Combat ends.
#[track_caller]
pub fn strikes_quietly(
    t: &mut TestGame,
    attackers: &[(ObjectId, Entity)],
    blocks: &[(ObjectId, ObjectId)],
) {
    let ap = t.g.turn.active;
    attack_as(t, attackers, 0);
    if !blocks.is_empty() {
        block_n(t, blocks, 0);
    }
    t.advance_to(ap, Step::CombatDamage);
    stacked(t, 0, "combat damage was dealt");
    end_combat(t);
}

/// The active player attacks as told, unblocked; nothing triggers for the attack, and exactly
/// `n` abilities for the combat damage. They stay on the stack.
#[track_caller]
pub fn strikes_n(t: &mut TestGame, attackers: &[(ObjectId, Entity)], n: usize) {
    let ap = t.g.turn.active;
    attack_as(t, attackers, 0);
    t.advance_to(ap, Step::CombatDamage);
    stacked(t, n, "combat damage was dealt");
}

/// Other creatures of each player's enter and nothing triggers; they leave.
#[track_caller]
pub fn others_enter(t: &mut TestGame) {
    for p in [P0, P1] {
        for o in ["Savannah Lions", "Memnite", "Watchwolf"] {
            let was = t.stack_len();
            let m = t.enter(p, o);
            stacked(t, was, &format!("{o} entered for {p:?}"));
            vanish(t, m);
        }
    }
}

/// P0 casts a new `n`, and exactly one ability triggers; with `n` on the stack P0 and P1 cast
/// other spells and nothing triggers. The second time it's P1's main phase (P0 may cast spells
/// as though they had flash).
#[track_caller]
pub fn when_cast(t: &mut TestGame, n: &str) -> ObjectId {
    aside(t, |t| {
        jump(t, P0);
        let c = pay(t, P0, n);
        t.cast(P0, c).go();
        t.settle();
        counter_top(t);
        let mut shocks = vec![];
        let others = [
            (P0, "Ambush Viper"),
            (P0, "Shimmer Myr"),
            (P1, "Ambush Viper"),
        ];
        for (i, (p, o)) in others.into_iter().enumerate() {
            let s = pay(t, p, o);
            t.cast(p, s).go();
            stacked(t, i + 2, "another spell was cast");
            shocks.push(s);
        }
        clear_stack(t);
        for x in shocks.into_iter().chain([c]) {
            vanish(t, x);
        }
    });
    jump(t, P1);
    let orrery = t.battlefield(P0, "Vedalken Orrery");
    let c = pay(t, P0, n);
    let s = t.cast(P0, c).go();
    vanish(t, orrery);
    stacked(t, 2, "it was cast");
    s
}

/// Two 1/1 white Soldier creature tokens are created for `p`, one of which leaves.
pub fn one_token(t: &mut TestGame, p: PlayerId) -> ObjectId {
    let ap = t.g.turn.active;
    let v = soldiers(t, p);
    vanish(t, v[1]);
    jump(t, ap);
    v[0]
}

/// A land token for `p`: Everywhere, which Overlord of the Hauntwoods creates as it enters (the
/// Overlord leaves), untapped.
#[track_caller]
pub fn land_token(t: &mut TestGame, p: PlayerId) -> ObjectId {
    let before = all_tokens(t, p);
    let by = t.enter(p, "Overlord of the Hauntwoods");
    stacked(t, 1, "the Overlord entered");
    t.resolve();
    vanish(t, by);
    let new = all_tokens(t, p).into_iter().find(|x| !before.contains(x));
    let new = new.expect("a land token");
    assert!(t.obj_now(new).is(CardType::Land));
    untap(t, new);
    new
}

/// P0 creates a token that's a copy of their creature `id` (Cackling Counterpart); exactly `n`
/// abilities trigger. They stay on the stack.
#[track_caller]
pub fn copy_token(t: &mut TestGame, id: ObjectId, n: usize) -> ObjectId {
    let before = all_tokens(t, P0);
    let s = cast_n(t, P0, "Cackling Counterpart", &[obj(t.g.current(id))], 0);
    t.resolve();
    stacked(t, n, "a token was created");
    vanish(t, s);
    let new = all_tokens(t, P0).into_iter().find(|x| !before.contains(x));
    new.expect("a token")
}

/// As [`arrives`], for a creature with tribute that wasn't paid: P1's answers are queued for
/// the one that enters last, and P1 was asked once.
#[track_caller]
pub fn arrives_tribute(t: &mut TestGame, n: &str) -> ObjectId {
    let was = asked_yes(t, P1);
    others_first(t, n);
    let c = t.enter(P0, n);
    stacked(t, 1, &format!("{n} entered"));
    assert_eq!(asked_yes(t, P1), was + 1, "P1 may pay tribute");
    c
}

/// P0 casts `n`, a card P1 owns, paying its multikicker cost (`cost`, in basic lands) `k` times;
/// it resolves, and exactly one ability triggers. It stays on the stack.
#[track_caller]
pub fn multikicked(t: &mut TestGame, n: &str, cost: &[&str], k: usize) -> ObjectId {
    let c = pay_for_theirs(t, n);
    for l in cost.repeat(k) {
        t.battlefield(P0, l);
    }
    jump(t, P0);
    let q = std::mem::take(&mut t.script.lock().unwrap().queues[0]);
    t.answer(P0, DecisionKind::OptionalCost, Answer::Number(k as i64));
    t.cast(P0, c).go();
    t.script.lock().unwrap().queues[0] = q;
    lender_leaves(t);
    jump(t, P1);
    age(t);
    t.resolve();
    stacked(t, 1, "it entered");
    let c = t.g.current(c);
    assert!(t.on_battlefield(c));
    c
}

/// P0 turns the face-down `id` face up, paying with `up` (basic lands), and exactly `k`
/// abilities trigger.
#[track_caller]
pub fn turn_up(t: &mut TestGame, id: ObjectId, up: &[&str], k: usize) {
    let lands: Vec<_> = up.iter().map(|l| t.battlefield(P0, l)).collect();
    special_n(t, P0, SpecialAction::TurnFaceUp { obj: id }, k);
    assert!(!t.obj_now(id).face_down && lands.iter().all(|l| tapped(t, *l)));
}

/// P0 casts `n` face down (`k`: its keyword); it enters, and another creature is turned face up
/// while a face-up `n` is there; nothing triggers.
#[track_caller]
pub fn face_down(t: &mut TestGame, n: &str, k: K) -> ObjectId {
    let mut ids = vec![];
    for (n, k) in [(n, k), ("Battering Craghorn", K::Morph)] {
        jump(t, P0);
        t.lands(P0, "Wastes", 3);
        let c = t.hand(P0, n);
        t.cast(P0, c).method(CastMethod::FaceDown(k)).go();
        t.resolve();
        stacked(t, 0, "it entered face down");
        let c = t.g.current(c);
        assert!(t.obj_now(c).face_down);
        ids.push(c);
    }
    let face_up = t.battlefield(P0, n);
    turn_up(t, ids[1], &["Mountain", "Mountain", "Wastes"], 0);
    vanish(t, face_up);
    vanish(t, ids[1]);
    ids[0]
}

/// Creates a predefined token ("Treasure", "Food", "Clue", ...) for `p`; returns it.
pub fn predef(t: &mut TestGame, p: PlayerId, name: &str) -> ObjectId {
    use mtg_engine::ability::{Effect, PlayerRef, Value};
    let spec = mtg_engine::tokens_predefined::predefined(name).expect("predefined token");
    let before = t.g.battlefield.clone();
    let mut ctx = mtg_engine::eval::Ctx::new(None, p);
    t.g.exec(
        &Effect::CreateToken {
            spec,
            count: Value::c(1),
            controller: PlayerRef::You,
            tapped: false,
            attacking: false,
        },
        &mut ctx,
    );
    t.g.recompute();
    let tok =
        t.g.battlefield
            .iter()
            .copied()
            .find(|id| !before.contains(id))
            .expect("no token");
    t.g.flush_events();
    t.settle();
    tok
}

/// `id` moves to `z` and exactly one ability triggers. It stays on the stack.
#[track_caller]
pub fn departs(t: &mut TestGame, id: ObjectId, z: Zone) {
    let cur = t.g.current(id);
    t.g.move_object(cur, z, MoveCause::Effect, None);
    stacked(t, 1, "it moved");
}

/// P0 casts `n` for its mutate cost (paid with `lands`) onto `target`, on top or under it, and
/// it resolves (in P1's main phase); exactly `k` abilities trigger. They stay on the stack.
#[track_caller]
pub fn mutates(t: &mut TestGame, n: &str, lands: &[&str], target: ObjectId, top: bool, k: usize) {
    for l in lands {
        t.battlefield(P0, l);
    }
    let c = t.hand(P0, n);
    let merged = |t: &TestGame| mtg_engine::merge::physical_components(&t.g, target).len();
    let was = merged(t).max(1);
    let q = std::mem::take(&mut t.script.lock().unwrap().queues[0]);
    let side = Answer::Index(if top { 0 } else { 1 });
    t.answer(P0, DecisionKind::Option, side);
    jump(t, P0);
    t.cast(P0, c)
        .method(CastMethod::Keyword(K::Mutate))
        .target(target)
        .go();
    t.script.lock().unwrap().queues[0].extend(q);
    jump(t, P1);
    t.resolve();
    stacked(t, k, "it mutated");
    assert_eq!(merged(t), was + 1);
}

/// P1 casts Dreamtail Heron for its mutate cost onto `target`, a creature they own and P0
/// controls (P0 still does, CR 731.2c), and it resolves; exactly `k` abilities trigger. They stay
/// on the stack.
#[track_caller]
pub fn owner_mutates(t: &mut TestGame, target: ObjectId, k: usize) {
    for l in ["Island", "Wastes", "Wastes", "Wastes"] {
        t.battlefield(P1, l);
    }
    let c = t.hand(P1, "Dreamtail Heron");
    t.answer(P1, DecisionKind::Option, Answer::Index(0));
    jump(t, P1);
    t.cast(P1, c)
        .method(CastMethod::Keyword(K::Mutate))
        .target(target)
        .go();
    t.resolve();
    stacked(t, k, "it mutated");
    assert_eq!(t.obj_now(target).controller, P0);
    let merged = mtg_engine::merge::physical_components(&t.g, target);
    assert_eq!(merged.len(), 2);
}

/// With `card` in P0's graveyard whose ability returns it (and not another card there) to `to`
/// (`paid` mana, which P0 may pay, or nothing; P1 could pay it too): `event` makes it trigger
/// once; P0 declines (`yes` = false) or accepts.
#[track_caller]
pub fn may_return_itself(
    t: &mut TestGame,
    card: ObjectId,
    to: &[Ch],
    paid: &[&str],
    mut event: impl FnMut(&mut TestGame),
) {
    let lands: Vec<_> = paid.iter().map(|l| t.battlefield(P0, l)).collect();
    for l in paid {
        t.battlefield(P1, l);
    }
    t.graveyard(P0, "Wall of Wood");
    for yes in [false, true] {
        event(t);
        t.answer_yes(P0, yes);
        let mut want = vec![Asks(P0)];
        if yes {
            want.extend_from_slice(to);
            if !paid.is_empty() {
                want.push(Paid(P0, paid.len() as i32));
            }
        }
        top_does(t, &want);
        clear_stack(t);
        assert!(lands.iter().all(|l| tapped(t, *l) == yes));
    }
    assert_ne!(t.zone(card), GRAVE);
}

/// In P0's next turn: other creatures of P0's attack, and nothing triggers; then `c` attacks P1
/// with two others and exactly one ability triggers. It stays on the stack. (An opponent's
/// `c`'s ability is its own.)
#[track_caller]
pub fn attacks_1(t: &mut TestGame, c: ObjectId) -> [ObjectId; 2] {
    t.g.players[1].life = 99;
    next_main(t, P0);
    aside(t, |t| {
        let v = ["Watchwolf", "Memnite", "Hill Giant"].map(|o| t.battlefield(P0, o));
        attack_n(t, &v, 0);
        end_combat(t);
        for o in v {
            vanish(t, o);
        }
    });
    let others = ["Hill Giant", "Shimmer Myr"].map(|o| t.battlefield(P0, o));
    put(t, others[0], "charge", 1);
    attack_n(t, &[c, others[0], others[1]], 1);
    others
}

/// P0's new `n` enters and has died by the time its ability is put on the stack (one effect did
/// both, say): its own card is a legal target then (CR 603.3d). P0, who may decline if `may`, aims
/// at it; it goes to `to`, `also` happens, and `k` abilities trigger, which are countered.
#[track_caller]
pub fn takes_itself(t: &mut TestGame, n: &str, may: bool, to: Zone, also: &[Ch], k: usize) {
    let c = t.enter(P0, n);
    takes_its_card(t, c, may, to, also, k);
}

/// As [`takes_itself`], for an ability that triggers as P0's new `n` deals combat damage to P1 (and
/// the same combat damage kills it, say).
#[track_caller]
pub fn strikes_and_takes_itself(t: &mut TestGame, n: &str, may: bool, to: Zone, k: usize) {
    let c = t.battlefield(P0, n);
    t.g.deal_damage(c, pl(P1), 1, true);
    takes_its_card(t, c, may, to, &[], k);
}

#[track_caller]
fn takes_its_card(t: &mut TestGame, c: ObjectId, may: bool, to: Zone, also: &[Ch], k: usize) {
    t.g.flush_events();
    t.g.destroy(c, None);
    let card = t.g.current(c);
    assert_eq!(t.zone(card), GRAVE);
    aim(t, card);
    stacked(t, 1, "it triggered before it died");
    let offered = target_choices(t, P0).pop().expect("a target");
    assert!(offered.contains(&obj(card)), "its own card: {offered:?}");
    let mut want = vec![To(card, to)];
    want.extend_from_slice(also);
    if may {
        t.answer_yes(P0, true);
        want.push(Asks(P0));
    }
    top_with(t, &want, k);
    clear_stack(t);
}

/// P0 casts their own `n` in their own turn, kicked if there's something to pay that with
/// (`extra`), and it dies before its ability is put on the stack (P1 has Elesh Norn, and more):
/// its own card is the only legal target then, and goes to `to`.
#[track_caller]
pub fn cast_takes_itself(t: &mut TestGame, n: &str, extra: &[&str], to: Zone) {
    let mut gone = t.g.player(P0).graveyard.clone();
    gone.extend(
        t.g.battlefield
            .iter()
            .filter(|x| t.obj_now(**x).is(CardType::Creature)),
    );
    for x in gone {
        vanish(t, x);
    }
    let c = pay(t, P0, n);
    for l in extra {
        t.battlefield(P0, l);
    }
    let small = [
        "Elesh Norn, Grand Cenobite",
        "Kaervek, the Spiteful",
        "Night of Souls' Betrayal",
    ]
    .map(|x| t.battlefield(P1, x));
    jump(t, P0);
    let cast = t.cast(P0, c);
    if extra.is_empty() {
        cast.go();
    } else {
        cast.kicked(true).go();
    }
    t.resolve();
    stacked(t, 1, "it entered, and died");
    let card = t.g.current(c);
    assert_eq!(t.zone(card), GRAVE);
    tgt(t, &[card]);
    for x in small {
        vanish(t, x);
    }
    does(t, &[To(card, to)]);
}

/// P0's new `n` enters; in response to its ability, which targets `at`, `gone` leaves P0's
/// graveyard and `n` dies: its own card counts there as the ability resolves, and `want` happens.
#[track_caller]
pub fn counts_itself(t: &mut TestGame, n: &str, at: ObjectId, gone: ObjectId, want: &[Ch]) {
    aim(t, at);
    let c = t.enter(P0, n);
    stacked(t, 1, "it entered");
    vanish(t, gone);
    t.g.destroy(c, None);
    does(t, want);
}

/// This turn's combat ends, nothing resolves any more, and P0 is in the beginning of another
/// combat phase of the same turn, with `c` untapped.
#[track_caller]
pub fn again(t: &mut TestGame, c: ObjectId) {
    let turn = t.g.turn.number;
    clear_stack(t);
    t.g.add_extra_combat(false);
    t.advance_to(P0, Step::EndOfCombat);
    t.settle();
    clear_stack(t);
    t.clear_answers();
    untap(t, c);
    t.advance_to(P0, Step::BeginningOfCombat);
    assert_eq!(t.g.turn.number, turn, "the same turn");
}

/// `c`, which attacked, attacks again this turn, and one ability triggers again.
#[track_caller]
pub fn attacks_again(t: &mut TestGame, c: ObjectId) {
    again(t, c);
    attack_n(t, &[c], 1);
    clear_stack(t);
    t.clear_answers();
}

/// Nothing but `want` happens as `c`'s ability, which is on the stack, resolves while P1
/// controls `c`: "you" is P0 all the same, who controlled it as it triggered (CR 109.5, 603.3a).
/// P0 has it back then, and it can attack.
#[track_caller]
pub fn does_lent(t: &mut TestGame, c: ObjectId, want: &[Ch]) {
    give(t, c, P1);
    does(t, want);
    give(t, c, P0);
    t.g.objects[c.0 as usize].summoning_sick = false;
}

/// P0's `c` deals noncombat damage to P1 and combat damage to a creature that blocks it, and
/// other creatures deal combat damage to P1: nothing triggers. It deals combat damage to P0, "a
/// player" too, and that ability is countered. Then, the same turn, `c` deals combat damage to
/// `to`, and exactly one ability triggers. It stays on the stack, and P1 gains control of `c`
/// (see [`does_lent`]).
#[track_caller]
pub fn connects(t: &mut TestGame, c: ObjectId, to: Entity) {
    give(t, c, P0);
    t.g.players[1].life = 99;
    aside(t, |t| {
        next_main(t, P0);
        pings_n(t, c, pl(P1), 0);
        let v = ["Watchwolf", "Hill Giant", "Shimmer Myr"].map(|o| t.battlefield(P0, o));
        with_p1p1_on(t, v[0], 1);
        let wall = t.battlefield(P1, "Steel Wall");
        t.g.deal_damage(c, obj(wall), 1, true);
        stacked(t, 0, "combat damage was dealt to a creature");
        for o in v {
            t.g.deal_damage(o, pl(P1), 1, true);
        }
        stacked(t, 0, "untapped creatures dealt combat damage");
        strikes_quietly(t, &v.map(|o| (o, pl(P1))), &[]);
        for o in v {
            vanish(t, o);
        }
        vanish(t, wall);
        next_main(t, P0);
        t.g.deal_damage(c, pl(P0), 1, true);
        stacked(t, 1, "it dealt combat damage to its controller");
        clear_stack(t);
    });
    strikes_n(t, &[(c, to)], 1);
    give(t, c, P1);
}

/// `c`, whose ability did what it says, is P0's again and deals combat damage to P1 again this
/// turn, and one ability triggers again.
#[track_caller]
pub fn connects_again(t: &mut TestGame, c: ObjectId) {
    give(t, c, P0);
    t.g.deal_damage(c, pl(P1), 1, true);
    stacked(t, 1, "it dealt combat damage again");
    clear_stack(t);
    t.clear_answers();
}

/// Many creatures and other permanents of both players, as decoys of "each creature".
pub struct Table {
    /// P0's Watchwolf (3/3 green and white; P1 owns it), Memnite (1/1 colorless artifact,
    /// tapped), and a 1/1 white Soldier token.
    pub mine: [ObjectId; 3],
    /// P1's Hill Giant (3/3 red), Watchwolf (tapped), a token as above, and P0's Craw Wurm.
    pub theirs: [ObjectId; 4],
}

/// Lays out a [`Table`], with a Sol Ring and a Forest for each player.
pub fn table(t: &mut TestGame) -> Table {
    let (a, b) = (on_loan(t, "Watchwolf"), t.battlefield(P0, "Memnite"));
    let [x, y] = ["Hill Giant", "Watchwolf"].map(|c| t.battlefield(P1, c));
    let w = t.battlefield(P0, "Craw Wurm");
    give(t, w, P1);
    tap(t, b);
    tap(t, y);
    for p in [P0, P1] {
        t.battlefield(p, "Sol Ring");
        t.battlefield(p, "Forest");
    }
    let (m, n) = (one_token(t, P0), one_token(t, P1));
    Table {
        mine: [a, b, m],
        theirs: [x, y, n, w],
    }
}

/// The other player's `card`, which `p` may cast from exile now, whatever the colors of the mana
/// (Dire Fleet Daredevil for an instant or sorcery; Hostage Taker for a creature or an artifact;
/// Gonti, Lord of Luxury), and `lands` lands for it.
pub fn theirs_to_cast(t: &mut TestGame, p: PlayerId, card: &str, lands: usize) -> ObjectId {
    let o = if p == P0 { P1 } else { P0 };
    let g = t.graveyard(o, card);
    let is = |k| t.obj_now(g).is(k);
    let (c, by, at) = if is(CardType::Instant) || is(CardType::Sorcery) {
        (g, "Dire Fleet Daredevil", obj(g))
    } else if is(CardType::Creature) || is(CardType::Artifact) {
        vanish(t, g);
        let c = t.battlefield(o, card);
        (c, "Hostage Taker", obj(c))
    } else {
        vanish(t, g);
        let c = t.library_top(o, card);
        take(t, p, &[c]);
        (c, "Gonti, Lord of Luxury", pl(o))
    };
    t.answer_targets(p, &[at]);
    enters(t, p, by, 1);
    t.lands(p, "Wastes", lands);
    let c = t.g.current(c);
    assert_eq!((t.zone(c), t.obj(c).owner), (Zone::Exile, o));
    c
}

/// 30 more cards of no name on top of P0's library.
pub fn restock(t: &mut TestGame) {
    let def = (*filler_card()).clone();
    for _ in 0..30 {
        t.custom(P0, def.clone(), LIB);
    }
}
