//! The forced game of "Magic: The Gathering Is Turing Complete" (Churchill, Biderman, Herrick,
//! FUN 2021): a position in which Rogozhin's universal Turing machine runs with no player ever
//! having a choice. The test builds the paper's position (its Table 1), lets the game play
//! itself, and at the end of every turn compares the table with a simulator that knows nothing
//! of the engine (`turing_machine_sim.rs`, `turing_machine_expected.rs`).
//!
//! docs/turing-machine/README.md says what's compared, what changed since the paper, and how to
//! run the longer run.

use crate::turing_machine_expected::*;
use crate::turing_machine_sim::{Dir, Machine, CARDS, PAPER_TYPES};
use mtg_engine::ability::Modification;
use mtg_engine::decision::{Action, Agent, Answer, Decision};
use mtg_engine::events::MoveCause;
use mtg_engine::game::{Affected, Agents, Game, GameResult};
use mtg_engine::mana::ManaType;
use mtg_engine::object::{Characteristics, Zone};
use mtg_engine::replacement::TokenCreate;
use mtg_engine::testing::*;
use mtg_engine::turn::{Stage, Step as TurnStep};
use mtg_engine::types::*;
use mtg_engine::*;
use std::collections::{BTreeMap, BTreeSet, VecDeque};
use std::sync::{Arc, Mutex, OnceLock};

const A: PlayerId = P0;
const B: PlayerId = P1;

// ------------------------------------------------------------------
// Agents
// ------------------------------------------------------------------

/// Answers the choices of the spells that set the position up: each is one of the words told,
/// in order, or the target told.
struct SetUp {
    words: Arc<Mutex<VecDeque<String>>>,
    target: Arc<Mutex<Option<ObjectId>>>,
}

impl Agent for SetUp {
    fn decide(&mut self, _g: &Game, _p: PlayerId, d: &Decision) -> Answer {
        match d {
            Decision::ChooseTargets { .. } => {
                let t = self.target.lock().unwrap().expect("a target");
                Answer::Entities(vec![Entity::Object(t)])
            }
            Decision::ChooseOption { options, .. } => {
                let w = self.words.lock().unwrap().pop_front();
                let w = w.unwrap_or_else(|| panic!("no word for {d:?}"));
                let i = options.iter().position(|o| *o == w);
                Answer::Index(i.unwrap_or_else(|| panic!("{w} isn't in {options:?}")))
            }
            _ => panic!("unexpected in the setup: {d:?}"),
        }
    }
}

/// The decisions players were asked while the game played itself, by kind, and those with one
/// possible answer, which the engine doesn't ask.
#[derive(Default, Debug)]
struct Asked {
    asked: BTreeMap<String, u64>,
    only: BTreeMap<String, u64>,
}

/// A player of the forced game. The paper's claim is that nobody has a choice, so any question
/// but one that has a single answer fails the test:
///
/// - priority with nothing to do but pass: it's how the game goes on, and there's no other action;
/// - the target of a spell that must have exactly one, with one creature it can target (Cleansing
///   Beam, whose target the paper leaves no choice of).
struct Forced(Arc<Mutex<Asked>>);

fn kind_of(d: &Decision) -> String {
    let s = format!("{d:?}");
    s.split([' ', '{']).next().unwrap_or_default().to_string()
}

impl Agent for Forced {
    fn decide(&mut self, g: &Game, p: PlayerId, d: &Decision) -> Answer {
        *self.0.lock().unwrap().asked.entry(kind_of(d)).or_insert(0) += 1;
        match d {
            Decision::Priority { actions } if actions.iter().all(|a| *a == Action::Pass) => {
                Answer::Action(Action::Pass)
            }
            Decision::ChooseTargets {
                candidates,
                min: 1,
                max: 1,
                ..
            } if candidates.len() == 1 => Answer::Entities(candidates.clone()),
            _ => panic!(
                "turn {}, {:?}: {p} has a choice: {d:?}",
                g.turn.number, g.turn.step
            ),
        }
    }

    fn only_choice(&mut self, _g: &Game, _p: PlayerId, d: &Decision) {
        *self.0.lock().unwrap().only.entry(kind_of(d)).or_insert(0) += 1;
    }
}

// ------------------------------------------------------------------
// The position
// ------------------------------------------------------------------

/// The position but for the tape: a game in the main phase of the turn of Alice's before the
/// first step, and the creatures that aren't on the tape, each with what the paper says of it.
#[derive(Clone)]
struct Position {
    g: Game,
    pieces: Vec<(ObjectId, Piece)>,
    /// The Auras that give phasing, by the creature each is on.
    cloaks: Vec<(ObjectId, ObjectId)>,
    /// The other permanents.
    others: Vec<ObjectId>,
}

