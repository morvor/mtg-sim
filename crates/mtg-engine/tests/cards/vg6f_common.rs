//! Helpers for the `vg6f_*` structure-coverage tests (item `verified-gap-6`): triggered
//! abilities that mill, scry or surveil, sacrifice, discard, change costs, create tokens or
//! grant keywords. As in the `vg6d_*` tests, most cases list everything that changes in the
//! game as an ability resolves (`vg6d_common::res`).

#![allow(dead_code)]

pub use super::vg4b_common::{
    check_token, die_rolls, discards, ntok, only, only_of, FOOD, TREASURE,
};
pub use super::vg6d_common::*;
use mtg_engine::object::StackKind;
use mtg_engine::replacement::TokenCreate;

/// How a player looks at the top cards of their library.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Eye {
    /// CR 701.22a.
    Scry,
    /// CR 701.25a.
    Surveil,
}
pub use Eye::{Scry, Surveil};

/// Cards that lie on top of the libraries: none is a creature or an artifact.
const TOPS: [&str; 9] = [
    "Island",
    "Swamp",
    "Mountain",
    "Plains",
    "Shock",
    "Divination",
    "Forest",
    "Opt",
    "Wastes",
];

/// The next player in turn order.
pub fn after(t: &TestGame, p: PlayerId) -> PlayerId {
    PlayerId((p.0 + 1) % t.g.players.len() as u8)
}

/// Every player.
pub fn everyone(t: &TestGame) -> Vec<PlayerId> {
    (0..t.g.players.len() as u8).map(PlayerId).collect()
}

/// A copy of the game (with the queued answers) in which "you", the player who controls the
/// abilities on the stack (CR 109.5), is neither the player whose turn it is (outside combat)
/// nor the owner or controller of the permanents they're from; and what those are called.
pub fn elsewhere(t: &TestGame) -> (TestGame, Vec<String>) {
    let mut f = fork_answered(t);
    let mut from = vec![];
    for a in f.g.stack.clone() {
        let kind = f.g.obj(a).stack.as_ref().map(|s| s.kind.clone());
        if let Some(StackKind::Triggered { source, .. }) = kind {
            if f.g.battlefield.contains(&source) {
                from.push(format!("{}@", f.obj_now(source).chars.name));
                let p = after(&f, f.g.obj(a).controller);
                let o = f.g.obj_mut(source);
                (o.owner, o.controller, o.base_controller) = (p, p, p);
            }
        }
    }
    if !f.g.turn.step.is_combat() {
        f.g.turn.active = after(&f, f.g.turn.active);
    }
    f.g.dirty = true;
    f.g.recompute();
    (f, from)
}

/// What resolves: the whole stack, or its top object.
#[derive(Clone, Copy)]
enum How {
    All,
    Top,
}

fn run(t: &mut TestGame, how: How) {
    match how {
        How::All => t.resolve_all(),
        How::Top => t.resolve(),
    }
}

