//! The outcomes check: what a quiet half-turn came to, against what our engine makes of it.
//!
//! Quiet is a half-turn without an attack in which the other player did nothing, and the
//! active player at most played a land and did one thing: cast a card, or activated an
//! ability. Its columns tell what came of it: both life totals, the permanents by name, and
//! how many cards are in each hand. Our engine plays it from its beginning, each way it can
//! go as far as a budget allows, until one comes to the same. What came from a library or
//! from the opponent's hand is taken to have been there.

use super::board::{self, counts, place, Board, Card, World};
use super::combat;
use super::explore::seek;
use super::rows::HalfTurn;
use super::triggers::{steady, STAND_IN};
use super::{face_down, texts, Seen, Spot};
use mtg_engine::ability::Ability;
use mtg_engine::card::{card, CardDef, Layout};
use mtg_engine::decision::Action;
use mtg_engine::designations;
use mtg_engine::game::Game;
use mtg_engine::keywords::KeywordKind;
use mtg_engine::mana::ManaType;
use mtg_engine::object::{Characteristics, GameObject, Zone};
use mtg_engine::turn::{Stage, Step};
use mtg_engine::types::counters::{ENERGY, LOYALTY};
use mtg_engine::types::*;
use mtg_engine::{cases, classes};
use std::collections::BTreeMap;
use std::sync::Arc;

/// What the active player did.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Did {
    Cast(u32),
    Activated(u32),
    /// Nothing, but this ability triggered (the first listed).
    Triggered(u32),
    Nothing,
}

/// The half-turns in which something was done.
#[derive(Clone, Debug, Default)]
pub struct Found {
    /// All of them.
    pub quiet: usize,
    /// Of those asked: something there isn't known here.
    pub unknown: usize,
    /// Our engine can't do it, for the mana told.
    pub impossible: Seen,
    /// It came to what one of our ways comes to.
    pub same: usize,
    /// It didn't, by what none of our ways has: with what the nearest of ours has otherwise,
    /// the first time.
    pub other: BTreeMap<String, (Seen, String)>,
}

impl Found {
    pub fn differ(&self) -> usize {
        self.other.values().map(|(s, _)| s.n).sum()
    }
    pub fn played(&self) -> usize {
        self.same + self.differ()
    }
}

#[derive(Clone, Debug, Default)]
pub struct Outcomes {
    pub of: BTreeMap<Did, Found>,
}

impl Outcomes {
    pub fn merge(&mut self, o: Outcomes) {
        for (did, f) in o.of {
            let e = self.of.entry(did).or_default();
            e.quiet += f.quiet;
            e.unknown += f.unknown;
            e.impossible.merge(f.impossible);
            e.same += f.same;
            for (w, (s, ours)) in f.other {
                let first = e.other.entry(w).or_insert((Seen::default(), ours));
                first.0.merge(s);
            }
        }
    }
}

/// What a half-turn came to.
#[derive(Clone, Debug, PartialEq)]
struct Outcome {
    life: [i32; 2],
    /// By name, sorted.
    boards: [Vec<String>; 2],
    /// The user's.
    hand: Vec<String>,
    /// How many cards the opponent has.
    others: usize,
}

/// Whether it may have been sacrificed for mana (a Treasure), which isn't told.
fn mana_from_itself(ch: &Characteristics) -> bool {
    let sacrificed = |text: &str| text.to_lowercase().contains("sacrifice");
    (ch.abilities.iter()).any(|a| a.is_mana_ability() && sacrificed(&a.text))
}

/// Permanents by what the comparison calls them: a card by its first half or face, basic
/// lands alike (which one came from a library isn't told).
fn sorted(names: impl Iterator<Item = String>) -> Vec<String> {
    let basic = |n: &str| ["Plains", "Island", "Swamp", "Mountain", "Forest"].contains(&n);
    let first = |n: &str| n.split(" // ").next().unwrap_or(n).to_string();
    let mut v: Vec<String> = names
        .map(|n| match n.trim_end_matches(" Token") {
            n if basic(n) => "basic land".to_string(),
            n => first(n),
        })
        .collect();
    v.sort();
    v
}

/// What is in the first list and not in the second.
fn only(x: &[String], y: &[String]) -> Vec<String> {
    let mut rest = y.to_vec();
    let left = x.iter().filter(|n| {
        let i = rest.iter().position(|m| m == *n);
        i.map(|i| rest.swap_remove(i)).is_none()
    });
    left.cloned().collect()
}

