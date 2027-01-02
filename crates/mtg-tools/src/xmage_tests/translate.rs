//! Turns an XMage test into a [`Scenario`]: a small interpreter for the Java the tests are
//! written in, whose test methods (`addCard`, `castSpell`, `assertLife`, ...) write the
//! scenario's operations. What it can't interpret, or what no scenario can say, is an
//! `Err` naming the construct: the test isn't translated.
//!
//! What each test method means was read from XMage's `CardTestPlayerAPIImpl` and
//! `TestPlayer` (MIT licence, see `docs/xmage-tests/README.md`).

mod custom;
#[cfg(test)]
mod custom_tests;
mod mana;
#[cfg(test)]
mod value_tests;
mod values;

use super::java;
use super::java::{Class, Expr, LambdaBody, Method, Stmt};
use crate::scenario::code::{Attr, Code, Expr as Ask};
use crate::scenario::run::split_how;
use crate::scenario::{
    Act, Among, Attack, Check, Filler, Forbidden, Later, Op, Placement, Queue, Refused, Say,
    Scenario, Seat, SeatSetup, Step, Table, Target, When, Where,
};
use mtg_engine::keywords::KeywordKind;
use std::collections::{BTreeMap, HashMap};
use std::path::Path;
use std::rc::Rc;
use values::Ty;

/// The base classes whose methods this file knows: they differ in the game they set up. (The
/// players of the classes with AI help choose better where a test says nothing; what the AI
/// plays on its own isn't translated.)
const BASES: &[&str] = &[
    "CardTestPlayerBase",
    "CardTestPlayerBaseWithAIHelps",
    "CardTestMultiPlayerBase",
    "CardTestMultiPlayerBaseWithRangeAll",
    "CardTestCommander4Players",
    "CardTestCommander4PlayersWithAIHelps",
    "CardTestCommander3PlayersFFA",
    "CardTestCommanderDuelBase",
];
/// Why a test isn't translated that expects an error about how the test is written (an answer
/// it doesn't give, a command XMage doesn't know).
const NOT_OF_THE_RULES: &str = "a test expecting an error that isn't of the rules";
/// Statements a test may run (a loop that doesn't end isn't translated).
const FUEL: u32 = 200_000;

/// A test of the checkout: `cards/abilities/keywords/FooTest#bar`.
#[derive(Clone)]
pub struct TestId {
    pub id: String,
    class: Rc<Class>,
    method: Method,
    /// It passes only if it ends with an exception.
    throws: bool,
    /// Why it isn't to be translated at all: it's ignored, abstract...
    pub skip: Option<String>,
}

/// The classes of a checkout's tests.
pub struct Source {
    /// Where the decks are.
    decks: std::path::PathBuf,
    by_name: HashMap<String, Rc<Class>>,
    pub tests: Vec<TestId>,
    /// Files that couldn't be parsed.
    pub unparsed: Vec<(String, String)>,
}

impl Source {
    /// Reads every test class under `Mage.Tests/src/test/java/org/mage/test`.
    pub fn read(checkout: &Path) -> Result<Source, String> {
        let root = checkout.join("Mage.Tests/src/test/java/org/mage/test");
        let mut files = Vec::new();
        list(&root, &mut files).map_err(|e| format!("{}: {e}", root.display()))?;
        files.sort();
        let mut classes: Vec<(String, Rc<Class>)> = Vec::new();
        let mut out = Source {
            decks: checkout.join("Mage.Tests"),
            by_name: HashMap::new(),
            tests: vec![],
            unparsed: vec![],
        };
        for f in files {
            let rel = f.strip_prefix(&root).unwrap_or(&f).with_extension("");
            let rel = rel.to_string_lossy().replace('\\', "/");
            let src = std::fs::read_to_string(&f).map_err(|e| format!("{}: {e}", f.display()))?;
            match java::parse_file(&src) {
                Ok(v) => {
                    for c in v {
                        let c = Rc::new(c);
                        out.by_name
                            .entry(c.name.clone())
                            .or_insert_with(|| c.clone());
                        classes.push((rel.clone(), c));
                    }
                }
                Err(e) => out.unparsed.push((rel, e)),
            }
        }
        for (rel, c) in classes {
            if c.is_abstract {
                continue;
            }
            // Its own tests, and those it inherits.
            let chain = out.chain(&c);
            let mut seen: Vec<String> = Vec::new();
            for k in &chain {
                for m in &k.methods {
                    let Some(test) = m.annotations.iter().find(|a| a.name.ends_with("Test")) else {
                        continue;
                    };
                    if seen.contains(&m.name) {
                        continue;
                    }
                    seen.push(m.name.clone());
                    let ignored = m.annotations.iter().any(|a| a.name.ends_with("Ignore"))
                        || c.annotations.iter().any(|a| a.name.ends_with("Ignore"));
                    let skip = if ignored {
                        Some("ignored by XMage".to_string())
                    } else if c.annotations.iter().any(|a| a.name.ends_with("RunWith")) {
                        Some("a parameterized class".to_string())
                    } else {
                        None
                    };
                    let last = rel.rsplit('/').next().unwrap_or(&rel);
                    let class = if last == c.name {
                        rel.clone()
                    } else {
                        format!("{rel}.{}", c.name)
                    };
                    out.tests.push(TestId {
                        id: format!("{class}#{}", m.name),
                        class: c.clone(),
                        method: m.clone(),
                        throws: test.args.contains("expected"),
                        skip,
                    });
                }
            }
        }
        out.tests.sort_by(|a, b| a.id.cmp(&b.id));
        Ok(out)
    }

    /// The class and the test classes it extends, up to XMage's base classes.
    fn chain(&self, c: &Rc<Class>) -> Vec<Rc<Class>> {
        let mut v = vec![c.clone()];
        let mut at = c.clone();
        while let Some(e) = &at.extends {
            if e.starts_with("CardTest") || e == "MageTestPlayerBase" || e == "MageTestBase" {
                break;
            }
            match self.by_name.get(e) {
                Some(p) if v.len() < 10 => {
                    v.push(p.clone());
                    at = p.clone();
                }
                _ => break,
            }
        }
        v
    }

    pub fn translate(&self, t: &TestId) -> Result<Scenario, String> {
        if let Some(s) = &t.skip {
            return Err(s.clone());
        }
        let chain = self.chain(&t.class);
        let base = chain
            .last()
            .and_then(|c| c.extends.clone())
            .unwrap_or_default();
        if !BASES.contains(&base.as_str()) {
            return Err(format!(
                "the base class {}",
                if base.is_empty() { "(none)" } else { &base }
            ));
        }
        // The base classes, for the game they set up.
        let mut all = chain.clone();
        while let Some(c) = all
            .last()
            .and_then(|c| c.extends.as_ref())
            .and_then(|e| self.by_name.get(e))
            .filter(|c| all.len() < 20 && c.name != "CardTestPlayerAPIImpl")
        {
            all.push(c.clone());
        }
        let mut it = Interp {
            src: self,
            chain: all.clone(),
            fields: HashMap::new(),
            frames: vec![vec![HashMap::new()]],
            ops: vec![],
            seats: vec![],
            created: vec![],
            called: vec![],
            strict: false,
            shuffle: true,
            life: 20,
            stop: (2, Step::Untap),
            stop_at: "UNTAP".into(),
            fuel: FUEL,
            thrown: false,
            refused: 0,
            back: None,
            planar: false,
            unlimited: true,
            code: vec![],
            pure: 0,
            base: vec![],
            loops: vec![],
            named: 0,
            by_name: HashMap::new(),
        };
        it.construct(0, vec![])?;
        let game = it.call(None, "createNewGameAndPlayers", &[])?;
        let table = it.table(&game)?;
        it.life = table.life;
        // (One seat to each side takes in all of three players.)
        let all = |r: u32| it.created.len() as u32 <= 2 * r + 1;
        it.unlimited = table.table.range.is_none_or(all);
        it.chain = chain.clone();
        for c in chain.iter().rev() {
            for m in &c.methods {
                if m.annotations.iter().any(|a| a.name.ends_with("Before")) {
                    it.body(m, vec![])?;
                }
            }
        }
        it.body(&t.method, vec![])?;
        if t.throws {
            // What went wrong isn't said: something of what the players were to do.
            let run = it.ops.iter().position(|o| matches!(o, Op::Run { .. }));
            it.ops.truncate(run.map_or(0, |i| i + 1));
            it.thrown = true;
            // (Without an answer, it's the lack of one.)
            if it.ops.iter().any(|o| matches!(o, Op::Answer { .. })) {
                it.ops.push(Op::Refused(Refused {
                    seat: None,
                    what: Forbidden::Anything,
                }));
                it.refused = 1;
            }
        }
        if it.thrown && it.refused == 0 {
            return Err(NOT_OF_THE_RULES.into());
        }
        if !it.ops.iter().any(|o| matches!(o, Op::Run { .. })) {
            return Err("a test that doesn't play a game".into());
        }
        let mut seats = Vec::new();
        let mut commanders = Vec::new();
        for (i, n) in it.seats.iter().enumerate() {
            let deck = it.created.iter().find(|(p, _)| p == n);
            let (library, side) = match deck.and_then(|(_, d)| d.as_ref()) {
                Some(d) => self.deck(d)?,
                None => (vec![], vec![]),
            };
            seats.push(SeatSetup {
                name: n.to_string(),
                life: table.life,
                library,
            });
            commanders.extend(side.into_iter().map(|card| {
                let companion = mtg_data::cards().by_name(&card).is_some_and(|c| {
                    let text = c.oracle_text.as_deref().unwrap_or_default();
                    text.starts_with("Companion ")
                });
                Op::Place(Placement {
                    seat: i as Seat,
                    zone: match companion {
                        true => Where::Sideboard,
                        false => Where::Command,
                    },
                    card,
                    tapped: false,
                    label: None,
                })
            }));
        }
        if !table.table.commander {
            let command = |o: &Op| matches!(o, Op::Place(p) if p.zone == Where::Command);
            if !commanders.is_empty() || it.ops.iter().any(command) {
                return Err("a card in the command zone of a game without commanders".into());
            }
        }
        it.ops.splice(0..0, commanders);
        let happens = |o: &Op| {
            let nothing = matches!(o, Op::Place(_) | Op::Define(_) | Op::Run { .. });
            !nothing && !matches!(o, Op::ClearLibrary { .. } | Op::Life { .. })
        };
        if let Some(name) = custom::twins(&it.ops) {
            return Err(format!("two cards made up as {name:?}"));
        }
        // (In strict mode that nobody is asked anything is something.)
        if !it.strict && !it.ops.iter().any(happens) {
            return Err("a test that does and checks nothing".into());
        }
        Ok(Scenario {
            name: t.id.clone(),
            seats,
            table: table.table,
            library: Filler {
                card: "Mountain".into(),
                count: 71,
            },
            shuffle: it.shuffle,
            strict: it.strict,
            ops: it.ops,
        })
    }
}

impl Source {
    /// A deck list's cards, and those of its sideboard, which are the commanders. (Lines:
    /// "1 [C14:54] Commander's Sphere", "SB: 1 [...] ...".)
    fn deck(&self, name: &str) -> R<(Vec<Filler>, Vec<String>)> {
        let f = self.decks.join(name);
        let list = std::fs::read_to_string(&f).map_err(|e| format!("the deck {name}: {e}"))?;
        let (mut cards, mut side) = (Vec::new(), Vec::new());
        for l in list.lines().map(str::trim) {
            let (l, sb) = match l.strip_prefix("SB:") {
                Some(l) => (l.trim(), true),
                None => (l, false),
            };
            let Some((n, card)) = l.split_once(" [").and_then(|(n, r)| {
                let (_, card) = r.split_once("] ")?;
                Some((n.parse::<u32>().ok()?, card.trim()))
            }) else {
                continue;
            };
            if sb {
                side.extend(std::iter::repeat_n(card.to_string(), n as usize));
            } else {
                cards.push(Filler {
                    card: card.into(),
                    count: n,
                });
            }
        }
        Ok((cards, side))
    }
}

fn list(dir: &Path, out: &mut Vec<std::path::PathBuf>) -> std::io::Result<()> {
    for e in std::fs::read_dir(dir)? {
        let p = e?.path();
        if p.is_dir() {
            list(&p, out)?;
        } else if p.extension().is_some_and(|x| x == "java") {
            out.push(p);
        }
    }
    Ok(())
}

#[derive(Clone, Debug)]
enum Value {
    Unit,
    Null,
    Int(i64),
    Bool(bool),
    Str(String),
    List(Vec<Value>),
    Player(Seat),
    /// A value of the game as it is then (`playerA.hasLost()`), and what it is.
    Sym(Ask, Ty),
    /// The game (`""`), or a part of it that has its own methods.
    Game(&'static str),
    /// `C::method`
    Method(String, String),
    /// `value::method`
    Bound(Box<Value>, String),
    /// `Zone.HAND`
    Const(String, String),
    /// `new C(args)`, `C.getInstance()`.
    Obj(String, Vec<Value>),
    Lambda(Vec<String>, Rc<LambdaBody>, Vec<HashMap<String, Value>>),
    /// The exception a game the rules don't allow ends with, and its message.
    Thrown,
    Message,
    /// The mana a player could have, or something of it (see `mana.rs`).
    Mana(Seat, mana::Part),
}

use Value as V;

enum Flow {
    Next,
    Break,
    Continue,
    Return(Value),
}

/// A scope's mark that what is above it was taken by a lambda from where it was written.
const LAMBDA: &str = " lambda";

struct Interp<'a> {
    /// The abilities of cards made up (`custom.rs`), as the test calls them and as they are.
    called: Vec<(String, String)>,
    src: &'a Source,
    chain: Vec<Rc<Class>>,
    fields: HashMap<String, Value>,
    /// Calls, each with its blocks' variables.
    frames: Vec<Vec<HashMap<String, Value>>>,
    ops: Vec<Op>,
    /// The players' names, in turn order.
    seats: Vec<String>,
    /// The players as they were created, each with their deck's file if it isn't the default.
    created: Vec<(String, Option<String>)>,
    strict: bool,
    shuffle: bool,
    /// The life each player starts with.
    life: i32,
    stop: (u32, Step),
    /// The same step, as XMage calls it.
    stop_at: String,
    fuel: u32,
    /// The test expects `execute()` to end with an exception.
    thrown: bool,
    /// How many [`Op::Refused`] that exception's message gave.
    refused: u32,
    /// What is done after a rollback, as long as the test is adding to it.
    back: Option<Vec<Later>>,
    /// The last thing a player was to do is to roll the planar die.
    planar: bool,
    /// Every player's range of influence takes in all.
    unlimited: bool,
    /// The scenario's code being written (see `values.rs`), innermost last; without any, steps
    /// go to `ops`.
    code: Vec<Vec<Code>>,
    /// Inside a value of the game, where there are no steps.
    pure: u32,
    /// Where each `if` and loop that depends on the game began: the frames and scopes then.
    base: Vec<(usize, usize)>,
    /// Whether each loop the test is in is one of the scenario's.
    loops: Vec<bool>,
    /// How many variables the scenario's code has.
    named: u32,
    /// The names of the permanents in variables (`getPermanent("Shock")`), by the variable.
    by_name: HashMap<String, String>,
}

/// The game a test sets up, but for its players' decks.
struct Setup {
    table: Table,
    life: i32,
}

type R<T> = Result<T, String>;

