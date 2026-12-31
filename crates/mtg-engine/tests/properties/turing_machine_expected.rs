//! What the paper says the table looks like at the end of every turn (`turing_machine.rs`),
//! worked out from the simulated machine ([`Machine`]) and the paper's section 4, with nothing
//! from the engine. Alice is the player whose turns do the computing.
//!
//! One step of the machine takes Alice four turns, or three when the state changes: Infest
//! (the cell is read and written), Cleansing Beam (+2 on the side being left), Coalition Victory
//! (only without a state change), Soul Snuffers (-1 on everything).

use crate::turing_machine_sim::{Dir, Machine, Step, PAPER_TYPES};
use std::collections::BTreeSet;

pub const ALICE: &str = "Alice";
pub const BOB: &str = "Bob";

/// The creature type that stands for a symbol now. Cephalid has gone from the list of creature
/// types since the paper (CR 205.3m; Cephalids are Octopuses in Oracle), so the
/// construction needs another type for the blank symbol.
pub fn type_now(paper: &str) -> &str {
    match paper {
        "Cephalid" => "Octopus",
        t => t,
    }
}

/// The cards Alice casts, in the order they come up.
const INFEST: &str = "Infest";
const BEAM: &str = "Cleansing Beam";
const VICTORY: &str = "Coalition Victory";
const SNUFFERS: &str = "Soul Snuffers";

#[derive(Clone, Debug)]
struct Token {
    kind: &'static str,
    size: i32,
    color: &'static str,
    controller: &'static str,
    tapped: bool,
}

/// When a creature that isn't on the tape is there.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Role {
    Always,
    /// Phased in while the machine reads a cell in this state (0 or 1).
    Half(usize),
    /// Like `Always`, but nothing prevents the damage dealt to it.
    Vigor,
}

/// The power and toughness printed on the creatures that aren't on the tape.
pub fn printed(name: &str) -> (i32, i32) {
    match name {
        "Rotlung Reanimator" | "Xathrid Necromancer" | "Fungus Sliver" => (2, 2),
        "Blazing Archon" => (5, 6),
        "Vigor" => (6, 6),
        _ => panic!("{name}"),
    }
}

/// A creature that isn't on the tape. Each is white, black, red and green.
#[derive(Clone, Debug)]
pub struct Piece {
    pub name: &'static str,
    pub controller: &'static str,
    /// Its creature types after its text is changed.
    pub types: BTreeSet<String>,
    /// +1/+1 if a Shared Triumph names one of its types.
    pub bonus: i32,
    /// +1/+1 counters.
    pub counters: i32,
    pub role: Role,
}

/// The whole table: the tape, the other creatures, and the players' cards.
#[derive(Clone, Debug)]
pub struct Table {
    pub machine: Machine,
    /// The color of the token under the head (it doesn't matter to the machine).
    head_color: &'static str,
    /// The cell written last, whose token Alice controls.
    last: i64,
    tape: Vec<Token>,
    pub pieces: Vec<Piece>,
    /// The half (0 or 1) phased in now.
    pub phased_in: usize,
    /// Infest's -2/-2 on the creatures there when it resolved (all but the tokens made
    /// afterwards), until the turn ends.
    infested: bool,
    /// Tokens made after Infest resolved: how many of the tape's.
    fresh: Vec<usize>,
    /// Damage on the Vigors, until the turn ends.
    vigor_damage: i32,
    hand: &'static str,
    /// Top first.
    library: Vec<&'static str>,
}

fn side_color(d: Dir) -> &'static str {
    // Green to the left of the head, white to the right.
    match d {
        Dir::Left => "green",
        Dir::Right => "white",
    }
}

/// The color of the token made for a move: it ends up on the side the head moves away from.
fn made_color(d: Dir) -> &'static str {
    match d {
        Dir::Left => side_color(Dir::Right),
        Dir::Right => side_color(Dir::Left),
    }
}