/// Takes one of them out, if there is one.
fn take(from: &mut BTreeMap<String, usize>, it: &str) -> bool {
    let n = from.get_mut(it).filter(|n| **n > 0);
    n.map(|n| *n -= 1).is_some()
}

/// What a card or token is called: of a card with halves or faces, which have ids of their
/// own, all of it.
fn name(world: &World, id: u32) -> String {
    let c = world.card(id);
    match c.token {
        true => c.name.clone(),
        false => c.full_name().to_string(),
    }
}

impl Outcome {
    fn theirs(world: &World, s: &Spot) -> Outcome {
        let name = |id: u32| name(world, id);
        let stays = |id: &u32| !world.card(*id).chars().is_some_and(mana_from_itself);
        Outcome {
            life: s.now.life.map(|n| n as i32),
            boards: [0, 1].map(|p| sorted(s.now.board(p).filter(stays).map(name))),
            hand: sorted(s.now.hand.iter().copied().map(name)),
            others: s.now.opponent_hand as usize,
        }
    }
    fn ours(g: &Game) -> Outcome {
        let name = |o: &GameObject| match &o.card {
            Some(d) if !o.is_token() => d.name.to_string(),
            _ => o.chars.name.to_string(),
        };
        let board = |p: usize| {
            let there = g.battlefield.iter().map(|x| g.obj(*x));
            // (By the name it has, whatever an Aura on it calls it.)
            let there = there.filter(|o| o.controller.idx() == p && o.base.name != STAND_IN);
            sorted(there.filter(|o| !mana_from_itself(&o.base)).map(name))
        };
        let [user, opponent] = [0, 1].map(|p| &g.players[p].hand);
        Outcome {
            life: [0, 1].map(|p| g.players[p].life),
            boards: [0, 1].map(board),
            hand: sorted(user.iter().map(|x| name(g.obj(*x)))),
            others: opponent.len(),
        }
    }
    /// What is so here, for what is so there; of the boards and the user's hand what only one
    /// of them has.
    fn beside(&self, there: &Outcome) -> String {
        let cards = |a: &[String], b: &[String]| format!("{:?} for {:?}", only(a, b), only(b, a));
        let [user, opponent] = [0, 1].map(|p| cards(&self.boards[p], &there.boards[p]));
        let hand = cards(&self.hand, &there.hand);
        format!(
            "life {:?} for {:?}, {user} vs {opponent}, hands {hand} and {} for {}",
            self.life, there.life, self.others, there.others
        )
    }
}

/// A half-turn to play here.
struct Asked<'a> {
    world: &'a World,
    s: &'a Spot<'a>,
    did: Did,
    real: Outcome,
}