impl Interp<'_> {
    // ------------------------------------------------------------------
    // Java
    // ------------------------------------------------------------------

    /// `new FreeForAll(MultiplayerAttackOption.LEFT, RangeOfInfluence.ONE, mulligan, 20, 7)`,
    /// with the players created. The turns go from the first player to the last one created,
    /// and on to the second.
    fn table(&mut self, game: &Value) -> R<Setup> {
        let V::Obj(class, args) = game else {
            return Err("a game set up in another way".into());
        };
        let commander = match class.as_str() {
            "TwoPlayerDuel" | "FreeForAll" => false,
            "CommanderDuel" | "CommanderFreeForAll" => true,
            c => return Err(format!("a game of {c}")),
        };
        let [V::Const(_, attack), V::Const(_, range), _, .., V::Int(life), V::Int(_)] =
            args.as_slice()
        else {
            return Err(format!("a {class} with other arguments"));
        };
        self.seats = self.created.iter().map(|x| x.0.clone()).collect();
        if self.seats.len() < 2 {
            return Err("a game set up in another way".into());
        }
        self.seats[1..].reverse();
        Ok(Setup {
            table: Table {
                commander,
                attack: match attack.as_str() {
                    "LEFT" => Attack::Left,
                    "MULTIPLE" => Attack::Any,
                    a => return Err(format!("the attack option {a}")),
                },
                range: match range.as_str() {
                    "ALL" => None,
                    "ONE" => Some(1),
                    "TWO" => Some(2),
                    r => return Err(format!("the range of influence {r}")),
                },
            },
            life: *life as i32,
        })
    }

    fn body(&mut self, m: &Method, args: Vec<Value>) -> R<Value> {
        if self.frames.len() > 60 {
            return Err("recursion".into());
        }
        let stmts = java::parse_body(&m.body)?;
        let mut vars = HashMap::new();
        let n = m.params.len();
        for (i, (ty, name)) in m.params.iter().enumerate() {
            let v = if ty.ends_with("...") {
                match (args.len() == n, args.get(i)) {
                    (true, Some(V::List(v))) => V::List(v.clone()),
                    _ => V::List(args[i.min(args.len())..].to_vec()),
                }
            } else {
                args.get(i)
                    .cloned()
                    .ok_or("a call with too few arguments")?
            };
            vars.insert(name.clone(), v);
        }
        let from = self.mark();
        self.frames.push(vec![vars]);
        let loops = std::mem::take(&mut self.loops);
        let r = self.block(&stmts).and_then(|f| self.returned(from, f));
        self.loops = loops;
        self.frames.pop();
        r
    }

    /// Runs the constructor of a class of the chain, and before it that of the class it
    /// extends, with what it passes it.
    fn construct(&mut self, at: usize, args: Vec<Value>) -> R<()> {
        let Some(c) = self.chain.get(at).cloned() else {
            return Ok(());
        };
        let own = c.constructors.iter().filter(|k| k.name != "{}");
        let fits = |k: &&Method| k.params.len() == args.len();
        let own = own.clone().find(fits).or(own.clone().next());
        let Some(k) = own else {
            self.construct(at + 1, vec![])?;
            return self.initialize(&c);
        };
        if k.params.len() != args.len() {
            return Err("a constructor with other arguments".into());
        }
        let stmts = java::parse_body(&k.body)?;
        let names = k.params.iter().map(|(_, n)| n.clone());
        self.frames.push(vec![names.zip(args).collect()]);
        let (up, rest) = match stmts.first() {
            Some(Stmt::Expr(Expr::Call(None, n, a))) if n == "super" => (a.as_slice(), 1),
            _ => (&[][..], 0),
        };
        let r = self
            .exprs(up)
            .and_then(|up| self.construct(at + 1, up))
            .and_then(|()| self.initialize(&c))
            .and_then(|()| self.block(&stmts[rest..]));
        self.frames.pop();
        r.map(|_| ())
    }

    fn initialize(&mut self, c: &Class) -> R<()> {
        for k in c.constructors.iter().filter(|k| k.name == "{}") {
            self.body(k, vec![])?;
        }
        Ok(())
    }

    /// `try { ...; execute(); fail("..."); } catch (Throwable e) { .. }`: a game the test
    /// expects XMage to refuse something in, which the exception's message names. (What
    /// follows `execute()` in the block isn't reached.)
    fn refusal(&mut self, body: &[Stmt], catches: &[(String, String, Vec<Stmt>)]) -> R<Flow> {
        let runs = |ops: &[Op]| ops.iter().filter(|o| matches!(o, Op::Run { .. })).count();
        let before = runs(&self.ops);
        self.scopes().push(HashMap::new());
        for s in body {
            self.stmt(s)?;
            if runs(&self.ops) > before {
                break;
            }
        }
        self.scopes().pop();
        let [(_, name, handler)] = catches else {
            return Err("a try statement with several handlers".into());
        };
        if runs(&self.ops) == before {
            return Err("a try statement without a game".into());
        }
        self.thrown = true;
        self.scopes()
            .push(HashMap::from([(name.clone(), V::Thrown)]));
        let r = self.block(handler);
        self.scopes().pop();
        // (`if (!e.getMessage().contains("...")) fail(...)`.)
        r.map_err(|e| match self.refused {
            0 => NOT_OF_THE_RULES.to_string(),
            _ => e,
        })
    }

    /// Takes it that the exception's message has this in it; false if it's nothing the rules
    /// have the game refuse.
    fn said(&mut self, text: &str) -> bool {
        let Some(r) = refused(text, &self.seats) else {
            return false;
        };
        // (XMage has creatures that must block do it before the blocks a test asks for, and
        // then refuses those: no rule does.)
        if let Forbidden::Block(a) = &r.what {
            let of = |op: &&Op| matches!(op, Op::Do { act: Act::Block { attacker, .. }, .. } if attacker == a);
            let again = text.contains(" already blocking ");
            let blocks = |op: &&Op| {
                matches!(
                    op,
                    Op::Do {
                        act: Act::Block { .. },
                        ..
                    }
                )
            };
            if self.ops.iter().find(of).is_none()
                || again && self.ops.iter().filter(blocks).count() < 2
            {
                return false;
            }
        }
        self.ops.push(Op::Refused(r));
        self.refused += 1;
        true
    }

    /// Runs a loop's body with the variable as each of these; what the method returns if it
    /// does in there.
    fn with_each(&mut self, var: &str, l: Vec<Value>, body: &Stmt) -> R<Option<Value>> {
        for x in l {
            self.scopes().push(HashMap::from([(var.to_string(), x)]));
            self.loops.push(false);
            let r = self.stmt(body);
            self.loops.pop();
            self.scopes().pop();
            match r? {
                Flow::Break => break,
                Flow::Return(v) => return Ok(Some(v)),
                _ => {}
            }
        }
        Ok(None)
    }

    fn block(&mut self, s: &[Stmt]) -> R<Flow> {
        self.scopes().push(HashMap::new());
        let mut out = Flow::Next;
        for x in s {
            match self.stmt(x) {
                Ok(Flow::Next) => {}
                Ok(f) => {
                    out = f;
                    break;
                }
                Err(e) => {
                    self.scopes().pop();
                    return Err(e);
                }
            }
        }
        self.scopes().pop();
        Ok(out)
    }

    fn scopes(&mut self) -> &mut Vec<HashMap<String, Value>> {
        self.frames.last_mut().expect("a frame")
    }

    fn burn(&mut self) -> R<()> {
        self.fuel = self
            .fuel
            .checked_sub(1)
            .ok_or("a test too long to interpret")?;
        Ok(())
    }

    fn stmt(&mut self, s: &Stmt) -> R<Flow> {
        self.burn()?;
        match s {
            Stmt::Empty => {}
            Stmt::Block(b) => return self.block(b),
            Stmt::Local(_, vars) => {
                for (n, e) in vars {
                    let v = match e {
                        Some(e) => {
                            let v = self.expr(e)?;
                            self.bind(v)?
                        }
                        None => V::Null,
                    };
                    if let Some(sc) = self.scopes().last_mut() {
                        sc.insert(n.clone(), v);
                    }
                }
            }
            Stmt::Expr(e) => {
                self.expr(e)?;
            }
            Stmt::If(c, a, b) => {
                let so = match self.expr(c)? {
                    V::Sym(e, _) => return self.when(e, a, b.as_deref()),
                    V::Bool(b) => b,
                    _ => return Err("a condition that isn't known".into()),
                };
                if so {
                    return self.stmt(a);
                } else if let Some(b) = b {
                    return self.stmt(b);
                }
            }
            Stmt::For(init, cond, step, body) => {
                self.scopes().push(HashMap::new());
                self.loops.push(false);
                let r = self.for_loop(init, cond.as_ref(), step, body);
                self.loops.pop();
                self.scopes().pop();
                return r;
            }
            Stmt::ForEach(var, e, body) => {
                let v = match self.expr(e)? {
                    V::List(v) => v,
                    of => return self.for_each(var, of, body),
                };
                if let Some(v) = self.with_each(var, v, body)? {
                    return Ok(Flow::Return(v));
                }
            }
            Stmt::While(c, body) => loop {
                match self.expr(c)? {
                    V::Sym(..) => return self.as_long_as(c, &[], body),
                    V::Bool(true) => {}
                    V::Bool(false) => break,
                    _ => return Err("a condition that isn't known".into()),
                }
                self.burn()?;
                self.loops.push(false);
                let r = self.stmt(body);
                self.loops.pop();
                match r? {
                    Flow::Break => break,
                    Flow::Return(v) => return Ok(Flow::Return(v)),
                    _ => {}
                }
            },
            Stmt::Return(e) => {
                let v = match e {
                    Some(e) => self.expr(e)?,
                    None => V::Unit,
                };
                return Ok(Flow::Return(v));
            }
            Stmt::Break => return Ok(Flow::Break),
            Stmt::Continue => return Ok(Flow::Continue),
            Stmt::Throw(_) if self.is_conditional() => {
                self.emit(Code::Fail("an error the test throws".into()))?
            }
            Stmt::Throw(_) => return Err("a throw statement".into()),
            Stmt::Try(body, catches, _) => return self.refusal(body, catches),
            Stmt::Assert(e) => match self.expr(e)? {
                V::Bool(true) => {}
                V::Bool(false) => return Err("a test that fails itself".into()),
                V::Sym(e, _) => self.emit(Code::Expect(e, String::new()))?,
                _ => return Err("a condition that isn't known".into()),
            },
            Stmt::Switch(of, cases) => return self.switch(of, cases),
        }
        Ok(Flow::Next)
    }

    fn switch(&mut self, of: &Expr, cases: &[(Option<Expr>, Vec<Stmt>)]) -> R<Flow> {
        let v = self.expr(of)?;
        if matches!(v, V::Sym(..)) {
            return self.switch_later(of, cases);
        }
        let mut at = cases.iter().position(|(c, _)| c.is_none());
        for (i, (c, _)) in cases.iter().enumerate() {
            let is = match (c, &v) {
                (None, _) => false,
                // (An enum's constant goes by its own name.)
                (Some(Expr::Name(n)), V::Const(_, k)) => n == k,
                (Some(c), _) => {
                    let c = self.expr(c)?;
                    matches!(binary("==", v.clone(), c, &self.seats)?, V::Bool(true))
                }
            };
            if is {
                at = Some(i);
                break;
            }
        }
        for (_, body) in &cases[at.unwrap_or(cases.len())..] {
            self.loops.push(false);
            let r = self.block(body);
            self.loops.pop();
            match r? {
                Flow::Next => {}
                Flow::Break => break,
                f => return Ok(f),
            }
        }
        Ok(Flow::Next)
    }

    /// A `switch` on what only the game knows: one `if` after the other, if no case goes on
    /// to the next.
    fn switch_later(&mut self, of: &Expr, cases: &[(Option<Expr>, Vec<Stmt>)]) -> R<Flow> {
        let mut ifs: Option<Box<Stmt>> = None;
        for (i, (c, body)) in cases.iter().enumerate().rev() {
            let last = i + 1 == cases.len();
            let body = match body.split_last() {
                Some((Stmt::Break, body)) => body,
                _ if last => &body[..],
                _ => return Err("a switch whose cases go on to the next".into()),
            };
            let body = Box::new(Stmt::Block(body.to_vec()));
            ifs = Some(match c {
                None if last => body,
                None => return Err("a switch whose default isn't last".into()),
                Some(c) => {
                    let of = Some(Box::new(of.clone()));
                    let is = Expr::Call(of, "equals".into(), vec![c.clone()]);
                    Box::new(Stmt::If(is, body, ifs))
                }
            });
        }
        match ifs {
            Some(s) => self.stmt(&s),
            None => Ok(Flow::Next),
        }
    }

    fn for_loop(
        &mut self,
        init: &[Stmt],
        cond: Option<&Expr>,
        step: &[Expr],
        body: &Stmt,
    ) -> R<Flow> {
        for s in init {
            self.stmt(s)?;
        }
        loop {
            self.burn()?;
            if let Some(c) = cond {
                match self.expr(c)? {
                    V::Sym(..) => return self.as_long_as(c, step, body),
                    V::Bool(true) => {}
                    V::Bool(false) => break,
                    _ => return Err("a condition that isn't known".into()),
                }
            }
            match self.stmt(body)? {
                Flow::Break => break,
                Flow::Return(v) => return Ok(Flow::Return(v)),
                _ => {}
            }
            for e in step {
                self.expr(e)?;
            }
        }
        Ok(Flow::Next)
    }

    fn name(&mut self, n: &str) -> R<Value> {
        for s in self.frames.last().expect("a frame").iter().rev() {
            if let Some(v) = s.get(n) {
                return Ok(v.clone());
            }
        }
        match n {
            "playerA" | "playerB" | "playerC" | "playerD" => {
                let is = |x: &String| x[1..] == n[1..];
                return match self.seats.iter().position(is) {
                    Some(i) => Ok(V::Player(i as Seat)),
                    None => Ok(V::Null),
                };
            }
            "this" => return Ok(V::Const("this".into(), String::new())),
            "currentGame" => return Ok(V::Game("")),
            "NO_TARGET" | "TARGET_SKIP" | "CHOICE_SKIP" | "MODE_SKIP" => {
                return self.constant("TestPlayer", n)
            }
            // (For a test that shows something at the step it stops at.)
            "stopAtStep" => return Ok(V::Const("PhaseStep".into(), self.stop_at.clone())),
            "ACTIVATE_ABILITY" => return Ok(V::Str("activate:".into())),
            _ => {}
        }
        if let Some(v) = self.fields.get(n) {
            return Ok(v.clone());
        }
        for c in self.chain.clone() {
            if let Some(f) = c.fields.iter().find(|f| f.name == n) {
                let v = self.field_value(f)?;
                self.fields.insert(n.to_string(), v.clone());
                return Ok(v);
            }
        }
        // Statically imported constants.
        if step(n).is_some() {
            return Ok(V::Const("PhaseStep".into(), n.into()));
        }
        if zone(n).is_some() {
            return Ok(V::Const("Zone".into(), n.into()));
        }
        let cards = self.src.by_name.get("ManaOptionsTestUtils").cloned();
        if let Some(f) = cards.iter().flat_map(|c| &c.fields).find(|f| f.name == n) {
            return self.field_value(f);
        }
        Err(format!("the name {n}"))
    }

    fn field_value(&mut self, f: &java::Field) -> R<Value> {
        let Some(t) = &f.init else {
            return Ok(V::Null);
        };
        let e = java::parse_expr(t)?;
        self.frames.push(vec![HashMap::new()]);
        let v = self.expr(&e);
        self.frames.pop();
        v
    }

    fn assign(&mut self, target: &Expr, v: Value) -> R<()> {
        match target {
            // `playerA = createPlayer(...)`
            Expr::Name(n)
                if matches!(n.as_str(), "playerA" | "playerB" | "playerC" | "playerD") =>
            {
                Ok(())
            }
            Expr::Name(n) => {
                if let Some(i) = self.scopes().iter().rposition(|s| s.contains_key(n)) {
                    let old = self.scopes()[i][n].clone();
                    let taken = self.scopes().iter().rposition(|s| s.contains_key(LAMBDA));
                    let outer = self.is_outer(i) || taken.is_some_and(|t| i < t);
                    let v = self.reassign(n, &old, v, outer)?;
                    self.scopes()[i].insert(n.clone(), v);
                    return Ok(());
                }
                let own = |c: &Rc<Class>| c.fields.iter().any(|f| f.name == *n);
                if n.starts_with("deckName") || self.chain.iter().any(own) {
                    return self.set_field(n, v);
                }
                Err(format!("setting {n}"))
            }
            Expr::Field(t, n) if matches!(&**t, Expr::Name(x) if x == "this") => {
                self.set_field(n, v)
            }
            Expr::Index(l, i) => {
                let V::Int(i) = self.expr(i)? else {
                    return Err("an index that isn't a number".into());
                };
                let V::List(mut v2) = self.expr(l)? else {
                    return Err("an index into something that isn't a list".into());
                };
                *v2.get_mut(i as usize).ok_or("an index out of bounds")? = v;
                self.assign(l, V::List(v2))
            }
            _ => Err("an assignment to an expression".into()),
        }
    }

    fn set_field(&mut self, n: &str, v: Value) -> R<()> {
        let old = self.fields.get(n).cloned().unwrap_or(V::Null);
        // (The code of a step sees what an earlier one left only if the scenario keeps it.)
        let outer = !self.base.is_empty() || !self.code.is_empty();
        let v = self.reassign(n, &old, v, outer)?;
        self.fields.insert(n.to_string(), v);
        Ok(())
    }

    fn expr(&mut self, e: &Expr) -> R<Value> {
        self.burn()?;
        Ok(match e {
            Expr::Int(n) => V::Int(*n),
            Expr::Float(f) => return Err(format!("the number {f}")),
            Expr::Str(s) => V::Str(spelled(s)),
            Expr::Char(c) => V::Str(c.to_string()),
            Expr::Bool(b) => V::Bool(*b),
            Expr::Null => V::Null,
            Expr::Name(n) => self.name(n)?,
            Expr::Field(t, n) => return self.field(t, n),
            Expr::Call(t, n, args) => return self.call(t.as_deref(), n, args),
            Expr::New(_, _, true) => return Err("an anonymous class".into()),
            Expr::New(c, args, false) => {
                let args = self.exprs(args)?;
                match c.as_str() {
                    "ArrayList" | "LinkedList" | "HashSet" => match args.into_iter().next() {
                        Some(V::Sym(e, Ty::List(t) | Ty::Set(t))) if c == "HashSet" => {
                            V::Sym(e.of(Attr::Distinct), Ty::Set(t))
                        }
                        Some(V::Sym(e, Ty::List(t) | Ty::Set(t))) => V::Sym(e, Ty::List(t)),
                        Some(V::List(v)) if c == "HashSet" => {
                            let item = v.first().map_or(Ty::Any, |x| self.ty(x));
                            let e = self.to_expr(&V::List(v))?;
                            V::Sym(e.of(Attr::Distinct), Ty::Set(Box::new(item)))
                        }
                        Some(V::List(v)) => V::List(v),
                        _ => V::List(vec![]),
                    },
                    "AbilitiesImpl" => match args.as_slice() {
                        [V::List(v)] => V::List(v.clone()),
                        _ => V::List(args),
                    },
                    "StringBuilder" if args.is_empty() => {
                        V::Obj(c.clone(), vec![V::Str(String::new())])
                    }
                    _ => V::Obj(c.clone(), args),
                }
            }
            Expr::Array(v) => V::List(self.exprs(v)?),
            Expr::NewArray(n) => match self.expr(n)? {
                V::Int(n) if (0..1000).contains(&n) => V::List(vec![V::Null; n as usize]),
                _ => return Err("an array of unknown length".into()),
            },
            Expr::Index(l, i) => match (self.expr(l)?, self.expr(i)?) {
                (V::List(v), V::Int(i)) => {
                    v.get(i as usize).cloned().ok_or("an index out of bounds")?
                }
                _ => return Err("an index into something that isn't a list".into()),
            },
            Expr::Unary(op, x) => match (*op, self.expr(x)?) {
                ("-", V::Int(n)) => V::Int(-n),
                ("+", V::Int(n)) => V::Int(n),
                ("!", V::Bool(b)) => V::Bool(!b),
                ("!", V::Sym(e, Ty::Bool)) => V::Sym(e.negated(), Ty::Bool),
                ("-", V::Sym(e, Ty::Int)) => {
                    V::Sym(Ask::Math('-', Box::new(Ask::Int(0)), Box::new(e)), Ty::Int)
                }
                ("++" | "--", V::Sym(e, Ty::Int)) => {
                    let by = Box::new(Ask::Int(if *op == "++" { 1 } else { -1 }));
                    let v = V::Sym(Ask::Math('+', Box::new(e), by), Ty::Int);
                    self.assign(x, v)?;
                    self.expr(x)?
                }
                ("++", V::Int(n)) => {
                    self.assign(x, V::Int(n + 1))?;
                    V::Int(n + 1)
                }
                ("--", V::Int(n)) => {
                    self.assign(x, V::Int(n - 1))?;
                    V::Int(n - 1)
                }
                _ => return Err(format!("the operator {op}")),
            },
            Expr::Postfix(op, x) => match self.expr(x)? {
                // (What it was before: of use to nobody where the game says what it is.)
                V::Sym(e, Ty::Int) => {
                    let by = Box::new(Ask::Int(if *op == "++" { 1 } else { -1 }));
                    let v = V::Sym(Ask::Math('+', Box::new(e), by), Ty::Int);
                    self.assign(x, v)?;
                    V::Unit
                }
                V::Int(n) => {
                    self.assign(x, V::Int(if *op == "++" { n + 1 } else { n - 1 }))?;
                    V::Int(n)
                }
                _ => return Err(format!("the operator {op}")),
            },
            Expr::Binary(op, a, b) => {
                let a = self.expr(a)?;
                match (*op, &a) {
                    ("&&", V::Bool(false)) => return Ok(V::Bool(false)),
                    ("||", V::Bool(true)) => return Ok(V::Bool(true)),
                    _ => {}
                }
                let b = match (*op, &a) {
                    ("&&" | "||", V::Sym(..)) => self.later(b)?,
                    _ => self.expr(b)?,
                };
                if matches!(a, V::Sym(..)) || matches!(b, V::Sym(..)) {
                    return self.operator(op, &a, &b);
                }
                binary(op, a, b, &self.seats)?
            }
            Expr::Assign(op, t, x) => {
                let mut v = self.expr(x)?;
                if *op != "=" {
                    let old = self.expr(t)?;
                    let op = op.trim_end_matches('=');
                    v = match matches!(old, V::Sym(..)) || matches!(v, V::Sym(..)) {
                        true => self.operator(op, &old, &v)?,
                        false => binary(op, old, v, &self.seats)?,
                    };
                }
                self.assign(t, v.clone())?;
                v
            }
            Expr::Cond(c, a, b) => match self.expr(c)? {
                V::Bool(true) => self.expr(a)?,
                V::Bool(false) => self.expr(b)?,
                V::Sym(e, _) => self.choose(e, a, b)?,
                _ => return Err("a condition that isn't known".into()),
            },
            Expr::Cast(_, x) => self.expr(x)?,
            Expr::InstanceOf(x, class) => {
                let v = self.expr(x)?;
                self.instance_of(&v, class)?
            }
            Expr::Lambda(p, b) => V::Lambda(p.clone(), b.clone(), self.scopes().clone()),
            Expr::MethodRef(t, n) => match &**t {
                Expr::Name(c) if c.starts_with(char::is_uppercase) => {
                    V::Method(c.clone(), n.clone())
                }
                Expr::Name(_) | Expr::Str(_) => V::Bound(Box::new(self.expr(t)?), n.clone()),
                Expr::Field(c, f) if f == "class" => match &**c {
                    Expr::Name(c) => V::Method(c.clone(), n.clone()),
                    _ => return Err("a method reference".into()),
                },
                _ => return Err("a method reference".into()),
            },
        })
    }

    fn exprs(&mut self, v: &[Expr]) -> R<Vec<Value>> {
        v.iter().map(|e| self.expr(e)).collect()
    }

    fn field(&mut self, t: &Expr, n: &str) -> R<Value> {
        if let Expr::Name(x) = t {
            if x == "this" {
                return self.name(n);
            }
            if x.starts_with(char::is_uppercase) {
                return self.constant(x, n);
            }
        }
        if let Expr::Field(_, x) = t {
            // `Filter.ComparisonScope.Any`
            if x.starts_with(char::is_uppercase) {
                return self.constant(x, n);
            }
        }
        match (self.expr(t)?, n) {
            (V::List(v), "length") => Ok(V::Int(v.len() as i64)),
            // (The test itself, handed to a method or a lambda.)
            (V::Const(c, k), _) if c == "this" && k.is_empty() => self.name(n),
            (v, _) => Err(format!("the field {n} of {}", kind(&v))),
        }
    }

    fn constant(&mut self, class: &str, n: &str) -> R<Value> {
        if class == "TestPlayer" {
            let s = match n {
                "TARGET_SKIP" => "[target_skip]",
                "CHOICE_SKIP" => "[choice_skip]",
                "MODE_SKIP" => "[mode_skip]",
                "CHOICE_NORMAL_COST" => "Cast with no alternative cost: ",
                "NO_TARGET" => "NO_TARGET",
                "FLIPCOIN_RESULT_TRUE" => "[flipcoin_true]",
                "FLIPCOIN_RESULT_FALSE" => "[flipcoin_false]",
                "DIE_ROLL" => "[die_roll]: ",
                _ => return Err(format!("TestPlayer.{n}")),
            };
            return Ok(V::Str(s.into()));
        }
        if class == "Integer" && n == "MAX_VALUE" {
            return Ok(V::Int(i32::MAX as i64));
        }
        // Another test class's constant.
        if n != "class" {
            let nested = self.chain[0].nested.iter().find(|c| c.name == class);
            if nested.is_some() {
                return Err("a nested class".into());
            }
            if let Some(c) = self.src.by_name.get(class).cloned() {
                if let Some(f) = c.fields.iter().find(|f| f.name == n) {
                    let saved = std::mem::replace(&mut self.chain, vec![c.clone()]);
                    let v = self.field_value(f);
                    self.chain = saved;
                    return v;
                }
            }
        }
        Ok(V::Const(class.into(), n.into()))
    }

    fn call(&mut self, t: Option<&Expr>, n: &str, args: &[Expr]) -> R<Value> {
        let class = match t {
            None => None,
            Some(Expr::Name(x)) if x == "this" => None,
            Some(Expr::Name(x)) if x == "super" => {
                let args = self.exprs(args)?;
                if let Some(m) = self.method(n, &args, 1) {
                    return self.body(&m, args);
                }
                return self.api(n, args);
            }
            Some(Expr::Name(x)) if x.starts_with(char::is_uppercase) => Some(x.clone()),
            Some(Expr::Name(x)) if x == "logger" => return Ok(V::Unit),
            Some(t) => {
                if let Expr::Name(x) = t {
                    if x == "currentGame" {
                        let ran = self.ops.iter().any(|o| matches!(o, Op::Run { .. }));
                        match (n, self.exprs(args)?.as_slice()) {
                            ("getStartingLife", []) => return Ok(V::Int(self.life.into())),
                            ("setDaytime", [V::Bool(is)]) if !ran => {
                                self.ops.push(Op::Day { is: *is });
                                return Ok(V::Unit);
                            }
                            ("rollbackTurns", [V::Int(turns)]) if ran => {
                                self.ops.push(Op::Rollback {
                                    turns: *turns as u32,
                                });
                                return Ok(V::Unit);
                            }
                            _ => {}
                        }
                    }
                }
                // `playerA.getLibrary().clear()`
                if let (Expr::Call(Some(of), m, none), "clear", []) = (t, n, args) {
                    let ran = self.ops.iter().any(|o| matches!(o, Op::Run { .. }));
                    if m == "getLibrary" && none.is_empty() && !ran {
                        if let V::Player(p) = self.expr(of)? {
                            self.ops.push(Op::ClearLibrary { seat: p });
                            return Ok(V::Unit);
                        }
                    }
                }
                // (What a test prints is for who reads along.)
                let prints = |e: &Expr| matches!(e, Expr::MethodRef(_, m) if m == "println");
                let out = matches!(t, Expr::Field(s, _) if matches!(&**s, Expr::Name(x) if x == "System"));
                if n == "forEach" && args.iter().all(prints) || out && n.starts_with("print") {
                    return Ok(V::Unit);
                }
                let v = self.expr(t)?;
                // `text.append(a).append(b)` changes `text`.
                if let (V::Obj(c, text), "append", [x]) = (&v, n, args) {
                    if let (true, [V::Str(text)]) = (c == "StringBuilder", text.as_slice()) {
                        let x = self.expr(x)?;
                        let more = V::Str(format!("{text}{}", show(&x, &self.seats)?));
                        let longer = V::Obj(c.clone(), vec![more]);
                        let mut of = t;
                        while let Expr::Call(Some(inner), m, _) = of {
                            if m != "append" {
                                return Err("a StringBuilder without a name".into());
                            }
                            of = inner;
                        }
                        self.assign(of, longer.clone())?;
                        return Ok(longer);
                    }
                }
                if matches!(&v, V::Const(c, k) if c == "this" && k.is_empty()) {
                    return self.call(None, n, args);
                }
                // (A lambda written where it's called is a loop's body.)
                if let (V::List(l), "forEach", [Expr::Lambda(p, body)]) = (&v, n, args) {
                    if let ([x], LambdaBody::Block(b)) = (p.as_slice(), &**body) {
                        let body = Stmt::Block(b.clone());
                        return match self.with_each(x, l.clone(), &body)? {
                            None => Ok(V::Unit),
                            Some(_) => Err("a loop's body that returns".into()),
                        };
                    }
                }
                let args = self.exprs(args)?;
                if let (V::Sym(e, Ty::List(_)), "add", [x], Expr::Name(_)) =
                    (&v, n, args.as_slice(), t)
                {
                    let longer = values::longer(e.clone(), self.to_expr(x)?);
                    let ty = Ty::List(Box::new(self.ty(x)));
                    self.assign(t, V::Sym(longer, ty))?;
                    return Ok(V::Unit);
                }
                if let (Some(m), Expr::Name(_)) = (custom::with_more(&v, n, &args), t) {
                    self.assign(t, m.clone())?;
                    return Ok(m);
                }
                if let (Some(m), Expr::Name(_)) = (changes_list(n, &v, &args), t) {
                    self.assign(t, m)?;
                    return Ok(V::Unit);
                }
                return self.value_call(v, n, args);
            }
        };
        // (What an assertion says first is a message: nobody needs to understand it.)
        let args = match args {
            [m, rest @ ..]
                if n.starts_with("assert")
                    && (class.is_some() || t.is_none())
                    && rest.len()
                        >= if n.contains("quals") || n.contains("Same") {
                            2
                        } else {
                            1
                        }
                    && self.method(n, &[], 0).is_none()
                    && !matches!(m, Expr::Str(_) | Expr::Name(_)) =>
            {
                let m = self.message(m)?;
                let mut all = vec![m];
                all.extend(self.exprs(rest)?);
                all
            }
            _ => self.exprs(args)?,
        };
        match class {
            // (The classes with AI help have another player; the game is the same.)
            None if n == "createPlayer" => self.api(n, args),
            None => match self.method(n, &args, 0) {
                Some(m) => self.body(&m, args),
                None => self.api(n, args),
            },
            Some(c) => self.static_call(&c, n, args),
        }
    }

    /// The test class's own method that a call with these arguments means.
    fn method(&self, n: &str, args: &[Value], from: usize) -> Option<Method> {
        for varargs in [false, true] {
            for c in self.chain.iter().skip(from) {
                for m in c.methods.iter().filter(|m| m.name == n && !m.is_abstract) {
                    let var = m.params.last().is_some_and(|p| p.0.ends_with("..."));
                    let fits = if varargs {
                        var && args.len() + 1 >= m.params.len()
                            && m.params.iter().zip(args).all(|(p, a)| {
                                is_a(a, p.0.trim_end_matches("...")) || matches!(a, V::List(_))
                            })
                    } else {
                        !var && m.params.len() == args.len()
                            && m.params.iter().zip(args).all(|(p, a)| is_a(a, &p.0))
                    };
                    if fits {
                        return Some(m.clone());
                    }
                }
            }
        }
        None
    }

    /// The first argument of an assertion: what it is if it can be said, else a message.
    fn message(&mut self, m: &Expr) -> R<Value> {
        let text = |e: &Expr| {
            matches!(e, Expr::Binary("+", ..))
                || matches!(e, Expr::Call(Some(t), f, _) if f == "format" && matches!(&**t, Expr::Name(c) if c == "String"))
        };
        match text(m) {
            true => Ok(self
                .purely(|me| me.expr(m))
                .map(|v| match v {
                    V::Sym(_, Ty::Text) => V::Str(String::new()),
                    v => v,
                })
                .unwrap_or(V::Str(String::new()))),
            false => self.expr(m),
        }
    }

    fn lambda(&mut self, f: &Value, args: Vec<Value>) -> R<Value> {
        let V::Lambda(p, b, env) = f else {
            return Err("a call of something that isn't a lambda".into());
        };
        let mut env = env.clone();
        for s in &mut env {
            s.retain(|k, _| !k.starts_with(' '));
        }
        let mut own: HashMap<String, Value> = p.iter().cloned().zip(args).collect();
        own.insert(LAMBDA.into(), V::Unit);
        env.push(own);
        let from = self.mark();
        let loops = std::mem::take(&mut self.loops);
        self.frames.push(env);
        let r = match &**b {
            LambdaBody::Expr(e) => self.expr(e),
            LambdaBody::Block(s) => self.block(s).and_then(|f| self.returned(from, f)),
        };
        self.loops = loops;
        self.frames.pop();
        r
    }

    fn static_call(&mut self, c: &str, n: &str, args: Vec<Value>) -> R<Value> {
        match (c, n, args.as_slice()) {
            ("Assert" | "Assertions" | "ManaOptionsTestUtils", _, _) => return self.api(n, args),
            ("Arrays", "asList", [V::List(v)]) => return Ok(V::List(v.clone())),
            ("Arrays", "asList", _) | ("List", "of", _) | ("ImmutableList", "of", _) => {
                return Ok(V::List(args))
            }
            ("Collections", "singletonList", _) | ("Stream", "of", _) => return Ok(V::List(args)),
            ("Collections", "singleton", [_]) => {
                let v = V::List(args);
                let ty = Ty::Set(Box::new(Ty::Any));
                return Ok(V::Sym(self.to_expr(&v)?, ty));
            }
            ("Arrays", "stream", [v @ V::List(_)]) => return Ok(v.clone()),
            ("IntStream", "range" | "rangeClosed", [V::Int(a), V::Int(b)]) => {
                let b = b + i64::from(n == "rangeClosed");
                return Ok(V::List((*a..b.min(a + 1000)).map(V::Int).collect()));
            }
            ("Collectors", "toList" | "toSet", []) => {
                return Ok(V::Const("Collectors".into(), n.into()))
            }
            ("CardUtil", "haveSameNames", [a, b] | [a, b, V::Game("") | V::Bool(_)])
                if matches!(a, V::Sym(..)) =>
            {
                let named = |v: &Value| match v {
                    V::Sym(e, Ty::Object | Ty::Any) => V::Sym(e.clone().of(Attr::Name), Ty::Text),
                    v => v.clone(),
                };
                return self.operator("==", &named(a), &named(b));
            }
            ("Objects", "equals", [a, b]) if matches!(a, V::Sym(..)) || matches!(b, V::Sym(..)) => {
                return self.operator("==", a, b)
            }
            ("Objects", "nonNull", [a @ V::Sym(..)]) => return self.operator("!=", a, &V::Null),
            ("String", "valueOf", [v]) | ("Integer", "toString", [v]) => {
                return Ok(V::Str(show(v, &self.seats)?))
            }
            ("String", "join", [V::Str(sep), rest @ ..]) => {
                let v: Vec<Value> = match rest {
                    [V::List(v)] => v.clone(),
                    v => v.to_vec(),
                };
                let v: R<Vec<String>> = v.iter().map(|x| show(x, &self.seats)).collect();
                return Ok(V::Str(v?.join(sep)));
            }
            ("Collections", "emptyList", []) => return Ok(V::List(vec![])),
            ("Objects", "equals", [V::Str(a), V::Str(b)]) => return Ok(V::Bool(a == b)),
            ("Objects", "equals", [V::Int(a), V::Int(b)]) => return Ok(V::Bool(a == b)),
            ("Math", "max", [V::Int(a), V::Int(b)]) => return Ok(V::Int(*a.max(b))),
            ("Math", "min", [V::Int(a), V::Int(b)]) => return Ok(V::Int(*a.min(b))),
            ("Integer", "valueOf" | "parseInt", [V::Int(a)]) => return Ok(V::Int(*a)),
            ("Integer", "valueOf" | "parseInt", [V::Str(a)]) => {
                return a.parse().map(V::Int).map_err(|_| format!("the number {a}"))
            }
            (_, "getInstance", []) => return Ok(V::Obj(c.into(), args)),
            ("Mana", color, [V::Int(k @ 0..=99)]) if color.ends_with("Mana") => {
                let of = match color {
                    "WhiteMana" => "{W}",
                    "BlueMana" => "{U}",
                    "BlackMana" => "{B}",
                    "RedMana" => "{R}",
                    "GreenMana" => "{G}",
                    "ColorlessMana" => "{C}",
                    _ => return Err(format!("Mana.{color}")),
                };
                return Ok(V::Obj("Mana".into(), vec![V::Str(of.repeat(*k as usize))]));
            }
            ("ProtectionAbility", "from", _) => return Ok(V::Obj(c.into(), args)),
            _ => {}
        }
        // A static method of this class or another test class.
        if self.chain.iter().any(|k| k.name == c) {
            if let Some(m) = self.method(n, &args, 0) {
                return self.body(&m, args);
            }
        }
        if let Some(k) = self.src.by_name.get(c).cloned() {
            let saved = std::mem::replace(&mut self.chain, vec![k]);
            let r = match self.method(n, &args, 0) {
                Some(m) => self.body(&m, args),
                None => Err(format!("{c}.{n}")),
            };
            self.chain = saved;
            return r;
        }
        Err(format!("{c}.{n}"))
    }

    fn value_call(&mut self, v: Value, n: &str, args: Vec<Value>) -> R<Value> {
        if let Some(r) = self.mana_call(&v, n, &args) {
            return r;
        }
        Ok(match (&v, n, args.as_slice()) {
            (V::Const(c, _), "getMulligan", _) if c == "MulliganType" => V::Unit,
            (V::Player(p), "getName", []) => V::Str(self.seats[*p as usize].clone()),
            (V::Player(p), "addTarget" | "addChoice" | "addModeChoice", _) => {
                let f = match n {
                    "addTarget" => "addTarget",
                    "addChoice" => "setChoice",
                    _ => "setModeChoice",
                };
                let mut a = vec![V::Player(*p)];
                a.extend(args);
                return self.api(f, a);
            }
            (V::Player(_), "getId", []) => v,
            (V::Sym(e, t), ..) => return self.sym_call(e.clone(), t.clone(), n, args),
            (V::Player(p), ..) => return self.sym_call(Ask::Seat(*p), Ty::Player, n, args),
            (V::Game(part), ..) => return self.game_call(part, n, args),
            (V::Thrown, "getMessage", []) => V::Message,
            (V::Message, "contains" | "startsWith" | "equals", [V::Str(x)]) => {
                V::Bool(self.said(x))
            }
            (V::Message, "split", _) => V::List(vec![V::Message]),
            (V::Str(s), "equals", [V::Str(x)]) => V::Bool(s == x),
            (V::Str(s), "contains", [V::Str(x)]) => V::Bool(s.contains(x.as_str())),
            (V::Str(s), "startsWith", [V::Str(x)]) => V::Bool(s.starts_with(x.as_str())),
            (V::Str(s), "isEmpty", []) => V::Bool(s.is_empty()),
            (V::Str(s), "length", []) => V::Int(s.chars().count() as i64),
            (V::Str(s), "toLowerCase", []) => V::Str(s.to_lowercase()),
            (V::Str(s), "replace", [V::Str(a), V::Str(b)]) => V::Str(s.replace(a.as_str(), b)),
            (V::Str(s), "concat", [V::Str(a)]) => V::Str(format!("{s}{a}")),
            (V::Str(s), "toString", []) => V::Str(s.clone()),
            (V::Str(s), "split", [V::Str(a)])
                if a.chars().all(|c| c.is_alphanumeric() || ", ".contains(c)) =>
            {
                V::List(s.split(a.as_str()).map(|x| V::Str(x.into())).collect())
            }
            (V::Obj(..), ..) if custom::with_more(&v, n, &args).is_some() => {
                custom::with_more(&v, n, &args).unwrap_or(V::Unit)
            }
            (V::List(l), "size", []) => V::Int(l.len() as i64),
            (V::Obj(c, text), "length" | "toString", []) if c == "StringBuilder" => {
                return self.value_call(text[0].clone(), n, args)
            }
            (V::List(l), "isEmpty", []) => V::Bool(l.is_empty()),
            (V::List(l), "get", [V::Int(i)]) => l
                .get(*i as usize)
                .cloned()
                .ok_or("an index out of bounds")?,
            (V::List(l), "forEach", [f]) => {
                for x in l {
                    self.apply(f, vec![x.clone()])?;
                }
                V::Unit
            }
            (V::List(_), "stream", []) => v,
            (V::List(l), "count", []) => V::Int(l.len() as i64),
            (V::List(l), "distinct", [])
                if l.iter().all(|x| matches!(x, V::Int(_) | V::Str(_))) =>
            {
                let same = |a: &Value, b: &Value| match (a, b) {
                    (V::Int(a), V::Int(b)) => a == b,
                    (V::Str(a), V::Str(b)) => a == b,
                    _ => false,
                };
                let mut once: Vec<Value> = Vec::new();
                for x in l {
                    if !once.iter().any(|o| same(o, x)) {
                        once.push(x.clone());
                    }
                }
                V::List(once)
            }
            (V::List(l), "map" | "mapToObj", [f]) => {
                let l: R<_> = l.iter().map(|x| self.apply(f, vec![x.clone()])).collect();
                V::List(l?)
            }
            (V::List(l), "collect", [V::Const(c, how)]) if c == "Collectors" && how == "toList" => {
                V::List(l.clone())
            }
            // (What the game says about each.)
            (V::List(l), ..) => {
                let item = l.first().map_or(Ty::Any, |x| self.ty(x));
                let e = self.to_expr(&v)?;
                return self.sym_call(e, Ty::List(Box::new(item)), n, args);
            }
            (V::Str(_), "equals", [x @ V::Sym(..)]) => return self.operator("==", &v, x),
            (V::Const(..), "equals", [x @ V::Sym(..)]) => return self.operator("==", &v, x),
            (V::Lambda(..), "run" | "accept" | "apply" | "get" | "test", _) => {
                return self.lambda(&v, args)
            }
            // (An interface of the test's own.)
            (V::Lambda(..), ..) if self.in_an_interface(n) => return self.lambda(&v, args),
            (V::Const(c, k), "createInstance", many) if c == "CounterType" => {
                let n = match many {
                    [] => V::Int(1),
                    [n @ V::Int(_)] => n.clone(),
                    _ => return Err("so many counters".into()),
                };
                V::Obj("Counter".into(), vec![V::Str(counter(k)), n])
            }
            // `EmptyNames.FACE_DOWN_CREATURE`
            (V::Const(c, k), "getTestCommand" | "getObjectName", []) if c == "EmptyNames" => {
                V::Str(match n {
                    "getObjectName" => String::new(),
                    _ => format!("[{}]", k.to_lowercase()),
                })
            }
            (V::Const(c, k), "getName", []) if c == "CounterType" => V::Str(counter(k)),
            (V::Const(c, k), "getDescription", []) if c == "ObjectColor" => {
                V::Str(k.to_lowercase())
            }
            (V::Obj(c, a), "getRule", []) if c == "MonstrosityAbility" => match a.as_slice() {
                [V::Str(cost), V::Int(n)] => V::Str(format!("{cost}: Monstrosity {n}")),
                _ => return Err("the text of a MonstrosityAbility".into()),
            },
            (V::Const(c, k), "toString", [])
                if c == "ModeChoice" && (k == "LEFT" || k == "RIGHT") =>
            {
                V::Str(k.to_lowercase())
            }
            (V::Const(c, k), "getDescription" | "toString", []) if c == "SubType" => {
                V::Str(subtype(k))
            }
            _ => return Err(format!("the method {n} of {}", kind(&v))),
        })
    }

    // ------------------------------------------------------------------
    // XMage's test methods
    // ------------------------------------------------------------------

    fn act(&mut self, seat: Seat, turn: i64, step: Step, act: Act) -> R<Value> {
        let turn = turn as u32;
        match &mut self.back {
            Some(then) => then.push(Later {
                seat,
                turn,
                step,
                act,
            }),
            None => self.ops.push(Op::Do {
                seat,
                turn,
                step,
                act,
            }),
        }
        Ok(V::Unit)
    }

    fn by_hand(&self, p: Seat) -> bool {
        let by_hand = |o: &Op| matches!(o, Op::ByHand { seat } if *seat == p);
        self.ops.iter().any(by_hand)
    }

    fn check(&mut self, c: Check) -> R<Value> {
        if self.pure > 0 || !self.code.is_empty() {
            self.emit(Code::Check(c))?;
            return Ok(V::Unit);
        }
        self.ops.push(Op::Check(c));
        Ok(V::Unit)
    }

    fn answer(&mut self, seat: Seat, queue: Queue, say: Say) -> R<Value> {
        self.ops.push(Op::Answer { seat, queue, say });
        Ok(V::Unit)
    }

    fn api(&mut self, n: &str, args: Vec<Value>) -> R<Value> {
        // The game stops where the test says; methods with a turn and a step.
        if let [V::Int(turn), V::Const(t, s), rest @ ..] = args.as_slice() {
            if t == "PhaseStep" {
                let step = step(s).ok_or_else(|| format!("PhaseStep.{s}"))?;
                if n == "setStopAt" {
                    self.stop_at = s.clone();
                }
                return self.at_step(n, *turn, step, rest);
            }
        }
        if n == "addPlane" {
            let [V::Player(p), V::Const(_, k)] = args.as_slice() else {
                return Err("addPlane with other arguments".into());
            };
            let card = plane(k).ok_or_else(|| format!("Planes.{k}"))?;
            self.add_card(*p, Where::Plane, &card, 1, false);
            return Ok(V::Unit);
        }
        match n {
            "runCode" => return self.run_code(&args),
            "getPermanent" => return self.permanent(&args),
            "fail" if self.is_conditional() => {
                let what = match args.first() {
                    Some(V::Str(s)) => s.clone(),
                    _ => String::new(),
                };
                self.emit(Code::Fail(what))?;
                return Ok(V::Unit);
            }
            _ => {}
        }
        if let Some(v) = self.expected(n, &args)? {
            return Ok(v);
        }
        if n.starts_with("check") {
            return self.check_at(n, &args);
        }
        if n.starts_with("show") {
            return Ok(V::Unit);
        }
        if n.starts_with("assert") {
            if let Some(r) = self.mana_assertion(n, &args) {
                return r;
            }
            return self.assertion(n, &args);
        }
        match (n, args.as_slice()) {
            ("setStrictChooseMode", [V::Bool(b)]) => self.strict |= *b,
            ("skipInitShuffling", []) => self.shuffle = false,
            ("setStopOnTurn", [V::Int(t)]) => self.stop = (*t as u32, Step::Untap),
            ("execute", []) => {
                let (turn, step) = self.stop;
                self.ops.push(Op::Run { turn, step });
            }
            (
                "setDecknamePlayerA" | "setDecknamePlayerB" | "setDecknamePlayerC"
                | "setDecknamePlayerD",
                [V::Str(d)],
            ) => {
                // (The decks are taken as the players are created.)
                if !self.seats.is_empty() {
                    return Err(format!("the test method {n}"));
                }
                let field = n.replace("setDecknamePlayer", "deckName");
                self.fields.insert(field, V::Str(d.clone()));
            }
            // (Of a constructor.)
            ("super", []) => {}
            ("createPlayer", [_, V::Str(name), deck @ ..]) if self.seats.is_empty() => {
                let deck = match deck {
                    [] => None,
                    [V::Str(d)] => Some(d.clone()),
                    _ => return Err("createPlayer with other arguments".into()),
                };
                self.created.push((name.clone(), deck));
            }
            ("setLife", [V::Player(p), V::Int(l)]) => self.ops.push(Op::Life {
                seat: *p,
                life: *l as i32,
            }),
            ("removeAllCardsFromLibrary", [V::Player(p)]) => {
                self.ops.push(Op::ClearLibrary { seat: *p })
            }
            // Nobody has cards in hand but those added.
            ("removeAllCardsFromHand", [V::Player(_)]) => {}
            ("addCard", [V::Const(z, zn), V::Player(p), V::Str(card), rest @ ..])
                if z == "Zone" =>
            {
                let (count, tapped) = match rest {
                    [] => (1, false),
                    [V::Int(n)] => (*n, false),
                    [V::Int(n), V::Bool(t)] => (*n, *t),
                    _ => return Err("addCard with other arguments".into()),
                };
                let zone = zone(zn).ok_or_else(|| format!("Zone.{zn}"))?;
                self.add_card(*p, zone, card, count, tapped);
            }
            ("attack", [V::Int(t), V::Player(p), V::Str(a), rest @ ..]) => {
                let defender = match rest {
                    [] => None,
                    [V::Player(d)] => Some(Target::Player(*d)),
                    [V::Str(d)] => Some(Target::Name(object(d)?)),
                    _ => return Err("attack with other arguments".into()),
                };
                let attacker = object(a)?;
                return self.act(
                    *p,
                    *t,
                    Step::DeclareAttackers,
                    Act::Attack { attacker, defender },
                );
            }
            ("attackSkip", [V::Int(t), V::Player(p)]) => {
                return self.act(*p, *t, Step::DeclareAttackers, Act::NoAttack)
            }
            ("block", [V::Int(t), V::Player(p), V::Str(b), V::Str(a)]) => {
                let act = Act::Block {
                    blocker: object(b)?,
                    attacker: object(a)?,
                };
                return self.act(*p, *t, Step::DeclareBlockers, act);
            }
            ("blockSkip", [V::Int(t), V::Player(p)]) => {
                return self.act(*p, *t, Step::DeclareBlockers, Act::NoBlock)
            }
            ("disableManaAutoPayment", [V::Player(seat)]) => {
                self.ops.push(Op::ByHand { seat: *seat });
            }
            // (How they go on paying: what comes next says with what.)
            ("setChoice", [V::Player(p), V::Str(s)])
                if self.by_hand(*p)
                    && (["Convoke", "Improvise", "Assist"].contains(&s.as_str())
                        || s.starts_with("Exile up to")
                        || s == "Exile a card") => {}
            ("setChoice", [V::Player(p), what, rest @ ..]) => {
                let say = match what {
                    V::Bool(true) => Say::Yes,
                    V::Bool(false) => Say::No,
                    V::Str(s) => choice(s)?,
                    _ => return Err("setChoice with other arguments".into()),
                };
                for _ in 0..times(rest)? {
                    self.answer(*p, Queue::Choice, say.clone())?;
                }
            }
            ("setChoiceAmount", [V::Player(p), rest @ ..]) => {
                let v = match rest {
                    [V::List(v)] => v.clone(),
                    v => v.to_vec(),
                };
                for x in v {
                    let V::Int(x) = x else {
                        return Err("setChoiceAmount with other arguments".into());
                    };
                    self.answer(*p, Queue::Choice, Say::Number(x))?;
                }
            }
            ("setModeChoice", [V::Player(p), V::Str(m)]) => {
                let say = match m.as_str() {
                    "[mode_skip]" => Say::Stop,
                    m => Say::Number(m.parse().map_err(|_| format!("the mode {m:?}"))?),
                };
                return self.answer(*p, Queue::Mode, say);
            }
            ("setFlipCoinResult", [V::Player(p), V::Bool(b)]) => {
                return self.answer(*p, Queue::Choice, Say::Coin(*b))
            }
            ("setDieRollResult", [V::Player(p), V::Int(x)]) => {
                // (XMage's planar die: 1 is chaos. Ours: 2, and 3 and up are blank.)
                let x = match (self.planar, x) {
                    (false, x) => *x as u32,
                    (true, 1) => 2,
                    (true, _) => 3,
                };
                return self.answer(*p, Queue::Choice, Say::Die(x));
            }
            ("rollbackAfterActionsStart", []) => self.back = Some(vec![]),
            ("rollbackAfterActionsEnd", []) => {
                let acts = self.back.take().unwrap_or_default();
                let last = self.ops.iter_mut().rev().find_map(|o| match o {
                    Op::Do {
                        act: Act::Rollback { then, .. },
                        ..
                    } => Some(then),
                    _ => None,
                });
                last.ok_or("rollbackAfterActionsEnd without a rollback")?
                    .extend(acts);
            }
            ("addTarget", [V::Player(p), what, rest @ ..]) => {
                let say = match what {
                    V::Player(t) => Say::Pick(vec![self.seats[*t as usize].clone()]),
                    V::Str(s) => target_answer(s)?,
                    _ => return Err("addTarget with other arguments".into()),
                };
                for _ in 0..times(rest)? {
                    self.answer(*p, Queue::Target, say.clone())?;
                }
            }
            ("addTargetAmount", [V::Player(p), what, rest @ ..]) => {
                let name = match what {
                    V::Player(t) => self.seats[*t as usize].to_string(),
                    V::Str(s) if s == "[target_skip]" => {
                        return self.answer(*p, Queue::Target, Say::Stop)
                    }
                    V::Str(s) => object(s)?,
                    _ => return Err("addTargetAmount with other arguments".into()),
                };
                let [V::Int(x)] = rest else {
                    return Err("addTargetAmount with other arguments".into());
                };
                return self.answer(*p, Queue::Target, Say::PickAmount(name, *x as u32));
            }
            (n, a) if n.starts_with("addCustom") => {
                return match self.custom(n, a)? {
                    Some(v) => Ok(v),
                    None => Err(format!("{n} with other arguments")),
                }
            }
            ("fail", _) => return Err("a test that fails itself".into()),
            _ => return Err(format!("the test method {n}")),
        }
        Ok(V::Unit)
    }

    fn add_card(&mut self, seat: Seat, zone: Where, card: &str, count: i64, tapped: bool) {
        let (card, alias) = match card.split_once('@') {
            Some((c, a)) => (c, Some(a)),
            None => (card, None),
        };
        // A card of a given set: "M10-Foo".
        let card = match card.split_once('-') {
            Some((s, c))
                if (3..=6).contains(&s.len())
                    && s.chars()
                        .all(|c| c.is_ascii_uppercase() || c.is_ascii_digit())
                    && !c.is_empty() =>
            {
                c
            }
            _ => card,
        };
        for i in 0..count {
            self.ops.push(Op::Place(Placement {
                seat,
                zone,
                card: card.to_string(),
                tapped,
                label: alias.map(|a| match count {
                    1 => a.to_string(),
                    _ => format!("{a}.{}", i + 1),
                }),
            }));
        }
    }

    fn at_step(&mut self, n: &str, turn: i64, step: Step, rest: &[Value]) -> R<Value> {
        let other = || Err(format!("{n} with other arguments"));
        match (n, rest) {
            ("rollbackTurns", [V::Player(p), V::Int(turns)]) => {
                let act = Act::Rollback {
                    turns: *turns as u32,
                    then: vec![],
                };
                self.act(*p, turn, step, act)
            }
            ("setStopAt", []) => {
                self.stop = (turn as u32, step);
                Ok(V::Unit)
            }
            ("playLand", [V::Player(p), V::Str(c)]) => {
                self.act(*p, turn, step, Act::PlayLand { card: object(c)? })
            }
            ("castSpell", [V::Player(p), V::Str(c), rest @ ..]) => {
                let (mut when, mut wait) = (None, false);
                let targets = match rest {
                    [] => vec![],
                    [V::Bool(w)] => {
                        wait = *w;
                        vec![]
                    }
                    [V::Player(t)] => vec![Target::Player(*t)],
                    [V::Player(t), V::Int(m)] => {
                        when = Some(When::ManaInPool(*m as u32));
                        vec![Target::Player(*t)]
                    }
                    [V::Str(t)] => targets(t, &self.seats)?,
                    [V::Str(t), V::Bool(w)] => {
                        wait = *w;
                        targets(t, &self.seats)?
                    }
                    [V::Str(t), V::Str(s)] => {
                        when = Some(When::OnStack(s.clone()));
                        targets(t, &self.seats)?
                    }
                    [V::Str(t), V::Str(s), V::Const(_, k)] => {
                        when = Some(clause(k, s)?);
                        targets(t, &self.seats)?
                    }
                    [V::Str(t), a, V::Str(top)] => {
                        if matches!(a, V::Str(a) if !a.is_empty()) {
                            return Err("castSpell with two conditions".into());
                        }
                        when = Some(When::OnTopOfStack(top.clone()));
                        targets(t, &self.seats)?
                    }
                    // (Nothing to target, but something to wait for.)
                    [V::Null, V::Str(s)] => {
                        when = (!s.is_empty()).then(|| When::OnStack(s.clone()));
                        vec![]
                    }
                    [V::Null, V::Str(s), V::Const(_, k)] => {
                        when = Some(clause(k, s)?);
                        vec![]
                    }
                    _ => return other(),
                };
                self.planar = false;
                let c = object(c)?;
                if c.contains('$') {
                    return Err("a raw command".into());
                }
                let (card, how) = split_how(&c);
                let act = Act::Cast {
                    card: card.to_string(),
                    how: how.map(str::to_string),
                    targets,
                    when,
                };
                self.act(*p, turn, step, act)?;
                if wait {
                    self.act(*p, turn, step, Act::WaitStack { one: false })?;
                }
                Ok(V::Unit)
            }
            ("activateManaAbility", [V::Player(p), V::Str(a), rest @ ..]) => {
                let (source, ability) = ability_text(&self.in_its_words(a))?;
                for _ in 0..times(rest)? {
                    let act = Act::Activate {
                        source: source.clone(),
                        ability: ability.clone(),
                        mana: true,
                        targets: vec![],
                        when: None,
                    };
                    self.act(*p, turn, step, act)?;
                }
                Ok(V::Unit)
            }
            ("activateAbility", [V::Player(p), V::Str(a), rest @ ..]) => {
                let mut when = None;
                let targets = match rest {
                    [] => vec![],
                    [V::Player(t)] => vec![Target::Player(*t)],
                    [V::Str(t)] => targets(t, &self.seats)?,
                    [V::Str(t), V::Str(s)] => {
                        if !s.is_empty() {
                            when = Some(When::OnStack(s.clone()));
                        }
                        targets(t, &self.seats)?
                    }
                    [V::Str(t), V::Str(s), V::Const(_, k)] => {
                        when = Some(clause(k, s)?);
                        targets(t, &self.seats)?
                    }
                    // (XMage reads a condition only after a target.)
                    [V::Null, V::Str(_)] | [V::Null, V::Str(_), V::Const(..)] => vec![],
                    [V::List(v)] => {
                        let v: R<Vec<String>> = v.iter().map(|x| show(x, &self.seats)).collect();
                        targets(&v?.join("^"), &self.seats)?
                    }
                    v if v.len() > 2 && v.iter().all(|x| matches!(x, V::Str(_))) => {
                        let v: R<Vec<String>> = v.iter().map(|x| show(x, &self.seats)).collect();
                        targets(&v?.join("^"), &self.seats)?
                    }
                    _ => return other(),
                };
                let (source, ability) = ability_text(&self.in_its_words(a))?;
                self.planar = ability.contains(": Roll the planar");
                let act = Act::Activate {
                    source,
                    ability,
                    mana: false,
                    targets,
                    when,
                };
                self.act(*p, turn, step, act)
            }
            ("waitStackResolved", _) => {
                let (who, rest) = match rest {
                    [V::Player(p), rest @ ..] => (vec![*p], rest),
                    rest => ((0..self.seats.len() as u8).collect(), rest),
                };
                let (one, n) = match rest {
                    [] => (false, 1),
                    [V::Bool(b)] => (*b, 1),
                    [V::Int(n)] => (true, *n),
                    _ => return other(),
                };
                for _ in 0..n {
                    for p in &who {
                        self.act(*p, turn, step, Act::WaitStack { one })?;
                    }
                }
                Ok(V::Unit)
            }
            ("addCounters", [V::Player(p), V::Str(c), V::Const(_, k), V::Int(n)]) => {
                let act = Act::AddCounters {
                    name: object(c)?,
                    kind: counter(k),
                    n: *n as u32,
                };
                self.act(*p, turn, step, act)
            }
            ("concede", [V::Player(p)]) => self.act(*p, turn, step, Act::Concede),
            _ => Err(format!("the test method {n}")),
        }
    }

    /// `checkX("what", turn, step, player, ...)`: compared when the player has priority.
    fn check_at(&mut self, n: &str, args: &[Value]) -> R<Value> {
        let other = || Err(format!("{n} with other arguments"));
        let (turn, st, p, rest) = match args {
            [_, V::Int(t), V::Const(_, s), V::Player(p), rest @ ..] => (
                *t,
                step(s).ok_or_else(|| format!("PhaseStep.{s}"))?,
                *p,
                rest,
            ),
            [_, V::Int(t), V::Player(p), rest @ ..] => (
                *t,
                match n {
                    "checkBlockers" => Step::DeclareBlockers,
                    _ => Step::DeclareAttackers,
                },
                *p,
                rest,
            ),
            _ => return other(),
        };
        let mut checks = Vec::new();
        match (n, rest) {
            ("checkPT", [V::Str(c), V::Int(a), V::Int(b)]) => checks.push(Check::PowerToughness {
                seat: p,
                name: object(c)?,
                power: *a as i32,
                toughness: *b as i32,
                among: Among::First,
                base: false,
            }),
            ("checkDamage", [V::Str(c), V::Int(x)]) => checks.push(Check::Damage {
                seat: p,
                name: object(c)?,
                n: *x as u32,
            }),
            ("checkLife", [V::Int(x)]) => checks.push(Check::Life(p, *x as i32)),
            ("checkPlayerInGame", [V::Player(q), V::Bool(b)]) => {
                checks.push(Check::InGame { seat: *q, is: *b })
            }
            ("checkAbility", [V::Str(c), k, V::Bool(b)]) => checks.push(Check::Keyword {
                seat: p,
                name: object(c)?,
                keyword: keyword(k)?,
                has: *b,
                of: None,
            }),
            ("checkPlayableAbility", [V::Str(t), V::Bool(b)]) => checks.push(Check::Playable {
                seat: p,
                text: self.in_its_words(t),
                is: *b,
            }),
            ("checkAttackers" | "checkBlockers", names) => {
                let names = match names {
                    [V::List(v)] => v.as_slice(),
                    v => v,
                };
                let mut v = Vec::new();
                for x in names {
                    let x = show(x, &self.seats)?;
                    if !x.is_empty() {
                        v.push(object(&x)?);
                    }
                }
                checks.push(match n {
                    "checkAttackers" => Check::Attackers { seat: p, names: v },
                    _ => Check::Blockers { seat: p, names: v },
                });
            }
            ("checkMayAttackDefender", [V::Str(c), V::Player(d), V::Bool(b)]) => {
                checks.push(Check::MayAttack {
                    seat: p,
                    name: object(c)?,
                    defender: *d,
                    is: *b,
                })
            }
            ("checkPermanentCount", [V::Str(c), V::Int(x)]) => checks.push(Check::Permanents {
                seat: p,
                name: Some(object(c)?),
                n: *x as u32,
            }),
            ("checkPermanentCount", [V::Player(q), V::Str(c), V::Int(x)]) => {
                checks.push(Check::Permanents {
                    seat: *q,
                    name: Some(object(c)?),
                    n: *x as u32,
                })
            }
            ("checkPermanentTapped", [rest @ .., V::Str(c), V::Bool(t), V::Int(x)]) => {
                let seat = match rest {
                    [V::Player(q)] => *q,
                    [] => p,
                    _ => return other(),
                };
                checks.push(Check::Tapped {
                    seat: Some(seat),
                    name: object(c)?,
                    tapped: *t,
                    n: *x as u32,
                })
            }
            ("checkPermanentCounters", [V::Str(c), V::Const(_, k), V::Int(x)]) => {
                checks.push(Check::Counters {
                    seat: Some(p),
                    name: object(c)?,
                    kind: counter(k),
                    n: *x as u32,
                })
            }
            ("checkCardCounters", [V::Str(c), V::Const(_, k), V::Int(x)]) => {
                checks.push(Check::ExiledCounters {
                    name: object(c)?,
                    kind: counter(k),
                    n: *x as u32,
                })
            }
            ("checkHandCount", [V::Int(x)]) => checks.push(Check::Hand {
                seat: p,
                name: None,
                n: *x as u32,
            }),
            (
                "checkExileCount"
                | "checkGraveyardCount"
                | "checkLibraryCount"
                | "checkHandCardCount"
                | "checkCommandCardCount",
                [V::Str(c), V::Int(x)],
            ) => {
                let (name, x) = (Some(object(c)?), *x as u32);
                checks.push(match n {
                    "checkExileCount" => Check::Exile {
                        owner: None,
                        name,
                        n: x,
                    },
                    "checkGraveyardCount" => Check::Graveyard {
                        seat: p,
                        name,
                        n: x,
                    },
                    "checkLibraryCount" => Check::Library {
                        seat: p,
                        name,
                        n: x,
                    },
                    "checkHandCardCount" => Check::Hand {
                        seat: p,
                        name,
                        n: x,
                    },
                    _ => Check::CommandZone {
                        seat: p,
                        name,
                        n: x,
                    },
                });
            }
            ("checkColor", [V::Str(c), V::Str(k), V::Bool(b)]) => checks.push(Check::Color {
                seat: p,
                name: object(c)?,
                colors: k.clone(),
                has: *b,
            }),
            ("checkType", [V::Str(c), V::Const(_, k), V::Bool(b)]) => checks.push(Check::Type {
                seat: Some(p),
                name: object(c)?,
                ty: words(k),
                has: *b,
            }),
            ("checkSubType", [V::Str(c), V::Const(_, k), V::Bool(b)]) => {
                checks.push(Check::Subtype {
                    seat: Some(p),
                    name: object(c)?,
                    subtype: subtype(k),
                    has: *b,
                })
            }
            ("checkManaPool", [V::Str(k), V::Int(x)]) => {
                checks.extend(k.chars().map(|c| Check::Mana {
                    seat: p,
                    ty: c,
                    n: *x as u32,
                }))
            }
            ("checkAliasZone", [V::Str(a), V::Const(_, z), rest @ ..]) => {
                checks.push(Check::ZoneOf {
                    label: a.clone(),
                    zone: zone(z).ok_or_else(|| format!("Zone.{z}"))?,
                    is: !matches!(rest, [V::Bool(false)]),
                })
            }
            ("checkStackSize", [V::Int(x)]) => checks.push(Check::Stack(*x as u32)),
            ("checkStackObject", [V::Str(t), V::Int(x)]) => checks.push(Check::OnStack {
                text: t.clone(),
                n: *x as u32,
            }),
            ("checkMonarch", [V::Player(q)]) => checks.push(Check::Monarch(Some(*q))),
            ("checkMonarch", [V::Null]) => checks.push(Check::Monarch(None)),
            _ => return Err(format!("the test method {n}")),
        }
        for c in checks {
            self.act(p, turn, st, Act::Check(c))?;
        }
        Ok(V::Unit)
    }

    fn assertion(&mut self, n: &str, args: &[Value]) -> R<Value> {
        let u = |x: &i64| *x as u32;
        let c = match (n, args) {
            ("assertAllCommandsUsed", []) => return Ok(V::Unit),
            (
                "assertActionsCount" | "assertChoicesCount" | "assertTargetsCount",
                [_, V::Int(0)],
            )
            | ("assertActionsMustBeEmpty", [_]) => return Ok(V::Unit),
            // Of values the test knows itself.
            ("assertTrue" | "assertFalse", [.., V::Bool(b)]) => {
                return if *b == (n == "assertTrue") {
                    Ok(V::Unit)
                } else {
                    Err("a test that fails itself".into())
                }
            }
            ("assertEquals", [.., V::Str(x), V::Message] | [.., V::Message, V::Str(x)]) => {
                return match self.said(x) {
                    true => Ok(V::Unit),
                    false => Err(NOT_OF_THE_RULES.into()),
                };
            }
            ("assertNotNull", [.., V::Player(_) | V::Str(_) | V::Int(_)]) => return Ok(V::Unit),
            ("assertEquals", [.., a, b]) => {
                return match (show(a, &self.seats), show(b, &self.seats)) {
                    (Ok(a), Ok(b)) if a == b => Ok(V::Unit),
                    _ => Err("assertEquals of its own values".into()),
                }
            }
            ("assertTurn", [V::Int(t)]) => Check::Turn(u(t)),
            ("assertResult", [V::Player(p), V::Const(_, r)]) => match r.as_str() {
                "WON" => Check::Won { seat: *p, is: true },
                // (With two players, the other one won.)
                "LOST" if self.seats.len() == 2 => Check::Won {
                    seat: 1 - *p,
                    is: true,
                },
                "LOST" => return Err("assertResult among several players".into()),
                _ => {
                    for seat in 1..self.seats.len() as Seat {
                        self.check(Check::Won { seat, is: false })?;
                    }
                    Check::Won { seat: 0, is: false }
                }
            },
            ("assertLife", [V::Player(p), V::Int(l)]) => Check::Life(*p, *l as i32),
            (
                "assertPowerToughness",
                [V::Player(p), V::Str(c), V::Int(a), V::Int(b), scope @ ..],
            ) => Check::PowerToughness {
                seat: *p,
                name: object(c)?,
                power: *a as i32,
                toughness: *b as i32,
                among: match scope.first() {
                    Some(V::Const(_, s)) if s == "All" => Among::Every,
                    _ => Among::Any,
                },
                base: matches!(scope.get(1), Some(V::Bool(true))),
            },
            ("assertBasePowerToughness", [V::Player(p), V::Str(c), V::Int(a), V::Int(b)]) => {
                Check::PowerToughness {
                    seat: *p,
                    name: object(c)?,
                    power: *a as i32,
                    toughness: *b as i32,
                    among: Among::Any,
                    base: true,
                }
            }
            ("assertAbility", [V::Player(p), V::Str(c), k, V::Bool(b), rest @ ..]) => {
                Check::Keyword {
                    seat: *p,
                    name: object(c)?,
                    keyword: keyword(k)?,
                    has: *b,
                    of: Some(match rest {
                        [V::Int(n)] => u(n),
                        _ => 1,
                    }),
                }
            }
            ("assertAbilityCount", [V::Player(p), V::Str(c), k, V::Int(x)]) => Check::Abilities {
                seat: *p,
                name: object(c)?,
                ability: ability_kind(k)?,
                n: u(x),
            },
            // (One permanent with that name, which has each of them.)
            ("assertAbilities", [V::Player(p), V::Str(c), all]) => {
                let all = match all {
                    V::List(v) => v.clone(),
                    _ => return Err("assertAbilities with other arguments".into()),
                };
                let name = object(c)?;
                for k in &all {
                    self.check(Check::Keyword {
                        seat: *p,
                        name: name.clone(),
                        keyword: keyword(k)?,
                        has: true,
                        of: Some(1),
                    })?;
                }
                Check::Permanents {
                    seat: *p,
                    name: Some(name),
                    n: 1,
                }
            }
            ("assertPermanentCount", [V::Player(p), V::Int(x)]) => Check::Permanents {
                seat: *p,
                name: None,
                n: u(x),
            },
            ("assertPermanentCount", [V::Player(p), V::Str(c), V::Int(x)]) => Check::Permanents {
                seat: *p,
                name: Some(object(c)?),
                n: u(x),
            },
            ("assertTokenCount", [V::Player(p), V::Str(c), V::Int(x)]) => Check::Tokens {
                seat: *p,
                name: object(c)?,
                n: u(x),
            },
            ("assertCommandZoneCount", [V::Player(p), V::Str(c), V::Int(x)]) => {
                Check::CommandZone {
                    seat: *p,
                    name: Some(object(c)?),
                    n: u(x),
                }
            }
            ("assertEmblemCount", [V::Player(p), V::Int(x)]) => {
                Check::Emblems { seat: *p, n: u(x) }
            }
            ("assertCounterCount", [V::Player(p), k @ V::Const(..), V::Int(x)]) => {
                Check::PlayerCounters {
                    seat: *p,
                    kind: counter_kind(k)?,
                    n: u(x),
                }
            }
            ("assertCounterCount", [V::Str(c), k, V::Int(x)]) => Check::Counters {
                seat: None,
                name: object(c)?,
                kind: counter_kind(k)?,
                n: u(x),
            },
            ("assertCounterCount", [V::Player(p), V::Str(c), k, V::Int(x)]) => Check::Counters {
                seat: Some(*p),
                name: object(c)?,
                kind: counter_kind(k)?,
                n: u(x),
            },
            ("assertCounterOnExiledCardCount", [V::Str(c), k, V::Int(x)]) => {
                Check::ExiledCounters {
                    name: object(c)?,
                    kind: counter_kind(k)?,
                    n: u(x),
                }
            }
            ("assertType" | "assertNotType", [V::Str(c), V::Const(_, k), rest @ ..]) => {
                let ty = Check::Type {
                    seat: None,
                    name: object(c)?,
                    ty: words(k),
                    has: n == "assertType" && !matches!(rest, [V::Bool(false)]),
                };
                if let [V::Const(_, s)] = rest {
                    self.check(ty)?;
                    Check::Subtype {
                        seat: None,
                        name: object(c)?,
                        subtype: subtype(s),
                        has: true,
                    }
                } else {
                    ty
                }
            }
            ("assertSubtype" | "assertNotSubtype", [V::Str(c), V::Const(_, k)]) => Check::Subtype {
                seat: None,
                name: object(c)?,
                subtype: subtype(k),
                has: n == "assertSubtype",
            },
            ("assertColor", [V::Player(p), V::Str(c), k, V::Bool(b)]) => Check::Color {
                seat: *p,
                name: object(c)?,
                colors: colors(k)?,
                has: *b,
            },
            ("assertTapped", [V::Str(c), V::Bool(t)]) => Check::AllTapped {
                name: object(c)?,
                tapped: *t,
            },
            ("assertTappedCount", [V::Str(c), V::Bool(t), V::Int(x)]) => Check::Tapped {
                seat: None,
                name: object(c)?,
                tapped: *t,
                n: u(x),
            },
            ("assertAttacking", [V::Str(c), V::Bool(b)]) => Check::Attacking {
                name: object(c)?,
                is: *b,
            },
            ("assertHandCount", [V::Player(p), rest @ ..]) => {
                let (name, n) = named_count(rest)?;
                Check::Hand { seat: *p, name, n }
            }
            ("assertGraveyardCount", [V::Player(p), rest @ ..]) => {
                let (name, n) = named_count(rest)?;
                Check::Graveyard { seat: *p, name, n }
            }
            ("assertLibraryCount", [V::Player(p), rest @ ..]) => {
                let (name, n) = named_count(rest)?;
                Check::Library { seat: *p, name, n }
            }
            ("assertExileCount", [V::Player(p), rest @ ..]) => {
                let (name, n) = named_count(rest)?;
                Check::Exile {
                    owner: Some(*p),
                    name,
                    n,
                }
            }
            ("assertExileCount", rest) => {
                let (name, n) = named_count(rest)?;
                Check::Exile {
                    owner: None,
                    name,
                    n,
                }
            }
            ("assertManaPool", [V::Player(p), V::Const(_, k), V::Int(x)]) => Check::Mana {
                seat: *p,
                ty: match k.as_str() {
                    "WHITE" => 'W',
                    "BLUE" => 'U',
                    "BLACK" => 'B',
                    "RED" => 'R',
                    "GREEN" => 'G',
                    "COLORLESS" => 'C',
                    _ => return Err(format!("ManaType.{k}")),
                },
                n: u(x),
            },
            ("assertActivePlayer", [V::Player(p)]) => Check::Active(*p),
            ("assertAttachedTo", [V::Player(p), V::Str(a), V::Str(t), V::Bool(b)]) => {
                Check::Attached {
                    seat: *p,
                    attachment: object(a)?,
                    to: object(t)?,
                    is: *b,
                }
            }
            ("assertDamageReceived", [V::Player(p), V::Str(c), V::Int(x)]) => Check::Damage {
                seat: *p,
                name: object(c)?,
                n: u(x),
            },
            ("assertWonTheGame", [V::Player(p)]) => Check::Won { seat: *p, is: true },
            ("assertHasNotWonTheGame", [V::Player(p)]) => Check::Won {
                seat: *p,
                is: false,
            },
            ("assertLostTheGame", [V::Player(p)]) => Check::Lost { seat: *p, is: true },
            ("assertHasNotLostTheGame", [V::Player(p)]) => Check::Lost {
                seat: *p,
                is: false,
            },
            _ => return Err(format!("the test method {n}")),
        };
        self.check(c)
    }
}

