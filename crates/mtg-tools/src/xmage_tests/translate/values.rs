//! Values of the game in a test: `getPermanent("X", playerA).isTapped()`, a loop over
//! `currentGame.getBattlefield()`, the code `runCode` runs at a step. Nothing is played as a
//! test is read, so what such a call gives is a value the scenario works out later
//! ([`Expr`]), and an `if` or a loop over one is a step of the scenario's ([`Code`]).
//!
//! What a variable holds is kept where the test sets it: the game goes on. What each method
//! gives was read from XMage's classes of cards, permanents, players and the game.

use super::{
    ability_kind, colors, counter, keyword, kind, step, subtype, words, zone, Flow, Interp, Value,
    Value as V, R,
};
use crate::scenario::code::{Attr, Cmp, Code, Expr, How, Of};
use crate::scenario::{Act, Op};
use crate::xmage_tests::java::{Expr as Java, Stmt};
use std::collections::HashMap;

/// What a value of the game is, as far as the methods it has go.
#[derive(Clone, Debug, PartialEq)]
pub enum Ty {
    /// An object, or what isn't known.
    Any,
    Bool,
    Int,
    Text,
    Object,
    Player,
    /// A power or toughness.
    Number,
    /// An object's or a player's counters: the value is the object or player.
    Counters,
    Colors,
    Pool,
    /// An object's abilities: the value is the object.
    Abilities,
    Ability,
    List(Box<Ty>),
    Set(Box<Ty>),
    /// What may be nothing.
    Maybe(Box<Ty>),
    /// What an ability says.
    Rule,
    /// A mana cost: the value is its text.
    Cost,
    /// A dungeon's room: the value is its name.
    Room,
    /// An attacking creature with what blocks it.
    Group,
}

/// The variables a scenario keeps, and those of its loops.
const KEPT: &str = "kept ";
const EACH: &str = "each ";
/// Where a frame has the variable for what it returns, if that depends on the game.
const RETURNED: &str = " returned";

fn sym(e: Expr, ty: Ty) -> Value {
    V::Sym(e, ty)
}

fn var(n: &str) -> Expr {
    Expr::Var(n.to_string())
}

fn text(s: impl Into<String>) -> Box<Expr> {
    Box::new(Expr::Text(s.into()))
}

fn more_than(n: i64, e: Expr) -> Expr {
    Expr::Compare(Cmp::Less, Box::new(Expr::Int(n)), Box::new(e))
}

fn both(a: Expr, b: Expr) -> Expr {
    Expr::And(Box::new(a), Box::new(b))
}

fn is_nothing(e: Expr) -> Expr {
    e.same(Expr::Nothing)
}