impl Asked<'_> {
    /// Each part of an outcome, and how far it is from what the half-turn came to.
    fn parts(&self, ours: &Outcome) -> [(&'static str, usize); 4] {
        let (real, a) = (&self.real, self.s.now.active);
        let board = |p: usize| {
            let (x, y) = (&ours.boards[p], &real.boards[p]);
            only(x, y).len() + only(y, x).len()
        };
        let life = |p: usize| real.life[p].abs_diff(ours.life[p]).min(3) as usize;
        let (x, y) = (only(&ours.hand, &real.hand), only(&real.hand, &ours.hand));
        // A card milled before others were drawn isn't told: here it's one of those told as
        // drawn, and one that stands for any is drawn.
        let drawn = sorted(self.s.now.drawn.iter().map(|x| name(self.world, *x)));
        let milled = only(&y, &drawn).is_empty() && x.iter().all(|n| filler(n));
        let hand = match milled && x.len() == y.len() {
            true => 0,
            false => x.len().max(y.len()),
        };
        // The opponent may have cast an adventurer from exile, and not from the hand.
        let from_exile = usize::from(a == 1 && self.adventurer());
        let others = match ours.others + from_exile == real.others {
            true => 0,
            false => ours.others.abs_diff(real.others),
        };
        // (The hands before a player's first turn aren't told.)
        let hands = match self.s.before.number {
            0 => 0,
            _ => hand + others,
        };
        [
            ("life", life(0) + life(1)),
            ("the active player's board", board(a)),
            ("the other's board", board(1 - a)),
            ("hands", hands),
        ]
    }
    /// How far an outcome is from it; 0 if it's the same.
    fn far(&self, ours: &Outcome) -> usize {
        self.parts(ours).iter().map(|(_, far)| far).sum()
    }
    fn adventurer(&self) -> bool {
        let Did::Cast(x) = self.did else { return false };
        let c = self.world.card(x);
        c.face == 0 && (c.def.as_ref()).is_some_and(|d| d.layout == Layout::Adventure)
    }
    /// The name of the spell cast, if it's a prepared creature's: no card is (CR 723.3).
    fn of_a_prepared_one(&self) -> Option<String> {
        let Did::Cast(x) = self.did else { return None };
        let c = self.world.card(x);
        let prepares = (c.def.as_ref()).is_some_and(|d| d.layout == Layout::Prepare);
        (prepares && c.face == 1).then(|| c.name.clone())
    }
    /// What the active player played: a land, and the card cast.
    fn played(&self) -> Vec<u32> {
        let mut out = self.s.now.lands_played.clone();
        match self.did {
            Did::Cast(x) if self.of_a_prepared_one().is_none() => out.push(x),
            _ => {}
        }
        out
    }
    /// What a player drew in the half-turn, and what else they have after it without having had
    /// it before or played it: it came from a library, or from a hand or graveyard not told.
    fn came(&self, p: usize) -> [Vec<u32>; 2] {
        let (b, t) = (self.s.before, self.s.now);
        let active = p == t.active;
        let name = |x: u32| name(self.world, x);
        let hand = |v: &HalfTurn| v.hand.clone().into_iter().filter(|_| p == 0);
        let told = t.drawn.iter().copied().filter(|_| p == 0);
        let mut held = counts(hand(b).chain(told).map(name));
        let mut there = counts(b.board(p).map(name));
        for x in self.played().into_iter().filter(|_| active) {
            held.entry(name(x)).or_insert(1);
        }
        let take = |from: &mut BTreeMap<String, usize>, x: &u32| take(from, &name(*x));
        let discarded = t.discarded.iter().copied().filter(|_| active);
        let mut drawn: Vec<u32> = hand(t).filter(|x| !take(&mut held, x)).collect();
        let found = t.board(p).filter(|x| !take(&mut there, x));
        let mut found: Vec<u32> = found.chain(discarded).collect();
        // What only changed places.
        drawn.retain(|x| !take(&mut there, x));
        found.retain(|x| !take(&mut held, x) && !self.world.card(*x).token);
        match p == 0 && active {
            true => [t.drawn.clone(), [drawn, found].concat()],
            false => [drawn, found],
        }
    }
}

/// What was done in a half-turn, if it's quiet.
fn quiet(world: &World, s: &Spot) -> Option<Did> {
    let t = s.now;
    let (a, d) = (t.active, 1 - t.active);
    let saga = |id: u32| {
        let c = world.card(id);
        c.chars().is_some_and(|c| c.has_subtype("Saga"))
    };
    let fought = !t.attacked.is_empty() || !t.blocking.is_empty();
    let theirs = t.mana[d] > 0.0 || !t.instants_cast[d].is_empty();
    let over = (t.life.iter().chain(&s.before.life)).any(|n| *n <= 0.0);
    // (With seven cards in hand, others may have been discarded at the end of the turn.)
    let full = t.hand.len() >= 7 || t.opponent_hand >= 7.0;
    if fought || theirs || over || full || t.lands_played.len() > 1 {
        return None;
    }
    // Which card a face-down permanent is, and how many counters a Saga has, aren't told.
    if face_down(s, 0) || face_down(s, 1) || s.before.board(a).any(saga) {
        return None;
    }
    let listed = |p: usize| t.abilities[p].iter().map(move |x| (p, *x));
    let all = || {
        listed(a)
            .chain(listed(d))
            .filter(|(_, x)| !world.makes_mana(*x))
    };
    let acts: Vec<(usize, u32)> = all().filter(|(_, x)| !world.triggers(*x)).collect();
    match (t.cast(a).as_slice(), acts.as_slice()) {
        ([board::FACE_DOWN], _) => None,
        ([x], []) => Some(Did::Cast(*x)),
        // (A Saga's chapters have no "when".)
        ([x], [(p, _)]) if *p == a && saga(*x) => Some(Did::Cast(*x)),
        // (One without a text may be a triggered one.)
        ([], [(p, x)]) if *p == a && world.map.abilities.contains_key(x) => {
            Some(Did::Activated(*x))
        }
        ([], []) if t.mana[a] == 0.0 => Some(match all().next() {
            Some((_, x)) => Did::Triggered(x),
            None => Did::Nothing,
        }),
        _ => None,
    }
}