/// The tape as the paper lays it out: a token for each cell, as big as its distance from the head
/// plus 2, and a Lhurgoyf and a Rat for the cells past the ends.
fn layout(m: &Machine, head_color: &'static str, last: i64) -> Vec<Token> {
    let n = m.cells.len() as i64;
    (-1..=n)
        .map(|i| Token {
            kind: if i < 0 {
                "Lhurgoyf"
            } else if i == n {
                "Rat"
            } else {
                PAPER_TYPES[m.cells[i as usize]]
            },
            size: (i - m.head).abs() as i32 + 2,
            color: match i.cmp(&m.head) {
                std::cmp::Ordering::Less => side_color(Dir::Left),
                std::cmp::Ordering::Equal => head_color,
                std::cmp::Ordering::Greater => side_color(Dir::Right),
            },
            controller: if i == last { ALICE } else { BOB },
            tapped: false,
        })
        .collect()
}

/// How a step ends.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Outcome {
    /// Alice's turns it takes.
    Turns(usize),
    /// Alice wins on the third turn, as Coalition Victory resolves.
    AliceWins,
}

impl Token {
    /// The counters that make a 2/2 as big as it is (-1: one -1/-1 counter). A Shared Triumph
    /// gives each end marker +1/+1.
    fn counters(&self) -> i32 {
        self.size - 2 - i32::from(matches!(self.kind, "Lhurgoyf" | "Rat"))
    }
}

/// A token of the tape to put on the table: a 2/2 with counters.
pub struct Start {
    pub kind: &'static str,
    pub color: &'static str,
    pub counters: i32,
    /// Illusory Gains goes on it.
    pub written_last: bool,
}

impl Table {
    /// The tokens to put on the table to begin with.
    pub fn start(&self) -> Vec<Start> {
        let start = |t: &Token| Start {
            kind: type_now(t.kind),
            color: t.color,
            counters: t.counters(),
            written_last: t.controller == ALICE,
        };
        self.tape.iter().map(start).collect()
    }

    /// The table at the end of the turn before a step begins, `machine` having moved in the
    /// direction `from` last.
    pub fn new(machine: Machine, from: Dir, pieces: Vec<Piece>) -> Table {
        let last = machine.head
            + match from {
                Dir::Left => 1,
                Dir::Right => -1,
            };
        // Moving left, the head came to a green token.
        let head_color = side_color(from);
        Table {
            tape: layout(&machine, head_color, last),
            phased_in: machine.state,
            machine,
            head_color,
            last,
            pieces,
            infested: false,
            fresh: vec![],
            vigor_damage: 0,
            hand: INFEST,
            library: vec![BEAM, VICTORY, SNUFFERS],
        }
    }

    /// The card Alice casts goes to the bottom of her library, and she draws one.
    fn cast(&mut self, card: &'static str) {
        assert_eq!(self.hand, card);
        self.library.push(card);
        self.hand = self.library.remove(0);
    }

    /// Bob's turn: his creatures with phasing phase in and out, and everything else wears off
    /// (at the end of Alice's turn).
    pub fn bobs_turn(&mut self) {
        self.phased_in = 1 - self.phased_in;
        self.infested = false;
        self.fresh.clear();
        self.vigor_damage = 0;
    }

    /// Alice's first turn of a step: Infest kills the token under the head, and one is made for
    /// what the machine writes. A blank past the end is first turned into a cell: the end marker
    /// is made anew one cell further.
    pub fn infest(&mut self) -> (Step, Outcome) {
        assert_eq!(self.phased_in, self.machine.state, "the half phased in");
        let step = self.machine.step();
        self.cast(INFEST);
        self.infested = true;
        // The machine as it was when it read the cell, on the tape as it is now.
        let mut at = self.machine.clone();
        if let Some(r) = step.rule {
            at.head -= match r.dir {
                Dir::Left => -1,
                Dir::Right => 1,
            };
        }
        self.last = at.head;
        self.tape = layout(&at, "", at.head);
        // Each token's place in `tape` is its cell's index plus one.
        let head = (at.head + 1) as usize;
        self.fresh = vec![head];
        match step.past_end {
            Some(Dir::Left) => self.fresh.push(head - 1),
            Some(Dir::Right) => self.fresh.push(head + 1),
            None => {}
        }
        let new = &mut self.tape[head];
        match step.rule {
            None => {
                new.kind = "Assassin";
                new.color = "blue";
                (step, Outcome::AliceWins)
            }
            Some(r) => {
                new.color = made_color(r.dir);
                new.tapped = r.next != step.state;
                let turns = if new.tapped { 3 } else { 4 };
                (step, Outcome::Turns(turns))
            }
        }
    }