// ----------------------------------------------------------------------
// Values and names
// ----------------------------------------------------------------------

fn kind(v: &Value) -> String {
    match v {
        V::Const(c, _) => c.clone(),
        V::Obj(c, _) => format!("a {c}"),
        V::Player(_) => "a player".into(),
        V::Str(_) => "a string".into(),
        V::List(_) => "a list".into(),
        V::Lambda(..) | V::Method(..) | V::Bound(..) => "a lambda".into(),
        V::Game(_) => "the game".into(),
        V::Mana(..) => "the mana a player could have".into(),
        _ => "a value".into(),
    }
}

/// Whether an argument can be passed for a parameter of that type.
fn is_a(v: &Value, ty: &str) -> bool {
    if let V::Sym(_, t) = v {
        return match ty {
            "int" | "Integer" | "long" | "Long" => matches!(t, Ty::Int | Ty::Any),
            "boolean" | "Boolean" => matches!(t, Ty::Bool | Ty::Any),
            "String" => matches!(t, Ty::Text | Ty::Any),
            "TestPlayer" | "Player" => matches!(t, Ty::Player | Ty::Any),
            _ => true,
        };
    }
    match ty {
        "Game" => matches!(v, V::Game("")),
        "UUID" => matches!(v, V::Player(_) | V::Null),
        "int" | "Integer" | "long" | "Long" => matches!(v, V::Int(_)),
        "boolean" | "Boolean" => matches!(v, V::Bool(_)),
        "String" => matches!(v, V::Str(_) | V::Null),
        "TestPlayer" | "Player" => matches!(v, V::Player(_) | V::Null),
        t if t.starts_with("List") || t.ends_with("[]") || t.starts_with("Collection") => {
            matches!(v, V::List(_) | V::Null)
        }
        t => match v {
            V::Const(c, k) if c == "this" && k.is_empty() => true,
            V::Const(c, _) => t.ends_with(c.as_str()),
            V::Int(_) | V::Bool(_) | V::Str(_) | V::Player(_) => t == "Object",
            _ => true,
        },
    }
}

