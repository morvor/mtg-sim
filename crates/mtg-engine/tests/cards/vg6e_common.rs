//! Helpers for the `vg6e_*` structure-coverage tests (item `verified-gap-6`): triggered
//! abilities that look at, reveal or exile cards from the top of a library, and that tap or
//! untap permanents. What an ability does is compared with the whole game before it, as in
//! `vg6d_common`.

#![allow(dead_code)]

pub use super::vg4f_common::crown;
pub use super::vg6c_common::{all_of, lent, only_players, seed, shown, three, unasked};
pub use super::vg6d_common::*;
use mtg_engine::object::StackKind;

/// Where the cards taken from the top of a library go.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum To {
    Hand,
    Field,
    Tapped,
    /// Onto the battlefield tapped and attacking.
    Attacking,
    /// On top of the library.
    Top,
    /// Elsewhere, as [`Snap::changes`] writes it after "->".
    As(&'static str),
}

/// Where the rest go.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Rest {
    /// On the bottom in a random order: nobody orders them.
    Random,
    /// On the bottom in any order: P0 orders them.
    Any,
    Yard,
}

/// Which cards are revealed (CR 701.20a).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Show {
    None,
    Taken,
    All,
}

/// "Look at the top `n` cards of your library. [You may] [reveal] ... `take` card(s) from among
/// them `to` .... Put the rest `rest`."
#[derive(Clone, Copy)]
pub struct Look<'a> {
    pub n: usize,
    /// At least and at most how many are taken; `(99, 99)`: all that match, without a choice.
    pub take: (u32, u32),
    pub to: To,
    pub show: Show,
    pub rest: Rest,
    /// "You may [do something. If you do,] look at ...": P0 is asked first.
    pub may: bool,
    /// "You may put one": P0 is asked whether to, and then which.
    pub yn: bool,
    /// What else changes if a card was taken ([`Snap::changes`]), and if none was.
    pub then: &'a [&'a str],
    pub or: &'a [&'a str],
}

/// "Look at the top `n` cards of your library. You may reveal a ... card from among them and
/// put it into your hand. Put the rest on the bottom of your library in a random order."
pub const fn may_take(n: usize) -> Look<'static> {
    Look {
        n,
        take: (0, 1),
        to: To::Hand,
        show: Show::Taken,
        rest: Rest::Random,
        may: false,
        yn: false,
        then: &[],
        or: &[],
    }
}

/// A choice among objects: what is offered, what P0 takes, and at least and at most how many.
pub type Pick = (Vec<Entity>, Vec<Entity>, (u32, u32));

/// What else P0 decides as an ability resolves that looks at cards: how many yes/no questions
/// (all answered yes), a choice before the cards are looked at, and one after.
#[derive(Clone, Default)]
pub struct More {
    pub yes: usize,
    pub before: Option<Pick>,
    pub after: Option<Pick>,
    /// A card put on top of those looked at (it's drawn first).
    pub above: Option<&'static str>,
    /// P0 answers no.
    pub no: bool,
}

/// Lines, sorted, equal ones as one ("2x ..."), as [`Snap::changes`] has them.
fn collapse(mut v: Vec<String>) -> Vec<String> {
    v.sort();
    let mut out: Vec<String> = vec![];
    while let Some(x) = v.first().cloned() {
        let n = v.iter().take_while(|y| **y == x).count();
        v.drain(..n);
        out.push(if n > 1 { format!("{n}x {x}") } else { x });
    }
    out.sort();
    out
}

/// A copy of the game (with the answers queued for it) in which "you", who controls the
/// abilities on the stack (CR 109.5), is neither the player whose turn it is (outside combat)
/// nor the owner or controller of the permanents they're from.
pub fn elsewhere(t: &TestGame) -> TestGame {
    let mut f = fork_answered(t);
    let next = |t: &TestGame, p: PlayerId| PlayerId((p.0 + 1) % t.g.players.len() as u8);
    for a in f.g.stack.clone() {
        let kind = f.g.obj(a).stack.as_ref().map(|s| s.kind.clone());
        if let Some(StackKind::Triggered { source, .. }) = kind {
            if f.g.battlefield.contains(&source) {
                let p = next(&f, f.g.obj(a).controller);
                let o = f.g.obj_mut(source);
                (o.owner, o.controller, o.base_controller) = (p, p, p);
            }
        }
    }
    let quiet = [Step::Upkeep, Step::Draw, Step::BeginningOfCombat, Step::End];
    if f.g.turn.step.is_main() || quiet.contains(&f.g.turn.step) {
        f.g.turn.active = next(&f, P0);
    }
    f.g.dirty = true;
    f.g.recompute();
    f
}

/// The names of `ids` and where they are, for a message.
fn named(t: &TestGame, ids: &[ObjectId]) -> Vec<String> {
    ids.iter()
        .map(|i| t.obj_now(*i).chars.name.to_string())
        .collect()
}

/// The decisions players made since there were `from`.
fn since(t: &TestGame, from: usize) -> Vec<(PlayerId, Decision)> {
    t.offered().into_iter().skip(from).collect()
}

/// The last order P0 was asked for since there were `from` decisions: the cards in the order
/// they were listed.
fn listed(t: &TestGame, from: usize, of: &[ObjectId]) -> Option<Vec<ObjectId>> {
    since(t, from).into_iter().rev().find_map(|(p, d)| match d {
        Decision::Order { items, .. } => {
            assert_eq!(p, P0, "P0 orders the cards");
            let find = |s: &String| {
                let is = |i: &&ObjectId| {
                    let name = &t.g.obj(**i).chars.name;
                    *s == name.to_string() || *s == format!("{name} {i}")
                };
                *of.iter()
                    .find(is)
                    .unwrap_or_else(|| panic!("{s} isn't one"))
            };
            Some(items.iter().map(find).collect())
        }
        _ => None,
    })
}