impl Interp<'_> {
    fn fresh(&mut self, kind: &str) -> String {
        self.named += 1;
        format!("{kind}{}", self.named)
    }

    /// A step of the scenario's code, where the test is.
    pub(super) fn emit(&mut self, c: Code) -> R<()> {
        if self.pure > 0 {
            return Err("steps inside a value".into());
        }
        if let Some(b) = self.code.last_mut() {
            b.push(c);
            return Ok(());
        }
        if !self.ops.iter().any(|o| matches!(o, Op::Run { .. })) {
            return Err("a value of the game before it begins".into());
        }
        self.ops.push(Op::Code(c));
        Ok(())
    }

    pub(super) fn purely<T>(&mut self, f: impl FnOnce(&mut Self) -> R<T>) -> R<T> {
        self.pure += 1;
        let r = f(self);
        self.pure -= 1;
        r
    }

    /// The code `f` writes.
    fn capture<T>(&mut self, f: impl FnOnce(&mut Self) -> R<T>) -> R<(T, Vec<Code>)> {
        self.code.push(vec![]);
        let n = self.ops.len();
        let r = f(self);
        let code = self.code.pop().unwrap_or_default();
        let r = r?;
        if self.ops.len() != n {
            self.ops.truncate(n);
            return Err("an action that depends on the game".into());
        }
        Ok((r, code))
    }

    /// The value as the scenario says it.
    pub(super) fn to_expr(&self, v: &Value) -> R<Expr> {
        Ok(match v {
            V::Sym(e, _) => e.clone(),
            V::Null => Expr::Nothing,
            V::Int(n) => Expr::Int(*n),
            V::Bool(b) => Expr::Bool(*b),
            V::Str(s) => Expr::Text(s.clone()),
            V::Player(p) => Expr::Seat(*p),
            V::List(l) => {
                let l: R<_> = l.iter().map(|x| self.to_expr(x)).collect();
                Expr::List(l?)
            }
            V::Const(c, k) => Expr::Text(match c.as_str() {
                "SubType" => subtype(k),
                "CardType" | "SuperType" => words(k),
                "CounterType" => counter(k),
                "ObjectColor" => colors(v)?,
                "Zone" => match zone(k) {
                    Some(_) if k == "EXILED" => "exile".into(),
                    Some(_) => k.to_lowercase(),
                    None if k == "STACK" => "stack".into(),
                    None => return Err(format!("Zone.{k}")),
                },
                "PhaseStep" => match step(k) {
                    Some(s) => format!("{s:?}"),
                    None => return Err(format!("PhaseStep.{k}")),
                },
                _ => return Err(format!("the value {c}.{k}")),
            }),
            V::Obj(c, _) if c == "ObjectColor" => {
                let c = colors(v)?;
                let in_order = "WUBRG".chars().filter(|x| c.contains(*x));
                Expr::Text(in_order.collect())
            }
            _ => return Err(format!("{} in a value of the game", kind(v))),
        })
    }

    pub(super) fn ty(&self, v: &Value) -> Ty {
        match v {
            V::Sym(_, t) => t.clone(),
            V::Int(_) => Ty::Int,
            V::Bool(_) => Ty::Bool,
            V::Str(_) | V::Const(..) => Ty::Text,
            V::Player(_) => Ty::Player,
            V::List(l) => Ty::List(Box::new(l.first().map_or(Ty::Any, |x| self.ty(x)))),
            _ => Ty::Any,
        }
    }

    /// What a variable holds: worked out where it's set.
    pub(super) fn bind(&mut self, v: Value) -> R<Value> {
        if self.pure > 0 {
            return Ok(v);
        }
        Ok(match v {
            V::Sym(e, t) => {
                let n = self.fresh(KEPT);
                if let Expr::Permanent(name, _) = &e {
                    self.by_name.insert(n.clone(), name.clone());
                }
                self.emit(Code::Keep(n.clone(), e))?;
                sym(Expr::Var(n), t)
            }
            V::List(l) if l.iter().any(|x| matches!(x, V::Sym(..) | V::List(_))) => {
                let l: R<_> = l.into_iter().map(|x| self.bind(x)).collect();
                V::List(l?)
            }
            v => v,
        })
    }

    /// The variable of the scenario's that a value is, if it is one a test's variable has for
    /// itself.
    fn kept(v: &Value) -> Option<&str> {
        match v {
            V::Sym(Expr::Var(n), _) if n.starts_with(KEPT) => Some(n),
            _ => None,
        }
    }

    /// Sets a variable of the test that holds `old`: what's kept for it changes. `None` if
    /// that isn't how it is kept. `outer`: it's from outside an `if` or a loop that depends
    /// on the game.
    pub(super) fn reassign(&mut self, name: &str, old: &Value, v: Value, outer: bool) -> R<Value> {
        if let (Some(n), 0) = (Self::kept(old), self.pure) {
            let n = n.to_string();
            let e = self.to_expr(&v)?;
            self.by_name.remove(&n);
            self.emit(Code::Keep(n.clone(), e))?;
            let (old, new) = (self.ty(old), self.ty(&v));
            return Ok(sym(Expr::Var(n), if old == Ty::Any { new } else { old }));
        }
        if outer {
            return Err(format!("changing {name} where the game says whether"));
        }
        self.bind(v)
    }

    /// Whether a variable of the scope with that index is from outside the innermost `if` or
    /// loop that depends on the game.
    pub(super) fn is_outer(&self, scope: usize) -> bool {
        self.base
            .last()
            .is_some_and(|(f, s)| *f == self.frames.len() && scope < *s)
    }

    /// Before an `if` or a loop that depends on the game: what it may change is kept by the
    /// scenario.
    fn lift(&mut self, s: &[&Stmt], e: &[Java]) -> R<()> {
        let mut names = Vec::new();
        s.iter().for_each(|s| changed(s, &mut names));
        e.iter().for_each(|e| changed_by(e, &mut names));
        names.sort();
        names.dedup();
        for n in names {
            let scopes = self.scopes();
            let local = scopes.iter().rposition(|s| s.contains_key(&n));
            let own = || {
                self.chain
                    .iter()
                    .any(|c| c.fields.iter().any(|f| f.name == n))
            };
            if local.is_none() && !own() {
                continue;
            }
            let v = self.name(&n)?;
            let Ok(e) = self.to_expr(&v) else {
                continue;
            };
            if Self::kept(&v).is_some() {
                continue;
            }
            let v = self.bind(sym(e, self.ty(&v)))?;
            match local {
                Some(i) => drop(self.scopes()[i].insert(n, v)),
                None => drop(self.fields.insert(n, v)),
            }
        }
        Ok(())
    }

    /// Runs part of an `if` or a loop that depends on the game.
    fn branch(
        &mut self,
        looped: bool,
        f: impl FnOnce(&mut Self) -> R<Flow>,
    ) -> R<(Vec<Code>, Flow)> {
        let at = (self.frames.len(), self.scopes().len());
        self.base.push(at);
        if looped {
            self.loops.push(true);
        }
        let r = self.capture(|me| {
            let f = f(me)?;
            match &f {
                Flow::Next => {}
                Flow::Break | Flow::Continue => {
                    if me.loops.last() != Some(&true) {
                        return Err("a jump out of a loop where the game says whether".into());
                    }
                    me.emit(match f {
                        Flow::Break => Code::Break,
                        _ => Code::Continue,
                    })?;
                }
                Flow::Return(v) => {
                    me.returns(v)?;
                    me.emit(Code::Leave)?;
                }
            }
            Ok(f)
        });
        self.base.pop();
        if looped {
            self.loops.pop();
        }
        r.map(|(f, c)| (c, f))
    }

    /// Keeps what the method the test is in returns.
    fn returns(&mut self, v: &Value) -> R<()> {
        let old = self.scopes()[0].get(RETURNED).cloned();
        if matches!(v, V::Unit) {
            if old.is_none() {
                self.scopes()[0].insert(RETURNED.into(), V::Unit);
            }
            return Ok(());
        }
        let n = match old.as_ref().and_then(|o| Self::kept(o)) {
            Some(n) => n.to_string(),
            None => self.fresh(KEPT),
        };
        let e = self.to_expr(v)?;
        if e != Expr::Var(n.clone()) {
            self.emit(Code::Keep(n.clone(), e))?;
        }
        let ty = match old {
            Some(V::Sym(_, t)) if t != Ty::Any => t,
            _ => self.ty(v),
        };
        self.scopes()[0].insert(RETURNED.into(), sym(Expr::Var(n), ty));
        Ok(())
    }

    /// The test class has an interface (or class) inside with a method of that name.
    pub(super) fn in_an_interface(&self, n: &str) -> bool {
        let nested = self.chain.iter().flat_map(|c| &c.nested);
        nested.flat_map(|c| &c.methods).any(|m| m.name == n)
    }

    /// Whether the game says if this point of the test is reached.
    pub(super) fn is_conditional(&self) -> bool {
        let returned = |f: &Vec<HashMap<String, Value>>| f[0].contains_key(RETURNED);
        !self.code.is_empty() || self.frames.iter().any(returned)
    }

    /// Where the test's code is, for [`Interp::returned`].
    pub(super) fn mark(&self) -> usize {
        self.code.last().map_or(self.ops.len(), Vec::len)
    }

    /// What a method gives that ended with `f`, its frame still there: if it returned from
    /// where the game says whether, the rest of it isn't done then.
    pub(super) fn returned(&mut self, from: usize, f: Flow) -> R<Value> {
        let Some(r) = self.scopes()[0].get(RETURNED).cloned() else {
            return Ok(match f {
                Flow::Return(v) => v,
                _ => V::Unit,
            });
        };
        if let Flow::Return(v) = &f {
            self.returns(v)?;
        }
        let r = self.scopes()[0].get(RETURNED).cloned().unwrap_or(r);
        let scope = match self.code.last_mut() {
            Some(b) => b.split_off(from),
            None => {
                let steps = self.ops.split_off(from).into_iter();
                let steps = steps.map(|o| match o {
                    Op::Code(c) => Ok(c),
                    Op::Check(c) => Ok(Code::Check(c)),
                    _ => Err("an action that depends on the game".to_string()),
                });
                steps.collect::<R<_>>()?
            }
        };
        self.emit(Code::Scope(scope))?;
        Ok(r)
    }

    pub(super) fn when(&mut self, so: Expr, a: &Stmt, b: Option<&Stmt>) -> R<Flow> {
        let all: Vec<&Stmt> = [Some(a), b].into_iter().flatten().collect();
        self.lift(&all, &[])?;
        let (x, fx) = self.branch(false, |me| me.stmt(a))?;
        let (y, fy) = match b {
            Some(b) => self.branch(false, |me| me.stmt(b))?,
            None => (vec![], Flow::Next),
        };
        self.emit(Code::If(so, x, y))?;
        // (Nothing comes after both returned.)
        if let (Flow::Return(_), Flow::Return(_)) = (fx, fy) {
            let r = self.scopes()[0].get(RETURNED).cloned();
            return Ok(Flow::Return(r.unwrap_or(V::Unit)));
        }
        Ok(Flow::Next)
    }

    pub(super) fn for_each(&mut self, name: &str, of: Value, body: &Stmt) -> R<Flow> {
        let V::Sym(of, ty) = of else {
            return Err("a loop over something that isn't a list".into());
        };
        let (of, ty) = match ty {
            Ty::Abilities => (all_abilities(of), Ty::List(Box::new(Ty::Ability))),
            t => (of, t),
        };
        let (Ty::List(item) | Ty::Set(item)) = ty else {
            return Err("a loop over something that isn't a list".into());
        };
        self.lift(&[body], &[])?;
        let v = self.fresh(EACH);
        let x = sym(var(&v), *item);
        let (body, _) = self.branch(true, |me| {
            me.scopes().push(HashMap::from([(name.to_string(), x)]));
            let r = me.stmt(body);
            me.scopes().pop();
            r
        })?;
        self.emit(Code::Each { of, var: v, body })?;
        Ok(Flow::Next)
    }

    /// A loop that goes on as long as the game says so.
    pub(super) fn as_long_as(&mut self, so: &Java, step: &[Java], body: &Stmt) -> R<Flow> {
        self.lift(&[body], step)?;
        let so = self.purely(|me| me.expr(so))?;
        let so = self.to_expr(&so)?;
        let (body, _) = self.branch(true, |me| me.stmt(body))?;
        let (step, _) = self.branch(true, |me| {
            me.exprs(step)?;
            Ok(Flow::Next)
        })?;
        self.emit(Code::While { so, body, step })?;
        Ok(Flow::Next)
    }

    /// `runCode("what", turn, step, player, (info, player, game) -> ...)`.
    pub(super) fn run_code(&mut self, args: &[Value]) -> R<Value> {
        let [info, V::Int(turn), V::Const(_, s), V::Player(p), f] = args else {
            return Err("runCode with other arguments".into());
        };
        let st = step(s).ok_or_else(|| format!("PhaseStep.{s}"))?;
        let with = vec![info.clone(), V::Player(*p), V::Game("")];
        let (_, code) = self.capture(|me| me.apply(f, with))?;
        self.act(*p, *turn, st, Act::Code(code))
    }

    // ------------------------------------------------------------------
    // Expressions
    // ------------------------------------------------------------------

    pub(super) fn apply(&mut self, f: &Value, args: Vec<Value>) -> R<Value> {
        match f {
            V::Lambda(..) => self.lambda(f, args),
            V::Bound(v, n) => self.value_call((**v).clone(), n, args),
            V::Method(c, n) if matches!(c.as_str(), "Objects" | "CardUtil" | "Integer") => {
                self.static_call(c, n, args)
            }
            V::Method(c, n) => {
                let mut args = args.into_iter();
                let first = args.next().ok_or("a method reference without a value")?;
                match n.as_str() {
                    "isInstance" => self.instance_of(&first, c),
                    "cast" => Ok(first),
                    _ => self.value_call(first, n, args.collect()),
                }
            }
            _ => Err("a call of something that isn't a lambda".into()),
        }
    }

    /// The condition or value `f` makes of something of that type.
    fn by(&mut self, f: &Value, ty: &Ty) -> R<(String, Box<Expr>, Ty)> {
        let v = self.fresh(EACH);
        let x = sym(var(&v), ty.clone());
        let r = self.purely(|me| me.apply(f, vec![x]))?;
        let e = self.to_expr(&r)?;
        Ok((v, Box::new(e), self.ty(&r)))
    }

    fn each(&mut self, of: Expr, ty: &Ty, how: How, f: &Value) -> R<(Expr, Ty)> {
        let (v, by, t) = self.by(f, ty)?;
        let of = Box::new(of);
        Ok((
            Expr::Each {
                of,
                var: v,
                how,
                by,
            },
            t,
        ))
    }

    pub(super) fn instance_of(&mut self, v: &Value, class: &str) -> R<Value> {
        let V::Sym(e, ty) = v else {
            return match v {
                V::Null => Ok(V::Bool(false)),
                V::Thrown => Ok(V::Bool(true)),
                _ => Err(format!("instanceof {class}")),
            };
        };
        let is = match (ty, class) {
            (Ty::Any | Ty::Object | Ty::Maybe(_), "PermanentToken" | "Token") => {
                e.clone().of(Attr::Token)
            }
            (Ty::Any | Ty::Object | Ty::Maybe(_), "Spell") => e.clone().of(Attr::Spell),
            (Ty::Any | Ty::Object | Ty::Maybe(_), "Permanent") => e.clone().of(Attr::Permanent),
            (Ty::Any | Ty::Object | Ty::Maybe(_), "Dungeon") => {
                e.clone().of(Attr::Is("Dungeon".into()))
            }
            (Ty::Any | Ty::Object | Ty::Maybe(_), "StackAbility") => {
                let on = e.clone().of(Attr::Zone).same(*text("stack"));
                both(on, e.clone().of(Attr::Spell).negated())
            }
            (Ty::Ability, "MageSingleton" | "Ability") => {
                return Err(format!("instanceof {class}"))
            }
            (Ty::Ability, _) => {
                let k = ability_kind(&V::Const(class.to_string(), "class".into()))?;
                return Ok(sym(e.clone().of(Attr::OfKind(k)), Ty::Bool));
            }
            (Ty::Maybe(t), _) if **t == Ty::Ability => {
                let k = ability_kind(&V::Const(class.to_string(), "class".into()))?;
                e.clone().of(Attr::OfKind(k))
            }
            _ => return Err(format!("instanceof {class}")),
        };
        let there = is_nothing(e.clone()).negated();
        Ok(sym(both(there, is), Ty::Bool))
    }

    /// An operator of values of which the game says at least one.
    pub(super) fn operator(&mut self, op: &str, a: &Value, b: &Value) -> R<Value> {
        for (r, t) in [(a, b), (b, a)] {
            if let (V::Sym(e, Ty::Rule), V::Str(t), "==" | "!=") = (r, t, op) {
                let is = e.clone().of(Attr::Reads('=', t.clone()));
                return Ok(sym(if op == "==" { is } else { is.negated() }, Ty::Bool));
            }
        }
        // (A text made of them: of what has one.)
        if op == "+"
            && [a, b]
                .iter()
                .any(|x| matches!(x, V::Str(_) | V::Sym(_, Ty::Text)))
        {
            return Ok(sym(
                Expr::Joined(vec![self.to_expr(a)?, self.to_expr(b)?]),
                Ty::Text,
            ));
        }
        match (op, a, b) {
            ("&&", V::Bool(true), x) | ("&&", x, V::Bool(true)) => return Ok(x.clone()),
            ("||", V::Bool(false), x) | ("||", x, V::Bool(false)) => return Ok(x.clone()),
            _ => {}
        }
        let (x, y) = (Box::new(self.to_expr(a)?), Box::new(self.to_expr(b)?));
        let (e, t) = match op {
            "&&" => (Expr::And(x, y), Ty::Bool),
            "||" => (Expr::Or(x, y), Ty::Bool),
            "==" => (Expr::Compare(Cmp::Same, x, y), Ty::Bool),
            "!=" => (Expr::Compare(Cmp::Same, x, y).negated(), Ty::Bool),
            "<" => (Expr::Compare(Cmp::Less, x, y), Ty::Bool),
            ">" => (Expr::Compare(Cmp::Less, y, x), Ty::Bool),
            "<=" => (Expr::Compare(Cmp::AtMost, x, y), Ty::Bool),
            ">=" => (Expr::Compare(Cmp::AtMost, y, x), Ty::Bool),
            "+" | "-" | "*" | "/" | "%" => {
                let c = op.chars().next().unwrap_or('+');
                (Expr::Math(c, x, y), Ty::Int)
            }
            _ => return Err(format!("the operator {op} of values of the game")),
        };
        Ok(sym(e, t))
    }

    /// The right side of `a && b`, `a || b` or a `c ? a : b` the game decides: looked at only
    /// if it matters.
    pub(super) fn later(&mut self, e: &Java) -> R<Value> {
        self.purely(|me| me.expr(e))
    }

    pub(super) fn choose(&mut self, so: Expr, a: &Java, b: &Java) -> R<Value> {
        let (a, b) = (self.later(a)?, self.later(b)?);
        let t = match self.ty(&a) {
            Ty::Any => self.ty(&b),
            t => t,
        };
        let (a, b) = (Box::new(self.to_expr(&a)?), Box::new(self.to_expr(&b)?));
        Ok(sym(Expr::If(Box::new(so), a, b), t))
    }

    // ------------------------------------------------------------------
    // What the test expects
    // ------------------------------------------------------------------

    /// An assertion about a value of the game; `None` if it isn't one.
    pub(super) fn expected(&mut self, n: &str, args: &[Value]) -> R<Option<Value>> {
        let of_game = |v: &Value| match v {
            V::Sym(..) => true,
            V::List(l) => l.iter().any(|x| matches!(x, V::Sym(..))),
            _ => false,
        };
        if !args.iter().any(of_game) {
            return Ok(None);
        }
        let one = |args: &[Value]| -> R<(Value, String)> {
            Ok(match args {
                [x] => (x.clone(), String::new()),
                // (The message first, or in newer tests last.)
                [V::Str(m), x] | [x, V::Str(m)] => (x.clone(), m.clone()),
                [V::Sym(_, Ty::Text), x] | [x, V::Sym(_, Ty::Text)] => (x.clone(), String::new()),
                _ => return Err(format!("{n} with other arguments")),
            })
        };
        let (e, what) = match n {
            "assertTrue" | "assertFalse" => {
                let (x, what) = one(args)?;
                let x = self.to_expr(&x)?;
                (if n == "assertTrue" { x } else { x.negated() }, what)
            }
            "assertNull" | "assertNotNull" => {
                let (x, what) = one(args)?;
                let x = is_nothing(self.to_expr(&x)?);
                (if n == "assertNull" { x } else { x.negated() }, what)
            }
            "assertEquals" | "assertNotEquals" | "assertSame" | "assertNotSame"
            | "assertArrayEquals" => {
                let (a, b, what) = match args {
                    [a, b] => (a, b, String::new()),
                    [V::Str(m), a, b] => (a, b, m.clone()),
                    [V::Sym(_, Ty::Text), a, b] if !matches!(b, V::Str(_)) => (a, b, String::new()),
                    [a, b, V::Str(m)] => (a, b, m.clone()),
                    _ => return Err(format!("{n} with other arguments")),
                };
                let sets = [a, b].iter().any(|x| matches!(x, V::Sym(_, Ty::Set(_))));
                let cmp = if sets { Cmp::SameSet } else { Cmp::Same };
                let (a, b) = (self.to_expr(a)?, self.to_expr(b)?);
                let e = Expr::Compare(cmp, Box::new(a), Box::new(b));
                (if n.contains("Not") { e.negated() } else { e }, what)
            }
            _ => return Ok(None),
        };
        self.emit(Code::Expect(e, what))?;
        Ok(Some(V::Unit))
    }

    // ------------------------------------------------------------------
    // The game's methods
    // ------------------------------------------------------------------

    /// `getPermanent("X", player)`.
    pub(super) fn permanent(&mut self, args: &[Value]) -> R<Value> {
        let (V::Str(name), of) = (match args {
            [n] => (n, None),
            [n, V::Null] => (n, None),
            [n, p] => (n, Some(Box::new(self.to_expr(p)?))),
            _ => return Err("getPermanent with other arguments".into()),
        }) else {
            return Err("getPermanent with other arguments".into());
        };
        Ok(sym(Expr::Permanent(super::object(name)?, of), Ty::Object))
    }

    /// Permanents as a filter of XMage's picks them, or those of a player or a card type.
    fn picked(&self, args: &[Value]) -> R<Expr> {
        let mut all = Expr::Game(Of::Battlefield);
        let is_player = |a: &Value| matches!(a, V::Player(_) | V::Sym(_, Ty::Player));
        for a in args {
            let x = Expr::Var("each permanent".into());
            let is = |t: &str| -> R<Expr> { Ok(x.clone().of(Attr::Is(t.into()))) };
            let by = match a {
                V::Player(_) | V::Sym(_, Ty::Player) => {
                    x.clone().of(Attr::Controller).same(self.to_expr(a)?)
                }
                V::Const(c, k) if c == "CardType" => is(&words(k))?,
                V::Const(c, k) if c == "StaticFilters" => match k.as_str() {
                    "FILTER_PERMANENT" => continue,
                    "FILTER_PERMANENT_CREATURE" | "FILTER_PERMANENT_CREATURES" => is("Creature")?,
                    "FILTER_LAND" | "FILTER_LANDS" => is("Land")?,
                    "FILTER_CONTROLLED_PERMANENT_LAND" if args.iter().any(is_player) => is("Land")?,
                    "FILTER_PERMANENT_ARTIFACT" => is("Artifact")?,
                    "FILTER_PERMANENT_ENCHANTMENT" => is("Enchantment")?,
                    "FILTER_PERMANENT_PLANESWALKER" => is("Planeswalker")?,
                    _ => return Err(format!("StaticFilters.{k}")),
                },
                V::Obj(c, a) if a.is_empty() => match c.as_str() {
                    "FilterPermanent" => continue,
                    "FilterCreaturePermanent" => is("Creature")?,
                    "FilterLandPermanent" => is("Land")?,
                    "FilterArtifactPermanent" => is("Artifact")?,
                    "FilterPlaneswalkerPermanent" => is("Planeswalker")?,
                    _ => return Err(format!("the filter {c}")),
                },
                _ => return Err(format!("permanents by {}", kind(a))),
            };
            all = Expr::Each {
                of: Box::new(all),
                var: "each permanent".into(),
                how: How::Filter,
                by: Box::new(by),
            };
        }
        Ok(all)
    }

    /// A method of the game (`""`, or its state) or of a part of it.
    pub(super) fn game_call(&mut self, part: &str, n: &str, args: Vec<Value>) -> R<Value> {
        // (Most take the game as an argument.)
        let args: Vec<Value> = args
            .into_iter()
            .filter(|a| !matches!(a, V::Game("")))
            .collect();
        let objects = || Ty::List(Box::new(Ty::Object));
        let of = |w: Of| Expr::Game(w);
        let owned = |e: Expr, p: Expr| Expr::Each {
            of: Box::new(e),
            var: "each card".into(),
            how: How::Filter,
            by: Box::new(Expr::Var("each card".into()).of(Attr::Owner).same(p)),
        };
        Ok(match (part, n, args.as_slice()) {
            ("", "getState", []) => V::Game(""),
            ("", "getBattlefield", []) => V::Game("battlefield"),
            ("", "getExile", []) => V::Game("exile"),
            ("", "getStack", []) => sym(of(Of::Stack), objects()),
            ("", "getCombat", []) => V::Game("combat"),
            ("", "getPlayer", [p]) => p.clone(),
            ("", "getPermanent", [x]) => {
                let e = self.to_expr(x)?;
                let on = both(
                    is_nothing(e.clone()).negated(),
                    e.clone().of(Attr::Permanent),
                );
                sym(
                    Expr::If(Box::new(on), Box::new(e), Box::new(Expr::Nothing)),
                    Ty::Maybe(Box::new(Ty::Object)),
                )
            }
            ("", "getCard", [x]) => sym(self.to_expr(x)?, Ty::Object),
            ("", "getCommand", []) => sym(of(Of::Command), objects()),
            ("", "getTurnNum", []) => sym(of(Of::Turn), Ty::Int),
            ("", "isExtraTurn", []) => sym(of(Of::ExtraTurn), Ty::Bool),
            ("", "getTurnStepType", []) => sym(of(Of::Step), Ty::Text),
            ("", "getActivePlayerId", []) => sym(of(Of::Active), Ty::Player),
            ("", "isActivePlayer", [p]) => {
                let p = self.to_expr(p)?;
                sym(of(Of::Active).same(p), Ty::Bool)
            }
            ("", "getMonarchId", []) => sym(of(Of::Monarch), Ty::Maybe(Box::new(Ty::Player))),
            ("", "getInitiativeId", []) => sym(of(Of::Initiative), Ty::Maybe(Box::new(Ty::Player))),
            ("", "hasDayNight", []) => sym(is_nothing(of(Of::Day)).negated(), Ty::Bool),
            ("", "checkDayNight", [V::Bool(day)]) => {
                sym(of(Of::Day).same(Expr::Bool(*day)), Ty::Bool)
            }
            ("", "hasEnded", []) => sym(of(Of::Over), Ty::Bool),
            ("", "isADraw", []) => sym(of(Of::Draw), Ty::Bool),
            ("", "getCards", []) => sym(of(Of::Cards), objects()),
            ("", "setDaytime", [V::Bool(day)]) if !self.code.is_empty() => {
                self.emit(Code::Day(*day))?;
                V::Unit
            }
            ("", "getZone", [x]) => sym(self.to_expr(x)?.of(Attr::Zone), Ty::Text),
            ("combat", "getAttackers", []) => sym(of(Of::Attackers), Ty::Set(Box::new(Ty::Object))),
            ("combat", "getBlockers", []) => sym(of(Of::Blocking), Ty::Set(Box::new(Ty::Object))),
            ("combat", "getGroups", []) => sym(of(Of::Attackers), Ty::List(Box::new(Ty::Group))),
            ("combat", "findGroup", [x]) => sym(self.to_expr(x)?, Ty::Group),
            ("combat", "getDefenderId", [x]) => sym(
                self.to_expr(x)?.of(Attr::Defender),
                Ty::Maybe(Box::new(Ty::Any)),
            ),
            (
                "battlefield",
                "getAllActivePermanents" | "getAllPermanents" | "getActivePermanents",
                v,
            ) => {
                // (Those in a player's range of influence: all, unless it's limited.)
                let v = match (n, v) {
                    // (A filter of what "you control": that player.)
                    ("getActivePermanents", [V::Const(c, k), V::Player(_)])
                        if c == "StaticFilters" && k.contains("_CONTROLLED_") =>
                    {
                        &args[..]
                    }
                    ("getActivePermanents", [f @ .., V::Player(_)]) if self.unlimited => f,
                    ("getActivePermanents", _) => {
                        return Err("permanents in range of a player".into())
                    }
                    (_, v) => v,
                };
                sym(self.picked(v)?, objects())
            }
            ("battlefield", "countAll", v) => sym(self.picked(v)?.of(Attr::Size), Ty::Int),
            ("exile", "getAllCards", []) => sym(of(Of::Exile), objects()),
            ("exile", "getAllCards" | "getCardsOwned", [p]) => {
                let p = self.to_expr(p)?;
                sym(owned(of(Of::Exile), p), objects())
            }
            ("exile", "getCardsInRange", [V::Player(_)]) if self.unlimited => {
                sym(of(Of::Exile), objects())
            }
            ("", _, _) => return Err(format!("currentGame.{n}")),
            (p, _, _) => return Err(format!("the method {n} of the game's {p}")),
        })
    }

    /// A method of a value of the game.
    pub(super) fn sym_call(&mut self, e: Expr, ty: Ty, n: &str, args: Vec<Value>) -> R<Value> {
        let args: Vec<Value> = args
            .into_iter()
            .filter(|a| !matches!(a, V::Game("")))
            .collect();
        let refused = || Err(format!("the method {n} of {}", named(&ty)));
        // What any value has.
        match (n, args.as_slice()) {
            ("equals", [x]) => {
                let sets = matches!(ty, Ty::Set(_)) || matches!(self.ty(x), Ty::Set(_));
                let cmp = if sets { Cmp::SameSet } else { Cmp::Same };
                let x = self.to_expr(x)?;
                return Ok(sym(Expr::Compare(cmp, Box::new(e), Box::new(x)), Ty::Bool));
            }
            ("toString", [])
                if matches!(
                    ty,
                    Ty::Text | Ty::Int | Ty::Number | Ty::Colors | Ty::Bool | Ty::List(_)
                ) =>
            {
                return Ok(sym(e.of(Attr::Shown), Ty::Text));
            }
            _ => {}
        }
        match ty.clone() {
            Ty::Any | Ty::Object => self.object_call(e, &ty, n, &args),
            Ty::Player => self.player_call(e, n, &args),
            Ty::List(t) | Ty::Set(t) => self.list_call(e, &ty, &t, n, &args),
            Ty::Maybe(t) => match (n, args.as_slice()) {
                ("orElse", [V::Null]) => Ok(sym(e, Ty::Maybe(t))),
                ("isPresent", []) => Ok(sym(is_nothing(e).negated(), Ty::Bool)),
                ("isEmpty", []) if *t == Ty::Object => Ok(sym(is_nothing(e), Ty::Bool)),
                ("get" | "orElseThrow", _) => Ok(sym(e, *t)),
                ("map", [f]) => {
                    let r = self.purely(|me| me.apply(f, vec![sym(e.clone(), (*t).clone())]))?;
                    let ty = self.ty(&r);
                    let r = Box::new(self.to_expr(&r)?);
                    let nothing = Box::new(is_nothing(e));
                    Ok(sym(
                        Expr::If(nothing, Box::new(Expr::Nothing), r),
                        Ty::Maybe(Box::new(ty)),
                    ))
                }
                _ => self.sym_call(e, *t, n, args),
            },
            Ty::Number => match (n, args.as_slice()) {
                ("getValue", []) => Ok(sym(e, Ty::Int)),
                ("getModifiedBaseValue", []) => match e {
                    Expr::Of(x, Attr::Power) => Ok(sym(x.of(Attr::BasePower), Ty::Int)),
                    Expr::Of(x, Attr::Toughness) => Ok(sym(x.of(Attr::BaseToughness), Ty::Int)),
                    _ => refused(),
                },
                _ => refused(),
            },
            Ty::Room => match (n, args.as_slice()) {
                ("getName", []) => Ok(sym(e, Ty::Text)),
                _ => refused(),
            },
            Ty::Int => match (n, args.as_slice()) {
                ("intValue", []) => Ok(sym(e, Ty::Int)),
                _ => refused(),
            },
            Ty::Counters => match (n, args.as_slice()) {
                ("getCount", [k]) => Ok(sym(e.of(Attr::Counters(counted(k)?)), Ty::Int)),
                ("containsKey", [k]) => Ok(sym(
                    more_than(0, e.of(Attr::Counters(counted(k)?))),
                    Ty::Bool,
                )),
                ("getTotalCount", []) => Ok(sym(e.of(Attr::AllCounters), Ty::Int)),
                ("isEmpty", []) => Ok(sym(e.of(Attr::AllCounters).same(Expr::Int(0)), Ty::Bool)),
                _ => refused(),
            },
            Ty::Colors => {
                let has = |c: &str| e.clone().of(Attr::Contains(text(c)));
                let b = match (n, args.as_slice()) {
                    ("isWhite", []) => has("W"),
                    ("isBlue", []) => has("U"),
                    ("isBlack", []) => has("B"),
                    ("isRed", []) => has("R"),
                    ("isGreen", []) => has("G"),
                    ("isColorless", []) => e.same(Expr::Text(String::new())),
                    ("isMulticolored", []) => more_than(1, e.of(Attr::Size)),
                    ("getColorCount", []) => return Ok(sym(e.of(Attr::Size), Ty::Int)),
                    ("contains", [c]) => {
                        let all = colors(c)?.chars().collect::<Vec<_>>();
                        let all = all.iter().map(|c| has(&c.to_string()));
                        all.reduce(both).ok_or("no color")?
                    }
                    _ => return refused(),
                };
                Ok(sym(b, Ty::Bool))
            }
            Ty::Pool => {
                let of = |c: char| Ok(sym(e.clone().of(Attr::Mana(Some(c))), Ty::Int));
                match (n, args.as_slice()) {
                    ("getWhite", []) => of('W'),
                    ("getBlue", []) => of('U'),
                    ("getBlack", []) => of('B'),
                    ("getRed", []) => of('R'),
                    ("getGreen", []) => of('G'),
                    ("getColorless", []) => of('C'),
                    ("get", [V::Const(c, k)]) if c == "ManaType" => match k.as_str() {
                        "WHITE" => of('W'),
                        "BLUE" => of('U'),
                        "BLACK" => of('B'),
                        "RED" => of('R'),
                        "GREEN" => of('G'),
                        "COLORLESS" => of('C'),
                        _ => Err(format!("ManaType.{k}")),
                    },
                    ("count", []) => Ok(sym(e.of(Attr::Mana(None)), Ty::Int)),
                    ("isEmpty", []) => Ok(sym(e.of(Attr::Mana(None)).same(Expr::Int(0)), Ty::Bool)),
                    _ => refused(),
                }
            }
            Ty::Abilities => self.abilities(e, n, &args),
            Ty::Text => match (n, args.as_slice()) {
                ("contains", [x]) => {
                    let x = Box::new(self.to_expr(x)?);
                    Ok(sym(e.of(Attr::Contains(x)), Ty::Bool))
                }
                ("startsWith", [x]) => {
                    let x = Box::new(self.to_expr(x)?);
                    Ok(sym(e.of(Attr::Begins(x)), Ty::Bool))
                }
                ("isEmpty", []) => Ok(sym(e.same(Expr::Text(String::new())), Ty::Bool)),
                ("length", []) => Ok(sym(e.of(Attr::Size), Ty::Int)),
                _ => refused(),
            },
            Ty::Ability => match (n, args.as_slice()) {
                ("getRule", []) => Ok(sym(e, Ty::Rule)),
                _ => refused(),
            },
            Ty::Cost => match (n, args.as_slice()) {
                ("getText", []) => Ok(sym(e, Ty::Text)),
                _ => Err(format!("{n} of a mana cost")),
            },
            Ty::Rule => {
                let is = |how: char, t: &str| {
                    Ok(sym(e.clone().of(Attr::Reads(how, t.into())), Ty::Bool))
                };
                match (n, args.as_slice()) {
                    ("startsWith", [V::Str(t)]) => is('^', t),
                    ("contains", [V::Str(t)]) => is('~', t),
                    ("equals", [V::Str(t)]) => is('=', t),
                    _ => refused(),
                }
            }
            Ty::Group => match (n, args.as_slice()) {
                ("canBlock", [x]) => {
                    let x = self.to_expr(x)?;
                    Ok(sym(x.of(Attr::MayBlock(Box::new(e))), Ty::Bool))
                }
                ("getBlocked", []) => Ok(sym(e.of(Attr::Blocked), Ty::Bool)),
                ("getBlockers", []) => {
                    Ok(sym(e.of(Attr::Blockers), Ty::List(Box::new(Ty::Object))))
                }
                ("getAttackers", []) => {
                    Ok(sym(Expr::List(vec![e]), Ty::List(Box::new(Ty::Object))))
                }
                _ => refused(),
            },
            Ty::Bool => refused(),
        }
    }

    fn object_call(&mut self, e: Expr, ty: &Ty, n: &str, args: &[Value]) -> R<Value> {
        let yes = |a: Attr| Ok(sym(e.clone().of(a), Ty::Bool));
        let number = |a: Attr| Ok(sym(e.clone().of(a), Ty::Int));
        let words_of = |a: Attr| Ok(sym(e.clone().of(a), Ty::List(Box::new(Ty::Text))));
        if args.is_empty() {
            if let Some(t) = n.strip_prefix("is") {
                let types = [
                    "Artifact",
                    "Battle",
                    "Creature",
                    "Enchantment",
                    "Instant",
                    "Kindred",
                    "Land",
                    "Planeswalker",
                    "Sorcery",
                    "Legendary",
                    "Basic",
                    "Snow",
                ];
                if types.contains(&t) {
                    return yes(Attr::Is(t.into()));
                }
                let marks = [
                    "Renowned",
                    "Suspected",
                    "Saddled",
                    "Prepared",
                    "Monstrous",
                    "Solved",
                    "Transformed",
                ];
                if marks.contains(&t) {
                    return yes(Attr::Marked(t.to_lowercase()));
                }
            }
        }
        match (n, args) {
            // (A thing's id is the thing; so is a permanent's card. A copy of its data isn't: that
            // stays as it was.)
            ("getId" | "getMainCard" | "getCard", []) => Ok(sym(e, ty.clone())),
            ("getName", []) => Ok(sym(e.of(Attr::Name), Ty::Text)),
            ("getPower", []) => Ok(sym(e.of(Attr::Power), Ty::Number)),
            ("getToughness", []) => Ok(sym(e.of(Attr::Toughness), Ty::Number)),
            ("getDamage", []) => number(Attr::Damage),
            ("getManaValue", []) => number(Attr::ManaValue),
            ("getManaCost", []) => Ok(sym(e.of(Attr::ManaCost), Ty::Cost)),
            ("isTapped", []) => yes(Attr::Tapped),
            ("isFaceDown", []) => yes(Attr::FaceDown),
            ("isCopy", []) => yes(Attr::Copy),
            ("isAttacking", []) => yes(Attr::Attacking),
            ("isInstantOrSorcery", []) => {
                let (a, b) = (e.clone().of(Attr::Is("Instant".into())), e);
                let b = b.of(Attr::Is("Sorcery".into()));
                Ok(sym(Expr::Or(Box::new(a), Box::new(b)), Ty::Bool))
            }
            ("getCounters", []) => Ok(sym(e, Ty::Counters)),
            ("getColor", [] | [V::Null]) => Ok(sym(e.of(Attr::Colors), Ty::Colors)),
            ("hasSubtype", [V::Const(c, k)]) if c == "SubType" => yes(Attr::Subtype(subtype(k))),
            ("getSubtype", []) => words_of(Attr::Subtypes),
            ("getCardType", []) => words_of(Attr::Types),
            ("getSuperType", []) => words_of(Attr::Supertypes),
            ("getControllerId", []) => Ok(sym(e.of(Attr::Controller), Ty::Player)),
            ("getOwnerId", []) => Ok(sym(e.of(Attr::Owner), Ty::Player)),
            ("getCurrentRoom", []) => Ok(sym(e.of(Attr::Room), Ty::Room)),
            // (XMage's text has part of an id behind the name, to tell it from others like it.)
            ("getIdName", []) => match &e {
                Expr::Permanent(name, _) => Ok(V::Str(name.clone())),
                Expr::Var(x) if self.by_name.contains_key(x) => Ok(V::Str(self.by_name[x].clone())),
                _ => Err("the method getIdName of an object".into()),
            },
            ("isControlledBy" | "isOwnedBy", [p]) => {
                let a = match n {
                    "isControlledBy" => Attr::Controller,
                    _ => Attr::Owner,
                };
                let p = self.to_expr(p)?;
                Ok(sym(e.of(a).same(p), Ty::Bool))
            }
            ("getPairedMOR", []) => Ok(sym(e.of(Attr::Paired), Ty::Maybe(Box::new(Ty::Object)))),
            ("getAttachedTo", []) => Ok(sym(e.of(Attr::AttachedTo), Ty::Any)),
            ("isAttachedTo", [x]) => {
                let x = self.to_expr(x)?;
                Ok(sym(e.of(Attr::AttachedTo).same(x), Ty::Bool))
            }
            ("getAttachments", []) => {
                Ok(sym(e.of(Attr::Attachments), Ty::List(Box::new(Ty::Object))))
            }
            ("getGoadingPlayers", []) => {
                Ok(sym(e.of(Attr::Goaders), Ty::Set(Box::new(Ty::Player))))
            }
            ("getAbilities", []) => Ok(sym(e, Ty::Abilities)),
            ("getRules", []) => Ok(sym(all_abilities(e), Ty::List(Box::new(Ty::Rule)))),
            ("getClassLevel", []) => number(Attr::Level),
            ("isProtectedBy", [p]) => {
                let p = self.to_expr(p)?;
                Ok(sym(e.of(Attr::Protector).same(p), Ty::Bool))
            }
            ("hasAbility", [k]) => yes(Attr::Has(keyword(k)?)),
            _ => Err(format!("the method {n} of {}", named(ty))),
        }
    }

    /// An object's abilities are told apart by XMage's classes; what one has to do with the
    /// rules is a kind of ability ([`ability_kind`]) or what it says. How many there are in
    /// all depends on the program.
    fn abilities(&mut self, e: Expr, n: &str, args: &[Value]) -> R<Value> {
        let ability = Ty::List(Box::new(Ty::Ability));
        Ok(match (n, args) {
            ("stream", []) => sym(e, Ty::Abilities),
            ("isEmpty", []) => sym(e.of(Attr::Plain), Ty::Bool),
            ("contains" | "containsClass" | "containsRule", [k]) => {
                sym(e.of(Attr::Has(keyword(k)?)), Ty::Bool)
            }
            ("getActivatedManaAbilities", [V::Const(c, z)])
                if c == "Zone" && z == "BATTLEFIELD" =>
            {
                sym(e.of(Attr::Abilities("mana".into())), ability)
            }
            ("filter" | "anyMatch" | "noneMatch" | "allMatch" | "map" | "forEach", _) => {
                return self.list_call(all_abilities(e), &ability, &Ty::Ability, n, args);
            }
            _ => return Err(format!("the method {n} of an object's abilities")),
        })
    }

    fn player_call(&mut self, e: Expr, n: &str, args: &[Value]) -> R<Value> {
        let yes = |a: Attr| Ok(sym(e.clone().of(a), Ty::Bool));
        let number = |a: Attr| Ok(sym(e.clone().of(a), Ty::Int));
        let objects = |a: Attr| Ok(sym(e.clone().of(a), Ty::List(Box::new(Ty::Object))));
        match (n, args) {
            ("getId", []) => Ok(sym(e, Ty::Player)),
            ("getName", []) => Ok(sym(e.of(Attr::Name), Ty::Text)),
            ("getLife", []) => number(Attr::Life),
            ("getHand", []) => objects(Attr::Hand),
            ("getLibrary", []) => objects(Attr::Library),
            ("getGraveyard", []) => objects(Attr::Graveyard),
            ("getManaPool", []) => Ok(sym(e, Ty::Pool)),
            ("getTurnControlledBy", []) => Ok(sym(e.of(Attr::ControlledBy), Ty::Player)),
            ("getLandsPlayed", []) => number(Attr::LandsPlayed),
            ("getSpeed", []) => number(Attr::Speed),
            ("getMaxHandSize", []) => number(Attr::HandLimit),
            ("getCounters", []) => Ok(sym(e, Ty::Counters)),
            ("getAliasByName", [V::Str(l)]) => {
                let l = super::object(l)?;
                let l = l.trim_start_matches('@').to_string();
                Ok(sym(Expr::Labelled(l), Ty::Object))
            }
            ("getCountersCount", [k]) => number(Attr::Counters(counted(k)?)),
            ("getAttachments", []) => objects(Attr::Attachments),
            ("isTopCardRevealed", []) => yes(Attr::TopRevealed),
            ("hasLost", []) => yes(Attr::Lost),
            ("hasWon", []) => yes(Attr::Won),
            ("hasLeft", []) => yes(Attr::Left),
            ("isInGame", []) => yes(Attr::InGame),
            ("getRingBearer", []) => {
                Ok(sym(e.of(Attr::RingBearer), Ty::Maybe(Box::new(Ty::Object))))
            }
            ("hasPlayerInRange", [p]) => {
                let p = Box::new(self.to_expr(p)?);
                yes(Attr::Reaches(p))
            }
            _ => Err(format!("the method {n} of a player")),
        }
    }

    fn list_call(&mut self, e: Expr, ty: &Ty, item: &Ty, n: &str, args: &[Value]) -> R<Value> {
        let maybe = |e: Expr| Ok(sym(e, Ty::Maybe(Box::new(item.clone()))));
        let list = |t: Ty| Ty::List(Box::new(t));
        match (n, args) {
            ("size" | "count", []) => Ok(sym(e.of(Attr::Size), Ty::Int)),
            ("isEmpty", []) => Ok(sym(e.of(Attr::Size).same(Expr::Int(0)), Ty::Bool)),
            // (`getCards(game)`, `getCardList()`: of a zone. The rest of a stream's ends.)
            (
                "stream" | "getCards" | "getCardList" | "iterator" | "toList" | "boxed" | "values"
                | "getUniqueCards",
                [],
            ) => Ok(sym(e, ty.clone())),
            ("collect", [V::Const(c, how)]) if c == "Collectors" => match how.as_str() {
                "toList" => Ok(sym(e, list(item.clone()))),
                "toSet" => Ok(sym(e.of(Attr::Distinct), Ty::Set(Box::new(item.clone())))),
                _ => Err(format!("Collectors.{how}")),
            },
            // (A card's id: that card, if it's there.)
            ("get", [x @ V::Sym(_, Ty::Any | Ty::Object)]) => {
                let x = self.to_expr(x)?;
                let there = e.of(Attr::Contains(Box::new(x.clone())));
                let x = Expr::If(Box::new(there), Box::new(x), Box::new(Expr::Nothing));
                maybe(x)
            }
            ("get", [i]) => {
                if !matches!(self.ty(i), Ty::Int | Ty::Any) {
                    return Err(format!("get of {} in a list", kind(i)));
                }
                let i = Box::new(self.to_expr(i)?);
                Ok(sym(e.of(Attr::At(i)), item.clone()))
            }
            ("getFirst" | "next", []) => {
                Ok(sym(e.of(Attr::At(Box::new(Expr::Int(0)))), item.clone()))
            }
            ("getFromTop" | "findFirst" | "findAny" | "getFirstOrNull" | "peekFirst", []) => {
                maybe(e.of(Attr::First))
            }
            ("getFromBottom", []) => {
                let last = Expr::Math(
                    '-',
                    Box::new(e.clone().of(Attr::Size)),
                    Box::new(Expr::Int(1)),
                );
                maybe(e.of(Attr::At(Box::new(last))))
            }
            ("contains", [x]) => {
                let x = Box::new(self.to_expr(x)?);
                Ok(sym(e.of(Attr::Contains(x)), Ty::Bool))
            }
            ("filter", [f]) => {
                let (e, _) = self.each(e, item, How::Filter, f)?;
                Ok(sym(e, ty.clone()))
            }
            ("map" | "mapToInt" | "mapToObj" | "mapToLong", [f]) => {
                let (e, t) = self.each(e, item, How::Map, f)?;
                Ok(sym(e, list(t)))
            }
            ("flatMap", [f]) => {
                let (e, t) = self.each(e, item, How::Flat, f)?;
                match t {
                    Ty::List(t) | Ty::Set(t) => Ok(sym(e, Ty::List(t))),
                    _ => Err("flatMap to what isn't a list".into()),
                }
            }
            ("anyMatch" | "noneMatch" | "allMatch", [f]) => {
                let how = if n == "allMatch" { How::All } else { How::Any };
                let (e, _) = self.each(e, item, how, f)?;
                Ok(sym(
                    if n == "noneMatch" { e.negated() } else { e },
                    Ty::Bool,
                ))
            }
            ("sum", []) => Ok(sym(e.of(Attr::Sum), Ty::Int)),
            ("distinct", []) => Ok(sym(e.of(Attr::Distinct), ty.clone())),
            ("sorted", []) if *item == Ty::Text => Ok(sym(e.of(Attr::Sorted), list(Ty::Text))),
            ("forEach", [f]) => {
                let v = self.fresh(EACH);
                let x = sym(var(&v), item.clone());
                let (body, _) = self.branch(false, |me| {
                    me.apply(f, vec![x])?;
                    Ok(Flow::Next)
                })?;
                self.emit(Code::Each {
                    of: e,
                    var: v,
                    body,
                })?;
                Ok(V::Unit)
            }
            _ => Err(format!("the method {n} of a list of the game's")),
        }
    }
}

