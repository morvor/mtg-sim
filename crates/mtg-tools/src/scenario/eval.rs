//! Works out the values and runs the steps of `code.rs` in the game as it is.

use super::ask::{has_name, is_named};
use super::code::{Attr, Cmp, Code, Expr, How, Of};
use super::run::{abilities_of, has_keyword, Loose, Runner};
use super::{text, Seat};
use mtg_engine::game::{Game, GameResult};
use mtg_engine::mana::ManaType;
use mtg_engine::multiplayer::range::player_in_range;
use mtg_engine::object::{FaceState, ObjKind, Zone};
use mtg_engine::types::{subtype_kind, CardType, Color, Entity, ObjectId, PlayerId, Supertype};
use std::cmp::Ordering;
use std::collections::{BTreeMap, BTreeSet};

/// How much code a scenario may run at one point of the game.
const FUEL: u32 = 200_000;

#[derive(Clone, Debug, PartialEq)]
pub enum Val {
    Nothing,
    Int(i64),
    Bool(bool),
    Text(String),
    Player(PlayerId),
    Object(ObjectId),
    /// An object's name: compared as scenarios name objects.
    Name(ObjectId),
    /// Of an object, by its `uid`, with its text.
    Ability(ObjectId, u64, String),
    List(Vec<Val>),
}

type Res = Result<Val, String>;

/// What looking at the game for a value came across.
#[derive(Default)]
pub struct Seen {
    /// Names things were compared with, each with whether one of them had it.
    names: BTreeMap<String, bool>,
    /// The same of texts of abilities.
    texts: BTreeMap<String, bool>,
    /// Words that mean nothing.
    unknown: BTreeSet<String>,
}

/// How a step ends.
enum Jump {
    On,
    Break,
    Continue,
    Leave,
}

struct Eval<'a> {
    g: &'a Game,
    r: &'a Runner,
    vars: Vec<(String, Val)>,
    seen: Seen,
    fuel: u32,
}

impl Runner {
    /// Runs the code; an error is a failure of the scenario.
    pub fn code(&mut self, c: &[Code]) -> Result<(), String> {
        if self.g.dirty {
            self.g.recompute();
        }
        let mut fuel = FUEL;
        self.steps(c, &mut vec![], &mut fuel).map(|_| ())
    }

    fn value(&mut self, e: &Expr, at: &[(String, Val)], fuel: &mut u32) -> Res {
        let mut ev = Eval {
            g: &self.g,
            r: self,
            vars: at.to_vec(),
            seen: Seen::default(),
            fuel: *fuel,
        };
        let v = ev.expr(e);
        let (seen, left) = (ev.seen, ev.fuel);
        *fuel = left;
        for (n, is) in seen.names {
            *self.seen.names.entry(n).or_default() |= is;
        }
        for (n, is) in seen.texts {
            *self.seen.texts.entry(n).or_default() |= is;
        }
        self.seen.unknown.extend(seen.unknown);
        v
    }

    fn so(&mut self, e: &Expr, at: &[(String, Val)], fuel: &mut u32) -> Result<bool, String> {
        match self.value(e, at, fuel)? {
            Val::Bool(b) => Ok(b),
            v => Err(format!("{} where yes or no was expected", self.show(&v))),
        }
    }