/// One way for P0 to scry or surveil the cards `top`: the first `away` of them go to the
/// bottom of the library or into the graveyard, and the others back on top in reverse order.
#[track_caller]
fn one_look(
    t: &mut TestGame,
    (eye, top): (Eye, &[ObjectId]),
    away: usize,
    (yes, want): (&[bool], &[&str]),
    from: &[String],
    how: How,
) {
    let (gone, kept) = top.split_at(away);
    let kept: Vec<ObjectId> = kept.iter().rev().copied().collect();
    let kind = match eye {
        Scry => DecisionKind::Scry,
        Surveil => DecisionKind::Surveil,
    };
    let split = Answer::Split(kept.clone(), gone.to_vec());
    t.answer(P0, kind, split);
    let mut asked: Vec<usize> = everyone(t).iter().map(|p| asked_yes(t, *p)).collect();
    asked[0] += yes.len();
    for y in yes {
        t.answer_yes(P0, *y);
    }
    let before = t.g.player(P0).library.clone();
    let others: Vec<_> = t.g.players[1..].iter().map(|p| p.library.clone()).collect();
    let since = t.asked().len();
    let s = snap(t);
    run(t, how);
    let mut lines: Vec<String> = want.iter().map(|x| x.to_string()).collect();
    if eye == Surveil {
        for c in gone {
            lines.push(format!("{}@L0 -> G0", t.obj_now(*c).chars.name));
        }
    }
    let mut have = s.changes(t);
    for v in [&mut have, &mut lines] {
        v.retain(|l| !from.iter().any(|f| l.contains(f.as_str())));
        v.sort();
    }
    assert_eq!(have, lines, "what changed");
    let looks: Vec<_> = t
        .offered_since(since)
        .into_iter()
        .filter_map(|(p, d)| match d {
            Decision::Scry { cards } => Some((p, Scry, cards)),
            Decision::Surveil { cards } => Some((p, Surveil, cards)),
            _ => None,
        })
        .collect();
    let (p, how, seen) = match &looks[..] {
        [one] => one.clone(),
        v => panic!("one scry or surveil, not {v:?}"),
    };
    assert_eq!((p, how), (P0, eye), "who does what");
    let (mut seen, mut top) = (seen, top.to_vec());
    seen.sort();
    top.sort();
    assert_eq!(seen, top, "the top cards");
    let mut lib = before[..before.len() - top.len()].to_vec();
    lib.extend(kept.iter().rev());
    let mut now = t.g.player(P0).library.clone();
    if eye == Scry {
        let mut under: Vec<ObjectId> = now.drain(..away).collect();
        under.sort();
        let mut gone = gone.to_vec();
        gone.sort();
        assert_eq!(under, gone, "on the bottom");
    }
    assert_eq!(now, lib, "the library");
    let same: Vec<_> = t.g.players[1..].iter().map(|p| p.library.clone()).collect();
    assert_eq!(same, others, "the other libraries");
    let now: Vec<usize> = everyone(t).iter().map(|p| asked_yes(t, *p)).collect();
    assert_eq!(now, asked, "who is asked a yes/no question");
}

#[track_caller]
fn all_looks(
    t: &mut TestGame,
    eye: Eye,
    n: usize,
    yes: &[bool],
    want: &[&str],
    how: How,
    forks: bool,
) {
    t.settle();
    for p in everyone(t) {
        stack_library(t, p, &TOPS[..n + 1]);
    }
    let lib = &t.g.player(P0).library;
    let top: Vec<ObjectId> = lib.iter().rev().take(n).copied().collect();
    if forks {
        let (mut f, from) = elsewhere(t);
        one_look(&mut f, (eye, &top), 1, (yes, want), &from, how);
    }
    for away in [0, n] {
        let mut f = fork_answered(t);
        one_look(&mut f, (eye, &top), away, (yes, want), &[], how);
    }
    one_look(t, (eye, &top), 1, (yes, want), &[], how);
}

/// Everything on the stack resolves: P0 scries or surveils `n` (once, and nobody else does; the
/// first card goes away, and in copies of the game none or all do), nobody is asked a yes/no
/// question, and exactly `want` changes besides ([`Snap::changes`]). The same in the game
/// [`elsewhere`].
#[track_caller]
pub fn sees(t: &mut TestGame, eye: Eye, n: usize, want: &[&str]) {
    all_looks(t, eye, n, &[], want, How::All, true);
}

/// As [`sees`], only in this game.
#[track_caller]
pub fn sees_here(t: &mut TestGame, eye: Eye, n: usize, want: &[&str]) {
    all_looks(t, eye, n, &[], want, How::All, false);
}

/// As [`sees`], P0 (nobody else) being asked as many yes/no questions as `yes` answers.
#[track_caller]
pub fn sees_if(t: &mut TestGame, eye: Eye, n: usize, yes: &[bool], want: &[&str]) {
    all_looks(t, eye, n, yes, want, How::All, true);
}

/// As [`sees`] for the top object of the stack.
#[track_caller]
pub fn sees1(t: &mut TestGame, eye: Eye, n: usize, want: &[&str]) {
    all_looks(t, eye, n, &[], want, How::Top, true);
}