/// The top object of the stack resolves, and P0 looks at the top `l.n` cards of their library,
/// which are `names` but for the last (top first): the last lies below them. Exactly those with
/// the indices `yes` can be taken, and P0 takes `take`. Checks what was offered, that nobody
/// else decided anything and there was no yes/no question, where each card went, in which
/// order, what was revealed and that nothing else changed but `also`.
#[track_caller]
fn look_here(
    t: &mut TestGame,
    names: &[&str],
    yes: &[usize],
    take: &[usize],
    l: &Look,
    also: &[String],
    x: &More,
) {
    assert_eq!(names.len(), l.n + 1);
    let mut ids: Vec<ObjectId> = names.iter().rev().map(|c| t.library_top(P0, c)).collect();
    ids.reverse();
    if let Some(c) = x.above {
        t.library_top(P0, c);
    }
    let at = |v: &[usize]| -> Vec<ObjectId> { v.iter().map(|i| ids[*i]).collect() };
    let (offer, taken) = (at(yes), at(take));
    let rest: Vec<ObjectId> = ids[..l.n]
        .iter()
        .copied()
        .filter(|i| !taken.contains(i))
        .collect();
    let all = l.take.0 == 99;
    let k = offer.len() as u32;
    let least = if l.yn { 1 } else { l.take.0 };
    let bounds = (least.min(k), l.take.1.min(k));
    let cards = (objs(&offer), objs(&taken), bounds);
    let none = yes.is_empty() || (l.yn && take.is_empty());
    let cards = (!none && !all).then_some(cards);
    let picks: Vec<Pick> = [x.before.clone(), cards, x.after.clone()]
        .into_iter()
        .flatten()
        .collect();
    for (_, v, _) in &picks {
        t.answer_choose(P0, v);
    }
    for _ in 0..x.yes {
        t.answer_yes(P0, !x.no);
    }
    if l.yn && !offer.is_empty() {
        t.answer_yes(P0, !taken.is_empty());
    }
    if l.rest == Rest::Any && rest.len() > 1 {
        let back = (0..rest.len()).rev().collect();
        t.answer(P0, DecisionKind::Order, Answer::Indices(back));
    }
    let (from, events) = (t.offered().len(), t.g.turn_events.len());
    let s = snap(t);
    t.resolve();
    // Who chose what.
    let (mut chosen, mut yes) = (0, 0);
    for (p, d) in since(t, from) {
        assert_eq!(p, P0, "P0 decides: {d:?}");
        match d {
            Decision::ChooseEntities {
                candidates,
                min,
                max,
                ..
            } => {
                if candidates.is_empty() {
                    continue;
                }
                let every = (candidates.len() as u32, candidates.len() as u32);
                if all && (min, max) == every && exactly(&candidates, &objs(&offer)) {
                    continue;
                }
                let (offer, _, n) = picks.get(chosen).unwrap_or_else(|| {
                    panic!("no such choice: {candidates:?} {min} {max} of {names:?}")
                });
                chosen += 1;
                assert!(
                    exactly(&candidates, offer),
                    "offered {candidates:?}, not {offer:?} of {ids:?} {names:?}"
                );
                assert_eq!((min, max), *n, "how many");
            }
            // (The owner of cards put into a graveyard orders them too, CR 404.3.)
            // (The timestamps of what enters at the same time, CR 613.7m.)
            Decision::Order { prompt, .. } if prompt.starts_with("Order objects entering") => {
                assert!(taken.len() > 1);
            }
            Decision::Order { .. } => {
                assert_ne!(l.rest, Rest::Random, "nobody orders them: {d:?}")
            }
            Decision::YesNo { .. } => yes += 1,
            d => panic!("{d:?}"),
        }
    }
    let asked = x.yes + (l.yn && !offer.is_empty()) as usize;
    assert_eq!((chosen, yes), (picks.len(), asked), "choices, questions");
    // Where they went, and what else changed.
    let label = |i: &ObjectId| format!("{}@L0", t.g.obj(*i).chars.name);
    let mut want: Vec<String> = also.to_vec();
    for i in &taken {
        let z = match l.to {
            To::Hand => "H0",
            To::Field => "B0",
            To::Tapped => "B0 tapped",
            To::Attacking => "B0 tapped attacking",
            To::As(z) => z,
            To::Top => continue,
        };
        want.push(format!("{} -> {z}", label(i)));
    }
    if l.rest == Rest::Yard {
        want.extend(rest.iter().map(|i| format!("{} -> G0", label(i))));
    }
    // (A revealed card that stays in the library may be a new object, CR 701.20d.)
    let mut have = s.changes(t);
    have.retain(|x| !x.contains("@L0 -> L0"));
    have.sort();
    assert_eq!(have, collapse(want), "what changed");
    let lib = all_of(t, P0);
    let now = |v: &[ObjectId]| -> Vec<ObjectId> { v.iter().map(|i| t.g.current(*i)).collect() };
    let sorted = |mut v: Vec<ObjectId>| {
        v.sort();
        v
    };
    let mut up = lib.iter().rev().copied();
    if l.to == To::Top && !taken.is_empty() {
        assert_eq!(up.next(), Some(t.g.current(taken[0])), "it's on top");
    }
    assert_eq!(up.next(), Some(t.g.current(ids[l.n])), "the next card");
    if l.rest != Rest::Yard {
        let low: Vec<ObjectId> = lib[..rest.len()].to_vec();
        let (a, b) = (sorted(low.clone()), sorted(now(&rest)));
        assert_eq!(a, b, "on the bottom: {:?}", named(t, &rest));
        if l.rest == Rest::Any && rest.len() > 1 {
            // Listed top first, and answered the other way round.
            let order = listed(t, from, &rest).expect("P0 orders them");
            assert_eq!(low, now(&order), "in P0's order");
        }
    }
    let public = match l.show {
        Show::None => vec![],
        Show::Taken => sorted(now(&taken)),
        Show::All => sorted(now(&ids[..l.n])),
    };
    assert_eq!(shown(t, events), public, "revealed");
}