    fn steps(
        &mut self,
        code: &[Code],
        at: &mut Vec<(String, Val)>,
        fuel: &mut u32,
    ) -> Result<Jump, String> {
        for c in code {
            *fuel = fuel.checked_sub(1).ok_or("code that doesn't end")?;
            match c {
                Code::Keep(n, e) => {
                    let v = self.value(e, at, fuel)?;
                    self.kept.insert(n.clone(), v);
                }
                Code::Expect(e, what) => self.expect(e, what, at, fuel)?,
                Code::Check(c) => self.check(c)?,
                Code::Fail(what) => return Err(format!("{what}: this wasn't to happen")),
                Code::If(so, a, b) => {
                    let way = if self.so(so, at, fuel)? { a } else { b };
                    self.tell("looks whether ", so, at);
                    match self.steps(way, at, fuel)? {
                        Jump::On => {}
                        j => return Ok(j),
                    }
                }
                Code::Each { of, var, body } => {
                    let Val::List(all) = self.value(of, at, fuel)? else {
                        return Err("a loop over something that isn't a list".into());
                    };
                    self.tell("goes through each of ", of, at);
                    for x in all {
                        at.push((var.clone(), x));
                        let j = self.steps(body, at, fuel);
                        at.pop();
                        match j? {
                            Jump::On | Jump::Continue => {}
                            Jump::Break => break,
                            Jump::Leave => return Ok(Jump::Leave),
                        }
                    }
                }
                Code::While { so, body, step } => {
                    while self.so(so, at, fuel)? {
                        *fuel = fuel.checked_sub(1).ok_or("code that doesn't end")?;
                        match self.steps(body, at, fuel)? {
                            Jump::On | Jump::Continue => {}
                            Jump::Break => break,
                            Jump::Leave => return Ok(Jump::Leave),
                        }
                        self.steps(step, at, fuel)?;
                    }
                }
                Code::Break => return Ok(Jump::Break),
                Code::Continue => return Ok(Jump::Continue),
                Code::Scope(body) => match self.steps(body, at, fuel)? {
                    Jump::On | Jump::Leave => {}
                    j => return Ok(j),
                },
                Code::Leave => return Ok(Jump::Leave),
                Code::Day(is) => {
                    self.g.set_day(*is);
                    self.g.recompute();
                }
            }
        }
        Ok(Jump::On)
    }

    /// What has to be so. If it's so whatever the game did, as it's about something there
    /// never was, it's no check.
    fn expect(
        &mut self,
        e: &Expr,
        what: &str,
        at: &[(String, Val)],
        fuel: &mut u32,
    ) -> Result<(), String> {
        let of = match what {
            "" => String::new(),
            w => format!("{w}: "),
        };
        if self.so(e, at, fuel).map_err(|e| format!("{of}{e}"))? {
            self.tell(&format!("expects {of}"), e, at);
            let seen = std::mem::take(&mut self.seen);
            let names = seen.names.into_iter().filter(|(_, is)| !is);
            let names: Vec<String> = names
                .filter(|(n, _)| !self.known(n))
                .map(|(n, _)| format!("nothing is named {n:?}"))
                .chain(
                    seen.texts
                        .into_iter()
                        .filter(|(_, is)| !is)
                        .map(|(t, _)| format!("no ability reads {t:?}")),
                )
                .chain(seen.unknown)
                .collect();
            match names.is_empty() {
                true => self.checked = true,
                false => {
                    let why = names.into_iter().map(|n| (Loose::Nothing, n));
                    self.loose.extend(why);
                }
            }
            return Ok(());
        }
        // What the two sides are says more than that they differ.
        let sides = match e {
            Expr::Compare(c, a, b) => Some((*c, a, b, "")),
            Expr::Not(x) => match &**x {
                Expr::Compare(c, a, b) => Some((*c, a, b, "not ")),
                _ => None,
            },
            _ => None,
        };
        let Some((c, a, b, not)) = sides else {
            return Err(format!(
                "{of}not so: {}",
                super::ask::brief(&format!("{e:?}"), 200)
            ));
        };
        let a = self.value(a, at, fuel).map(|v| self.show(&v));
        let b = self.value(b, at, fuel).map(|v| self.show(&v));
        let (a, b) = (a?, b?);
        Err(match c {
            Cmp::Same | Cmp::SameSet => format!("{of}expected {not}{a}, got {b}"),
            Cmp::Less => format!("{of}expected {not}{a} < {b}"),
            Cmp::AtMost => format!("{of}expected {not}{a} <= {b}"),
        })
    }

    pub fn show(&self, v: &Val) -> String {
        show(&self.g, v)
    }