/// How many times a player has scryed or surveilled.
pub fn looks_so_far(t: &TestGame) -> usize {
    let look = |d: &Decision| matches!(d, Decision::Scry { .. } | Decision::Surveil { .. });
    t.offered().iter().filter(|(_, d)| look(d)).count()
}

/// Puts one more card than `n[i]` (if any) on top of the library of each player `i`: what
/// milling those numbers changes, with `want`.
fn to_mill(t: &mut TestGame, n: &[usize], want: &[&str]) -> Vec<String> {
    let mut v: Vec<String> = want.iter().map(|x| x.to_string()).collect();
    for (i, k) in n.iter().enumerate() {
        if *k > 0 {
            let cards: Vec<&str> = TOPS.iter().cycle().take(k + 1).copied().collect();
            stack_library(t, PlayerId(i as u8), &cards);
            v.extend(cards[..*k].iter().map(|c| format!("{c}@L{i} -> G{i}")));
        }
    }
    merged(v)
}

/// The lines sorted, equal ones as one ("2x ..."), as [`Snap::changes`] has them.
pub fn merged(mut v: Vec<String>) -> Vec<String> {
    v.sort();
    let mut out: Vec<String> = vec![];
    while let Some(x) = v.first().cloned() {
        let n = v.iter().take_while(|y| **y == x).count();
        v.drain(..n);
        out.push(if n > 1 { format!("{n}x {x}") } else { x });
    }
    out
}

fn strs(v: &[String]) -> Vec<&str> {
    v.iter().map(|x| x.as_str()).collect()
}

/// Everything on the stack resolves: each player `i` mills the top `n[i]` cards of their
/// library (CR 701.17a), nobody is asked a yes/no question, and exactly `want` changes besides,
/// as in [`res`].
#[track_caller]
pub fn mills(t: &mut TestGame, n: &[usize], want: &[&str]) {
    let v = to_mill(t, n, want);
    res(t, &strs(&v));
}

/// As [`mills`], P0 being asked as many yes/no questions as `yes` answers.
#[track_caller]
pub fn mills_if(t: &mut TestGame, yes: &[bool], n: &[usize], want: &[&str]) {
    let v = to_mill(t, n, want);
    res_yes(t, yes, &strs(&v));
}

/// As [`mills`], only in this game ([`res_here`]).
#[track_caller]
pub fn mills_here(t: &mut TestGame, n: &[usize], want: &[&str]) {
    let v = to_mill(t, n, want);
    res_here(t, &strs(&v));
}

/// As [`mills`] for the top object of the stack.
#[track_caller]
pub fn mills1(t: &mut TestGame, n: &[usize], want: &[&str]) {
    let v = to_mill(t, n, want);
    res1(t, &strs(&v));
}

/// As [`mills1`], P0 being asked one yes/no question and answering `yes`.
#[track_caller]
pub fn mills1_may(t: &mut TestGame, yes: bool, n: &[usize], want: &[&str]) {
    let v = to_mill(t, n, want);
    res1_may(t, yes, &strs(&v));
}

/// The permanents `ids` are destroyed at the same time: exactly `n` abilities trigger. They stay
/// on the stack.
#[track_caller]
pub fn die_together(t: &mut TestGame, ids: &[ObjectId], n: usize) {
    let before = t.stack_len();
    t.g.destroy_all(ids.to_vec(), None, false);
    assert!(ids.iter().all(|i| !t.on_battlefield(*i)), "they died");
    stacked(t, before + n, "they died at the same time");
}

/// `id` becomes tapped (an effect): exactly `n` abilities trigger. They stay on the stack.
#[track_caller]
pub fn taps_n(t: &mut TestGame, id: ObjectId, n: usize) {
    let before = t.stack_len();
    t.g.tap(id);
    assert!(tapped(t, id));
    stacked(t, before + n, "it became tapped");
}

/// The Ring tempts `p` (Birthday Escape, paid with a new Island, which draws a card first), who
/// chooses `who` as their Ring-bearer (if there's a choice): exactly `n` abilities trigger. They
/// stay on the stack.
#[track_caller]
pub fn tempts_n(t: &mut TestGame, p: PlayerId, who: Option<ObjectId>, n: usize) {
    if let Some(w) = who {
        t.answer_choose(p, &[obj(w)]);
    }
    cast_n(t, p, "Birthday Escape", &[], 0);
    t.resolve();
    // (With one creature there was no choice.)
    t.clear_answers();
    stacked(t, n, "the Ring tempted a player");
    assert_eq!(mtg_engine::kwa::ring::ring_bearer(&t.g, p), who);
}