/// The lines `also` as they are in `f` ([`elsewhere`]), where the abilities' sources are another
/// player's.
fn there(t: &TestGame, f: &TestGame, also: &[&str]) -> Vec<String> {
    let moved: Vec<(String, String)> =
        t.g.battlefield
            .iter()
            .filter(|i| f.g.battlefield.contains(i) && whose(f, **i) != whose(t, **i))
            .map(|i| {
                let l = |t: &TestGame| format!("{}@{}", t.obj_now(*i).chars.name, whose(t, *i).0);
                (l(t), l(f))
            })
            .collect();
    also.iter()
        .map(|l| {
            let to = moved.iter().find(|(a, _)| l.starts_with(a.as_str()));
            to.map_or(l.to_string(), |(a, b)| l.replacen(a.as_str(), b, 1))
        })
        .collect()
}

/// [`look_here`], and before that the same in a copy of the game in another player's turn, the
/// ability's source being that player's ([`elsewhere`]).
#[track_caller]
pub fn look1(
    t: &mut TestGame,
    names: &[&str],
    yes: &[usize],
    take: &[usize],
    l: &Look,
    also: &[&str],
) {
    look1_more(t, names, yes, take, l, also, &More::default());
}

/// [`look1`], with what else P0 decides.
#[track_caller]
pub fn look1_more(
    t: &mut TestGame,
    names: &[&str],
    yes: &[usize],
    take: &[usize],
    l: &Look,
    also: &[&str],
    x: &More,
) {
    t.settle();
    let mut f = elsewhere(t);
    let lines = there(t, &f, also);
    look_here(&mut f, names, yes, take, l, &lines, x);
    let lines: Vec<String> = also.iter().map(|x| x.to_string()).collect();
    look_here(t, names, yes, take, l, &lines, x);
}

/// The rounds of [`looks`]: the cards on top of the library, those looked at first and one
/// more, and which of them match.
fn rounds_of<'a>(n: usize, yes: &[&'a str], no: &[&'a str]) -> Vec<(Vec<&'a str>, Vec<usize>)> {
    let mut out = vec![];
    let (mut y, mut x) = (yes.to_vec(), no.to_vec());
    let (mut iy, mut ix) = (yes.iter().cycle(), no.iter().cycle());
    while !y.is_empty() || !x.is_empty() || out.is_empty() {
        let mut v: Vec<(&str, bool)> = vec![];
        // At least one that matches, last of those looked at.
        for k in 0..n {
            let left = n - k;
            let want_yes = left == 1 || (k % 2 == 1 && !y.is_empty()) || no.is_empty();
            let c = if want_yes {
                let c = if y.is_empty() {
                    None
                } else {
                    Some(y.remove(0))
                };
                (c.unwrap_or_else(|| iy.next().expect("a match")), true)
            } else {
                let c = if x.is_empty() {
                    None
                } else {
                    Some(x.remove(0))
                };
                (c.unwrap_or_else(|| ix.next().expect("no match")), false)
            };
            v.push(c);
        }
        let hits = (0..n).filter(|i| v[*i].1).collect();
        let mut names: Vec<&str> = v.into_iter().map(|c| c.0).collect();
        names.push(iy.next().expect("a match"));
        out.push((names, hits));
    }
    out
}

/// "Look at the top `l.n` cards of your library ...": `fire` makes the ability trigger (it's on
/// top of the stack then; the permanent `fire` returns is exiled after the ability has resolved)
/// as often as it takes for each of `yes` (cards that match) and `no` (cards that don't) to be
/// among the cards looked at, P0 taking as many as they may; then P0 takes none (if they may),
/// and none of the cards matches. A card that matches always lies just below the ones looked at.
#[track_caller]
pub fn looks(
    t: &mut TestGame,
    l: &Look,
    yes: &[&str],
    no: &[&str],
    mut fire: impl FnMut(&mut TestGame) -> Option<ObjectId>,
) {
    if l.may {
        let c = fire(t);
        declined(t);
        if let Some(c) = c {
            vanish(t, c);
        }
    }
    let mut round = |t: &mut TestGame, names: &[&str], hits: &[usize], take: &[usize]| {
        let c = fire(t);
        let also = if take.is_empty() { l.or } else { l.then };
        let x = More {
            yes: l.may as usize,
            ..More::default()
        };
        look1_more(t, names, hits, take, l, also, &x);
        if let Some(c) = c {
            vanish(t, c);
        }
    };
    let all = rounds_of(l.n, yes, no);
    for (i, (names, hits)) in all.iter().enumerate() {
        let k = (l.take.1 as usize).min(hits.len());
        // Another one each time.
        let take: Vec<usize> = (0..k).map(|j| hits[(i + j) % hits.len()]).collect();
        round(t, names, hits, &take);
    }
    let (names, hits) = &all[0];
    if l.take.0 == 0 {
        round(t, names, hits, &[]);
    }
    if !no.is_empty() {
        let mut names: Vec<&str> = no.iter().cycle().take(l.n).copied().collect();
        names.push(yes[0]);
        round(t, &names, &[], &[]);
    }
}