    /// Writes to the trace what a condition came out as and of what. (What's so of nothing, or
    /// of each of an empty list, is a pass that says nothing.)
    fn tell(&mut self, what: &str, e: &Expr, at: &[(String, Val)]) {
        let seen = std::mem::take(&mut self.seen);
        let told = self.told(e, at);
        self.seen = seen;
        let line = format!("{} the code {what}{told}", self.at());
        self.script().trace.push(line);
    }

    fn told(&mut self, e: &Expr, at: &[(String, Val)]) -> String {
        let is = match self.value(e, at, &mut FUEL.clone()) {
            Ok(v) => self.show(&v),
            Err(e) => format!("({e})"),
        };
        match e {
            Expr::Compare(c, a, b) => {
                let sign = match c {
                    Cmp::Same => "=",
                    Cmp::SameSet => "~",
                    Cmp::Less => "<",
                    Cmp::AtMost => "<=",
                };
                let (a, b) = (self.told(a, at), self.told(b, at));
                format!("[{a} {sign} {b}: {is}]")
            }
            Expr::Not(x) => format!("[not {}: {is}]", self.told(x, at)),
            Expr::And(a, b) | Expr::Or(a, b) => {
                let sign = if matches!(e, Expr::And(..)) {
                    "and"
                } else {
                    "or"
                };
                let (a, b) = (self.told(a, at), self.told(b, at));
                format!("[{a} {sign} {b}: {is}]")
            }
            Expr::Each { of, how, .. } => format!("[{how:?} of {}: {is}]", self.told(of, at)),
            Expr::Of(x, a) => {
                let a = super::ask::brief(&format!("{a:?}"), 80);
                format!("[{a} of {}: {is}]", self.told(x, at))
            }
            _ => is,
        }
    }
}

/// The name of an object, which a player who may look at it knows.
fn name_of(g: &Game, id: ObjectId) -> String {
    let o = g.obj(id);
    match &o.card {
        Some(c) if o.face_down && !matches!(o.zone, Zone::Battlefield | Zone::Stack) => {
            c.name.to_string()
        }
        _ => o.chars.name.to_string(),
    }
}

pub fn show(g: &Game, v: &Val) -> String {
    match v {
        Val::Nothing => "nothing".into(),
        Val::Int(n) => n.to_string(),
        Val::Bool(b) => b.to_string(),
        Val::Text(s) | Val::Ability(_, _, s) => s.clone(),
        Val::Player(p) => g.player(*p).name.clone(),
        Val::Object(o) | Val::Name(o) => name_of(g, *o),
        Val::List(l) => {
            let l: Vec<String> = l.iter().map(|x| show(g, x)).collect();
            format!("[{}]", l.join(", "))
        }
    }
}

fn letters(c: mtg_engine::types::ColorSet) -> String {
    let all = Color::ALL.iter().filter(|x| c.contains(**x));
    all.map(|x| x.letter()).collect()
}

fn entity(e: Entity) -> Val {
    match e {
        Entity::Player(p) => Val::Player(p),
        Entity::Object(o) => Val::Object(o),
    }
}

fn objects(v: impl IntoIterator<Item = ObjectId>) -> Val {
    Val::List(v.into_iter().map(Val::Object).collect())
}

fn texts<T: ToString>(v: impl IntoIterator<Item = T>) -> Val {
    Val::List(v.into_iter().map(|x| Val::Text(x.to_string())).collect())
}

fn int(n: impl TryInto<i64>) -> Val {
    Val::Int(n.try_into().unwrap_or(i64::MAX))
}