struct Builder {
    t: TestGame,
    words: Arc<Mutex<VecDeque<String>>>,
    target: Arc<Mutex<Option<ObjectId>>>,
    /// The cards of the setup in Alice's hand.
    tools: BTreeMap<String, ObjectId>,
    pieces: Vec<(ObjectId, Piece)>,
    others: Vec<ObjectId>,
}

impl Builder {
    fn say(&self, words: &[&str]) {
        let mut w = self.words.lock().unwrap();
        assert!(w.is_empty(), "words left: {w:?}");
        w.extend(words.iter().map(|s| s.to_string()));
    }

    fn mana(&mut self) {
        for ty in [ManaType::U, ManaType::R] {
            self.t.g.players[A.idx()].mana_pool.add_type(ty, 2);
        }
    }

    /// Alice casts the spell on `on`, choosing `words`, and it resolves. Its card goes back to her
    /// hand: the paper's deck has one of each, used again and again.
    fn cast(&mut self, spell: &str, on: ObjectId, words: &[&str]) {
        self.say(words);
        *self.target.lock().unwrap() = Some(on);
        self.mana();
        let card = match self.tools.get(spell) {
            Some(c) => *c,
            None => self.t.hand(A, spell),
        };
        self.t.cast(A, card).go();
        self.t.resolve_all();
        let c = self.t.g.current(card);
        assert_eq!(self.t.g.obj(c).zone, Zone::Graveyard(A), "{spell}");
        let back = self
            .t
            .g
            .move_object(c, Zone::Hand(A), MoveCause::Effect, None);
        self.tools.insert(spell.to_string(), back.unwrap());
        self.say(&[]);
    }

    /// Changes the creature type `from` to `to` in the permanent's text (CR 612).
    fn evolve(&mut self, on: ObjectId, from: &str, to: &str) {
        self.cast("Artificial Evolution", on, &[type_now(from), type_now(to)]);
    }

    /// The permanent becomes white, black, red and green.
    fn lace(&mut self, on: ObjectId) {
        self.cast("Prismatic Lace", on, &["white and black and red and green"]);
    }

    /// A creature with its colors and text changed, `types` being those it ends up with.
    fn creature(
        &mut self,
        p: PlayerId,
        name: &'static str,
        text: &[(&str, &str)],
        color: Option<&str>,
        (types, bonus, counters, role): (&[&str], i32, i32, Role),
    ) -> ObjectId {
        let id = self.t.battlefield(p, name);
        for (from, to) in text {
            self.evolve(id, from, to);
        }
        if let Some(c) = color {
            self.cast("Glamerdye", id, &["black", c]);
        }
        self.lace(id);
        let piece = Piece {
            name,
            controller: if p == A { ALICE } else { BOB },
            types: types.iter().map(|s| s.to_string()).collect(),
            bonus,
            counters,
            role,
        };
        self.pieces.push((id, piece));
        id
    }

    /// A noncreature permanent that enters with a creature type chosen.
    fn naming(&mut self, name: &str, kind: &str) {
        self.say(&[type_now(kind)]);
        let id = self.t.enter(A, name);
        self.say(&[]);
        self.others.push(id);
    }

    fn other(&mut self, p: PlayerId, name: &str) -> ObjectId {
        let id = self.t.battlefield(p, name);
        self.others.push(id);
        id
    }
}