/// [`looks`] for "When ~ enters": other permanents entering trigger nothing ([`came`]).
#[track_caller]
pub fn enter_looks(t: &mut TestGame, n: &str, l: Look, yes: &[&str], no: &[&str]) {
    cr!("603.2", "603.6a", "109.5");
    looks(t, &l, yes, no, |t| Some(came(t, n)));
}

/// `n`, P0's, dies, and one ability triggers; it doesn't when another creature dies, when `n`
/// is exiled or returned to its owner's hand (CR 700.4).
#[track_caller]
pub fn died(t: &mut TestGame, n: &str) {
    for z in [Zone::Exile, Zone::Hand(P0)] {
        let c = t.battlefield(P0, n);
        goes(t, c, z, 0);
    }
    let c = t.battlefield(P0, n);
    let twin = twin(t, c);
    die_n(t, twin, 0);
    die_n(t, c, 1);
}

/// [`looks`] for "When ~ dies"; P1 owns every other one that dies.
#[track_caller]
pub fn die_looks(t: &mut TestGame, n: &str, l: Look, yes: &[&str], no: &[&str]) {
    cr!("603.2", "603.6c", "700.4", "109.5");
    let mut own = false;
    looks(t, &l, yes, no, |t| {
        own = !own;
        if own {
            died(t, n);
        } else {
            let c = lent(t, n);
            die_n(t, c, 1);
        }
        None
    });
}

/// How long P0 may play an exiled card.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Until {
    /// "This turn", "until end of turn".
    EndOfTurn,
    /// "Until the end of your next turn".
    EndOfYourNextTurn,
    /// "Until your next end step".
    YourNextEndStep,
}

/// Whether P0 can play `c` in `step` of the next turn of `p` (or in this one), in a copy.
pub fn later(t: &TestGame, c: ObjectId, p: PlayerId, step: Step) -> bool {
    let f = &mut fork(t);
    f.advance_to(p, step);
    playable(f, P0, c)
}

/// The card `c` lies face up in exile and P0, not its owner's opponents or anyone else, may
/// play it for its mana cost (it's a Shock, paid {R}) `until` then and no longer. It's P0's turn
/// or another player's.
#[track_caller]
pub fn may_play(t: &TestGame, c: ObjectId, until: Until) {
    assert!(playable(t, P0, c), "P0 may play it now");
    for p in 1..t.g.players.len() as u8 {
        assert!(!playable(t, PlayerId(p), c), "P{p} may not");
    }
    let f = &mut broke(t);
    let mana: &[ManaType] = match f.obj_now(c).chars.name.as_str() {
        "Lightning Strike" => &[ManaType::C, ManaType::R],
        _ => &[ManaType::R],
    };
    costs(f, P0, c, mana);
    for m in mana {
        f.g.player_mut(P0).mana_pool.add_type(*m, 1);
    }
    let card = f.g.current(c);
    f.answer_targets(P0, &[pl(P1)]);
    f.cast(P0, card).go();
    while f.zone(c) == Zone::Stack {
        f.resolve();
    }
    let owner = f.obj_now(c).owner;
    assert_eq!(f.zone(c), Zone::Graveyard(owner), "the spell resolved");
    let ap = t.g.turn.active;
    let next = PlayerId((ap.0 + 1) % t.g.players.len() as u8);
    let in_end_step = t.g.turn.step == Step::End;
    match until {
        Until::EndOfTurn => {
            if !in_end_step {
                assert!(later(t, c, ap, Step::End), "until the turn ends");
            }
            assert!(!later(t, c, next, Step::Upkeep), "not in the next turn");
        }
        Until::EndOfYourNextTurn => {
            let f = &mut fork(t);
            if ap == P0 {
                f.advance_to(P1, Step::End);
                assert!(playable(f, P0, c), "in P1's turn");
            }
            f.advance_to(P0, Step::Upkeep);
            assert!(playable(f, P0, c) && later(f, c, P0, Step::End));
            assert!(!later(f, c, P1, Step::Upkeep), "not after P0's next turn");
        }
        Until::YourNextEndStep => {
            let f = &mut fork(t);
            if in_end_step && ap == P0 {
                f.advance_to(P1, Step::Upkeep);
            }
            f.advance_to(P0, Step::PostcombatMain);
            assert!(playable(f, P0, c), "until the end step");
            assert!(!later(f, c, P0, Step::End), "not in P0's next end step");
        }
    }
}