/// Something a half-turn doesn't tell, taken to be so.
struct Guess {
    /// Whether the one thing was done after playing a land, and in which main phase.
    land_first: bool,
    step: Step,
    /// What the libraries and the opponent's hand are made of beside what came from them.
    hidden: &'static [&'static str],
    /// What the graveyards have beside what is known to be there.
    graveyards: Yards,
    /// How many counters the planeswalkers have, if not what they're made with.
    loyalty: Option<u32>,
    /// Whether what was sacrificed for mana was before anything else was done.
    spent: bool,
    /// Which doors of the Rooms there are unlocked.
    doors: [bool; 2],
    /// The levels of the Classes (up to 3) and the players' speed; if more than 1, what can be
    /// solved or harnessed is.
    stage: u32,
    /// How many times each way of doing it is played.
    runs: usize,
}

/// What is in the graveyards that isn't known to be.
#[derive(Clone, Copy, PartialEq)]
enum Yards {
    Nothing,
    /// What came from somewhere.
    Found,
    /// That, and cards of many kinds.
    Full,
}

impl Guess {
    fn when(&self) -> (bool, Step) {
        (self.land_first, self.step)
    }
}

const MIXED: [&str; 8] = [
    "Forest",
    "Shock",
    "Island",
    "Swamp",
    "Ornithopter",
    "Mountain",
    "Plains",
    "Grizzly Bears",
];
/// Cards of many kinds, for what looks for one of them or counts them: the first ones are in
/// the opponent's hand, the last ones on top of the libraries.
const KINDS: [&str; 19] = [
    "Woodland Changeling",
    "Pacifism",
    "Short Sword",
    "Isamaru, Hound of Konda",
    "Forest",
    "Island",
    "Swamp",
    "Mountain",
    "Plains",
    "Evolving Wilds",
    "Wall of Stone",
    "Shivan Dragon",
    "Gingerbrute",
    "Bottomless Pool // Locker Room",
    "Introduction to Prophecy",
    "Jace Beleren",
    "Smuggler's Copter",
    "Shock",
    "Universal Automaton",
];
/// Whether it's the name ([`sorted`]) of a card that stands for one not told.
fn filler(name: &str) -> bool {
    let all = MIXED.iter().chain(&KINDS).map(|n| n.to_string());
    sorted(all).iter().any(|n| n == name)
}

const FIRST: Guess = Guess {
    land_first: true,
    step: Step::PrecombatMain,
    hidden: &MIXED,
    graveyards: Yards::Nothing,
    loyalty: None,
    spent: false,
    doors: [true, true],
    stage: 1,
    runs: 200,
};
const LATER: Guess = Guess { runs: 40, ..FIRST };
/// What is tried, one after another.
const GUESSES: [Guess; 13] = [
    FIRST,
    Guess {
        land_first: false,
        ..LATER
    },
    Guess {
        step: Step::PostcombatMain,
        ..LATER
    },
    Guess {
        hidden: &KINDS,
        ..LATER
    },
    Guess {
        graveyards: Yards::Found,
        spent: true,
        ..LATER
    },
    Guess {
        graveyards: Yards::Full,
        ..LATER
    },
    Guess {
        hidden: &["Grizzly Bears"],
        loyalty: Some(1),
        ..LATER
    },
    Guess {
        hidden: &["Forest"],
        loyalty: Some(12),
        ..LATER
    },
    Guess {
        doors: [true, false],
        ..LATER
    },
    Guess {
        doors: [false, true],
        ..LATER
    },
    Guess { stage: 2, ..LATER },
    Guess { stage: 3, ..LATER },
    Guess { stage: 4, ..LATER },
];
/// How many ways of doing it are tried: the methods of casting a card, each permanent with an
/// ability.
const WAYS: usize = 6;
/// How much energy the players have: it isn't told.
const SOME_ENERGY: u32 = 6;