fn show(v: &Value, seats: &[String]) -> R<String> {
    Ok(match v {
        V::Int(n) => n.to_string(),
        V::Bool(b) => b.to_string(),
        V::Str(s) => s.clone(),
        V::Player(p) => seats[*p as usize].to_string(),
        V::Message => "(what went wrong)".into(),
        v => return Err(format!("the text of {}", kind(v))),
    })
}

fn binary(op: &str, a: Value, b: Value, seats: &[String]) -> R<Value> {
    Ok(match (op, &a, &b) {
        ("+", V::Int(x), V::Int(y)) => V::Int(x + y),
        ("+", V::Str(_), _) | ("+", _, V::Str(_)) => V::Str(show(&a, seats)? + &show(&b, seats)?),
        ("-", V::Int(x), V::Int(y)) => V::Int(x - y),
        ("*", V::Int(x), V::Int(y)) => V::Int(x * y),
        ("/", V::Int(x), V::Int(y)) if *y != 0 => V::Int(x / y),
        ("%", V::Int(x), V::Int(y)) if *y != 0 => V::Int(x % y),
        ("<", V::Int(x), V::Int(y)) => V::Bool(x < y),
        (">", V::Int(x), V::Int(y)) => V::Bool(x > y),
        ("<=", V::Int(x), V::Int(y)) => V::Bool(x <= y),
        (">=", V::Int(x), V::Int(y)) => V::Bool(x >= y),
        ("==", V::Int(x), V::Int(y)) => V::Bool(x == y),
        ("!=", V::Int(x), V::Int(y)) => V::Bool(x != y),
        ("==", V::Bool(x), V::Bool(y)) => V::Bool(x == y),
        ("!=", V::Bool(x), V::Bool(y)) => V::Bool(x != y),
        ("&&", V::Bool(x), V::Bool(y)) => V::Bool(*x && *y),
        ("||", V::Bool(x), V::Bool(y)) => V::Bool(*x || *y),
        ("==", V::Player(x), V::Player(y)) => V::Bool(x == y),
        ("==", V::Str(x), V::Str(y)) => V::Bool(x == y),
        ("==", V::Null, V::Null) => V::Bool(true),
        ("!=", V::Null, V::Null) => V::Bool(false),
        ("==", V::Null, _) | ("==", _, V::Null) => V::Bool(false),
        ("!=", V::Null, _) | ("!=", _, V::Null) => V::Bool(true),
        _ => {
            return Err(format!(
                "the operator {op} of {} and {}",
                kind(&a),
                kind(&b)
            ))
        }
    })
}