impl Eval<'_> {
    fn expr(&mut self, e: &Expr) -> Res {
        self.fuel = self.fuel.checked_sub(1).ok_or("code that doesn't end")?;
        Ok(match e {
            Expr::Nothing => Val::Nothing,
            Expr::Int(n) => Val::Int(*n),
            Expr::Bool(b) => Val::Bool(*b),
            Expr::Text(s) => Val::Text(s.clone()),
            Expr::Seat(s) => Val::Player(PlayerId(*s)),
            Expr::List(v) => {
                let v: Result<_, String> = v.iter().map(|x| self.expr(x)).collect();
                Val::List(v?)
            }
            Expr::Var(n) => {
                let here = self.vars.iter().rev().find(|(x, _)| x == n);
                let v = here.map(|(_, v)| v).or_else(|| self.r.kept.get(n));
                v.cloned().ok_or_else(|| format!("no value {n}"))?
            }
            Expr::Permanent(name, of) => {
                let who = match of {
                    None => None,
                    Some(p) => match self.expr(p)? {
                        Val::Player(p) => Some(p.0 as Seat),
                        v => return Err(format!("{} isn't a player", show(self.g, &v))),
                    },
                };
                let (base, i) = match name.rsplit_once(':') {
                    Some((b, i)) => match i.parse::<usize>() {
                        Ok(i) => (b.to_string(), i),
                        Err(_) => (name.clone(), 0),
                    },
                    None => (name.clone(), 0),
                };
                let all = self.r.permanents(who, Some(&base));
                match all.last() {
                    Some(id) if all.len() > i => Val::Object(*id),
                    _ => return Err(format!("no permanent {name:?}")),
                }
            }
            Expr::Game(what) => self.game(*what),
            Expr::Labelled(l) => match self.r.script().labels.get(l) {
                Some(id) => Val::Object(*id),
                None => return Err(format!("nothing is called {l:?}")),
            },
            Expr::Of(x, a) => {
                let v = self.expr(x)?;
                self.attr(v, a)?
            }
            Expr::Not(x) => Val::Bool(!self.truth(x)?),
            Expr::And(a, b) => Val::Bool(self.truth(a)? && self.truth(b)?),
            Expr::Or(a, b) => Val::Bool(self.truth(a)? || self.truth(b)?),
            Expr::If(c, a, b) => match self.truth(c)? {
                true => self.expr(a)?,
                false => self.expr(b)?,
            },
            Expr::Compare(c, a, b) => {
                let (a, b) = (self.expr(a)?, self.expr(b)?);
                Val::Bool(match c {
                    Cmp::Same => self.same(&a, &b),
                    Cmp::SameSet => {
                        let (Val::List(a), Val::List(mut b)) = (&a, b) else {
                            return Err("what isn't a list as a set".into());
                        };
                        a.len() == b.len()
                            && a.iter().all(|x| {
                                let i = b.iter().position(|y| self.same(x, y));
                                i.map(|i| b.remove(i)).is_some()
                            })
                    }
                    Cmp::Less => self.order(&a, &b)? == Ordering::Less,
                    Cmp::AtMost => self.order(&a, &b)? != Ordering::Greater,
                })
            }
            Expr::Math(op, a, b) => {
                let (Val::Int(a), Val::Int(b)) = (self.expr(a)?, self.expr(b)?) else {
                    return Err(format!("{op} of what aren't numbers"));
                };
                let n = match op {
                    '+' => a.checked_add(b),
                    '-' => a.checked_sub(b),
                    '*' => a.checked_mul(b),
                    '/' => a.checked_div(b),
                    '%' => a.checked_rem(b),
                    _ => None,
                };
                Val::Int(n.ok_or_else(|| format!("{a} {op} {b}"))?)
            }
            Expr::Joined(v) => {
                let mut s = String::new();
                for x in v {
                    let x = self.expr(x)?;
                    s += &show(self.g, &x);
                }
                Val::Text(s)
            }
            Expr::Each { of, var, how, by } => {
                let Val::List(all) = self.expr(of)? else {
                    return Err("each of what isn't a list".into());
                };
                let mut out = Vec::new();
                for x in all {
                    self.vars.push((var.clone(), x.clone()));
                    let y = self.expr(by);
                    self.vars.pop();
                    let y = y?;
                    match (how, y) {
                        (How::Map, y) => out.push(y),
                        (How::Flat, Val::List(y)) => out.extend(y),
                        (How::Filter, Val::Bool(true)) => out.push(x),
                        (How::Any, Val::Bool(true)) => return Ok(Val::Bool(true)),
                        (How::All, Val::Bool(false)) => return Ok(Val::Bool(false)),
                        (How::Filter | How::Any | How::All, Val::Bool(_)) => {}
                        (_, y) => return Err(format!("{} of each", show(self.g, &y))),
                    }
                }
                match how {
                    How::Any => Val::Bool(false),
                    How::All => Val::Bool(true),
                    _ => Val::List(out),
                }
            }
        })
    }

    fn truth(&mut self, e: &Expr) -> Result<bool, String> {
        match self.expr(e)? {
            Val::Bool(b) => Ok(b),
            v => Err(format!("{} where yes or no was expected", show(self.g, &v))),
        }
    }

    fn order(&self, a: &Val, b: &Val) -> Result<Ordering, String> {
        match (a, b) {
            (Val::Int(a), Val::Int(b)) => Ok(a.cmp(b)),
            _ => Err("an order of what aren't numbers".into()),
        }
    }

    fn same(&mut self, a: &Val, b: &Val) -> bool {
        match (a, b) {
            (Val::Name(o), Val::Text(n)) | (Val::Text(n), Val::Name(o)) => {
                let is = self.called(*o, n);
                *self.seen.names.entry(n.clone()).or_default() |= is;
                is
            }
            (Val::Name(a), Val::Name(b)) => {
                let (x, y) = (&self.g.obj(*a).chars, &self.g.obj(*b).chars);
                x.name == y.name || !x.name.is_empty() && x.has_name(&y.name)
            }
            (Val::Object(a), Val::Object(b)) => self.g.current(*a) == self.g.current(*b),
            (Val::List(a), Val::List(b)) => {
                a.len() == b.len() && a.iter().zip(b).all(|(x, y)| self.same(x, y))
            }
            _ => a == b,
        }
    }

    fn called(&self, o: ObjectId, name: &str) -> bool {
        let labels = &self.r.script().labels;
        let known = !matches!(self.g.obj(o).zone, Zone::Battlefield | Zone::Stack);
        has_name(self.g, labels, o, name)
            || known && self.g.obj(o).face_down && self.r.is_face_down(o, name)
            || self.g.obj(o).kind == ObjKind::StackAbility && is_named(self.g, labels, o, name)
    }

    fn game(&self, what: Of) -> Val {
        let g = self.g;
        match what {
            Of::Battlefield => objects(self.r.permanents(None, None)),
            Of::Exile => objects(g.exile.iter().copied()),
            Of::Command => objects(g.command.iter().copied()),
            Of::Attackers => {
                let all = g.combat.iter().flat_map(|c| c.attackers.iter());
                objects(all.map(|a| a.id).filter(|a| g.is_attacking(*a)))
            }
            Of::Blocking => {
                let there = self.r.permanents(None, None).into_iter();
                objects(there.filter(|x| g.is_blocking(*x)))
            }
            Of::Stack => objects(g.stack.iter().rev().copied()),
            Of::Players => Val::List(g.players.iter().map(|p| Val::Player(p.id)).collect()),
            Of::Cards => {
                let card = |o: &&mtg_engine::object::GameObject| {
                    o.kind == ObjKind::Card && o.zone != Zone::Nowhere && g.is_live(o.id)
                };
                objects(g.objects.iter().filter(card).map(|o| o.id))
            }
            Of::Turn => int(g.turn.number),
            Of::ExtraTurn => Val::Bool(g.turn.extra),
            Of::Step => Val::Text(format!("{:?}", g.turn.step)),
            Of::Active => Val::Player(g.turn.active),
            Of::Monarch => g.monarch.map_or(Val::Nothing, Val::Player),
            Of::Initiative => g.initiative.map_or(Val::Nothing, Val::Player),
            Of::Day => g.day.map_or(Val::Nothing, Val::Bool),
            Of::Over => Val::Bool(g.result.is_some()),
            Of::Draw => Val::Bool(g.result == Some(GameResult::Draw)),
        }
    }

    fn attr(&mut self, v: Val, a: &Attr) -> Res {
        // (The same of what's nothing as of anything.)
        if matches!(a, Attr::Shown) {
            return Ok(Val::Text(show(self.g, &v)));
        }
        match v {
            Val::Object(o) => self.object(o, a),
            Val::Player(p) => self.player(p, a),
            Val::List(l) => self.list(l, a),
            Val::Text(s) => self.text(&s, a),
            Val::Name(o) => {
                let s = name_of(self.g, o);
                self.text(&s, a)
            }
            Val::Ability(o, uid, s) => match a {
                Attr::Controller | Attr::Owner => self.object(o, a),
                Attr::OfKind(k) => {
                    let those = abilities_of(self.g, o, k)?;
                    Ok(Val::Bool(those.iter().any(|x| x.uid == uid)))
                }
                Attr::Reads(how, want) => {
                    let name = self.g.obj(o).chars.name.to_string();
                    // (700.4: "dies" means just that.)
                    let plain = |s: &str| {
                        let s = text::plain(s, &[&name]);
                        s.replace("is put into a graveyard from the battlefield", "dies")
                    };
                    let (own, t) = (plain(&s), plain(want));
                    let is = match how {
                        '^' => own.starts_with(&t),
                        '~' => own.contains(&t),
                        _ => own.trim_end_matches('.') == t.trim_end_matches('.'),
                    };
                    *self.seen.texts.entry(want.clone()).or_default() |= is;
                    Ok(Val::Bool(is))
                }
                _ => self.text(&s, a),
            },
            Val::Nothing => Err(format!("{a:?} of nothing")),
            v => Err(format!("{a:?} of {}", show(self.g, &v))),
        }
    }

    fn object(&mut self, id: ObjectId, a: &Attr) -> Res {
        let g = self.g;
        let o = g.obj(id);
        let yes = |b: bool| Ok(Val::Bool(b));
        Ok(match a {
            Attr::Name => Val::Name(id),
            Attr::Power => int(o.power()),
            Attr::Toughness => int(o.toughness()),
            Attr::BasePower => int(o.base_pt.0.unwrap_or_else(|| o.power())),
            Attr::BaseToughness => int(o.base_pt.1.unwrap_or_else(|| o.toughness())),
            Attr::Damage => int(o.damage),
            Attr::ManaValue => int(g.mana_value_of(id)),
            Attr::ManaCost => {
                let cost = o.chars.mana_cost.as_ref();
                Val::Text(cost.map_or(String::new(), |c| c.to_string()))
            }
            Attr::Types => texts(o.chars.card_types.iter().map(|t| format!("{t:?}"))),
            Attr::Supertypes => {
                let all = Supertype::ALL.iter();
                texts(
                    all.filter(|s| o.chars.supertypes.contains(**s))
                        .map(|s| format!("{s:?}")),
                )
            }
            Attr::Subtypes => texts(o.chars.subtypes.iter()),
            Attr::Is(t) => match (CardType::from_word(t), Supertype::from_word(t)) {
                (Some(t), _) => return yes(o.chars.is(t)),
                (_, Some(t)) => return yes(o.chars.supertypes.contains(t)),
                _ => return Err(format!("unknown card type {t:?}")),
            },
            Attr::Subtype(t) => {
                if subtype_kind(t).is_none() {
                    self.seen.unknown.insert(format!("unknown subtype {t:?}"));
                }
                return yes(o.chars.has_subtype(t));
            }
            Attr::Colors => Val::Text(letters(o.chars.colors)),
            Attr::Color(c) if c == "C" => return yes(o.chars.colors.is_colorless()),
            Attr::Color(c) => {
                let has = |c| Color::from_letter(c).is_some_and(|c| o.chars.colors.contains(c));
                return yes(c.chars().all(has));
            }
            Attr::Controller => Val::Player(o.controller),
            Attr::Owner => Val::Player(o.owner),
            Attr::Tapped => return yes(o.tapped),
            Attr::FaceDown => return yes(o.face_down),
            Attr::Token => return yes(o.kind == ObjKind::Token),
            Attr::Copy => return yes(super::ask::is_copy(g, id)),
            Attr::Spell => {
                return yes(o.zone == Zone::Stack && o.kind != ObjKind::StackAbility);
            }
            Attr::Permanent => return yes(g.obj(g.current(id)).zone == Zone::Battlefield),
            Attr::AttachedTo => o.attached_to.map_or(Val::Nothing, entity),
            Attr::Attachments => objects(g.attachments_of(Entity::Object(id))),
            Attr::Zone => Val::Text(
                match g.obj(g.current(id)).zone {
                    Zone::Library(_) => "library",
                    Zone::Hand(_) => "hand",
                    Zone::Battlefield => "battlefield",
                    Zone::Graveyard(_) => "graveyard",
                    Zone::Stack => "stack",
                    Zone::Exile => "exile",
                    Zone::Command => "command",
                    Zone::Ante => "ante",
                    Zone::Outside(_) => "outside",
                    Zone::Nowhere => "nowhere",
                }
                .into(),
            ),
            Attr::Marked(m) => {
                return yes(match m.as_str() {
                    "renowned" => o.renowned,
                    "suspected" => o.suspected,
                    "saddled" => o.saddled,
                    "prepared" => o.prepared.is_some(),
                    "monstrous" => o.monstrous,
                    "solved" => o.solved,
                    "exerted" => o.exerted,
                    "transformed" => o.face == FaceState::Back,
                    _ => return Err(format!("the mark {m:?}")),
                })
            }
            Attr::Goaders => Val::List(g.goaders(id).into_iter().map(Val::Player).collect()),
            Attr::Attacking => return yes(g.is_attacking(id)),
            Attr::Blocking => return yes(g.is_blocking(id)),
            Attr::Blocked | Attr::Blockers | Attr::Defender => {
                let all = g.combat.iter().flat_map(|c| c.attackers.iter());
                let id = g.current(id);
                let this = all.into_iter().find(|x| x.id == id);
                let this = this.ok_or_else(|| format!("{:?} isn't attacking", name_of(g, id)))?;
                match a {
                    Attr::Blocked => return yes(this.blocked),
                    Attr::Blockers => objects(this.blockers.iter().copied()),
                    _ => this.target.map_or(Val::Nothing, entity),
                }
            }
            Attr::MayBlock(what) => match self.expr(what)? {
                Val::Object(a) => return yes(g.can_block(id, a)),
                _ => return Err("blocking what isn't a creature".into()),
            },
            Attr::Protector => {
                let p = mtg_engine::battle::protector(g, id);
                p.map_or(Val::Nothing, Val::Player)
            }
            Attr::Paired => o.paired_with.map_or(Val::Nothing, Val::Object),
            Attr::Room => {
                let room = mtg_engine::dungeons::marker_room(g, id);
                room.map_or(Val::Nothing, Val::Text)
            }
            Attr::Level => int(mtg_engine::classes::level(g, id)),
            Attr::Has(k) => return yes(has_keyword(g, id, k)?),
            Attr::Abilities(k) => {
                let all = abilities_of(g, id, k)?;
                let one =
                    |x: &mtg_engine::ability::Ability| Val::Ability(id, x.uid, text::ability(x));
                Val::List(all.iter().map(one).collect())
            }
            Attr::Plain => return yes(o.chars.abilities.is_empty()),
            Attr::Targets => {
                let chosen = o.stack.iter().flat_map(|s| s.chosen.iter());
                let all = chosen.flat_map(|c| c.targets.iter().flatten());
                Val::List(all.map(|e| entity(*e)).collect())
            }
            Attr::Counters(k) => int(o.counter(k)),
            Attr::AllCounters => int(o.counters.values().sum::<u32>()),
            _ => return Err(format!("{a:?} of {:?}", name_of(g, id))),
        })
    }

    fn player(&mut self, p: PlayerId, a: &Attr) -> Res {
        let g = self.g;
        let x = g.player(p);
        Ok(match a {
            Attr::Name => Val::Text(x.name.clone()),
            Attr::Life => int(x.life),
            Attr::Hand => objects(x.hand.iter().copied()),
            Attr::Library => objects(x.library.iter().rev().copied()),
            Attr::Graveyard => objects(x.graveyard.iter().copied()),
            Attr::Mana(None) => int(x.mana_pool.total() as i64),
            Attr::Mana(Some(c)) => {
                let t = ManaType::from_letter(*c).ok_or_else(|| format!("unknown mana {c}"))?;
                int(x.mana_pool.count(t) as i64)
            }
            Attr::ControlledBy => Val::Player(mtg_engine::player_control::decider(g, p)),
            Attr::LandsPlayed => int(x.lands_played_this_turn),
            Attr::Speed => int(x.speed.unwrap_or(0)),
            Attr::InGame => Val::Bool(x.in_game()),
            Attr::Lost => Val::Bool(x.has_lost),
            Attr::Left => Val::Bool(!x.in_game()),
            Attr::Won => Val::Bool(matches!(&g.result, Some(GameResult::Win(v)) if v.contains(&p))),
            Attr::RingBearer => x.ring_bearer.map_or(Val::Nothing, Val::Object),
            Attr::RingLevel => int(x.ring_level),
            Attr::TopRevealed => Val::Bool(
                x.library
                    .last()
                    .is_some_and(|c| mtg_engine::reveal::is_revealed(g, *c)),
            ),
            Attr::HandLimit => int(x.max_hand_size.unwrap_or(i32::MAX)),
            Attr::Counters(k) => int(x.counter(k)),
            Attr::AllCounters => int(x.counters.values().sum::<u32>()),
            Attr::Attachments => objects(g.attachments_of(Entity::Player(p))),
            Attr::Reaches(other) => match self.expr(other)? {
                Val::Player(q) => Val::Bool(player_in_range(g, p, q)),
                _ => return Err("the reach to what isn't a player".into()),
            },
            _ => return Err(format!("{a:?} of a player")),
        })
    }

    fn list(&mut self, l: Vec<Val>, a: &Attr) -> Res {
        Ok(match a {
            Attr::Size => int(l.len() as i64),
            Attr::At(i) => match self.expr(i)? {
                Val::Int(i) => {
                    let n = l.len();
                    let at = usize::try_from(i).ok().and_then(|i| l.into_iter().nth(i));
                    at.ok_or_else(|| format!("number {i} of {n}"))?
                }
                _ => return Err("an index that isn't a number".into()),
            },
            Attr::First => l.into_iter().next().unwrap_or(Val::Nothing),
            Attr::Contains(x) => {
                let x = self.expr(x)?;
                let mut is = false;
                for y in &l {
                    is |= self.same(y, &x);
                }
                Val::Bool(is)
            }
            Attr::Sum => {
                let mut n = 0i64;
                for x in &l {
                    let Val::Int(x) = x else {
                        return Err("the sum of what aren't numbers".into());
                    };
                    n = n.saturating_add(*x);
                }
                Val::Int(n)
            }
            Attr::Distinct => {
                let mut out: Vec<Val> = Vec::new();
                for x in l {
                    let mut there = false;
                    for y in &out {
                        there |= self.same(y, &x);
                    }
                    if !there {
                        out.push(x);
                    }
                }
                Val::List(out)
            }
            Attr::Sorted => {
                let mut v: Vec<String> = l.iter().map(|x| show(self.g, x)).collect();
                v.sort();
                texts(v)
            }
            _ => return Err(format!("{a:?} of a list")),
        })
    }

    fn text(&mut self, s: &str, a: &Attr) -> Res {
        let mut other = |x: &Expr| match self.expr(x)? {
            Val::Text(t) => Ok::<_, String>(t),
            v => Ok(show(self.g, &v)),
        };
        Ok(match a {
            Attr::Size => int(s.chars().count() as i64),
            Attr::Contains(x) => Val::Bool(s.contains(&other(x)?)),
            Attr::Begins(x) => Val::Bool(s.starts_with(&other(x)?)),
            _ => return Err(format!("{a:?} of a text")),
        })
    }
}