/// A half-turn before its beginning.
struct Ready {
    b: Board,
    land: Option<ObjectId>,
    /// The card cast, where it may have been: in the hand (or just drawn), or in the
    /// graveyard.
    spell: Vec<ObjectId>,
}

/// Whether something else is on the board for a card not known: for a creature token, of which
/// another has the name and types.
fn in_place(c: &Card) -> bool {
    c.token && c.types.contains("Creature")
}

/// Whether it has a stage ([`Guess`]), or asks for one.
fn has_stages(c: &Characteristics) -> bool {
    let of_it = |a: &Ability| {
        let text = a.text.to_lowercase();
        text.contains("speed") || text.contains("harness")
    };
    c.has_subtype("Class") || c.has_subtype("Case") || c.abilities.iter().any(of_it)
}

/// Where a card played came from.
#[derive(Clone, Copy, PartialEq)]
enum From {
    Hand,
    /// The cards drawn in the turn, counted from the first.
    Drawn(usize),
    /// The top of the library.
    Top,
    Graveyard,
}

/// Where the cards played came from, and the user's hand without them.
fn played_from(q: &Asked) -> (Vec<(u32, From)>, Vec<u32>) {
    let (b, t) = (q.s.before, q.s.now);
    let name = |x: u32| name(q.world, x);
    let mut hand: Vec<(String, u32)> = b.hand.iter().map(|x| (name(*x), *x)).collect();
    let mut drawn: Vec<Option<String>> = t.drawn.iter().map(|x| Some(name(*x))).collect();
    // The opponent's hand isn't told, only how many; nor is anybody's before their first turn.
    let mut others = b.opponent_hand as usize;
    let first = b.number == 0;
    let mut from = |x: u32| match t.active {
        _ if first => From::Hand,
        1 if others > 0 => {
            others -= 1;
            From::Hand
        }
        1 => From::Top,
        _ => {
            let it = name(x);
            if let Some(i) = hand.iter().position(|(y, _)| *y == it) {
                hand.remove(i);
                From::Hand
            } else if let Some(i) = drawn.iter().position(|y| *y == Some(it.clone())) {
                drawn[i] = None;
                From::Drawn(i)
            } else if q.did == Did::Cast(x) && q.s.graveyards[0].contains(&x) {
                From::Graveyard
            } else {
                // (From exile, as far as is told, or searched for: as good as from the hand.)
                From::Hand
            }
        }
    };
    let played = (q.played().into_iter()).map(|x| (x, from(x))).collect();
    (played, hand.into_iter().map(|(_, x)| x).collect())
}