/// The list with one more at its end.
pub(super) fn longer(list: Expr, x: Expr) -> Expr {
    Expr::Each {
        of: Box::new(Expr::List(vec![list, Expr::List(vec![x])])),
        var: "each part".into(),
        how: How::Flat,
        by: Box::new(var("each part")),
    }
}

fn all_abilities(of: Expr) -> Expr {
    of.of(Attr::Abilities(String::new()))
}

fn counted(k: &Value) -> R<String> {
    super::counter_kind(k)
}

fn named(t: &Ty) -> &'static str {
    match t {
        Ty::Any | Ty::Object => "a card",
        Ty::Bool => "a truth",
        Ty::Int => "a number",
        Ty::Text => "a text of the game's",
        Ty::Player => "a player",
        Ty::Number => "a power or toughness",
        Ty::Counters => "counters",
        Ty::Colors => "colors",
        Ty::Pool => "a mana pool",
        Ty::Abilities => "an object's abilities",
        Ty::Ability => "an ability",
        Ty::List(_) | Ty::Set(_) => "a list of the game's",
        Ty::Maybe(_) => "what may be nothing",
        Ty::Rule => "an ability's text",
        Ty::Cost => "a mana cost",
        Ty::Room => "a room",
        Ty::Group => "a combat group",
    }
}