    /// The second turn: Cleansing Beam puts two +1/+1 counters on everything of the new token's
    /// color (one on a Vigor, which is dealt the damage). The new token untaps first if it was
    /// tapped, which puts Coalition Victory on the bottom of the library.
    pub fn cleansing_beam(&mut self) {
        let new = (self.last + 1) as usize;
        let color = self.tape[new].color;
        let was_tapped = std::mem::take(&mut self.tape[new].tapped);
        self.library.push(BEAM);
        if was_tapped {
            let c = self.library.remove(0);
            assert_eq!(c, VICTORY);
            self.library.push(c);
        }
        self.hand = self.library.remove(0);
        for t in self.tape.iter_mut().filter(|t| t.color == color) {
            t.size += 2;
        }
        // The other creatures are white, black, red and green.
        if color != "blue" {
            self.vigor_damage = 2;
            let half = self.phased_in;
            for p in &mut self.pieces {
                match p.role {
                    Role::Vigor => p.counters += 1,
                    Role::Half(h) if h != half => {}
                    _ => p.counters += 2,
                }
            }
        }
    }

    /// The third turn without a state change: Coalition Victory, which does nothing.
    pub fn coalition_victory(&mut self) {
        self.cast(VICTORY);
    }

    /// The last turn: Soul Snuffers puts a -1/-1 counter on each creature, itself included.
    pub fn soul_snuffers(&mut self, moved: Dir) {
        self.cast(SNUFFERS);
        for t in &mut self.tape {
            t.size -= 1;
        }
        let half = self.phased_in;
        for p in &mut self.pieces {
            if !matches!(p.role, Role::Half(h) if h != half) {
                p.counters -= 1;
            }
        }
        // The arithmetic of the last turns leaves the tape laid out around the head's new place.
        self.head_color = side_color(moved);
        let anew = layout(&self.machine, self.head_color, self.last);
        assert_eq!(format!("{:?}", self.tape), format!("{anew:?}"));
    }

    /// The token at the place `i` of the tape: its type, its size now, its color.
    fn token(&self, i: usize) -> String {
        let t = &self.tape[i];
        let less = if self.infested && !self.fresh.contains(&i) {
            2
        } else {
            0
        };
        let s = t.size - less;
        format!("{} {s}/{s} {}", type_now(t.kind), t.color)
    }

    /// The tape's tokens, one line each, in no order.
    fn tokens(&self) -> Vec<String> {
        let line = |(i, t): (usize, &Token)| {
            let tapped = if t.tapped { "tapped" } else { "untapped" };
            format!(
                "token {} {} {} counters, {tapped}, 0 damage",
                self.token(i),
                t.controller,
                t.counters(),
            )
        };
        self.tape.iter().enumerate().map(line).collect()
    }

    fn piece(&self, p: &Piece) -> String {
        let types: BTreeSet<&str> = p.types.iter().map(|t| type_now(t)).collect();
        let head = format!("{} {types:?} {}", p.name, p.controller);
        if matches!(p.role, Role::Half(h) if h != self.phased_in) {
            return format!("{head} {} counters, phased out", p.counters);
        }
        // Black creatures get -1/-1 twice (two Dreads of Night).
        let less = if self.infested { 4 } else { 2 };
        let by = p.counters + p.bonus - less;
        let base = printed(p.name);
        let damage = match p.role {
            Role::Vigor => self.vigor_damage,
            _ => 0,
        };
        assert!(base.1 + by > damage, "{p:?} would die: {self:?}");
        format!(
            "{head} {} counters, {}/{} WBRG untapped, {damage} damage",
            p.counters,
            base.0 + by,
            base.1 + by
        )
    }

    /// Everything that's compared, one line each, sorted.
    pub fn lines(&self) -> Vec<String> {
        let mut v = self.tokens();
        v.extend(self.pieces.iter().map(|p| self.piece(p)));
        v.push(format!(
            "Alice: 20 life, hand [{}], library [{}]",
            self.hand,
            self.library.join(", ")
        ));
        v.push("Bob: 20 life, hand [], library []".to_string());
        v.push(format!(
            "Illusory Gains is on {}",
            self.token((self.last + 1) as usize)
        ));
        v.sort();
        v
    }
}