/// The `i`th choice among objects (not targets) from the end: whose it was, of how many (at
/// least, at most), and the names of what was offered, sorted.
#[track_caller]
pub fn choice_names(t: &TestGame, i: usize) -> (PlayerId, (u32, u32), Vec<String>) {
    let v: Vec<_> = t
        .offered()
        .into_iter()
        .filter_map(|(q, d)| match d {
            Decision::ChooseEntities {
                candidates,
                min,
                max,
                ..
            } => Some((q, (min, max), names(t, &candidates))),
            _ => None,
        })
        .collect();
    v[v.len() - 1 - i].clone()
}

/// Nothing triggers in `step` of the other players' turns, from the next player's turn on, and
/// `n` abilities do in P0's.
#[track_caller]
pub fn only_mine(t: &mut TestGame, step: Step, n: usize) {
    for p in &everyone(t)[1..] {
        jump_to(t, *p, step);
        quiet(t, *p, step);
    }
    trigger_at(t, P0, step, n);
}

/// It's a step before `step` of `p`'s turn now (a jump): the main phase, or the end step of the
/// turn before.
pub fn jump_to(t: &mut TestGame, p: PlayerId, step: Step) {
    if step <= Step::PrecombatMain {
        let n = t.g.players.len() as u8;
        t.set_step(PlayerId((p.0 + n - 1) % n), Step::End);
    } else {
        jump(t, p);
    }
}

/// The last choice among objects (not targets) was `p`'s, of `n.0` to `n.1` of the objects with
/// exactly these names (cards in the zone they've moved to, say).
#[track_caller]
pub fn chose_among(t: &TestGame, p: PlayerId, n: (u32, u32), want: &[&str]) {
    let (q, c, b) = t
        .offered()
        .into_iter()
        .rev()
        .find_map(|(q, d)| match d {
            Decision::ChooseEntities {
                candidates,
                min,
                max,
                ..
            } => Some((q, candidates, (min, max))),
            _ => None,
        })
        .expect("a choice");
    let mut want: Vec<String> = want.iter().map(|x| x.to_string()).collect();
    want.sort();
    assert_eq!((q, b, names(t, &c)), (p, n, want), "who chooses what");
}

/// `n` (a card of P1's under P0's control, in the case's game) dies, and one ability triggers;
/// none does when another creature dies, or when `n` is exiled or returned to a hand (CR
/// 700.4). Returns it.
#[track_caller]
pub fn stolen_dies(t: &mut TestGame, n: &str) -> ObjectId {
    for z in [Zone::Exile, Zone::Hand(P0)] {
        let c = t.battlefield(P0, n);
        goes(t, c, z, 0);
    }
    let c = t.battlefield(P1, n);
    give(t, c, P0);
    for p in [P0, P1] {
        let m = t.battlefield(p, "Hill Giant");
        die_n(t, m, 0);
    }
    die_n(t, c, 1);
    c
}

/// The answers queued for the next scry or surveil: everything stays on top.
pub fn keep_all(t: &mut TestGame, eye: Eye, cards: &[ObjectId]) {
    let kind = if eye == Scry {
        DecisionKind::Scry
    } else {
        DecisionKind::Surveil
    };
    t.answer(P0, kind, Answer::Split(cards.to_vec(), vec![]));
}

/// Who sacrifices or discards what: a player, the objects that qualify, and those they choose.
pub type Edict<'a> = (PlayerId, &'a [ObjectId], &'a [ObjectId]);

/// What happens to a permanent that's sacrificed or a card in a hand that's discarded, as
/// [`Snap::changes`] has it.
fn lost(t: &TestGame, id: ObjectId) -> String {
    let o = t.obj_now(id);
    let (name, p) = (&o.chars.name, o.controller.0);
    match o.kind {
        _ if o.zone == Zone::Hand(o.owner) => format!("{name}@H{0} -> G{0}", o.owner.0),
        mtg_engine::object::ObjKind::Token => format!("{name}@{p} -> gone"),
        _ => format!("{name}@{p} -> G{}", o.owner.0),
    }
}