/// The top object of the stack resolves and P0 exiles the top card of their library (if they
/// `may`, they're asked and do), which they may play `until` then: a Shock, a Forest or a
/// Divination, and nothing else changes but `also`; in a copy of the game in another player's
/// turn, the source being that player's, too. Nobody is asked anything else. Returns the Shock.
#[track_caller]
pub fn exiles_top(t: &mut TestGame, may: bool, until: Until, also: &[&str]) -> ObjectId {
    t.settle();
    let run = |t: &mut TestGame, name: &str, also: &[&str]| {
        t.library_top(P0, "Shock");
        let c = t.library_top(P0, name);
        if may {
            t.answer_yes(P0, true);
        }
        let (from, s) = (t.offered().len(), snap(t));
        t.resolve();
        let d = since(t, from);
        let yn = |(p, d): &(PlayerId, Decision)| *p == P0 && matches!(d, Decision::YesNo { .. });
        assert!(d.len() == may as usize && d.iter().all(yn), "asked {d:?}");
        let line = format!("{name}@L0 -> X");
        let want: Vec<&str> = also.iter().copied().chain([line.as_str()]).collect();
        s.diff(t, &want);
        t.g.current(c)
    };
    let f = &mut elsewhere(t);
    let lines = there(t, f, also);
    let lines: Vec<&str> = lines.iter().map(|x| x.as_str()).collect();
    let c = run(f, "Lightning Strike", &lines);
    may_play(f, c, until);
    for name in ["Forest", "Divination"] {
        let f = &mut fork(t);
        let c = run(f, name, also);
        while f.stack_len() > 0 {
            counter_top(f);
        }
        assert!(!playable(f, P0, c) || f.g.turn.active == P0 && f.g.turn.step.is_main());
        if f.g.turn.active != P0 {
            continue;
        }
        if f.g.turn.step != Step::PrecombatMain {
            f.advance_to(P0, Step::PostcombatMain);
        }
        // The normal timing, and the one land a turn (CR 116.2a, 307.1).
        assert!(playable(f, P0, c), "in a main phase");
        if name == "Forest" {
            f.play_land(P0, c).expect("it's played");
            assert!(f.on_battlefield(c) && !tapped(f, c));
            let other = f.hand(P0, "Forest");
            assert!(!playable(f, P0, other), "it was the turn's land");
        } else {
            f.advance_to(P0, Step::End);
            assert!(!playable(f, P0, c), "not in the end step");
        }
    }
    let c = run(t, "Lightning Strike", also);
    may_play(t, c, until);
    c
}

/// The top object of the stack resolves, P0 is asked whether they do it, doesn't, and nothing
/// changes.
#[track_caller]
pub fn declined(t: &mut TestGame) {
    res_yes1(t, false, &[]);
}

/// The top object of the stack resolves; P0 answers `yes` to the only yes/no question, and
/// exactly `want` changes.
#[track_caller]
pub fn res_yes1(t: &mut TestGame, yes: bool, want: &[&str]) -> Snap {
    res1_may(t, yes, want)
}

/// The top object of the stack resolves, and P0 puts the top `n` cards of `p`'s library back in
/// the order they choose (CR 701.20e): P0 orders exactly those, once, and nobody else sees or
/// moves a card; nothing else changes but `also`. (`yes`: P0 is asked whether they do, and says
/// yes.) The same in a copy where the source is another player's ([`elsewhere`]).
#[track_caller]
pub fn reorders(t: &mut TestGame, p: PlayerId, n: usize, yes: bool, also: &[&str]) {
    t.settle();
    let run = |t: &mut TestGame, also: &[String]| {
        let names = ["Shock", "Forest", "Grizzly Bears", "Divination", "Sol Ring"];
        let ids: Vec<ObjectId> = names.iter().map(|c| t.library_top(p, c)).collect();
        let lib = all_of(t, p);
        // Of three: the second on top, then the third, then the first.
        let turn: Vec<usize> = (0..n).map(|i| (i + 1) % n).collect();
        t.answer(P0, DecisionKind::Order, Answer::Indices(turn.clone()));
        if yes {
            t.answer_yes(P0, true);
        }
        let (from, events) = (t.offered().len(), t.g.turn_events.len());
        let s = snap(t);
        t.resolve();
        let d = since(t, from);
        assert_eq!(d.len(), 1 + yes as usize, "{d:?}");
        let mine = |(q, d): &(PlayerId, Decision)| {
            *q == P0 && matches!(d, Decision::Order { .. } | Decision::YesNo { .. })
        };
        assert!(d.iter().all(mine), "{d:?}");
        let order = listed(t, from, &ids).expect("P0 orders them");
        let mut want = lib[..lib.len() - n].to_vec();
        want.extend(turn.iter().rev().map(|i| order[*i]));
        assert_eq!(all_of(t, p), want, "the library");
        let was: Vec<ObjectId> = lib.iter().rev().take(n).copied().collect();
        assert_eq!(order, was, "listed as they lay, and moved");
        let mut have = s.changes(t);
        have.sort();
        assert_eq!(have, collapse(also.to_vec()), "what else changed");
        assert_eq!(shown(t, events), vec![], "only P0 sees them");
    };
    let mut f = elsewhere(t);
    let lines = there(t, &f, also);
    run(&mut f, &lines);
    let lines: Vec<String> = also.iter().map(|x| x.to_string()).collect();
    run(t, &lines);
}

/// The top object of the stack resolves with `names` on top of P0's library (top first), P0
/// answering the yes/no questions with `yes` (nobody else is asked anything, nor P0 anything
/// else): exactly `want` changes, and exactly the cards named `revealed` are revealed. A
/// revealed card that stays in the library is no change. The same in a copy ([`elsewhere`]).
#[track_caller]
pub fn tops(t: &mut TestGame, names: &[&str], yes: &[bool], want: &[&str], revealed: &[&str]) {
    scry_tops(t, 0, 0, names, yes, want, revealed);
}