/// Table 1 of the paper, with the creatures of Table 2 saying `cards`.
///
/// The spells and abilities the paper changes them with (Artificial Evolution, Glamerdye,
/// Prismatic Lace, Olivia Voldaren, Reality Ripple) are cast and activated for real; the
/// permanents are put onto the battlefield directly.
///
/// The paper doesn't say that the small creatures need +1/+1 counters to begin with: they are
/// black, so the two Dreads of Night make a 2/2 a 0/0, and Infest takes 2 more. Here each has
/// the fewest it can have (`Piece::counters`): worked out from what each turn does to it,
/// 3 for those that Infest finds before any Cleansing Beam, 2 with a Shared Triumph's +1/+1, and 1
/// for the second half, which isn't there for the first Infest and gets two counters in every
/// step before one finds it.
fn position(cards: &[[&str; 18]; 2]) -> Position {
    let mut t = TestGame::new(2);
    let words = Arc::new(Mutex::new(VecDeque::new()));
    let target = Arc::new(Mutex::new(None));
    let agent = || {
        Box::new(SetUp {
            words: words.clone(),
            target: target.clone(),
        }) as Box<dyn Agent>
    };
    t.g.agents = Agents(Arc::new(Mutex::new(vec![agent(), agent()])));
    for p in &mut t.g.players {
        p.library.clear();
    }
    let mut b = Builder {
        t,
        words,
        target,
        tools: BTreeMap::new(),
        pieces: vec![],
        others: vec![],
    };

    // The program: 29 Rotlung Reanimators and 7 Xathrid Necromancers, each with a Cloak of
    // Invisibility.
    let mut cloaks = vec![];
    for (half, cards) in cards.iter().enumerate() {
        for text in cards {
            let w: Vec<&str> = text.split(' ').collect();
            let (dies, color, made) = (w[0], w[w.len() - 2], w[w.len() - 1]);
            let role = (0, [3, 1][half], Role::Half(half));
            let id = if w.contains(&"tapped") {
                b.creature(
                    B,
                    "Xathrid Necromancer",
                    &[("Human", dies), ("Zombie", made)],
                    Some(color),
                    (&[dies, "Wizard"], role.0, role.1, role.2),
                )
            } else {
                b.creature(
                    B,
                    "Rotlung Reanimator",
                    &[("Cleric", dies), ("Zombie", made)],
                    Some(color),
                    (&[dies, made], role.0, role.1, role.2),
                )
            };
            let cloak = b.t.battlefield(A, "Cloak of Invisibility");
            assert!(b.t.g.attach(cloak, Entity::Object(id)));
            cloaks.push((cloak, id));
        }
    }

    // The ends of the tape.
    for (end, color) in [("Lhurgoyf", "green"), ("Rat", "white")] {
        b.creature(
            A,
            "Rotlung Reanimator",
            &[("Cleric", end), ("Zombie", "Cephalid")],
            None,
            (&[end, "Cephalid", "Assembly-Worker"], 1, 2, Role::Always),
        );
        b.creature(
            B,
            "Rotlung Reanimator",
            &[("Cleric", end), ("Zombie", end)],
            Some(color),
            (&[end], 1, 2, Role::Always),
        );
    }
    let fungus = b.creature(
        A,
        "Fungus Sliver",
        &[],
        None,
        (
            &["Fungus", "Incarnation", "Assembly-Worker"],
            0,
            3,
            Role::Always,
        ),
    );
    for p in [A, B] {
        let types: &[&str] = if p == A {
            &["Archon", "Assembly-Worker"]
        } else {
            &["Archon"]
        };
        b.creature(p, "Blazing Archon", &[], None, (types, 0, 0, Role::Always));
    }

    // Alice's creatures become Assembly-Workers (the Vigors come last, so that they prevent none
    // of Olivia's damage).
    let olivia = b.t.battlefield(A, "Olivia Voldaren");
    b.evolve(olivia, "Vampire", "Assembly-Worker");
    let assembly_worker = |b: &mut Builder, id: ObjectId| {
        b.mana();
        *b.target.lock().unwrap() = Some(id);
        b.t.activate(A, olivia, 0, &[]).expect("Olivia's ability");
        b.t.resolve_all();
        assert!(b.t.obj_now(id).chars.has_subtype("Assembly-Worker"));
    };
    let mine = |b: &Builder| -> Vec<ObjectId> {
        let v = b.pieces.iter().filter(|(_, p)| p.controller == ALICE);
        v.map(|(id, _)| *id).collect()
    };
    for id in mine(&b) {
        assembly_worker(&mut b, id);
    }
    b.creature(
        B,
        "Vigor",
        &[],
        None,
        (&["Elemental", "Incarnation"], 0, 0, Role::Vigor),
    );
    let vigor = b.creature(
        A,
        "Vigor",
        &[],
        None,
        (
            &["Elemental", "Incarnation", "Assembly-Worker"],
            0,
            0,
            Role::Vigor,
        ),
    );
    assembly_worker(&mut b, vigor);
    // (Only now, or Olivia's damage would have put a counter on the Vigor.)
    b.evolve(fungus, "Sliver", "Incarnation");
    b.t.g.exile_object(olivia, None);

    for (id, p) in b.pieces.clone() {
        // (The Fungus Sliver, a Sliver when Olivia dealt it damage, has one already.)
        let n = p.counters as u32 - b.t.g.obj(id).counter(counters::PLUS1);
        b.t.g
            .add_counters(Entity::Object(id), counters::PLUS1, n, None);
    }

    // The first half is phased out until Bob's turn (Reality Ripple).
    for (id, p) in b.pieces.clone() {
        if p.role == Role::Half(0) {
            b.cast("Reality Ripple", id, &[]);
            assert!(b.t.g.obj(id).phased_out);
        }
    }

    for _ in 0..2 {
        let dread = b.other(A, "Dread of Night");
        b.cast("Glamerdye", dread, &["white", "black"]);
    }
    let wheel = b.other(A, "Wheel of Sun and Moon");
    assert!(b.t.g.attach(wheel, Entity::Player(A)));
    let tomb = b.other(A, "Ancient Tomb");
    b.t.g.objects[tomb.0 as usize].tapped = true;
    for name in ["Mesmeric Orb", "Prismatic Omen", "Choke"] {
        b.other(A, name);
    }
    for name in ["Wild Evocation", "Recycle", "Privileged Position"] {
        b.other(B, name);
    }
    b.naming("Shared Triumph", "Lhurgoyf");
    b.naming("Shared Triumph", "Rat");
    b.naming("Steely Resolve", "Assembly-Worker");
    b.t.settle();
    b.t.g.players[A.idx()].mana_pool.empty();

    // The cards of the setup go away (the paper exiles them with Karn Liberated), and the four
    // Alice casts stay.
    for (_, card) in std::mem::take(&mut b.tools) {
        b.t.g.exile_object(card, None);
    }
    b.t.hand(A, "Infest");
    for name in ["Soul Snuffers", "Coalition Victory", "Cleansing Beam"] {
        b.t.library_top(A, name);
    }
    Position {
        g: b.t.g.clone(),
        pieces: b.pieces,
        cloaks,
        others: b.others,
    }
}