/// The choices among objects (not targets) since there were `from` decisions: whose, of how
/// many, and among which (sorted).
pub fn choices_since(t: &TestGame, from: usize) -> Vec<(PlayerId, (u32, u32), Vec<ObjectId>)> {
    let ids = |v: Vec<Entity>| -> Vec<ObjectId> {
        let mut v: Vec<ObjectId> = v
            .into_iter()
            .filter_map(|e| match e {
                Entity::Object(o) => Some(o),
                _ => None,
            })
            .collect();
        v.sort();
        v
    };
    t.offered_since(from)
        .into_iter()
        .filter_map(|(p, d)| match d {
            Decision::ChooseEntities {
                candidates,
                min,
                max,
                ..
            } => Some((p, (min, max), ids(candidates))),
            _ => None,
        })
        .collect()
}

/// Everything on the stack resolves, and each of `who`, in this order (CR 101.4), sacrifices
/// permanents of their choice (or discards cards of their choice): exactly those that qualify
/// are offered. Besides, exactly `want` changes. The players are asked as many yes/no questions
/// as there are answers `yes`. `here`: only in this game (see [`res_here`]).
#[track_caller]
fn edicts_as(t: &mut TestGame, who: &[Edict], want: &[&str], yes: &[(PlayerId, bool)], here: bool) {
    t.settle();
    let from = t.asked().len();
    let mut lines: Vec<String> = want.iter().map(|x| x.to_string()).collect();
    for (p, _, pick) in who {
        t.answer_choose(*p, &objs(pick));
        lines.extend(pick.iter().map(|i| lost(t, *i)));
    }
    let lines = merged(lines);
    match (here, yes) {
        (true, []) => res_here(t, &strs(&lines)),
        (true, [(P0, y)]) => res_may_here(t, *y, &strs(&lines)),
        (true, _) => panic!("one question of P0's"),
        (false, y) => res_who(t, y, &strs(&lines)),
    };
    let mut asked = vec![];
    for (p, among, pick) in who {
        let n = pick.len() as u32;
        let mut v = among.to_vec();
        v.sort();
        asked.push((*p, (n, n), v));
    }
    assert_eq!(choices_since(t, from), asked, "who chooses among what");
}

#[track_caller]
pub fn edicts(t: &mut TestGame, who: &[Edict], want: &[&str]) {
    edicts_as(t, who, want, &[], false);
}

/// As [`edicts`], only in this game.
#[track_caller]
pub fn edicts_here(t: &mut TestGame, who: &[Edict], want: &[&str]) {
    edicts_as(t, who, want, &[], true);
}

/// As [`edicts`] where P0 may, and does, sacrifice.
#[track_caller]
pub fn may_edicts(t: &mut TestGame, who: &[Edict], want: &[&str]) {
    edicts_as(t, who, want, &[(P0, true)], false);
}

/// `n` creatures, one for each name, that `p` controls.
pub fn have_all<const N: usize>(t: &mut TestGame, p: PlayerId, names: [&str; N]) -> [ObjectId; N] {
    names.map(|n| t.battlefield(p, n))
}

/// The flip card `name`, flipped (CR 710), under `p`'s control (setup).
pub fn flipped(t: &mut TestGame, p: PlayerId, name: &str) -> ObjectId {
    let id = t.battlefield(p, name);
    assert!(mtg_engine::flip::flip(&mut t.g, id));
    t.g.recompute();
    id
}

/// A new predefined token (CR 111.10) of `p`'s: "Clue", "Powerstone", "Treasure" ... (setup).
pub fn token_named(t: &mut TestGame, p: PlayerId, name: &str) -> ObjectId {
    let spec = mtg_engine::tokens::predefined(name).expect("a predefined token");
    let spec = TokenCreate {
        chars: mtg_engine::tokens::token_characteristics(&spec),
        card: None,
        tapped: false,
        attacking: None,
        copy_of: None,
        copy_exceptions: vec![],
    };
    let id = t.g.create_tokens(p, spec, 1, None)[0];
    t.settle();
    id
}