/// The list after a method that changes it.
fn changes_list(n: &str, v: &Value, args: &[Value]) -> Option<Value> {
    let V::List(l) = v else {
        return None;
    };
    let mut l = l.clone();
    match (n, args) {
        ("add", [x]) => l.push(x.clone()),
        ("addAll", [V::List(x)]) => l.extend(x.clone()),
        ("clear", []) => l.clear(),
        _ => return None,
    }
    Some(V::List(l))
}

fn times(rest: &[Value]) -> R<i64> {
    match rest {
        [] => Ok(1),
        [V::Int(n)] => Ok(*n),
        _ => Err("a count that isn't a number".into()),
    }
}

/// An object's name as a test gives it; XMage has names for objects without one.
fn object(s: &str) -> R<String> {
    Ok(match s {
        "[face_down_creature]"
        | "[face_down_token]"
        | "[face_down_card]"
        | "[fully_locked_room]" => String::new(),
        // A name with the set it's from.
        // An ability on the stack, by its text.
        // (Any ability on the stack: their names there begin so.)
        "stack" => "stack ability".into(),
        s if s.starts_with("stack ability (") => {
            let t = &s["stack ability (".len()..];
            t.strip_suffix(')').unwrap_or(t).to_string()
        }
        s if s.starts_with('[') => return Err(format!("the name {s}")),
        s => s.to_string(),
    })
}