/// [`tops`] for an ability that has P0 scry `n` first: P0 puts the first `away` of `names` on
/// the bottom.
#[track_caller]
pub fn scry_tops(
    t: &mut TestGame,
    n: usize,
    away: usize,
    names: &[&str],
    yes: &[bool],
    want: &[&str],
    revealed: &[&str],
) {
    t.settle();
    let run = |t: &mut TestGame, want: &[String]| {
        let mut ids: Vec<ObjectId> = names.iter().rev().map(|c| t.library_top(P0, c)).collect();
        ids.reverse();
        if n > 0 {
            let split = Answer::Split(ids[away..n].to_vec(), ids[..away].to_vec());
            t.answer(P0, DecisionKind::Scry, split);
        }
        for y in yes {
            t.answer_yes(P0, *y);
        }
        let (from, events) = (t.offered().len(), t.g.turn_events.len());
        let s = snap(t);
        t.resolve();
        let mut asked = 0;
        for (p, d) in since(t, from) {
            assert_eq!(p, P0, "{d:?}");
            match d {
                Decision::Scry { cards } => assert_eq!(cards, ids[..n], "scry {n}"),
                Decision::YesNo { .. } => asked += 1,
                // The one card there is: no choice.
                Decision::ChooseEntities {
                    candidates, min: 1, ..
                } if candidates.len() == 1 => {}
                d => panic!("{d:?}"),
            }
        }
        assert_eq!(asked, yes.len(), "yes/no questions");
        let low: Vec<ObjectId> = all_of(t, P0)[..away].to_vec();
        assert!(ids[..away].iter().all(|i| low.contains(i)), "on the bottom");
        let mut have = s.changes(t);
        have.retain(|x| !x.contains("@L0 -> L0"));
        have.sort();
        assert_eq!(have, collapse(want.to_vec()), "what changed");
        let mut names = named(t, &shown(t, events));
        names.sort();
        assert_eq!(names, revealed, "revealed");
    };
    let mut f = elsewhere(t);
    let lines = there(t, &f, want);
    run(&mut f, &lines);
    let lines: Vec<String> = want.iter().map(|x| x.to_string()).collect();
    run(t, &lines);
}

/// The top object of the stack resolves: P0 looks at the top card of a library, and nothing
/// changes, nobody decides anything and no card is revealed (CR 401.2, 701.20e).
#[track_caller]
pub fn only_looks(t: &mut TestGame) {
    cr!("401.2", "701.20e");
    let run = |t: &mut TestGame| {
        let players = (0..t.g.players.len() as u8).map(PlayerId);
        let libs: Vec<_> = players.clone().map(|p| all_of(t, p)).collect();
        let (from, events) = (t.offered().len(), t.g.turn_events.len());
        let s = snap(t);
        t.resolve();
        s.diff(t, &[]);
        assert!(since(t, from).is_empty(), "nobody decides anything");
        assert_eq!(shown(t, events), vec![], "only P0 sees it");
        assert_eq!(players.map(|p| all_of(t, p)).collect::<Vec<_>>(), libs);
    };
    run(&mut elsewhere(t));
    run(t);
}

/// "Reveal cards from the top of your library until you reveal ...": the top object of the stack
/// resolves with `rest` and then `found` on top of P0's library (and `found` once more below):
/// all of them are revealed and no other; `found` goes where `l` says and the others go
/// where it says the rest go. (`l.n` and `l.take` don't matter.)
#[track_caller]
pub fn reveals_until(t: &mut TestGame, rest: &[&str], found: &str, l: &Look, x: &More) {
    let n = rest.len() + 1;
    let mut names = rest.to_vec();
    names.extend([found, found]);
    let l = Look {
        n,
        take: (99, 99),
        show: Show::All,
        ..*l
    };
    look1_more(t, &names, &[n - 1], &[n - 1], &l, l.then, x);
}

/// The top card of P0's library is called `name`.
#[track_caller]
pub fn on_top(t: &TestGame, name: &str) {
    assert_eq!(t.obj(top(t, P0)).chars.name, name, "on top of the library");
}

/// Exactly `n` abilities trigger at the beginning of `step` of P0's next turn (or of this one),
/// and none in that step of the other players' turns before it (P1's turn begins at once, so
/// that no such step of P0's passes before).
#[track_caller]
pub fn mine_only(t: &mut TestGame, step: Step, n: usize) {
    let early = [Step::Untap, Step::Upkeep, Step::Draw, Step::PrecombatMain].contains(&step);
    jump(t, if early { P0 } else { P1 });
    for p in 1..t.g.players.len() as u8 {
        trigger_at(t, PlayerId(p), step, 0);
    }
    trigger_at(t, P0, step, n);
}

/// P0 casts `name` from their hand at `at`, paying the kicker cost with `extra` lands if `yes`
/// (else the lands are there, and P0 doesn't), and it resolves: exactly `n` abilities trigger.
#[track_caller]
pub fn cast_kicked(
    t: &mut TestGame,
    name: &str,
    extra: &[&str],
    at: &[Entity],
    yes: bool,
    n: usize,
) -> ObjectId {
    cr!("702.33a", "702.33d");
    let c = pay(t, P0, name);
    for l in extra {
        t.lands(P0, l, 1);
    }
    let mut b = t.cast(P0, c).kicked(yes);
    for e in at {
        b = b.target(*e);
    }
    b.go();
    stacked(t, 1, "it was cast");
    t.resolve();
    assert!(t.on_battlefield(c), "it entered");
    stacked(t, n, "it entered");
    t.g.current(c)
}

/// `src` deals `k` damage (`combat` damage or not) to `to`; exactly `n` abilities trigger and
/// stay on the stack. If any does, one does as well for a source another player owns.
#[track_caller]
pub fn deals(t: &mut TestGame, src: ObjectId, to: Entity, k: u32, combat: bool, n: usize) {
    let run = |t: &mut TestGame| {
        let before = t.stack_len();
        t.g.deal_damage(src, to, k, combat);
        stacked(
            t,
            before + n,
            &format!("{k} damage to {to:?}, combat: {combat}"),
        );
    };
    if n > 0 {
        let f = &mut fork(t);
        let o = f.g.obj_mut(src);
        o.owner = PlayerId((o.owner.0 + 1) % 2);
        run(f);
    }
    run(t);
}