/// Gives `p` `n` energy counters (setup).
pub fn set_energy(t: &mut TestGame, p: PlayerId, n: u32) {
    t.g.players[p.idx()].counters.insert("energy".into(), n);
}

/// As [`edicts`], the players giving these answers to yes/no questions.
#[track_caller]
pub fn edicts_who(t: &mut TestGame, yes: &[(PlayerId, bool)], who: &[Edict], want: &[&str]) {
    edicts_as(t, who, want, yes, false);
}

/// Cards in `p`'s hand (setup), with those names.
pub fn in_hand<const N: usize>(t: &mut TestGame, p: PlayerId, names: [&str; N]) -> [ObjectId; N] {
    names.map(|n| t.hand(p, n))
}

/// Everything on the stack resolves: P0 (nobody else) chooses `n.0` to `n.1` of exactly the
/// cards `among` in `p`'s hand, and `pick` are discarded; besides, exactly `want` changes. If
/// `shows`, `p` revealed exactly their hand, otherwise nobody revealed anything.
#[track_caller]
pub fn robs(
    t: &mut TestGame,
    p: PlayerId,
    (among, pick): (&[ObjectId], &[ObjectId]),
    n: (u32, u32),
    shows: bool,
    want: &[&str],
) {
    t.settle();
    let from = t.asked().len();
    let mut hand = t.g.player(p).hand.clone();
    t.answer_choose(P0, &objs(pick));
    let mut lines: Vec<String> = want.iter().map(|x| x.to_string()).collect();
    lines.extend(pick.iter().map(|i| lost(t, *i)));
    let events = t.g.turn_events.len();
    res(t, &strs(&merged(lines)));
    let mut v = among.to_vec();
    v.sort();
    assert_eq!(choices_since(t, from), [(P0, n, v)], "who chooses what");
    let mut seen = shown_since(t, events);
    seen.sort();
    hand.sort();
    let all: Vec<_> = hand.into_iter().map(|c| (p, c)).collect();
    assert_eq!(seen, if shows { all } else { vec![] }, "what's revealed");
}

/// The cards revealed since there were `from` events this turn, and by whom.
pub fn shown_since(t: &TestGame, from: usize) -> Vec<(PlayerId, ObjectId)> {
    let mut v: Vec<(PlayerId, ObjectId)> = vec![];
    for e in &t.g.turn_events[from..] {
        if let Event::Custom {
            name,
            player: Some(p),
            obj: Some(o),
            ..
        } = e
        {
            if name == mtg_engine::reveal::REVEALED && !v.contains(&(*p, *o)) {
                v.push((*p, *o));
            }
        }
    }
    v
}

/// Everything on the stack resolves: `p` discards `n` cards at random (CR 701.9b: nobody chooses
/// them; `p`'s hand is some Forests), P0 being asked as many yes/no questions as `yes`
/// answers, and exactly `want` changes besides.
#[track_caller]
pub fn at_random(t: &mut TestGame, p: PlayerId, n: usize, yes: &[bool], want: &[&str]) {
    let from = t.asked().len();
    for _ in 0..n + 2 {
        t.hand(p, "Forest");
    }
    let mut lines: Vec<String> = want.iter().map(|x| x.to_string()).collect();
    lines.extend((0..n).map(|_| format!("Forest@H{0} -> G{0}", p.0)));
    res_yes(t, yes, &strs(&merged(lines)));
    assert_eq!(choices_since(t, from), [], "nobody chooses");
    empty_hand(t, p);
}