fn named_count(rest: &[Value]) -> R<(Option<String>, u32)> {
    match rest {
        [V::Int(n)] => Ok((None, *n as u32)),
        [V::Str(c), V::Int(n)] => Ok((Some(object(c)?), *n as u32)),
        _ => Err("a count with other arguments".into()),
    }
}

/// `@alias text`: the source of an ability, and its text.
fn ability_text(a: &str) -> R<(Option<String>, String)> {
    if a.contains('$') {
        return Err("a raw command".into());
    }
    Ok(match a.strip_prefix('@').and_then(|r| r.split_once(' ')) {
        Some((l, t)) => (Some(format!("@{l}")), t.trim().to_string()),
        None => (None, a.trim().to_string()),
    })
}

fn targets(s: &str, seats: &[String]) -> R<Vec<Target>> {
    if s == "NO_TARGET" || s.is_empty() {
        return Ok(vec![]);
    }
    if s.contains('$') {
        return Err("a raw command".into());
    }
    let s = s.strip_prefix("target=").unwrap_or(s);
    let mut out: Vec<Target> = Vec::new();
    for t in s.split('^') {
        let mut t = t.trim();
        if let Some(n) = t.strip_prefix("X=") {
            let n = n.parse().map_err(|_| format!("the amount {t}"))?;
            match out.pop() {
                Some(Target::Name(x)) => out.push(Target::Amount(x, n)),
                Some(Target::Player(p)) => {
                    out.push(Target::Amount(seats[p as usize].to_string(), n))
                }
                _ => return Err("an amount without a target".into()),
            }
            continue;
        }
        if let Some(r) = t.strip_prefix("mode=") {
            let d = r.chars().take_while(|c| c.is_ascii_digit()).count();
            let m = r[..d].parse().map_err(|_| format!("the mode {t}"))?;
            out.push(Target::Mode(m));
            t = &r[d..];
            if t.is_empty() {
                continue;
            }
        }
        let p = t.strip_prefix("targetPlayer=").unwrap_or(t);
        match seats.iter().position(|n| *n == p) {
            Some(i) => out.push(Target::Player(i as Seat)),
            None => out.push(Target::Name(object(t)?)),
        }
    }
    Ok(out)
}