/// The variables a statement may change.
fn changed(s: &Stmt, out: &mut Vec<String>) {
    match s {
        Stmt::Block(b) => b.iter().for_each(|s| changed(s, out)),
        Stmt::Local(_, v) => v
            .iter()
            .filter_map(|(_, e)| e.as_ref())
            .for_each(|e| changed_by(e, out)),
        Stmt::Expr(e) | Stmt::Throw(e) | Stmt::Assert(e) | Stmt::Return(Some(e)) => {
            changed_by(e, out)
        }
        Stmt::If(c, a, b) => {
            changed_by(c, out);
            changed(a, out);
            if let Some(b) = b {
                changed(b, out);
            }
        }
        Stmt::For(init, c, step, body) => {
            init.iter().for_each(|s| changed(s, out));
            c.iter().for_each(|e| changed_by(e, out));
            step.iter().for_each(|e| changed_by(e, out));
            changed(body, out);
        }
        Stmt::ForEach(_, e, body) | Stmt::While(e, body) => {
            changed_by(e, out);
            changed(body, out);
        }
        Stmt::Try(a, b, c) => {
            let all = a.iter().chain(b.iter().flat_map(|x| x.2.iter())).chain(c);
            all.for_each(|s| changed(s, out));
        }
        Stmt::Switch(e, cases) => {
            changed_by(e, out);
            let all = cases.iter().flat_map(|c| c.1.iter());
            all.for_each(|s| changed(s, out));
        }
        Stmt::Return(None) | Stmt::Break | Stmt::Continue | Stmt::Empty => {}
    }
}

fn changed_by(e: &Java, out: &mut Vec<String>) {
    let mut of = |x: &Java| match x {
        Java::Name(n) => out.push(n.clone()),
        Java::Field(t, n) if matches!(&**t, Java::Name(x) if x == "this") => out.push(n.clone()),
        _ => {}
    };
    match e {
        Java::Assign(_, t, x) => {
            of(t);
            changed_by(x, out);
        }
        Java::Unary("++" | "--", x) | Java::Postfix(_, x) => of(x),
        Java::Unary(_, x) | Java::Cast(_, x) => changed_by(x, out),
        Java::Binary(_, a, b) => {
            changed_by(a, out);
            changed_by(b, out);
        }
        Java::Cond(a, b, c) => [a, b, c].into_iter().for_each(|x| changed_by(x, out)),
        Java::Call(t, n, args) => {
            if let (Some(t), "add" | "addAll" | "clear" | "remove") = (t, n.as_str()) {
                of(t);
            }
            args.iter().for_each(|x| changed_by(x, out));
        }
        _ => {}
    }
}