/// The top object of the stack resolves: the players are asked as many yes/no questions as
/// there are `answers`, and give those, and exactly `want` changes; the same in the game
/// [`elsewhere`].
#[track_caller]
pub fn top_who(t: &mut TestGame, answers: &[(PlayerId, bool)], want: &[&str]) {
    t.settle();
    let (mut f, from) = elsewhere(t);
    let once = |t: &mut TestGame, from: &[String]| {
        let mut asked: Vec<usize> = everyone(t).iter().map(|p| asked_yes(t, *p)).collect();
        for (p, y) in answers {
            asked[p.idx()] += 1;
            t.answer_yes(*p, *y);
        }
        let s = snap(t);
        t.resolve();
        let mut lines: Vec<String> = want.iter().map(|x| x.to_string()).collect();
        let mut have = s.changes(t);
        for v in [&mut have, &mut lines] {
            v.retain(|l| !from.iter().any(|f| l.contains(f.as_str())));
            v.sort();
        }
        assert_eq!(have, lines, "what changed");
        let now: Vec<usize> = everyone(t).iter().map(|p| asked_yes(t, *p)).collect();
        assert_eq!(now, asked, "who is asked a yes/no question");
    };
    once(&mut f, &from);
    once(t, &[]);
}

/// The spell below the top object of the stack is countered (setup): what triggered resolves
/// without it.
pub fn counter_below(t: &mut TestGame) {
    let s = t.g.stack[t.g.stack.len() - 2];
    t.g.counter(s, None);
    t.settle();
}

/// The card `id` (in a hand or graveyard) isn't there any more (setup).
pub fn vanish_card(t: &mut TestGame, id: ObjectId) {
    let o = t.obj_now(id).owner;
    t.g.move_object(id, Zone::Outside(o), MoveCause::Effect, None);
}

/// `p` could cast a new `name` for exactly this mana now ([`costs`]; `p` has no other source of
/// mana), given as one letter a mana.
#[track_caller]
pub fn price(t: &TestGame, p: PlayerId, name: &str, mana: &str) {
    let mut f = fork(t);
    let c = f.hand(p, name);
    let mana: Vec<ManaType> = mana
        .chars()
        .map(|m| match m {
            'W' => ManaType::W,
            'U' => ManaType::U,
            'B' => ManaType::B,
            'R' => ManaType::R,
            'G' => ManaType::G,
            _ => ManaType::C,
        })
        .collect();
    costs(&f, p, c, &mana);
}

/// "You may pay. When you do, [...] target [...]": the one ability on the stack resolves. If P0
/// doesn't pay, nothing changes; when P0 does, `paid` changes, and then the ability with the
/// target `at` triggers: it's on the stack now (CR 603.12), having been able to target exactly
/// `among`.
#[track_caller]
pub fn pays_when(t: &mut TestGame, paid: &[&str], at: ObjectId, among: &[ObjectId]) {
    stacked(t, 1, "it triggered");
    res_may(&mut fork(t), false, &[]);
    let mut f = fork(t);
    f.answer_yes(P0, false);
    f.resolve();
    stacked(&mut f, 0, "P0 didn't pay");
    let asked = everyone(t).iter().map(|p| asked_yes(t, *p)).sum::<usize>();
    let aims = aimed(t);
    t.answer_yes(P0, true);
    aim(t, at);
    let s = snap(t);
    assert_eq!(aimed(t), aims, "no target before the payment");
    t.resolve();
    s.diff(t, paid);
    stacked(t, 1, "P0 paid");
    let now = everyone(t).iter().map(|p| asked_yes(t, *p)).sum::<usize>();
    assert_eq!((now - asked, aimed(t) - aims), (1, 1), "what P0 is asked");
    offered(t, &objs(among));
}

/// The active player's turn goes on to its postcombat main phase ("until end of combat" is
/// over), where `id` still is `pt` with `kws`.
#[track_caller]
pub fn lasts(t: &mut TestGame, id: ObjectId, pt: (i32, i32), kws: &[K]) {
    let ap = t.g.turn.active;
    t.advance_to(ap, Step::PostcombatMain);
    is(t, id, pt, kws);
}

/// This combat phase of P0's ends, and P0 gets another one after an additional main phase of
/// the same turn, with `ids` untapped.
pub fn another_combat(t: &mut TestGame, ids: &[ObjectId]) {
    t.advance_to(P0, Step::PostcombatMain);
    jump(t, P0);
    for id in ids {
        untap(t, *id);
    }
}