fn target_answer(s: &str) -> R<Say> {
    if s == "[target_skip]" {
        return Ok(Say::Stop);
    }
    if s.starts_with("mode=") {
        return Err("addTarget with a mode".into());
    }
    if let Some((n, x)) = s.split_once("^X=") {
        let x = x.parse().map_err(|_| format!("the amount {s}"))?;
        let n = n.strip_prefix("targetPlayer=").unwrap_or(n);
        return Ok(Say::PickAmount(object(n)?, x));
    }
    let v: R<Vec<String>> = s
        .split('^')
        .map(|n| object(n.strip_prefix("targetPlayer=").unwrap_or(n)))
        .collect();
    Ok(Say::Pick(v?))
}

fn choice(s: &str) -> R<Say> {
    Ok(match s {
        "Yes" => Say::Yes,
        "No" => Say::No,
        "[choice_skip]" => Say::Stop,
        // The roll of the planar die to keep.
        "Chaos Roll" => Say::Pick(vec!["Keep the chaos symbol".into()]),
        "Blank Roll" => Say::Pick(vec!["Keep a blank face".into()]),
        "[flipcoin_true]" => Say::Coin(true),
        "[flipcoin_false]" => Say::Coin(false),
        "[skip_failed_command]" | "[mana_cancel]" => return Err(format!("the choice {s}")),
        _ => {
            if let Some(n) = s.strip_prefix("[die_roll]: ") {
                return n.parse().map(Say::Die).map_err(|_| format!("the roll {n}"));
            }
            if let Ok(n) = s.strip_prefix("X=").unwrap_or(s).parse() {
                return Ok(Say::Number(n));
            }
            let v: R<Vec<String>> = s
                .split('^')
                .map(|n| object(n.strip_prefix("targetPlayer=").unwrap_or(n)))
                .collect();
            Say::Pick(v?)
        }
    })
}

fn clause(k: &str, s: &str) -> R<When> {
    Ok(match k {
        "WHILE_ON_STACK" => When::OnStack(s.into()),
        "WHILE_COPY_ON_STACK" => When::CopyOnStack(s.into()),
        "WHILE_NOT_ON_STACK" => When::NotOnStack(s.into()),
        _ => return Err(format!("StackClause.{k}")),
    })
}

fn step(s: &str) -> Option<Step> {
    Some(match s {
        "UNTAP" => Step::Untap,
        "UPKEEP" => Step::Upkeep,
        "DRAW" => Step::Draw,
        "PRECOMBAT_MAIN" => Step::PrecombatMain,
        "BEGIN_COMBAT" => Step::BeginningOfCombat,
        "DECLARE_ATTACKERS" => Step::DeclareAttackers,
        "DECLARE_BLOCKERS" => Step::DeclareBlockers,
        "FIRST_COMBAT_DAMAGE" => Step::FirstStrikeDamage,
        "COMBAT_DAMAGE" => Step::CombatDamage,
        "END_COMBAT" => Step::EndOfCombat,
        "POSTCOMBAT_MAIN" => Step::PostcombatMain,
        "END_TURN" => Step::End,
        "CLEANUP" => Step::Cleanup,
        _ => return None,
    })
}

fn zone(z: &str) -> Option<Where> {
    Some(match z {
        "BATTLEFIELD" => Where::Battlefield,
        "HAND" => Where::Hand,
        "GRAVEYARD" => Where::Graveyard,
        "LIBRARY" => Where::Library,
        "EXILED" => Where::Exile,
        "COMMAND" => Where::Command,
        _ => return None,
    })
}

fn counter_kind(v: &Value) -> R<String> {
    match v {
        V::Const(_, k) => Ok(counter(k)),
        V::Str(s) => Ok(s.clone()),
        _ => Err("a counter of unknown kind".into()),
    }
}

/// `CounterType.P1P1`: "+1/+1".
fn counter(k: &str) -> String {
    let b = k.as_bytes();
    if b.len() == 4 && b"PM".contains(&b[0]) && b"PM".contains(&b[2]) && b[1].is_ascii_digit() {
        let sign = |c: u8| if c == b'P' { '+' } else { '-' };
        return format!(
            "{}{}/{}{}",
            sign(b[0]),
            b[1] as char,
            sign(b[2]),
            b[3] as char
        );
    }
    k.to_lowercase().replace('_', " ")
}

/// `TIME_LORD`: "Time Lord".
fn words(k: &str) -> String {
    k.split('_')
        .map(|w| match w.chars().next() {
            Some(c) => format!("{c}{}", w[c.len_utf8()..].to_lowercase()),
            None => String::new(),
        })
        .collect::<Vec<_>>()
        .join(" ")
}

fn subtype(k: &str) -> String {
    match k {
        "POWER_PLANT" | "ASSEMBLY_WORKER" | "EL_AURIAN" | "MINDLESS_ONE" => {
            words(k).replace(' ', "-")
        }
        "URZAS" => "Urza's".into(),
        "CTAN" => "C'tan".into(),
        "SHIAR" => "Shi'ar".into(),
        "TWILEK" => "Twi'lek".into(),
        _ => words(k),
    }
}

fn colors(v: &Value) -> R<String> {
    Ok(match v {
        V::Str(s) => s.clone(),
        V::Obj(c, a) if c == "ObjectColor" => match a.as_slice() {
            [V::Str(s)] => s.clone(),
            _ => return Err("a color".into()),
        },
        V::Const(c, k) if c == "ObjectColor" => match k.as_str() {
            "WHITE" => "W",
            "BLUE" => "U",
            "BLACK" => "B",
            "RED" => "R",
            "GREEN" => "G",
            _ => return Err(format!("ObjectColor.{k}")),
        }
        .into(),
        _ => return Err("a color".into()),
    })
}

/// What an exception's message says the game refused, if it's something the rules forbid:
/// that an action, an attack or a block couldn't be made, or that a choice wasn't offered.
fn refused(text: &str, seats: &[String]) -> Option<Refused> {
    let seat = |n: &str| seats.iter().position(|s| s == n).map(|i| i as Seat);
    let any = |what| Some(Refused { seat: None, what });
    if let Some((_, r)) = text.split_once("Player ") {
        if let Some((who, _)) = r.split_once(" must have 0 actions but found 1") {
            let what = Forbidden::Deed;
            return Some(Refused {
                seat: Some(seat(who)?),
                what,
            });
        }
    }
    if let Some((_, r)) = text.split_once("Can't find available command - attack:") {
        let name = r.split('$').next()?;
        return any(Forbidden::Attack(name.into()));
    }
    if let Some((_, r)) = text.split_once("Can't use mode: ") {
        return any(Forbidden::Choice(Some(format!("mode {r}"))));
    }
    if let Some((_, r)) = text.split_once("Found wrong X value = ") {
        return any(Forbidden::Choice(Some(r.into())));
    }
    if let Some((one, _)) = text.split_once("], but not used") {
        let (_, name) = one.rsplit_once('[')?;
        let name = name.strip_prefix("targetPlayer=").unwrap_or(name);
        return any(Forbidden::Choice(Some(name.into())));
    }
    if text == "setup good targets" || text.ends_with("Targets list was setup by addTarget") {
        return any(Forbidden::Choice(None));
    }
    if let Some((attacker, r)) = text.split_once(" is blocked by ") {
        if r.contains(" creature(s). It ") {
            return any(Forbidden::Block(attacker.into()));
        }
    }
    if let Some((_, r)) = text.split_once(" cannot block ") {
        let (attacker, _) = r.split_once(" it is already blocking the maximum")?;
        return any(Forbidden::Block(attacker.into()));
    }
    let act = text
        .strip_prefix("Can't find ability to activate command: ")
        .unwrap_or(text);
    let act = act.split('$').next()?.trim();
    let begins = ["Cast ", "Play ", "{", "-", "+", "Sacrifice"];
    begins
        .iter()
        .any(|b| act.starts_with(b))
        .then(|| any(Forbidden::Act(act.into())))?
}

/// `PLANE_FEEDING_GROUNDS`: the plane card "Feeding Grounds".
fn plane(k: &str) -> Option<String> {
    let want = plain_name(&k.strip_prefix("PLANE_")?.replace('_', " "));
    let cards = mtg_data::cards();
    let is = |c: &&mtg_data::scryfall::ScryfallCard| {
        c.type_line
            .as_deref()
            .is_some_and(|t| t.starts_with("Plane "))
            && plain_name(&c.name) == want
    };
    cards.iter().find(is).map(|c| c.name.to_string())
}