/// The most a turn may take, in steps begun and ended and passes of priority. The longest turn of
/// these games takes 51; a wrong engine's could go on for ever (a loop in which triggers pile up
/// isn't recognized, register `growing-loops-run-to-the-limit`).
const MOST_IN_A_TURN: usize = 500;

/// A game being compared with the simulator.
struct Run {
    g: Game,
    at: Position,
    gains: ObjectId,
    table: Table,
    log: Arc<Mutex<Asked>>,
    turns: u32,
    steps: usize,
    /// The transitions used (state, symbol), and the end markers read (state, end).
    used: BTreeSet<(usize, usize)>,
    ends: BTreeSet<(usize, String)>,
}

fn who(p: PlayerId) -> &'static str {
    if p == A {
        ALICE
    } else {
        BOB
    }
}

fn color_word(c: ColorSet) -> String {
    let v: Vec<&str> = c.iter().map(|c| c.word()).collect();
    v.join(" and ")
}

impl Run {
    /// The position with a tape on it: a 2/2 token for each cell with +1/+1 or -1/-1 counters, as
    /// the game itself makes and moves them, and Illusory Gains on the one written last.
    fn new(at: &Position, machine: Machine, from: Dir) -> Run {
        let at = at.clone();
        let mut g = at.g.clone();
        let log = Arc::new(Mutex::new(Asked::default()));
        let agent = || Box::new(Forced(log.clone())) as Box<dyn Agent>;
        g.agents = Agents(Arc::new(Mutex::new(vec![agent(), agent()])));
        let gains = place_card(
            &mut g,
            A,
            mtg_engine::card::card("Illusory Gains"),
            Zone::Battlefield,
        );
        let pieces = at.pieces.iter().map(|(_, p)| p.clone()).collect();
        let table = Table::new(machine, from, pieces);
        for t in table.start() {
            let chars = Characteristics {
                name: format!("{} Token", t.kind).into(),
                colors: ColorSet::single(Color::from_word(t.color).unwrap()),
                card_types: [CardType::Creature].into_iter().collect(),
                subtypes: [t.kind.into()].into_iter().collect(),
                power: Some(2),
                toughness: Some(2),
                rules_text: Arc::from(""),
                ..Default::default()
            };
            let spec = TokenCreate {
                chars,
                card: None,
                tapped: false,
                attacking: None,
                copy_of: None,
                copy_exceptions: vec![],
            };
            let id = g.create_tokens(B, spec, 1, None)[0];
            let kind = if t.counters < 0 {
                counters::MINUS1
            } else {
                counters::PLUS1
            };
            g.add_counters(Entity::Object(id), kind, t.counters.unsigned_abs(), None);
            if t.written_last {
                assert!(g.attach(gains, Entity::Object(id)));
            }
        }
        // (Nothing sees the tokens put there.)
        g.events.clear();
        g.recompute();
        let mut run = Run {
            turns: g.turn.number,
            g,
            at,
            gains,
            table,
            log,
            steps: 0,
            used: BTreeSet::new(),
            ends: BTreeSet::new(),
        };
        assert!(run.turn(B));
        run
    }