/// The private looks at hands there were since the log had `from` entries, in order: who
/// looked, and at whose hand.
pub fn looks_since(t: &TestGame, from: usize) -> Vec<String> {
    let looks = t.g.log[from..]
        .iter()
        .filter(|l| l.text.contains(" looks at "));
    looks
        .filter_map(|l| l.text.split(':').next().map(String::from))
        .collect()
}

/// The turn is over and it's P1's: what kept `blocker` from blocking `attacker` this turn no
/// longer does (P1 has the attacker now, P0 the blocker).
#[track_caller]
pub fn blocks_next_turn(t: &TestGame, attacker: ObjectId, blocker: ObjectId) {
    let f = &mut fork(t);
    end_combat(f);
    f.clear_answers();
    give(f, attacker, P1);
    give(f, blocker, P0);
    next_main(f, P1);
    untap(f, attacker);
    untap(f, blocker);
    super::vg4g_common::declare(f, &[(attacker, pl(P0))]);
    f.advance_to(P1, Step::DeclareAttackers);
    assert!(f.g.is_attacking(attacker));
    let options = mtg_engine::combat::block_options(&f.g, &[P0]);
    assert!(
        mtg_engine::combat::block_declaration_legal(&f.g, &options, &[(blocker, attacker)]),
        "it was for one turn only"
    );
}

/// As `discards`, with exactly `n` abilities triggering; they resolve.
#[track_caller]
pub fn discards_n(t: &mut TestGame, p: PlayerId, names: &[&str], n: usize) {
    let cs: Vec<_> = names.iter().map(|n| (p, t.hand(p, n))).collect();
    t.g.discard_together(&cs, None);
    stacked(t, n, "cards were discarded");
    t.resolve_all();
}

/// The ability of the token `id`, a Food or a Treasure (CR 111.10a–b), in its controller's
/// turn and in another player's: what it costs, and what that player gets.
#[track_caller]
pub fn cracks(t: &TestGame, id: ObjectId) {
    let p = t.obj_now(id).controller;
    let food = t.obj_now(id).chars.has_subtype("Food");
    let text = if food { "gain 3 life" } else { "add one mana" };
    for q in everyone(t).into_iter().filter(|q| *q == P0 || *q == P1) {
        let f = &mut fork(t);
        f.g.stack.clear();
        jump(f, q);
        for l in f.g.battlefield.clone() {
            // (Another Food might pay: The Cabbage Merchant.)
            let o = &f.obj_now(l).chars;
            let more = o.has_subtype("Food") || o.has_subtype("Treasure");
            if o.card_types.contains(CardType::Land) || (more && l != id) {
                vanish(f, l);
            }
        }
        f.settle();
        untap(f, id);
        if food {
            f.lands(p, "Wastes", 1);
            assert!(act(f, p, id, text, &[]).is_err(), "it costs {{2}}");
            f.lands(p, "Wastes", 1);
        }
        {
            let f = &mut fork(f);
            tap(f, id);
            assert!(act(f, p, id, text, &[]).is_err(), "it's tapped");
        }
        let other = if p == P0 { P1 } else { P0 };
        f.lands(other, "Wastes", 2);
        assert!(act(&mut fork(f), other, id, text, &[]).is_err(), "its controller's");
        f.answer(p, DecisionKind::Option, Answer::Index(1));
        let (s, yes) = (snap(f), asked_yes(f, p));
        act(f, p, id, text, &[]).expect("the token's ability");
        let gone = format!("{} -> gone", at(f, id, p));
        let life = format!("P{} life +3", p.0);
        let paid = format!("2x Wastes@{} tapped", p.0);
        let mana = format!("P{} mana U=1", p.0);
        if food {
            assert_eq!(f.stack_len(), 1, "it's no mana ability");
            f.resolve();
            s.diff(f, &[&gone, &life, &paid]);
        } else {
            f.settle();
            s.diff(f, &[&gone, &mana]);
        }
        assert_eq!(asked_yes(f, p), yes, "no choice");
    }
}

fn at(t: &TestGame, id: ObjectId, p: PlayerId) -> String {
    format!("{}@{}", t.obj_now(id).chars.name, p.0)
}