/// Builds the half-turn. `None` if something there isn't known.
fn ready(q: &Asked, guess: &Guess) -> Option<Ready> {
    let (world, s) = (q.world, q.s);
    let a = s.now.active;
    let mut boards = [0, 1].map(|p| s.before.board(p).collect::<Vec<u32>>());
    if guess.spent {
        let mut left = counts(s.now.board(a));
        boards[a].retain(|x| {
            let n = left.entry(*x).or_default();
            let stays = *n > 0;
            *n = n.saturating_sub(1);
            stays || !world.card(*x).chars().is_some_and(mana_from_itself)
        });
    }
    let boards = [&boards[0][..], &boards[1][..]];
    let mut b = board::build(world, boards, s.before.life, a, Step::Untap);
    let missing = b.missing.iter().flatten();
    if missing.clone().any(|x| !in_place(&world.card(*x))) {
        return None;
    }
    steady(&mut b);
    // What attacked in the other player's turn is tapped.
    let attacked = &s.before.attacked;
    for x in combat::find(&b, 1 - a, attacked).into_iter().flatten() {
        let o = &mut b.t.g.objects[x.0 as usize];
        o.tapped = !o.has_keyword(KeywordKind::Vigilance);
    }
    let g = &mut b.t.g;
    for doors in g.special.rooms.unlocked.values_mut() {
        *doors = guess.doors;
    }
    for x in g.battlefield.clone() {
        let counters = &mut g.objects[x.0 as usize].counters;
        if let Some((n, now)) = counters.get_mut(LOYALTY).zip(guess.loyalty) {
            *n = now;
        }
    }
    for p in &mut g.players {
        p.counters.insert(ENERGY.into(), SOME_ENERGY);
    }
    if guess.stage > 1 {
        for p in &mut g.players {
            p.speed = Some(guess.stage);
        }
        for x in g.battlefield.clone() {
            classes::set_level(g, x, guess.stage.min(3));
            cases::solve(g, x);
            g.kwa.harnessed.push(x);
        }
    }
    let def = |x: u32| world.card(x).def.clone();
    let fill = |of: &'static [&'static str]| of.iter().cycle().map(|n| card(n));
    let (played, hand) = played_from(q);
    let mut cards: Vec<Option<ObjectId>> = vec![None; played.len()];
    let mut in_graveyard = vec![];
    for p in [0, 1] {
        let pl = PlayerId(p as u8);
        let (library, in_hand) = (Zone::Library(pl), Zone::Hand(pl));
        let from = |f: From| {
            let those = played.iter().enumerate();
            let those = those.filter(move |(_, (_, y))| p == a && *y == f);
            those.map(|(i, (x, _))| (i, *x))
        };
        let [drawn, found] = q.came(p);
        let known = s.graveyards[p].iter().filter_map(|x| Some((*x, def(*x)?)));
        let mut graveyard: Vec<(u32, Arc<CardDef>)> = known.collect();
        let in_library = guess.graveyards == Yards::Nothing;
        if !in_library {
            let mut known = counts(graveyard.iter().map(|(x, _)| name(world, *x)));
            let more = found
                .iter()
                .filter(|x| !take(&mut known, &name(world, **x)));
            graveyard.extend(more.filter_map(|x| Some((0, def(*x)?))));
        }
        if guess.graveyards == Yards::Full {
            graveyard.extend(fill(&KINDS).take(KINDS.len()).map(|d| (0, d)));
        }
        for (x, d) in graveyard {
            let o = place(g, pl, d, Zone::Graveyard(pl));
            // (Not in this turn.)
            g.objects[o.0 as usize].entered_turn = 0;
            if q.did == Did::Cast(x) && p == a {
                in_graveyard.push(o);
            }
        }
        // The library, from its bottom.
        for d in fill(guess.hidden).take(32_usize.next_multiple_of(guess.hidden.len())) {
            place(g, pl, d, library);
        }
        for x in found.iter().rev().filter(|_| in_library) {
            place(g, pl, def(*x)?, library);
        }
        // Which card the opponent drew for the turn isn't told, unless they played it.
        if p == a && drawn.is_empty() && from(From::Top).next().is_none() {
            place(g, pl, card(guess.hidden[0]), library);
        }
        for (n, x) in drawn.iter().enumerate().rev() {
            let o = place(g, pl, def(*x)?, library);
            if let Some((i, _)) = from(From::Drawn(n)).next() {
                cards[i] = Some(o);
            }
        }
        for (i, x) in from(From::Top) {
            cards[i] = Some(place(g, pl, def(x)?, library));
        }
        for (i, x) in from(From::Hand) {
            cards[i] = Some(place(g, pl, def(x)?, in_hand));
        }
        let rest = match p {
            0 => hand.iter().map(|x| def(*x)).collect::<Option<Vec<_>>>()?,
            _ => {
                let n = (s.before.opponent_hand as usize).saturating_sub(from(From::Hand).count());
                let found = found.iter().filter_map(|x| def(*x));
                found.chain(fill(guess.hidden)).take(n).collect()
            }
        };
        for d in rest {
            place(g, pl, d, in_hand);
        }
    }
    g.recompute();
    let (lands, spells) = cards.split_at(s.now.lands_played.len());
    let (land, spells) = (lands.first().copied().flatten(), spells.iter().flatten());
    let mut spell: Vec<ObjectId> = spells.copied().chain(in_graveyard).collect();
    // (That a creature was prepared isn't told.)
    if let Some(its_spell) = q.of_a_prepared_one() {
        spell = prepared(g, PlayerId(a as u8), &its_spell);
    }
    g.events.clear();
    Some(Ready { b, land, spell })
}

/// Prepares a player's permanents with a spell of this name (CR 723.3): the copies to cast.
fn prepared(g: &mut Game, p: PlayerId, name: &str) -> Vec<ObjectId> {
    for x in g.battlefield.clone() {
        let o = g.obj(x);
        let spell = o.card.as_ref().and_then(|d| d.faces.get(1));
        if o.controller == p && spell.is_some_and(|f| f.chars.name == name) {
            designations::become_prepared(g, x);
        }
    }
    g.recompute();
    designations::castable_prepared_copies(g, p)
}