    /// The table as the engine has it, in the simulator's words.
    fn lines(&self) -> Vec<String> {
        let g = &self.g;
        let tapped = |o: &object::GameObject| if o.tapped { "tapped" } else { "untapped" };
        // The number of +1/+1 counters, or of -1/-1 counters below 0: nothing has both kinds
        // (CR 704.5q), or another.
        let counters = |o: &object::GameObject| {
            let has: Vec<(&str, i32)> = (o.counters.iter())
                .filter(|(_, n)| **n > 0)
                .map(|(k, n)| (k.as_str(), *n as i32))
                .collect();
            match has[..] {
                [] => 0,
                [(counters::PLUS1, n)] => n,
                [(counters::MINUS1, n)] => -n,
                _ => panic!("{has:?} on {}", o.chars.name),
            }
        };
        let token = |o: &object::GameObject| {
            let kinds: Vec<&str> = o.chars.subtypes.iter().map(|s| s.as_str()).collect();
            let kinds = kinds.join(" ");
            // Its name comes from the changed type too (CR 612.2a).
            assert_eq!(o.chars.name, format!("{kinds} Token"));
            format!(
                "{kinds} {}/{} {}",
                o.power(),
                o.toughness(),
                color_word(o.chars.colors)
            )
        };
        let mut v = vec![];
        let mut known: BTreeSet<ObjectId> = self.at.others.iter().copied().collect();
        known.insert(self.gains);
        for (id, _) in &self.at.pieces {
            let o = g.obj(*id);
            assert!(g.is_live(*id) && o.zone == Zone::Battlefield, "{o:?}");
            known.insert(*id);
            let types: BTreeSet<&str> = o.chars.subtypes.iter().map(|s| s.as_str()).collect();
            let head = format!("{} {types:?} {}", o.chars.name, who(o.controller));
            v.push(if o.phased_out {
                format!("{head} {} counters, phased out", counters(o))
            } else {
                format!(
                    "{head} {} counters, {}/{} {:?} {}, {} damage",
                    counters(o),
                    o.power(),
                    o.toughness(),
                    o.chars.colors,
                    tapped(o),
                    o.damage
                )
            });
        }
        // What's attached and tapped doesn't change; the Cloaks phase with their creatures.
        for (cloak, on) in &self.at.cloaks {
            let o = g.obj(*cloak);
            known.insert(*cloak);
            assert!(g.is_live(*cloak));
            assert_eq!(o.attached_to, Some(Entity::Object(*on)));
            assert_eq!(o.phased_out, g.obj(*on).phased_out);
            assert_eq!(o.controller, A);
        }
        for id in &self.at.others {
            let o = g.obj(*id);
            assert!(g.is_live(*id) && o.zone == Zone::Battlefield, "{o:?}");
            assert_eq!(o.controller, self.at.g.obj(*id).controller);
            assert!(!o.phased_out);
            assert_eq!(o.tapped, o.chars.name == "Ancient Tomb", "{o:?}");
        }
        for id in &g.battlefield {
            if known.contains(id) {
                continue;
            }
            let o = g.obj(*id);
            assert!(o.is_token() && !o.phased_out, "{o:?}");
            v.push(format!(
                "token {} {} {} counters, {}, {} damage",
                token(o),
                who(o.controller),
                counters(o),
                tapped(o),
                o.damage
            ));
        }
        for p in [A, B] {
            let q = g.player(p);
            let names = |ids: &mut dyn Iterator<Item = &ObjectId>| {
                let v: Vec<String> = ids.map(|i| g.obj(*i).chars.name.to_string()).collect();
                v.join(", ")
            };
            v.push(format!(
                "{}: {} life, hand [{}], library [{}]",
                who(p),
                q.life,
                names(&mut q.hand.iter()),
                // The top of a library is the last of the list.
                names(&mut q.library.iter().rev())
            ));
            assert!(q.graveyard.is_empty(), "{:?}", q.graveyard);
        }
        v.push(match g.obj(self.gains).attached_to {
            Some(Entity::Object(o)) => format!("Illusory Gains is on {}", token(g.obj(o))),
            x => format!("Illusory Gains is on {x:?}"),
        });
        // Nothing is anywhere else: the setup's cards are still the only ones in exile.
        assert_eq!(g.exile, self.at.g.exile);
        assert!(g.stack.is_empty());
        v.sort();
        v
    }