/// P0 casts `name` at `at`; `n` abilities trigger, on top of the spell on the stack, and the
/// spell is still there when they've resolved. Returns the spell.
#[track_caller]
pub fn casts_first(t: &mut TestGame, name: &str, at: &[Entity], n: usize) -> ObjectId {
    let s = cast_n(t, P0, name, at, n);
    assert_eq!(t.g.stack[0], s, "the spell is below the abilities");
    s
}

/// `p` casts `name` at `at` in their main phase, everything before it resolved; exactly `n`
/// abilities trigger (see [`cast_n`]). They and the spell stay on the stack.
#[track_caller]
pub fn turn_cast(t: &mut TestGame, p: PlayerId, name: &str, at: &[Entity], n: usize) -> ObjectId {
    t.resolve_all();
    jump(t, p);
    cast_n(t, p, name, at, n)
}

/// [`looks`] for "Whenever ~ attacks": `a`, P0's, attacks P1 alone each turn, and one ability
/// triggers; none triggers when P0's Grizzly Bears attacks without it.
#[track_caller]
pub fn attack_looks(t: &mut TestGame, a: ObjectId, l: Look, yes: &[&str], no: &[&str]) {
    cr!("508.3a", "109.5");
    let bear = t.battlefield(P0, "Grizzly Bears");
    attack_as(t, &[(bear, pl(P1))], 0);
    end_combat(t);
    looks(t, &l, yes, no, |t| {
        new_turn(t, &[a]);
        attack_as(t, &[(a, pl(P1))], 1);
        None
    });
    end_combat(t);
}

/// A new turn of P0's (its first main phase), `untapped` untapped and P1 at 20 life.
pub fn new_turn(t: &mut TestGame, untapped: &[ObjectId]) {
    my_next(t);
    life_is(t, P1, 20);
    for i in untapped {
        untap(t, *i);
    }
}

/// [`look1`] only here (whose turn it is matters), P0 being asked one yes/no question more with
/// this `answer`, if there is one.
#[track_caller]
pub fn look_yn(
    t: &mut TestGame,
    names: &[&str],
    yes: &[usize],
    take: &[usize],
    l: &Look,
    answer: Option<bool>,
) {
    t.settle();
    let x = More {
        yes: answer.is_some() as usize,
        no: answer == Some(false),
        ..More::default()
    };
    look_here(t, names, yes, take, l, &[], &x);
}

/// A copy of the game in which all permanents are tapped and P0 has no mana.
pub fn broke(t: &TestGame) -> TestGame {
    let mut f = fork(t);
    for i in f.g.battlefield.clone() {
        f.g.obj_mut(i).tapped = true;
    }
    f.g.dirty = true;
    f.g.player_mut(P0).mana_pool = Default::default();
    f
}

/// `x`'s line in a [`Snap`]'s changes once it's tapped (`down`) or untapped.
pub fn turned(t: &TestGame, x: ObjectId, down: bool) -> String {
    let o = t.obj_now(x);
    let not = if down { "" } else { "not " };
    format!("{}@{} {not}tapped", o.chars.name, o.controller.0)
}

/// Makes each of `xs` tapped (`down`) or untapped (setup).
pub fn put_down(t: &mut TestGame, xs: &[ObjectId], down: bool) {
    for x in xs {
        t.g.obj_mut(*x).tapped = down;
    }
    t.g.dirty = true;
}

/// The top object of the stack resolves without a yes/no question, and taps (`down`) or untaps
/// each of `xs`, which weren't so (setup), and exactly `also` changes besides. If they're
/// already so, only that does (CR 701.26a-b).
#[track_caller]
pub fn turns(t: &mut TestGame, xs: &[ObjectId], down: bool, also: &[&str]) {
    cr!("701.26a", "701.26b");
    let f = &mut fork_answered(t);
    put_down(f, xs, down);
    res1(f, also);
    put_down(t, xs, !down);
    let lines: Vec<String> = xs.iter().map(|x| turned(t, *x, down)).collect();
    let want: Vec<&str> = lines
        .iter()
        .map(|l| l.as_str())
        .chain(also.iter().copied())
        .collect();
    res1(t, &want);
}

/// "You may tap or untap [the target]", which is `x`: the top object of the stack resolves, and
/// P0 does what's possible or neither. In the end `x` has been tapped or untapped.
#[track_caller]
pub fn tap_or_untap(t: &mut TestGame, x: ObjectId) {
    cr!("701.26a", "701.26b", "608.2d");
    let was = tapped(t, x);
    for from in [!was, was] {
        let g = &mut fork_answered(t);
        put_down(g, &[x], from);
        res1_may(&mut fork_answered(g), false, &[]);
        let line = turned(g, x, !from);
        let act = |t: &mut TestGame| {
            t.answer(P0, DecisionKind::Option, Answer::Index(from as usize));
            let from = t.offered().len();
            res1_may(t, true, &[&line]);
            assert!(since(t, from).iter().all(|(p, _)| *p == P0), "P0 decides");
        };
        act(g);
        if from == was {
            act(t);
        }
    }
}