/// Resolves what is on the stack, and gives the active player priority.
fn clear(g: &mut Game) {
    g.settle();
    for _ in 0..40 {
        if g.stack.is_empty() {
            break;
        }
        g.resolve_top();
        g.settle();
    }
    g.turn.priority = Some(g.turn.active);
}

/// How our engine can do what was done: the `k`th way.
fn way(q: &Asked, g: &mut Game, r: &Ready, k: usize) -> Option<Action> {
    let spell: Vec<ObjectId> = r.spell.iter().map(|x| g.current(*x)).collect();
    let all = g.legal_actions(g.turn.active).into_iter();
    let mut those = all.filter(|w| match (q.did, w) {
        (Did::Cast(_), Action::Cast { card, .. }) => spell.contains(card),
        (Did::Activated(x), Action::Activate { source, ability }) => {
            let abilities = &g.obj(*source).chars.abilities;
            let it = abilities.iter().find(|y| y.uid == *ability);
            let key = it.map(|y| texts::activated_key(abilities, y));
            key.is_some_and(|k| q.world.ability_ids(&k).contains(&x))
        }
        _ => false,
    });
    those.nth(k)
}

/// Farther than any outcome.
const FAR: usize = 1000;

/// Why a run ended before the half-turn did.
enum Stop {
    /// Our engine has no such way.
    NoWay,
    /// It went as it can't have gone: how far from it, as the mana told tells.
    Otherwise(usize),
}

/// Whether a choice made before it was cast took a card away (discarded for an ability).
fn taken(r: &Ready, g: &Game, x: ObjectId) -> bool {
    let away = |z: Zone| matches!(z, Zone::Graveyard(_) | Zone::Exile);
    !away(r.b.t.g.obj(x).zone) && away(g.obj(g.current(x)).zone)
}

/// Plays the half-turn to its end, doing what was done the `k`th way.
fn go(q: &Asked, r: &Ready, guess: &Guess, k: usize, g: &mut Game) -> Result<Outcome, Stop> {
    let (me, turn) = (g.turn.active, g.turn.number);
    let told = q.s.now.mana[me.idx()] as u32;
    let spent = |g: &Game| g.players[me.idx()].mana_spent_this_turn;
    let may = |ok: bool| ok.then_some(()).ok_or(Stop::Otherwise(FAR));
    let paid = |ok: bool, n: u32| {
        let off = n.abs_diff(told) as usize;
        ok.then_some(()).ok_or(Stop::Otherwise(FAR / 2 + off))
    };
    may(g.run_until(120, |g| {
        g.turn.step == guess.step && g.turn.stage == Stage::Priority
    }))?;
    clear(g);
    let play_land = |g: &mut Game| {
        let Some(l) = r.land else { return true };
        // (A search for it may have found another of the same name.)
        let l = g.current(l);
        let named = |x: &&ObjectId| g.obj(**x).chars.name == g.obj(l).chars.name;
        let hand = &g.players[me.idx()].hand;
        let l = match hand.contains(&l) {
            true => l,
            false => hand.iter().find(named).copied().unwrap_or(l),
        };
        let played = g.play_land(me, l).is_ok();
        clear(g);
        played
    };
    if guess.land_first {
        may(play_land(g))?;
    }
    if let Did::Cast(_) | Did::Activated(_) = q.did {
        for t in ManaType::ALL {
            g.players[me.idx()].mana_pool.add_type(t, 6);
        }
        g.recompute();
        let w = way(q, g, r, k).ok_or_else(|| match r.spell.iter().any(|x| taken(r, g, *x)) {
            true => Stop::Otherwise(FAR),
            false => Stop::NoWay,
        })?;
        may(g.perform_action(me, w).is_ok())?;
        // The id names one half or face of a card.
        if let (Did::Cast(x), Some(spell)) = (q.did, g.stack.last()) {
            let c = q.world.card(x);
            let faces = c.def.as_ref().map_or(1, |d| d.faces.len());
            may(faces == 1 || g.obj(*spell).chars.name == c.name)?;
        }
        paid(spent(g) <= told, spent(g))?;
        clear(g);
    }
    if !guess.land_first {
        may(play_land(g))?;
    }
    may(g.run_until(900, |g| {
        g.turn.step == Step::Cleanup || g.turn.number != turn
    }))?;
    paid(spent(g) == told, spent(g))?;
    may(g.run_until(50, |g| g.turn.number != turn))?;
    g.recompute();
    Ok(Outcome::ours(g))
}