    /// Compares the table with the simulator's; what differs, if anything does.
    fn compare(&self) -> Result<(), String> {
        let (want, got) = (self.table.lines(), self.lines());
        if want == got && self.g.turn.number == self.turns {
            return Ok(());
        }
        let less = |a: &[String], b: &[String]| {
            let mut b = b.to_vec();
            let mut v = a.to_vec();
            v.retain(|x| match b.iter().position(|y| x == y) {
                Some(i) => {
                    b.remove(i);
                    false
                }
                None => true,
            });
            v.join("\n  ")
        };
        Err(format!(
            "step {}, turn {} (expected {}), {}'s end step\nexpected:\n  {}\ngot:\n  {}",
            self.steps,
            self.g.turn.number,
            self.turns,
            who(self.g.turn.active),
            less(&want, &got),
            less(&got, &want)
        ))
    }

    /// Plays to the end step of the next turn, which is `p`'s. False if the game ended.
    fn turn(&mut self, p: PlayerId) -> bool {
        self.turns += 1;
        let n = self.turns;
        let there = |g: &Game| g.turn.number == n && at_end_of_turn_of(g, p);
        let done = self.g.run_until(MOST_IN_A_TURN, there);
        assert!(done || self.g.result.is_some(), "turn {n} doesn't end");
        done
    }

    /// Plays a turn of Alice's, then Bob's, comparing at the end of each.
    fn round(&mut self, alices: impl FnOnce(&mut Table)) -> Result<(), String> {
        alices(&mut self.table);
        assert!(self.turn(A), "the game ended: {:?}", self.g.result);
        self.compare()?;
        self.table.bobs_turn();
        assert!(self.turn(B), "the game ended: {:?}", self.g.result);
        self.compare()
    }

    /// Plays one step of the machine. True if it halted, and Alice has won.
    fn step(&mut self) -> Result<bool, String> {
        self.steps += 1;
        let mut done = None;
        self.round(|t| done = Some(t.infest()))?;
        let (step, outcome) = done.expect("the step");
        self.used.insert((step.state, step.read));
        if let Some(d) = step.past_end {
            self.ends.insert((step.state, format!("{d:?}")));
        }
        self.round(Table::cleansing_beam)?;
        match (step.rule, outcome) {
            (None, Outcome::AliceWins) => {
                // Alice controls a blue creature now: Coalition Victory wins her the game as it
                // resolves, in her upkeep.
                self.halt();
                Ok(true)
            }
            (Some(r), Outcome::Turns(n)) => {
                if n == 4 {
                    self.round(Table::coalition_victory)?;
                }
                self.round(|t| t.soul_snuffers(r.dir))?;
                Ok(false)
            }
            x => panic!("{x:?}"),
        }
    }

    fn halt(&mut self) {
        assert!(!self.turn(A), "the game goes on");
        assert_eq!(self.g.result, Some(GameResult::Win(vec![A])));
        assert_eq!(self.g.turn.number, self.turns);
        assert_eq!(
            (self.g.turn.active, self.g.turn.step),
            (A, TurnStep::Upkeep)
        );
        // Neither player has lost for another reason first.
        assert_eq!((self.g.player(A).life, self.g.player(B).life), (20, 20));
        let last: Vec<&str> = self.g.log.iter().rev().map(|l| l.text.as_str()).collect();
        let resolved = last.iter().find(|l| l.starts_with("Resolving"));
        assert!(
            resolved.is_some_and(|l| l.contains("Coalition Victory")),
            "{:?}",
            &last[..8]
        );
    }

    /// Plays until the machine halts, or for `steps` steps. True if it halted.
    fn play(&mut self, steps: usize) -> bool {
        if let Err(e) = self.compare() {
            panic!("before the first step: {e}");
        }
        let start = std::time::Instant::now();
        for _ in 0..steps {
            match self.step() {
                Ok(true) => return true,
                Ok(false) => {}
                Err(e) => panic!("{e}"),
            }
            if self.steps.is_multiple_of(50) {
                let (n, t) = (self.g.objects.len(), start.elapsed().as_secs_f32());
                eprintln!("{} steps, {n} objects so far, {t:.1} s", self.steps);
            }
        }
        false
    }
}

fn at_end_of_turn_of(g: &Game, p: PlayerId) -> bool {
    g.turn.active == p
        && g.turn.step == TurnStep::End
        && g.turn.stage == Stage::Priority
        && g.turn.priority == Some(p)
}

// ------------------------------------------------------------------
// The tests
// ------------------------------------------------------------------

/// A tape to run: its cells by the initials of their creature types, the head's in brackets; the
/// direction the head came from; the steps to play, and whether the machine halts on the last.
struct Tape {
    cells: &'static str,
    from: Dir,
    steps: usize,
    halts: bool,
}