/// Letters and digits only, in lower case, without accents.
fn plain_name(n: &str) -> String {
    let low: String = n.chars().map(unaccented).collect();
    let keep = |c: &char| c.is_alphanumeric();
    low.to_lowercase().chars().filter(keep).collect()
}

fn unaccented(c: char) -> char {
    match c {
        'á' | 'à' | 'â' | 'ä' | 'ã' | 'å' => 'a',
        'é' | 'è' | 'ê' | 'ë' => 'e',
        'í' | 'ì' | 'î' | 'ï' => 'i',
        'ó' | 'ò' | 'ô' | 'ö' | 'õ' => 'o',
        'ú' | 'ù' | 'û' | 'ü' => 'u',
        'ñ' => 'n',
        'Á' | 'À' | 'Â' | 'Ä' | 'Å' => 'A',
        'É' | 'È' | 'Ê' | 'Ë' => 'E',
        'Í' | 'Î' => 'I',
        'Ó' | 'Ö' | 'Ô' => 'O',
        'Ú' | 'Û' | 'Ü' => 'U',
        c => c,
    }
}

/// The text with the accents our data has in cards' names (`Khârn the Betrayer`), which
/// XMage's names don't.
fn spelled(s: &str) -> String {
    use std::sync::OnceLock;
    static NAMES: OnceLock<Vec<(String, String)>> = OnceLock::new();
    let names = NAMES.get_or_init(|| {
        let faces = mtg_data::cards()
            .iter()
            .flat_map(|c| c.name.split(" // ").map(str::to_string));
        let with = faces.filter(|n| n.chars().any(|c| unaccented(c) != c));
        let mut v: Vec<_> = with
            .map(|n| (n.chars().map(unaccented).collect::<String>(), n))
            .collect();
        // (A longer name first, and none that is a card's own.)
        v.sort_by_key(|(n, _)| std::cmp::Reverse(n.len()));
        v.dedup();
        v
    });
    let mut out = s.to_string();
    for (plain, name) in names {
        let Some(i) = out.find(plain.as_str()) else {
            continue;
        };
        let word = |c: Option<char>| c.is_some_and(char::is_alphanumeric);
        let (before, after) = (&out[..i], &out[i + plain.len()..]);
        let whole = !word(before.chars().last()) && !word(after.chars().next());
        if whole && mtg_data::cards().by_name(s).is_none() {
            out = format!("{before}{name}{after}");
        }
    }
    out
}

/// What `assertAbilityCount` counts.
fn ability_kind(v: &Value) -> R<String> {
    let V::Const(class, _) = v else {
        return Err("an ability".into());
    };
    Ok(match class.as_str() {
        "SagaAbility" => "chapter".into(),
        "SimpleActivatedAbility" => "activated".into(),
        "BeginningOfUpkeepTriggeredAbility" => "\"at the beginning of your upkeep".into(),
        "WerewolfFrontTriggeredAbility" => {
            "\"at the beginning of each upkeep, if no spells were cast last turn".into()
        }
        _ => return keyword(v),
    })
}

/// The keyword ability (or the text, after a quotation mark) an XMage class stands for.
fn keyword(v: &Value) -> R<String> {
    let (class, args) = match v {
        V::Const(c, k) if k == "class" => (c, &[][..]),
        V::Obj(c, a) => (c, a.as_slice()),
        _ => return Err("an ability".into()),
    };
    let mana = match class.as_str() {
        "WhiteManaAbility" => "{W}",
        "BlueManaAbility" => "{U}",
        "BlackManaAbility" => "{B}",
        "RedManaAbility" => "{R}",
        "GreenManaAbility" => "{G}",
        "ColorlessManaAbility" => "{C}",
        "AnyColorManaAbility" => "one mana of any color",
        _ => "",
    };
    if !mana.is_empty() && args.is_empty() {
        return Ok(format!("\"{{T}}: Add {mana}."));
    }
    match (class.as_str(), args) {
        // (Whether the reminder text is shown.)
        ("MenaceAbility", [V::Bool(_)]) => return Ok("menace".into()),
        ("DealsCombatDamageToAPlayerTriggeredAbility", [V::Obj(e, n), V::Bool(false)])
            if e == "DrawCardSourceControllerEffect" && matches!(n.as_slice(), [V::Int(1)]) =>
        {
            return Ok(
                "\"whenever this permanent deals combat damage to a player, draw a card.".into(),
            )
        }
        ("SimpleManaAbility", [z, V::Obj(m, what), V::Obj(t, none)])
            if matches!(z, V::Const(c, k) if c == "Zone" && k == "BATTLEFIELD")
                && m == "Mana"
                && t == "TapSourceCost"
                && none.is_empty() =>
        {
            if let [V::Str(what)] = what.as_slice() {
                return Ok(format!("\"{{T}}: Add {what}."));
            }
        }
        ("TreasureAbility", [V::Bool(token)]) => {
            let this = if *token { "token" } else { "artifact" };
            return Ok(format!(
                "\"{{T}}, Sacrifice this {this}: Add one mana of any color."
            ));
        }
        _ => {}
    }
    let base = class.strip_suffix("Ability").unwrap_or(class);
    let mut name = String::new();
    for c in base.chars() {
        if c.is_uppercase() && !name.is_empty() {
            name.push(' ');
        }
        name.extend(c.to_lowercase());
    }
    let refused = Err(format!("the ability {class}"));
    if name == "protection" {
        return match args {
            // (From what a filter of one color lets through.)
            [V::Obj(f, all)] if f == "FilterPermanent" => match all.as_slice() {
                [V::Str(_), V::Obj(_, p)] => match p.as_slice() {
                    [V::Obj(c, a)] if c == "ColorPredicate" && a.len() == 1 => {
                        keyword(&V::Obj("ProtectionAbility".into(), a.clone()))
                    }
                    _ => refused,
                },
                _ => refused,
            },
            // (From anything.)
            [] => Ok(name),
            [c @ V::Const(..)] => Ok(format!(
                "protection from {}",
                match colors(c)?.as_str() {
                    "W" => "white",
                    "U" => "blue",
                    "B" => "black",
                    "R" => "red",
                    _ => "green",
                }
            )),
            _ => refused,
        };
    }
    let known = KeywordKind::from_name(&name).is_some()
        || name.ends_with("walk")
        || name.starts_with("hexproof from ");
    match known && args.is_empty() {
        true => Ok(name),
        false => refused,
    }
}

/// How many tests each construct stops, most first.
pub fn by_construct<'a>(refusals: impl Iterator<Item = &'a str>) -> Vec<(u32, String)> {
    let mut m: BTreeMap<String, u32> = BTreeMap::new();
    for r in refusals {
        *m.entry(r.to_string()).or_default() += 1;
    }
    let mut v: Vec<(u32, String)> = m.into_iter().map(|(k, n)| (n, k)).collect();
    v.sort_by(|a, b| b.0.cmp(&a.0).then(a.1.cmp(&b.1)));
    v
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_of_constants() {
        assert_eq!(counter("P1P1"), "+1/+1");
        assert_eq!(counter("M0M2"), "-0/-2");
        assert_eq!(counter("FIRST_STRIKE"), "first strike");
        assert_eq!(subtype("TIME_LORD"), "Time Lord");
        assert_eq!(subtype("POWER_PLANT"), "Power-Plant");
        let k = V::Obj("FirstStrikeAbility".into(), vec![]);
        assert_eq!(keyword(&k).unwrap(), "first strike");
        let green = V::Obj("GreenManaAbility".into(), vec![]);
        assert_eq!(keyword(&green).unwrap(), "\"{T}: Add {G}.");
        assert!(keyword(&V::Obj("LicidAbility".into(), vec![])).is_err());
    }

    /// Names our data has with accents, and those of planes.
    #[test]
    fn names_our_data_spells_otherwise() {
        let gilraen = mtg_data::cards()
            .iter()
            .find(|c| plain_name(&c.name) == "gilraendunedainprotector")
            .expect("the card");
        assert_eq!(spelled("Gilraen, Dunedain Protector"), &*gilraen.name);
        let cast = format!("Cast {}", gilraen.name);
        assert_eq!(spelled("Cast Gilraen, Dunedain Protector"), cast);
        assert_eq!(spelled("Cast Shock"), "Cast Shock");
        assert_eq!(plane("PLANE_FEEDING_GROUNDS").unwrap(), "Feeding Grounds");
        assert!(plane("PLANE_SHOCK").is_none());
    }

    /// Which errors are refusals the rules define; the others are left.
    #[test]
    fn what_an_expected_error_refuses() {
        let seats = ["PlayerA".to_string(), "PlayerB".to_string()];
        let what = |text: &str| refused(text, &seats).map(|r| (r.seat, r.what));
        let act = "Can't find ability to activate command: Cast Shock$target=Bear";
        let cast = Forbidden::Act("Cast Shock".into());
        assert_eq!(what(act), Some((None, cast)));
        assert_eq!(
            what("Player PlayerB must have 0 actions but found 1"),
            Some((Some(1), Forbidden::Deed))
        );
        let mode = Forbidden::Choice(Some("mode 2".into()));
        assert_eq!(what("Can't use mode: 2"), Some((None, mode)));
        assert_eq!(what("Missing something of the program's"), None);
    }

    #[test]
    fn targets_of_commands() {
        let two = ["PlayerA".to_string(), "PlayerB".to_string()];
        assert_eq!(
            targets("mode=2Some Bear^PlayerB^X=3", &two).unwrap(),
            vec![
                Target::Mode(2),
                Target::Name("Some Bear".into()),
                Target::Amount("PlayerB".into(), 3),
            ]
        );
        assert_eq!(targets("NO_TARGET", &two).unwrap(), vec![]);
        assert_eq!(choice("X=4").unwrap(), Say::Number(4));
    }

    /// A small test file in the form XMage's take, written for this test.
    const SAMPLE: &str = r#"
        package org.mage.test.sample;
        public class SampleTest extends CardTestPlayerBase {
            private static final String bolt = "Lightning Bolt";
            private void mana(int n) { addCard(Zone.BATTLEFIELD, playerA, "Mountain", n); }
            @Test
            public void damage() {
                mana(1);
                addCard(Zone.HAND, playerA, bolt);
                castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, bolt, playerB);
                setStopAt(1, PhaseStep.BEGIN_COMBAT);
                execute();
                assertLife(playerB, 20 - 3);
                assertGraveyardCount(playerA, bolt, 1);
            }
            @Test
            public void wrong() {
                setStopAt(1, PhaseStep.BEGIN_COMBAT);
                execute();
                assertLife(playerB, 19);
            }
            @Ignore
            @Test
            public void ignored() { }
        }"#;

    /// A game of two players, and one of three with commanders, set up as XMage's base classes
    /// do.
    pub(super) const DUEL: &str = r#"
        package org.mage.test.sample;
        public abstract class CardTestPlayerBase extends CardTestPlayerAPIImpl {
            protected Game createNewGameAndPlayers() {
                Game game = new TwoPlayerDuel(MultiplayerAttackOption.LEFT, RangeOfInfluence.ALL,
                    MulliganType.GAME_DEFAULT.getMulligan(0), 60, 20, 7);
                playerA = createPlayer(game, "PlayerA");
                playerB = createPlayer(game, "PlayerB");
                return game;
            }
        }"#;
    const TABLE: &str = r#"
        package org.mage.test.sample;
        public abstract class CardTestCommander3PlayersFFA extends CardTestPlayerAPIImpl {
            protected Game createNewGameAndPlayers() {
                Game game = new CommanderFreeForAll(MultiplayerAttackOption.MULTIPLE,
                    RangeOfInfluence.ONE, MulliganType.GAME_DEFAULT.getMulligan(0), 40, 7);
                playerA = createPlayer(game, "PlayerA", "one.dck");
                playerB = createPlayer(game, "PlayerB", "one.dck");
                playerC = createPlayer(game, "PlayerC", "one.dck");
                return game;
            }
        }"#;
    const AT_THE_TABLE: &str = r#"
        package org.mage.test.sample;
        public class TableTest extends CardTestCommander3PlayersFFA {
            @Test
            public void night() {
                currentGame.setDaytime(false);
                playerA.getLibrary().clear();
                addCard(Zone.LIBRARY, playerA, "Swamp");
                addCard(Zone.HAND, playerA, "Outland Liberator");
                addCard(Zone.BATTLEFIELD, playerA, "Forest", 2);
                castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Outland Liberator");
                setChoice(playerA, CHOICE_SKIP);
                setStopAt(1, PhaseStep.BEGIN_COMBAT);
                execute();
                assertPermanentCount(playerA, "Frenzied Trapbreaker", 1);
                assertCommandZoneCount(playerC, "Isamaru, Hound of Konda", 1);
                assertHandCount(playerA, "Swamp", 1);
                assertLibraryCount(playerA, 0);
                assertLife(playerB, currentGame.getStartingLife() - 1);
            }
        }"#;

    /// These files as a checkout.
    pub(super) fn sample(name: &str, files: &[(&str, &str)]) -> Source {
        let dir = std::env::temp_dir().join(format!("scenario-{name}-{}", std::process::id()));
        let at = dir.join("Mage.Tests/src/test/java/org/mage/test/sample");
        std::fs::create_dir_all(&at).unwrap();
        for (f, text) in files {
            std::fs::write(at.join(f), text).unwrap();
        }
        let src = Source::read(&dir);
        std::fs::remove_dir_all(&dir).unwrap();
        src.unwrap()
    }

    /// Turns go from the first player to the last one created; the commanders are the decks'
    /// sideboards.
    #[test]
    fn a_table_with_commanders() {
        let mut src = sample(
            "table",
            &[
                ("CardTestCommander3PlayersFFA.java", TABLE),
                ("TableTest.java", AT_THE_TABLE),
            ],
        );
        let id = src.tests[0].clone();
        assert!(src.translate(&id).is_err(), "no deck");
        let dir = std::env::temp_dir().join(format!("scenario-deck-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(
            dir.join("one.dck"),
            "NAME:One\n40 [XYZ:1] Plains\nSB: 1 [XYZ:2] Isamaru, Hound of Konda\n",
        )
        .unwrap();
        src.decks = dir.clone();
        let s = src.translate(&id);
        std::fs::remove_dir_all(&dir).unwrap();
        let s = s.unwrap();
        let names: Vec<&str> = s.seats.iter().map(|x| x.name.as_str()).collect();
        assert_eq!(names, ["PlayerA", "PlayerC", "PlayerB"]);
        assert!(s.table.commander && s.table.attack == Attack::Any);
        assert_eq!(s.table.range, Some(1));
        assert_eq!(s.seats[2].library[0].count, 40);
        let o = crate::scenario::run::play(&s, Default::default()).unwrap();
        assert_eq!(o.failures, ["P2 life: expected 39, got 40"]);
    }

    #[test]
    fn a_test_is_translated_and_played() {
        let src = sample(
            "sample",
            &[
                ("CardTestPlayerBase.java", DUEL),
                ("SampleTest.java", SAMPLE),
            ],
        );
        let ids: Vec<&str> = src.tests.iter().map(|t| t.id.as_str()).collect();
        assert_eq!(
            ids,
            [
                "sample/SampleTest#damage",
                "sample/SampleTest#ignored",
                "sample/SampleTest#wrong"
            ]
        );
        assert!(src.translate(&src.tests[1]).is_err());
        let play = |i: usize| {
            let s = src.translate(&src.tests[i]).unwrap();
            // The scenario survives being written as JSON.
            let s: Scenario = serde_json::from_str(&serde_json::to_string(&s).unwrap()).unwrap();
            crate::scenario::run::play(&s, Default::default())
                .unwrap()
                .failures
        };
        assert_eq!(play(0), Vec::<String>::new());
        assert_eq!(play(2), ["P1 life: expected 19, got 20"]);
    }
}