/// What came of playing a half-turn here.
enum Verdict {
    /// Something there isn't known here.
    Unknown,
    /// Our engine can't do what was done, for the mana told.
    Impossible,
    Same,
    /// What none of our ways comes to, and the nearest one.
    Differs(String, String),
}

/// Plays a half-turn in which `did` was done until one way comes to what it came to.
fn judge(world: &World, s: &Spot, did: Did) -> Verdict {
    let real = Outcome::theirs(world, s);
    let q = Asked {
        world,
        s,
        did,
        real,
    };
    let acts = matches!(did, Did::Cast(_) | Did::Activated(_));
    let room = |x: u32| world.card(x).chars().is_some_and(|c| c.has_subtype("Room"));
    let stages = |x: u32| world.card(x).chars().is_some_and(has_stages);
    let there = || [0, 1].into_iter().flat_map(|p| s.before.board(p));
    let rooms = there().any(room);
    let stages = there().chain(q.played()).any(stages);
    let mut runs: Vec<(usize, Outcome)> = Vec::new();
    let mut all_known = true;
    for guess in &GUESSES {
        // (Nothing is done at any time; without a land it isn't before or after it.)
        let other_time = guess.when() != FIRST.when();
        if !acts && other_time || !guess.land_first && s.now.lands_played.is_empty() {
            continue;
        }
        if guess.doors != FIRST.doors && !rooms || guess.stage != FIRST.stage && !stages {
            continue;
        }
        let Some(r) = ready(&q, guess) else {
            return Verdict::Unknown;
        };
        // (There is one way to do nothing.)
        for k in 0..if acts { WAYS } else { 1 } {
            let mut ended = false;
            let same = seek(&r.b.t.g, guess.runs, |g| match go(&q, &r, guess, k, g) {
                Ok(o) => {
                    let far = q.far(&o);
                    runs.push((far, o));
                    Some(far)
                }
                Err(Stop::NoWay) => {
                    ended = true;
                    None
                }
                Err(Stop::Otherwise(far)) => Some(far),
            });
            if same {
                return Verdict::Same;
            }
            if ended {
                break;
            }
        }
        all_known &= r.b.missing.iter().all(Vec::is_empty);
    }
    // (What differs may come from what is there for a token not known.)
    if !all_known {
        return Verdict::Unknown;
    }
    let Some((_, nearest)) = runs.iter().min_by_key(|(far, _)| *far) else {
        return Verdict::Impossible;
    };
    let never = (0..4).filter(|i| runs.iter().all(|(_, o)| q.parts(o)[*i].1 > 0));
    let never: Vec<&str> = never.map(|i| q.parts(nearest)[i].0).collect();
    let what = match never.is_empty() {
        true => "all at once".to_string(),
        false => never.join(", "),
    };
    Verdict::Differs(what, nearest.beside(&q.real))
}

/// How many half-turns with nothing at all are played for each one of a card's.
const IDLE: usize = 50;

pub fn check(world: &World, s: &Spot, out: &mut Outcomes, enough: usize) {
    let Some(did) = quiet(world, s) else { return };
    let f = out.of.entry(did).or_default();
    f.quiet += 1;
    let most = match did {
        Did::Nothing => enough * IDLE,
        _ => enough,
    };
    if f.quiet > most {
        return;
    }
    match judge(world, s, did) {
        Verdict::Unknown => f.unknown += 1,
        Verdict::Impossible => f.impossible.add(s),
        Verdict::Same => f.same += 1,
        Verdict::Differs(what, ours) => {
            let first = f.other.entry(what).or_insert((Seen::default(), ours));
            first.0.add(s);
        }
    }
}

/// What was done, in words.
pub fn describe(world: &World, did: Did) -> String {
    let text = |x: u32| {
        let t = world.map.abilities.get(&x).into_iter();
        let t: String = t.flat_map(|t| t.chars()).take(90).collect();
        format!("{t:?} ({x})")
    };
    match did {
        Did::Cast(x) => format!("{} ({x})", world.card(x).name),
        Did::Activated(x) => format!("activated {}", text(x)),
        Did::Triggered(x) => format!("only triggered {}", text(x)),
        Did::Nothing => "nothing".to_string(),
    }
}