const fn tape(cells: &'static str, from: Dir, steps: usize, halts: bool) -> Tape {
    Tape {
        cells,
        from,
        steps,
        halts,
    }
}

/// Found by a search with a simulator: together they use every line of the program, and go past
/// both ends of the tape in both states (`the_tapes_use_the_whole_program`).
const TAPES: [Tape; 4] = [
    tape("AMJ[S]P", Dir::Right, 11, false),
    tape("[N]IE", Dir::Left, 11, false),
    tape("D[K]NGH", Dir::Left, 11, false),
    tape("K[L]BGPMPFNR", Dir::Right, 11, true),
];

/// For the longer run: uses every line of the program too, and halts after 301 steps.
const LONG: Tape = tape("DBDOKPIPF[F]MKL", Dir::Left, 301, true);

/// Set to a number of steps, plays the longer run (up to its 301 steps).
const LONG_RUN: &str = "MTG_TURING_STEPS";

/// What a run used: the program's lines (state, symbol), and the end markers read (state, end).
type Used = (BTreeSet<(usize, usize)>, BTreeSet<(usize, String)>);

/// What the machine alone uses in the tape's steps.
fn simulated(t: &Tape) -> Used {
    let mut m = Machine::new(t.cells);
    let mut used = Used::default();
    for i in 0..t.steps {
        assert!(!m.halted, "{} halts after {i} steps", t.cells);
        let s = m.step();
        used.0.insert((s.state, s.read));
        if let Some(d) = s.past_end {
            used.1.insert((s.state, format!("{d:?}")));
        }
    }
    assert_eq!(m.halted, t.halts, "{}", t.cells);
    used
}

/// The paper's position, built once for the tests of this file.
fn the_position() -> &'static Position {
    static AT: OnceLock<Position> = OnceLock::new();
    AT.get_or_init(|| position(&CARDS))
}

/// Plays the tape's steps with the engine, comparing at the end of every turn.
fn play(t: &Tape) {
    // While the engine's games are being recorded for a clean-room reference (docs/CI.md), one
    // step is plenty: a step has some 150 records of a big table (8 MB of the replacement log).
    let recorded = [
        "MTG_REPLACE_LOG",
        "MTG_LAYERS_SNAPSHOT",
        "MTG_COMBAT_SNAPSHOT",
        "MTG_COSTS_SNAPSHOT",
        "MTG_SETTLE_SNAPSHOT",
        "MTG_STACK_SNAPSHOT",
    ]
    .iter()
    .any(|k| std::env::var_os(k).is_some());
    let steps = if recorded { t.steps.min(1) } else { t.steps };
    let mut run = Run::new(the_position(), Machine::new(t.cells), t.from);
    let before = run.turns;
    let halted = run.play(steps);
    assert_eq!(run.steps, steps);
    // Neither player was asked anything but to pass, and for Cleansing Beam's only target, and the
    // engine took no choice for them.
    let asked = run.log.lock().unwrap();
    assert!(asked.only.is_empty(), "{asked:?}");
    let kinds: Vec<&str> = asked.asked.keys().map(|k| k.as_str()).collect();
    assert_eq!(kinds, ["ChooseTargets", "Priority"], "{asked:?}");
    assert_eq!(asked.asked["ChooseTargets"], steps as u64);
    if steps == t.steps {
        assert_eq!(halted, t.halts);
        assert_eq!((run.used, run.ends), simulated(t));
    }
    eprintln!(
        "{}: {steps} steps, {} turns, {asked:?}",
        t.cells,
        run.turns - before
    );
}

fn cite_the_step() {
    // The creatures of the state phase in and out in Bob's untap steps, with their Auras,
    // keeping their counters. While they're phased out they don't trigger, and nothing Alice casts
    // changes their counters.
    cr!("502.1", "702.26a", "702.26b", "702.26d", "702.26g");
    // The token made tapped for a change of state untaps in Alice's next untap step.
    cr!("502.3");
    // Mesmeric Orb triggers in Alice's untap step, and goes on the stack in her upkeep: under
    // Wild Evocation's trigger, Bob's, which resolves first.
    cr!("503.1a", "603.3b");
    // The words changed in the text of the 40 Rotlung Reanimators and Xathrid Necromancers say
    // what they trigger on, and the color, creature type and name of the tokens they make.
    cr!("612.1", "612.2", "612.2a");
    // Each card Alice casts goes to the bottom of her library instead of her graveyard (Wheel of
    // Sun and Moon), and the damage of Cleansing Beam becomes as many counters (Vigor).
    cr!("614.6", "615.5");
    // The token under the head dies of 0 toughness, and -1/-1 counters take +1/+1 ones away.
    cr!("704.5f", "704.5q");
}