/// "[Those permanents] don't untap during their controller's next untap step": `xs`, tapped,
/// don't, `other`, another tapped permanent of the same player's, does; and in the untap step
/// after that one they all do.
#[track_caller]
pub fn frozen(t: &TestGame, xs: &[ObjectId], other: ObjectId) {
    cr!("502.3");
    let f = &mut fork(t);
    while f.stack_len() > 0 {
        counter_top(f);
    }
    put_down(f, xs, true);
    put_down(f, &[other], true);
    let p = whose(f, xs[0]);
    let past = if p == P0 { P1 } else { P0 };
    if f.g.turn.active == p {
        f.advance_to(past, Step::Upkeep);
    }
    f.advance_to(p, Step::Upkeep);
    assert!(
        xs.iter().all(|x| tapped(f, *x)),
        "not in the next untap step"
    );
    assert!(!tapped(f, other), "the others untap");
    f.advance_to(past, Step::Upkeep);
    f.advance_to(p, Step::Upkeep);
    assert!(!xs.iter().any(|x| tapped(f, *x)), "in the one after that");
}

/// P0 casts the Aura `n` on `on` and it enters: exactly `k` abilities trigger.
#[track_caller]
pub fn enchants(t: &mut TestGame, n: &str, on: ObjectId, k: usize) -> ObjectId {
    cr!("303.4a", "603.6a");
    let s = super::vg4g_common::cast_n(t, P0, n, &[obj(on)], 0);
    t.resolve();
    stacked(t, k, "the Aura entered");
    t.g.current(s)
}

/// How many combat phases there are from now on in this turn of the active player's.
pub fn combats_left(t: &TestGame) -> usize {
    let f = &mut fork(t);
    while f.stack_len() > 0 {
        counter_top(f);
    }
    let (p, turn) = (f.g.turn.active, f.g.turn.number);
    let mut k = 0;
    loop {
        f.advance_to(p, Step::BeginningOfCombat);
        if f.g.turn.number != turn {
            return k;
        }
        k += 1;
        f.advance_to(p, Step::EndOfCombat);
    }
}

/// "You may tap [the target]" (`down`) or "you may untap [it]", which is `x`: P0 does or
/// doesn't; if it's already so, nothing happens.
#[track_caller]
pub fn may_turn(t: &mut TestGame, x: ObjectId, down: bool) {
    cr!("701.26a", "701.26b", "603.5");
    {
        let f = &mut fork_answered(t);
        put_down(f, &[x], down);
        let was = snap(f);
        f.answer_yes(P0, true);
        f.resolve();
        was.diff(f, &[]);
    }
    put_down(t, &[x], !down);
    res1_may(&mut fork_answered(t), false, &[]);
    let line = turned(t, x, down);
    let from = t.offered().len();
    res1_may(t, true, &[&line]);
    assert!(since(t, from).iter().all(|(p, _)| *p == P0), "P0 decides");
}

/// "Tap [the target]", which is `x` (see [`turns`]).
#[track_caller]
pub fn taps(t: &mut TestGame, x: ObjectId) {
    turns(t, &[x], true, &[]);
}

/// For each of `xs`: `trigger` makes exactly one ability of P0's trigger that targets it, one
/// of exactly those that `legal` lists, and `act` checks what it does as it resolves. What
/// else is on the stack resolves after that.
#[track_caller]
pub fn aims(
    t: &mut TestGame,
    xs: &[ObjectId],
    legal: &dyn Fn(&TestGame) -> Vec<Entity>,
    trigger: &mut dyn FnMut(&mut TestGame),
    act: fn(&mut TestGame, ObjectId),
) {
    for x in xs {
        t.answer_targets(P0, &[obj(*x)]);
        trigger(t);
        offered_n(t, (1, 1), &legal(t));
        act(t, *x);
        t.resolve_all();
        t.clear_answers();
    }
}

/// Who has goaded `x`.
pub fn goaders(t: &TestGame, x: ObjectId) -> Vec<PlayerId> {
    t.obj_now(x).goaded_by.clone()
}

/// As [`res1`], but only in this game: for an ability to do with whose turn it is.
#[track_caller]
pub fn res1_here(t: &mut TestGame, want: &[&str]) {
    let (was, k) = (snap(t), t.stack_len());
    let asked = |t: &TestGame| {
        let all = t.offered().into_iter();
        all.filter(|(_, d)| matches!(d, Decision::YesNo { .. }))
            .count()
    };
    let before = asked(t);
    t.resolve();
    assert_eq!(asked(t), before, "a question");
    assert_eq!(t.stack_len(), k - 1, "one ability resolved");
    was.diff(t, want);
}

/// As [`turns`], but only in this game (see [`res1_here`]).
#[track_caller]
pub fn turns_here(t: &mut TestGame, xs: &[ObjectId], down: bool) {
    cr!("701.26a", "701.26b");
    put_down(t, xs, !down);
    let mut lines: Vec<String> = xs.iter().map(|x| turned(t, *x, down)).collect();
    if lines.len() == 2 && lines[0] == lines[1] {
        lines = vec![format!("2x {}", lines[0])];
    }
    res1_here(t, &lines.iter().map(|l| l.as_str()).collect::<Vec<_>>());
}

/// The turn's next combat phase comes, and `a` attacks P1 alone: exactly `n` abilities trigger.
#[track_caller]
pub fn attacks_next(t: &mut TestGame, a: ObjectId, n: usize) {
    let (p, turn) = (t.g.turn.active, t.g.turn.number);
    let a = t.g.current(a);
    t.advance_to(p, Step::BeginningOfCombat);
    t.answer(
        p,
        DecisionKind::Attackers,
        Answer::Attackers(vec![(a, pl(P1))]),
    );
    t.advance_to(p, Step::DeclareAttackers);
    assert!(
        t.g.turn.number == turn && t.g.is_attacking(a),
        "it attacks again this turn"
    );
    stacked(t, n, "it attacked in the next combat phase");
}