/// The simulator's part of the coverage: every line of the program is used by the tapes below,
/// whose runs check that the game used the same ones.
#[test]
fn the_tapes_use_the_whole_program() {
    let mut all = Used::default();
    for t in &TAPES {
        let (used, ends) = simulated(t);
        all.0.extend(used);
        all.1.extend(ends);
    }
    let every: BTreeSet<_> = (0..2).flat_map(|q| (0..18).map(move |s| (q, s))).collect();
    assert_eq!(all.0, every);
    assert_eq!(all.1.len(), 4, "{:?}", all.1);
    assert_eq!(simulated(&LONG).0, every);
}

#[test]
fn the_machine_runs_on_a_first_tape() {
    cite_the_step();
    // The blank made for a cell past the end is Alice's token. It dies all the same, or the
    // creature of the program for a blank wouldn't trigger.
    ruling!(
        "Wheel of Sun and Moon",
        "affect tokens that are put into the graveyard from the battlefield"
    );
    ruling!(
        "Wild Evocation",
        "Timing restrictions based on the card's type (such as creature or sorcery) are ignored."
    );
    play(&TAPES[0]);
}

#[test]
fn the_machine_runs_on_a_second_tape() {
    cite_the_step();
    // Bob's new creature has hexproof (his Privileged Position). Illusory Gains moves to it, and
    // Alice isn't asked.
    ruling!(
        "Illusory Gains",
        "It will become attached to that creature even if that creature has hexproof or shroud."
    );
    ruling!(
        "Illusory Gains",
        "Illusory Gains's last ability is mandatory."
    );
    play(&TAPES[1]);
}

#[test]
fn the_machine_runs_on_a_third_tape() {
    cite_the_step();
    // Three-turn steps: the new token untaps in Alice's untap step, and Mesmeric Orb mills
    // Coalition Victory in her upkeep.
    cr!("701.17a");
    ruling!(
        "Mesmeric Orb",
        "wait to be put on the stack until the upkeep"
    );
    ruling!(
        "Soul Snuffers",
        "The ability puts a -1/-1 counter on Soul Snuffers, too."
    );
    play(&TAPES[2]);
}

#[test]
fn the_machine_halts_and_alice_wins() {
    cite_the_step();
    // Until the halting line makes a blue token, Coalition Victory finds no blue creature.
    cr!("104.2b");
    ruling!(
        "Coalition Victory",
        "it checks for the five basic land types"
    );
    play(&TAPES[3]);
}

/// The longer run, asked for with an environment variable (docs/turing-machine/README.md):
/// some two minutes in a release build, over ten in a debug one.
#[test]
fn the_machine_runs_for_hundreds_of_steps() {
    let Some(steps) = std::env::var_os(LONG_RUN) else {
        eprintln!("not asked for ({LONG_RUN}=301)");
        return;
    };
    let steps: usize = steps.to_str().and_then(|s| s.parse().ok()).expect(LONG_RUN);
    if steps < LONG.steps {
        play(&Tape {
            steps,
            halts: false,
            ..LONG
        });
    } else {
        play(&LONG);
    }
}

/// The comparison notices a creature that says another word: with "green" for "white" in the text
/// of the one the first step uses, the table differs at the end of the first turn.
#[test]
fn a_wrong_word_is_noticed() {
    let mut at = the_position().clone();
    let machine = Machine::new(TAPES[0].cells);
    let read = machine.cells[machine.head as usize];
    // The creatures of the program come first, by state and symbol.
    let (id, piece) = &at.pieces[18 * machine.state + read];
    assert!(piece.types.contains(type_now(PAPER_TYPES[read])));
    let mut changed = 0;
    for e in &mut at.g.effects {
        if !matches!(&e.affected, Affected::Objects(v) if v == &[*id]) {
            continue;
        }
        for m in &mut e.mods {
            if let Modification::ChangeText { from, to } = m {
                if from == "black" && to == "green" {
                    *to = "white".into();
                    changed += 1;
                }
            }
        }
    }
    assert_eq!(changed, 1);
    at.g.recompute();
    let mut run = Run::new(&at, machine, TAPES[0].from);
    assert_eq!(run.compare(), Ok(()));
    let e = run.step().expect_err("the difference");
    assert!(e.starts_with("step 1, turn"), "{e}");
    let blank = type_now("Cephalid");
    assert!(e.contains(&format!("token {blank} 2/2 green Alice")), "{e}");
    assert!(e.contains(&format!("token {blank} 2/2 white Alice")), "{e}");
}
