//! Reads one of Parun's scenarios (a JSON file) as a [`Timeline`]. What the format or the
//! runner can't say is an error that names the construct.

use crate::scenario::timeline::*;
use crate::scenario::Step;
use serde_json::{Map, Value};

type Res<T> = Result<T, String>;
type Object = Map<String, Value>;

/// Reads a scenario. An error is a short code: what can't be read.
pub fn read(text: &str) -> Res<Timeline> {
    let v: Value = serde_json::from_str(text).map_err(|e| format!("json: {e}"))?;
    let o = v.as_object().ok_or("json: no object")?;
    if o.contains_key("game") {
        return Err("starts with a game's setup".into());
    }
    let board = o
        .get("board")
        .and_then(Value::as_object)
        .ok_or("no board")?;
    let board = read_board(board)?;
    let names: Vec<String> = board.players.iter().map(|p| p.name.clone()).collect();
    let r = Reader { names };
    let mut entries = Vec::new();
    for e in list(o.get("timeline"))? {
        if let Some(e) = r.entry(e)? {
            entries.push(e);
        }
    }
    let mut end = Vec::new();
    for c in list(o.get("final"))? {
        end.push(r.fact(c)?);
    }
    Ok(Timeline {
        board,
        entries,
        end,
    })
}

fn list(v: Option<&Value>) -> Res<&[Value]> {
    match v {
        None | Some(Value::Null) => Ok(&[]),
        Some(Value::Array(a)) => Ok(a),
        Some(v) => Err(format!("not a list: {}", kind(v))),
    }
}

fn kind(v: &Value) -> &'static str {
    match v {
        Value::Null => "null",
        Value::Bool(_) => "true or false",
        Value::Number(_) => "number",
        Value::String(_) => "text",
        Value::Array(_) => "list",
        Value::Object(_) => "object",
    }
}

fn text(v: &Value) -> Res<&str> {
    v.as_str().ok_or_else(|| format!("no text: {}", kind(v)))
}

fn number(v: &Value) -> Res<i64> {
    // (Some are written `20.0`.)
    let whole = |x: f64| (x.fract() == 0.0 && x.abs() < 1e15).then_some(x as i64);
    let n = v.as_i64().or_else(|| v.as_f64().and_then(whole));
    n.ok_or_else(|| format!("no number: {}", kind(v)))
}

fn count(v: &Value) -> Res<u32> {
    u32::try_from(number(v)?).map_err(|_| "a number out of range".to_string())
}

fn field<'a>(o: &'a Object, k: &str) -> Res<&'a Value> {
    o.get(k).ok_or_else(|| format!("no field {k}"))
}

fn object(v: &Value) -> Res<&Object> {
    v.as_object()
        .ok_or_else(|| format!("no object: {}", kind(v)))
}

/// `{"type": "Named", "value": ...}`.
fn tagged(v: &Value) -> Res<(&str, Option<&Value>)> {
    let o = object(v)?;
    Ok((text(field(o, "type")?)?, o.get("value")))
}

/// The only field of an object.
fn single(o: &Object) -> Res<(&str, &Value)> {
    match (o.iter().next(), o.len()) {
        (Some((k, v)), 1) => Ok((k, v)),
        _ => Err("an object with several fields".into()),
    }
}

/// An object and which of its faces is meant: "$x A Face", "A Card A Face".
fn faced(s: &str) -> (String, Option<String>) {
    if s.starts_with('$') {
        return match s.split_once(' ') {
            Some((r, f)) => (r.to_string(), Some(f.to_string())),
            None => (s.to_string(), None),
        };
    }
    for (i, _) in s.match_indices(' ') {
        let (name, face) = (&s[..i], &s[i + 1..]);
        let bare = name.split('#').next().unwrap_or(name);
        let card = mtg_engine::card::CardDb::global().get(bare);
        if card.is_some_and(|c| c.faces.iter().any(|f| f.chars.name == face)) {
            return (name.to_string(), Some(face.to_string()));
        }
    }
    (s.to_string(), None)
}

/// An object and the procedure by which it's turned face up, where there are several (CR
/// 701.40c): "$x Morph".
fn procedure(s: &str) -> Option<(&str, String)> {
    let (r, w) = s.rsplit_once(' ')?;
    let all = ["Morph", "Megamorph", "Disguise", "Manifest", "Cloak"];
    all.contains(&w).then(|| (r, w.to_lowercase()))
}

/// "FirstStrike" as "first strike".
pub fn words(s: &str) -> String {
    let mut out = String::new();
    for c in s.chars() {
        if c.is_uppercase() && !out.is_empty() && !out.ends_with([' ', '-', '\'']) {
            out.push(' ');
        }
        out.extend(c.to_lowercase());
    }
    out
}

fn step(v: &Value) -> Res<Step> {
    Ok(match text(v)? {
        "Untap" => Step::Untap,
        "Upkeep" => Step::Upkeep,
        "DrawStep" => Step::Draw,
        "PrecombatMain" => Step::PrecombatMain,
        "BeginningOfCombat" => Step::BeginningOfCombat,
        "DeclareAttackers" => Step::DeclareAttackers,
        "DeclareBlockers" => Step::DeclareBlockers,
        "CombatDamage" => Step::CombatDamage,
        "EndOfCombat" => Step::EndOfCombat,
        "PostcombatMain" => Step::PostcombatMain,
        "EndStep" => Step::End,
        "Cleanup" => Step::Cleanup,
        s => return Err(format!("step {s}")),
    })
}

fn colour(s: &str) -> Option<char> {
    Some(match s {
        "White" => 'W',
        "Blue" => 'U',
        "Black" => 'B',
        "Red" => 'R',
        "Green" => 'G',
        "Colorless" => 'C',
        _ => return None,
    })
}

/// The letter of a type of mana.
fn mana_type(v: &Value) -> Res<char> {
    let (t, x) = tagged(v)?;
    let name = match (t, x) {
        ("Colored", Some(x)) => text(x)?,
        ("OfType", Some(x)) => return mana_type(x),
        (t, _) => t,
    };
    colour(name).ok_or_else(|| format!("mana type {name}"))
}

/// The letters of a list of mana.
fn mana(v: &Value) -> Res<String> {
    list(Some(v))?
        .iter()
        .map(|m| mana_type(field(object(m)?, "manaType")?))
        .collect()
}

/// A mana cost in letters and numbers, "{2}{W}", if it's one of plain symbols.
fn cost(v: &Value) -> Option<String> {
    let mut out = String::new();
    for m in v.as_array()? {
        let (t, x) = tagged(m).ok()?;
        match t {
            "Generic" => out += &format!("{{{}}}", x?.as_u64()?),
            "OfType" => out += &format!("{{{}}}", mana_type(x?).ok()?),
            "Variable" => out += "{X}",
            "Snow" => out += "{S}",
            _ => return None,
        }
    }
    Some(match out.is_empty() {
        true => "{0}".into(),
        false => out,
    })
}

/// The name of a kind of counter.
fn counter(v: &Value) -> Res<String> {
    let (t, x) = tagged(v)?;
    Ok(match (t, x) {
        ("PlusOnePlusOne", _) => "+1/+1".into(),
        ("MinusOneMinusOne", _) => "-1/-1".into(),
        ("Named", Some(x)) => text(x)?.to_string(),
        ("PowerToughness", Some(x)) => match list(Some(x))? {
            [p, t] => format!("{:+}/{:+}", number(p)?, number(t)?),
            _ => return Err("counter PowerToughness".into()),
        },
        ("Keyword", Some(x)) => match tagged(x)? {
            (k, None) => words(k),
            (k, _) => return Err(format!("counter of {k}")),
        },
        (t, None) => words(t),
        (t, _) => return Err(format!("counter {t}")),
    })
}

fn counters(v: &Value, by_name: bool) -> Res<Vec<(String, u32)>> {
    list(Some(v))?
        .iter()
        .map(|c| {
            let c = object(c)?;
            let k = field(c, "key")?;
            let k = match by_name {
                true => words(text(k)?),
                false => counter(k)?,
            };
            Ok((k, count(field(c, "value")?)?))
        })
        .collect()
}

fn place(v: &Value) -> Res<Place> {
    Ok(match text(v)? {
        "Battlefield" => Place::Battlefield,
        "Hand" => Place::Hand,
        "Graveyard" => Place::Graveyard,
        "Library" => Place::Library,
        "Exile" => Place::Exile,
        "Command" => Place::Command,
        "Stack" => Place::Stack,
        "Ante" => Place::Ante,
        s => return Err(format!("zone {s}")),
    })
}

fn texts(v: &Value) -> Res<Vec<String>> {
    list(Some(v))?
        .iter()
        .map(|x| Ok(text(x)?.to_string()))
        .collect()
}

fn indices(v: &Value) -> Res<Vec<usize>> {
    list(Some(v))?
        .iter()
        .map(|x| Ok(count(x)? as usize))
        .collect()
}

fn read_board(b: &Object) -> Res<Board> {
    let mut out = Board {
        turn: 1,
        step: Some(Step::PrecombatMain),
        rules: Rules {
            attack_multiple: true,
            ..Rules::default()
        },
        ..Board::default()
    };
    let seats = list(b.get("seats"))?;
    let mut names = Vec::new();
    for s in seats {
        names.push(text(field(object(s)?, "name")?)?.to_string());
    }
    let who = |v: &Value| -> Res<usize> {
        let n = text(v)?;
        let i = names.iter().position(|x| x == n);
        i.ok_or_else(|| "an unknown player".to_string())
    };
    let yes = |v: &Value| v.as_bool().unwrap_or(false);
    for s in seats {
        out.players.push(read_player(object(s)?, &who)?);
    }
    for (k, v) in b {
        match k.as_str() {
            "seats" | "note" => {}
            "active" => out.active = who(v)?,
            "turn" => out.turn = count(v)?,
            "step" => out.step = Some(step(v)?),
            _ if v.is_null() && k != "attackOption" => {}
            "monarch" => out.monarch = Some(who(v)?),
            "initiative" => out.initiative = Some(who(v)?),
            "attackOption" => match v.as_str() {
                None => out.rules.attack_multiple = false,
                Some("MultiplePlayers") => {}
                Some("Leftward") => out.rules.attack_side = Some(Side::Left),
                Some("Rightward") => out.rules.attack_side = Some(Side::Right),
                Some(s) => return Err(format!("attack option {s}")),
            },
            "sharedTeamTurns" => out.rules.shared_team_turns = yes(v),
            "sharedTeamLife" => out.rules.shared_team_life = yes(v),
            "deployCreatures" => out.rules.deploy_creatures = yes(v),
            "twoHeadedGiant" => out.rules.two_headed_giant = yes(v),
            "alternatingTeams" => out.rules.alternating_teams = yes(v),
            "brawl" => out.rules.brawl = yes(v),
            "ante" => out.rules.ante = yes(v),
            "stack" => {
                for x in list(Some(v))?.iter().rev() {
                    let mut x = object(x)?.clone();
                    let owner = x.remove("owner").ok_or("a spell without an owner")?;
                    out.stack.push((who(&owner)?, piece(&x, &who)?));
                }
            }
            k => return Err(format!("board: {k}")),
        }
    }
    Ok(out)
}

fn read_player(s: &Object, who: &dyn Fn(&Value) -> Res<usize>) -> Res<Player> {
    let mut p = Player {
        life: 20,
        ..Player::default()
    };
    let pieces = |v: &Value| -> Res<Vec<Piece>> {
        list(Some(v))?
            .iter()
            .map(|x| piece(object(x)?, who))
            .collect()
    };
    for (k, v) in s {
        let empty = match v {
            Value::Null => true,
            Value::Array(a) => a.is_empty(),
            Value::Object(o) => o.is_empty(),
            _ => false,
        };
        match k.as_str() {
            "name" => p.name = text(v)?.to_string(),
            _ if empty => {}
            "life" => p.life = number(v)? as i32,
            "counters" => p.counters = counters(v, true)?,
            "team" => p.team = Some(count(v)?),
            "range" => p.range = Some(count(v)?),
            "emperor" => p.emperor = v.as_bool().unwrap_or(false),
            "speed" => p.speed = Some(count(v)?),
            "manaPool" => p.mana = text(v)?.to_string(),
            "battlefield" => p.battlefield = pieces(v)?,
            "hand" => p.hand = pieces(v)?,
            "graveyard" => p.graveyard = pieces(v)?,
            "library" => p.library = pieces(v)?,
            "exile" => p.exile = pieces(v)?,
            "command" => p.command = pieces(v)?,
            "ante" => p.ante = pieces(v)?,
            "dungeons" => p.dungeons = Some(texts(v)?),
            // (The order of a graveyard is always kept here.)
            "graveyardOrder" => {}
            "sideDecks" => {
                for d in list(Some(v))? {
                    let d = object(d)?;
                    let kind = d.get("key").and_then(Value::as_str).unwrap_or("");
                    if !matches!(kind, "Planar" | "Scheme") {
                        return Err(format!("side deck {kind}"));
                    }
                    p.decks
                        .extend(pieces(d.get("value").unwrap_or(&Value::Null))?);
                }
            }
            "outsideTheGame" => {
                for c in list(Some(v))? {
                    let c = object(c)?;
                    let card = text(c.get("key").unwrap_or(&Value::Null))?;
                    for _ in 0..count(c.get("value").unwrap_or(&Value::Null))? {
                        p.outside.push(Piece {
                            card: card.to_string(),
                            ..Piece::default()
                        });
                    }
                }
            }
            k => return Err(format!("seat: {k}")),
        }
    }
    Ok(p)
}

fn piece(x: &Object, who: &dyn Fn(&Value) -> Res<usize>) -> Res<Piece> {
    let mut p = Piece::default();
    for (k, v) in x {
        let yes = v.as_bool().unwrap_or(false);
        if v.is_null() || v.as_array().is_some_and(Vec::is_empty) {
            continue;
        }
        match k.as_str() {
            "card" => p.card = text(v)?.to_string(),
            "label" => p.label = Some(text(v)?.to_string()),
            "tapped" => p.tapped = yes,
            "ready" => p.ready = yes,
            "damage" => p.damage = count(v)?,
            "counters" => p.counters = counters(v, false)?,
            "token" => p.token = yes,
            "controller" => p.controller = Some(who(v)?),
            "attached" => p.attached = Some(text(v)?.to_string()),
            "commander" => p.commander = yes,
            "face" => p.face = Some(text(v)?.to_string()),
            "faceDown" => {
                p.face_down = Some(match text(v)? {
                    "Morphed" => FaceDown::Morph,
                    "Disguised" => FaceDown::Disguise,
                    "Manifested" => FaceDown::Manifest,
                    "Cloaked" => FaceDown::Cloak,
                    s => return Err(format!("face down: {s}")),
                })
            }
            "protector" => p.protector = Some(who(v)?),
            "designations" => {
                for d in texts(v)? {
                    match d.as_str() {
                        "Suspected" => p.suspected = true,
                        d => return Err(format!("designation {d}")),
                    }
                }
            }
            k => return Err(format!("placement: {k}")),
        }
    }
    Ok(p)
}

struct Reader {
    names: Vec<String>,
}

impl Reader {
    fn player(&self, v: &Value) -> Res<usize> {
        let n = text(v)?;
        let n = n.strip_prefix('$').unwrap_or(n);
        let i = self.names.iter().position(|x| x == n);
        i.ok_or_else(|| "an unknown player".to_string())
    }

    fn maybe_player(&self, v: &Value) -> Res<Option<usize>> {
        match v.is_null() {
            true => Ok(None),
            false => self.player(v).map(Some),
        }
    }

    fn reference(&self, v: &Value) -> Res<Ref> {
        self.reference_in(text(v)?)
    }

    fn reference_in(&self, s: &str) -> Res<Ref> {
        if let Some(l) = s.strip_prefix('$') {
            return Ok(Ref::Label(l.to_string()));
        }
        let of = |r: &str| Ok::<_, String>(Box::new(self.reference_in(r)?));
        for (p, f) in [
            ("trigger of ", Ref::TriggerOf as fn(Box<Ref>) -> Ref),
            ("ability of ", Ref::AbilityOf),
            ("spell of ", Ref::SpellOf),
        ] {
            if let Some(r) = s.strip_prefix(p) {
                return Ok(f(of(r)?));
            }
        }
        if let Some(n) = s.strip_prefix("stack ").and_then(|n| n.parse().ok()) {
            return Ok(Ref::Stack(n));
        }
        let (gone, s) = match s.strip_prefix("departed ") {
            Some(s) => (true, s),
            None => (false, s),
        };
        let nth = s
            .rsplit_once('#')
            .and_then(|(n, i)| Some((n.to_string(), i.parse().ok()?)));
        let (n, i) = nth.unwrap_or((s.to_string(), 1));
        Ok(match gone {
            true => Ref::Gone(n, i),
            false => Ref::Named(n, i),
        })
    }

    fn references(&self, v: &Value) -> Res<Vec<Ref>> {
        list(Some(v))?.iter().map(|x| self.reference(x)).collect()
    }

    /// `["Creature", "$x"]`, `["Player", "bob"]`; or a bare reference or player.
    fn recipient(&self, v: &Value) -> Res<Ref> {
        match v {
            Value::Array(a) => match a.as_slice() {
                [t, x] if t == "Player" => self.named(x),
                [_, x] => self.reference(x),
                _ => Err("a recipient".into()),
            },
            v => self.named(v),
        }
    }

    /// An object, or a player by name.
    fn named(&self, v: &Value) -> Res<Ref> {
        let s = text(v)?;
        match self.names.iter().any(|n| n == s) {
            true => Ok(Ref::Label(s.to_string())),
            false => self.reference(v),
        }
    }

    fn entry(&self, v: &Value) -> Res<Option<Entry>> {
        let o = object(v)?;
        if o.get("depth").is_some_and(|d| d != 0) {
            return Err("a subgame".into());
        }
        let source = match o.get("source") {
            None | Some(Value::Null) => None,
            Some(s) => Some(self.reference(s)?),
        };
        let mut e = Entry {
            turn: count(field(o, "turn")?)?,
            step: step(field(o, "step")?)?,
            player: self.player(field(o, "player")?)?,
            what: What::Do(Move::Pass),
            source,
            named: false,
            part: false,
        };
        if let Some(c) = o.get("check") {
            e.what = What::Check(self.fact(c)?);
            return Ok(Some(e));
        }
        let (refuse, m) = match (o.get("do"), o.get("refuse")) {
            (Some(m), None) => (false, m),
            (None, Some(m)) => (true, m),
            _ => return Err("an entry of another kind".into()),
        };
        let prompt = m.get("Answer").and_then(|a| a.get("prompt"));
        e.named = prompt.is_some_and(|p| p != "ChooseOptional");
        let Some(m) = self.a_move(m, &mut e.source)? else {
            return Ok(None);
        };
        e.what = match refuse {
            true => What::Refuse(m),
            false => What::Do(m),
        };
        Ok(Some(e))
    }

    fn a_move(&self, v: &Value, source: &mut Option<Ref>) -> Res<Option<Move>> {
        if let Some(s) = v.as_str() {
            return match s {
                "Pass" => Ok(Some(Move::Pass)),
                "Concede" => Ok(Some(Move::Concede)),
                s => Err(format!("do {s}")),
            };
        }
        let (k, x) = single(object(v)?)?;
        Ok(Some(match k {
            "Cast" => {
                let o = object(x)?;
                Move::Cast(self.reference(field(o, "object")?)?, self.choices(o)?)
            }
            "Activate" => {
                let o = object(x)?;
                let n = o.get("ability").filter(|n| !n.is_null());
                let n = n.map(|n| count(n).map(|n| n as usize)).transpose()?;
                Move::Activate(self.reference(field(o, "object")?)?, n, self.choices(o)?)
            }
            "PlayLand" => Move::PlayLand(self.reference(x)?, Choices::default()),
            "Take" => self.take(object(x)?)?,
            "Attack" => Move::Attack(self.references(x)?),
            "ChooseAttackTarget" => Move::AttackTarget(self.named(x)?),
            "ChooseDefender" => Move::Say(Topic::Defender, Said::Pick(vec![self.named(x)?])),
            "Block" => Move::Block(
                object(x)?
                    .iter()
                    .map(|(b, a)| Ok((self.reference_in(b)?, self.references(a)?)))
                    .collect::<Res<_>>()?,
            ),
            "AssignDamage" => Move::AssignDamage(
                object(x)?
                    .iter()
                    .map(|(r, n)| {
                        let r = self.named(&Value::String(r.clone()))?;
                        Ok((r, count(n)?))
                    })
                    .collect::<Res<_>>()?,
            ),
            "ChooseTargets" => Move::Targets(self.slots(x)?),
            "ChooseOptional" => Move::Say(Topic::May, yes_no(x)?),
            "ChooseToPay" => {
                let o = object(x)?;
                let pays = match text(field(o, "decision")?)? {
                    "Pays" => true,
                    "Declines" => false,
                    s => return Err(format!("pay: {s}")),
                };
                if let Some(s) = o.get("source").filter(|s| !s.is_null()) {
                    *source = Some(self.reference(s)?);
                }
                Move::Pay(pays, self.choices(o)?)
            }
            "OrderTriggers" => {
                let one = |x: &Value| match x {
                    Value::Null => Ok(Ref::NoSource),
                    x => self.reference(x),
                };
                let v = list(Some(x))?.iter().map(one).collect::<Res<_>>()?;
                Move::Say(Topic::OrderTriggers, Said::Ordered(v))
            }
            "OrderTimestamps" => Move::Say(Topic::OrderObjects, Said::Ordered(self.references(x)?)),
            "ChooseCopyTarget" => Move::Say(Topic::Copy, self.maybe_one(x)?),
            "ChooseWordSwap" => {
                let o = object(x)?;
                let word = |k: &str| Ok::<_, String>(swap_word(field(o, k)?)?.to_string());
                Move::Say(
                    Topic::WordSwap,
                    Said::Words(vec![word("from")?, word("to")?]),
                )
            }
            "Answer" => {
                let o = object(x)?;
                let prompt = text(field(o, "prompt")?)?;
                let with = o.get("with").unwrap_or(&Value::Null);
                if o.get("unoffered").is_some_and(|u| u == true) {
                    return Err("an answer that wasn't offered".into());
                }
                return self.answer(prompt, with);
            }
            k => return Err(format!("do {k}")),
        }))
    }

    fn maybe_one(&self, v: &Value) -> Res<Said> {
        Ok(match v.is_null() {
            true => Said::Nothing,
            false => Said::Pick(vec![self.named(v)?]),
        })
    }

    /// `{"target": ["$x"]}`.
    fn slots(&self, v: &Value) -> Res<Vec<(String, Vec<Ref>)>> {
        object(v)?
            .iter()
            .map(|(k, r)| {
                let r: Res<Vec<Ref>> = list(Some(r))?.iter().map(|x| self.recipient(x)).collect();
                Ok((k.clone(), r?))
            })
            .collect()
    }

    fn choices(&self, o: &Object) -> Res<Choices> {
        let mut c = Choices::default();
        for (k, v) in o {
            if v.is_null() {
                continue;
            }
            match k.as_str() {
                "object" | "ability" | "action" | "decision" | "source" => {}
                "targets" => {
                    let t: Res<Vec<Ref>> =
                        list(Some(v))?.iter().map(|x| self.recipient(x)).collect();
                    c.targets = Some(t?);
                }
                "targetsBySlot" => c.slots = self.slots(v)?,
                "modes" => c.modes = Some(indices(v)?),
                "x" => c.x = Some(number(v)?),
                "mana" => {
                    let sources = list(Some(v))?.iter().filter(|x| !x.is_null());
                    c.mana = Some(sources.map(|x| self.reference(x)).collect::<Res<_>>()?);
                }
                "yields" => c.yields = list(Some(v))?.iter().map(mana).collect::<Res<_>>()?,
                "face" => c.face = Some(text(v)?.to_string()),
                "faceDown" => c.face_down = v.as_bool(),
                "cost" => c.cost = Some(cost(v).ok_or("a cost of other symbols")?),
                "costOrder" => c.cost_order = Some(indices(v)?),
                "costOffer" => {
                    c.way = Some(match tagged(v)? {
                        ("ByNoKeyword", _) => String::new(),
                        ("ByKeyword", Some(x)) => match tagged(x)? {
                            ("OfFamily", Some(f)) => words(text(f)?),
                            ("OfKeyword", Some(k)) => words(tagged(k)?.0),
                            (t, _) => return Err(format!("cost offer {t}")),
                        },
                        (t, _) => return Err(format!("cost offer {t}")),
                    })
                }
                // (The format has no such keys, and ignores what it doesn't know.)
                "player" | "keyword" | "index" | "sacrifice" | "tap" | "taps" => {}
                k => return Err(format!("choice {k}")),
            }
        }
        Ok(c)
    }

    fn take(&self, o: &Object) -> Res<Move> {
        let a = text(field(o, "action")?)?;
        let (verb, rest) = a.split_once(' ').unwrap_or((a, ""));
        let c = self.choices(o)?;
        let one = |r: &str| self.reference_in(r);
        // (`{` begins what tells apart offers of the same kind for one object.)
        if rest.contains('{') {
            return Err(format!("take {verb} with details"));
        }
        let of = match verb {
            "TurnFaceUp" => Special::TurnFaceUp,
            "Foretell" => Special::Foretell,
            "Suspend" => Special::Suspend,
            "Plot" => Special::Plot,
            // (Which of several alike is a number after the object.)
            "EndEffect" => {
                let (r, _) = last_number(rest);
                return Ok(Move::Special(Special::EndEffect, Some(one(r)?), c));
            }
            "Ignore" => Special::Ignore,
            "DiscardFromHand" => Special::Discard,
            "PayLifeForMana" => return Ok(Move::Special(Special::PayLifeForMana, None, c)),
            "RollPlanarDie" => return Ok(Move::Special(Special::RollPlanarDie, None, c)),
            "ActivateManaAbility" => {
                let (r, n) = last_number(rest);
                return Ok(Move::ManaAbility(one(r)?, n, c));
            }
            "Activate" => {
                let (r, n) = last_number(rest);
                return Ok(Move::Activate(one(r)?, n, c));
            }
            "PlayLand" | "Cast" => {
                let (r, face) = faced(rest);
                let c = Choices {
                    face: face.or(c.face.clone()),
                    ..c
                };
                return Ok(match verb {
                    "Cast" => Move::Cast(one(&r)?, c),
                    _ => Move::PlayLand(one(&r)?, c),
                });
            }
            "Pass" => return Ok(Move::Pass),
            "Unlock" => {
                // (The object, then the name of the half.)
                let (r, half) = match rest.strip_prefix('$') {
                    Some(_) => rest.split_once(' ').unwrap_or((rest, "")),
                    None => (rest, ""),
                };
                let half = (!half.is_empty()).then(|| half.to_string());
                return Ok(Move::Special(Special::Unlock(half), Some(one(r)?), c));
            }
            v => return Err(format!("take {v}")),
        };
        let (rest, way) = match procedure(rest) {
            Some((r, w)) if of == Special::TurnFaceUp => (r, Some(w)),
            _ => (rest, None),
        };
        let c = Choices { way, ..c };
        Ok(Move::Special(of, Some(one(rest)?), c))
    }

    /// An answer to one of their prompts.
    fn answer(&self, prompt: &str, v: &Value) -> Res<Option<Move>> {
        let pick = |t: Topic| Ok::<_, String>(Move::Say(t, Said::Pick(self.many(v)?)));
        let one = |t: Topic| Ok::<_, String>(Move::Say(t, self.maybe_one(v)?));
        let say = |t: Topic, s: Said| Move::Say(t, s);
        let unread = || Move::Say(Topic::Other, Said::Unread(prompt.to_string()));
        // (A place, or all of them in a new order.)
        let places = |t: Topic| {
            let v = match v {
                Value::Null => return Ok(say(t, Said::Nothing)),
                Value::Array(_) => indices(v)?,
                v => vec![count(v)? as usize],
            };
            Ok::<_, String>(say(t, Said::Places(prompt.to_string(), v)))
        };
        Ok(Some(match prompt {
            "ChooseReplacement" => places(Topic::Replacement)?,
            "ChooseCost" => places(Topic::Cost)?,
            "ChooseClause" | "ChooseDieResult" | "ChooseRoom" | "ChooseEntryOption"
            | "ChooseLearn" | "ChooseDungeon" | "ChooseTokenKind" | "ChooseManaYield" => {
                places(Topic::Option)?
            }
            "ChooseHeldPermission" => places(Topic::Permission)?,
            "ChoosePlayPermission" => match v {
                Value::Null => say(Topic::Permission, Said::Nothing),
                v => match list(Some(v))? {
                    [by, ..] => say(Topic::Permission, Said::Pick(vec![self.reference(by)?])),
                    _ => return Err("a permission".into()),
                },
            },
            "OrderTriggers" => places(Topic::OrderTriggers)?,
            "OrderTimestamps" | "OrderEntries" => places(Topic::OrderObjects)?,
            "OrderForEach"
            | "OrderComponentCards"
            | "OrderManaActivations"
            | "ArrangeLibraryArrivals"
            | "ArrangeLibraryCards" => places(Topic::Order)?,
            "ArrangeGraveyardCards" if v.is_array() => places(Topic::Order)?,
            "AnnounceHybridHalf" | "ChooseHybridHalf" => {
                let half = match tagged(v)? {
                    ("Generic", _) => "PaysGeneric".into(),
                    _ => mana_type(v)?.to_string(),
                };
                say(Topic::Symbol, Said::Word(half))
            }
            "AnnouncePhyrexianPayment" | "AnnounceHybridPayment" => {
                say(Topic::Symbol, Said::Word(text(v)?.to_string()))
            }
            "ChooseSearchZones" => {
                // (What has no zone is outside the game.)
                let zone = |z: &Value| match z {
                    Value::Null => Ok("Outside".to_string()),
                    z => text(z).map(str::to_string),
                };
                let v = list(Some(v))?.iter().map(zone).collect::<Res<_>>()?;
                say(Topic::Zones, Said::Words(v))
            }
            "ChooseLoopMembers" => pick(Topic::Members)?,
            "ChooseTimeTravel" => {
                let one = |x: &Value| match list(Some(x))? {
                    [r, how] => Ok((self.recipient(r)?, u32::from(how == "Add"))),
                    _ => Err("time travel".to_string()),
                };
                let v = list(Some(v))?.iter().map(one).collect::<Res<_>>()?;
                say(Topic::Time, Said::Amounts(v))
            }
            // (Counted from 0; a random number is from 1.)
            "RandomClause" => say(Topic::Random, Said::Number(number(v)? + 1)),
            "ChooseCounterRemovalAmong"
            | "ChooseCounterRemovalAtLeast"
            | "ChooseCounterRemovalUpTo" => say(Topic::Counters, Said::Amounts(self.amounts(v)?)),
            "ChoosePlacedCounter"
            | "ChoosePlacedCounterOrNone"
            | "ChooseEntryCounter"
            | "ChooseAnotherCounter"
            | "ChooseCopiedCounter"
            | "ChooseMovedCounter"
            | "ChooseMovedCounterOrNone" => match v {
                Value::Null => say(Topic::Word, Said::Nothing),
                Value::String(s) => say(Topic::Word, Said::Word(words(s))),
                v => say(Topic::Word, Said::Word(counter(v)?)),
            },
            "ChooseDesignation" => {
                let s = text(v)?;
                let s = s.strip_suffix("Sector").unwrap_or(s);
                say(Topic::Word, Said::Word(s.to_string()))
            }
            "ChooseCombatDamageMeasure" => say(Topic::Word, Said::Word(words(text(v)?))),
            // (Not to take what is offered beside the mana of a payment.)
            "PayLifeForMana" if v == "Declines" => say(Topic::MoreMana, Said::Nothing),
            "DeclareBands" => {
                let bands = list(Some(v))?.iter().map(|b| self.many(b));
                say(Topic::Bands, Said::Groups(bands.collect::<Res<_>>()?))
            }
            "Shuffle" => pick(Topic::Shuffle)?,
            "RollDie" => say(Topic::Die, Said::Number(number(v)?)),
            "FlipCoin" => say(Topic::Coin, heads(v)?),
            "CallCoin" => say(Topic::CallCoin, heads(v)?),
            "RandomObject" | "RandomCard" | "RandomPlayer" | "RandomTarget" => {
                say(Topic::Random, Said::Pick(vec![self.recipient(v)?]))
            }
            "RandomNumber" => say(Topic::Random, Said::Number(number(v)?)),
            "ChooseSacrifices" | "ChooseAnyNumberToSacrifice" | "ChooseSacrificesForTotalPower" => {
                pick(Topic::Sacrifice)?
            }
            "ChooseDiscard" | "ChooseAnyNumberToDiscard" => pick(Topic::Discard)?,
            "Search" => pick(Topic::Search)?,
            "ChooseCardFromAmong"
            | "ChoosePermanent"
            | "ChooseCardInHand"
            | "ChooseCardInGraveyard"
            | "ChooseDamageSource"
            | "ChooseAttachment"
            | "ChooseOpponent"
            | "ChoosePlayer"
            | "ChooseLegend"
            | "ChooseRingBearer"
            | "ChooseBlight"
            | "ChooseAmass"
            | "ChooseBolster"
            | "ChooseProtector"
            | "ChooseEnlist"
            | "ChooseEncode"
            | "ChooseBehold"
            | "ChooseRevealOnEntry"
            | "ChooseAssistant"
            | "ChooseCounterRemoval"
            | "ChooseRerolledDie" => one(Topic::Choose)?,
            // (Who of a team is asked or comes first.)
            "ChooseActivePlayer" => one(Topic::Order)?,
            // (The card, and as what it's cast.)
            "ChooseOfferedCastSpell" | "CastWhileSearching" => match v {
                Value::Null => say(Topic::Choose, Said::Nothing),
                v => match list(Some(v))? {
                    [card, ..] => say(Topic::Choose, Said::Pick(vec![self.recipient(card)?])),
                    _ => unread(),
                },
            },
            "ChooseCopyTarget" => one(Topic::Copy)?,
            "ChooseDefender" => one(Topic::Defender)?,
            "ChooseAnyNumberOfPermanents"
            | "ChooseTaps"
            | "ChooseUntaps"
            | "ChooseTapsForTotalPower"
            | "ChooseCardsFromAmong"
            | "ChooseCardsInHand"
            | "ChooseCardsInGraveyards"
            | "ChooseReturns"
            | "ChooseAnyNumberToUntap"
            | "ChooseExilesFromGraveyard"
            | "ChooseExilesTotalling"
            | "ChooseExiles"
            | "ChooseMaterials"
            | "ChooseAnyNumberToReveal"
            | "ChooseAnyNumberToExile"
            | "ChooseSplice"
            | "ChooseAnyNumberIntoPile"
            | "ChoosePile" => pick(Topic::Choose)?,
            "ChooseProliferate" => {
                let mut all = Vec::new();
                for part in list(Some(v))? {
                    all.extend(self.many(part)?);
                }
                say(Topic::Proliferate, Said::Pick(all))
            }
            "ChooseScry" | "ChooseSurveil" | "ChooseFateseal" => {
                let parts = list(Some(v))?;
                let part = |i: usize| match parts.get(i) {
                    Some(x) => self.many(x),
                    None => Ok(vec![]),
                };
                say(Topic::Look, Said::Split(part(0)?, part(1)?))
            }
            "ChooseOptional"
            | "OfferedCast"
            | "ChooseExert"
            | "ChooseExplore"
            | "ChooseDredge"
            | "ChooseRepeat"
            | "ChooseTribute"
            | "ChooseRiot"
            | "ChoosePayLifeOnEntry"
            | "OfferedMiracleReveal"
            | "ChoosePutExiledOnEntry"
            | "ChooseUnleash"
            | "ChoosePrevention"
            | "ChooseRedirect"
            | "ChooseSubstitute"
            | "OfferedExtra"
            | "OfferedTokenCopy"
            | "ChooseTurnUpAttachment"
            | "ChooseCombatDamageOption"
            | "ChoosePreventionRider"
            | "Rethrow" => say(Topic::May, yes_no(v)?),
            "ReturnCommander" => say(Topic::Commander, yes_no(v)?),
            "ReverseManaAbilities" => say(Topic::ReverseMana, yes_no(v)?),
            "ChooseEntwine" | "ChooseBuyback" => say(Topic::OptionalCost, yes_no(v)?),
            "ChooseKicker" => say(Topic::OptionalCost, Said::Number(number(v)?)),
            "ChooseToPay" => match yes_no(v)? {
                Said::Yes => Move::Pay(true, Choices::default()),
                _ => Move::Pay(false, Choices::default()),
            },
            "ChooseManaSource" => one(Topic::ManaSource)?,
            "ChooseExtraManaSource" => one(Topic::MoreMana)?,
            "ChooseModes" => say(Topic::Modes, Said::Indices(indices(v)?)),
            "ChooseX" => say(Topic::X, Said::Number(number(v)?)),
            "ChooseNumber"
            | "ChoosePaidEnergy"
            | "ChooseReadAheadChapter"
            | "ChooseAssistAmount" => say(Topic::Number, Said::Number(number(v)?)),
            "ChooseColor"
            | "ChooseCardName"
            | "ChooseCreatureType"
            | "ChooseWord"
            | "ChooseCardType"
            | "ChooseBasicLandType"
            | "ChooseLandType"
            | "ChoosePlaneswalkerType"
            | "ChooseNonbasicLandType"
            | "ChooseParity"
            | "ChooseMutateSide"
            | "ChooseClash"
            | "ChooseLibraryEnd"
            | "ChooseHalf"
            | "ChooseConjuredCard"
            | "ChooseGuess"
            | "ChooseLandOrNonland"
            | "ChooseForage"
            | "ChooseCoinResult" => match v {
                Value::Null => say(Topic::Word, Said::Nothing),
                Value::String(s) => say(Topic::Word, Said::Word(s.clone())),
                v => say(Topic::Word, Said::Word(tagged(v)?.0.to_string())),
            },
            "ChooseVote" => match v {
                Value::Null => say(Topic::Vote, Said::Nothing),
                Value::String(s) if s.starts_with('$') || self.names.contains(s) => {
                    say(Topic::Vote, Said::Pick(vec![self.named(v)?]))
                }
                v => say(Topic::Vote, Said::Word(text(v)?.to_string())),
            },
            "ChooseManaType" => {
                let c = mana_type(v)?;
                say(Topic::ManaType, Said::Word(c.to_string()))
            }
            "ChooseTargets" => {
                let mut slots = Vec::new();
                for s in list(Some(v))? {
                    match list(Some(s))? {
                        [n, r] => {
                            let r: Res<Vec<Ref>> = list(Some(r))?
                                .iter()
                                .map(|x| match x.as_array().map(Vec::as_slice) {
                                    Some([_, o]) if o.is_object() => Err("a pile as target".into()),
                                    _ => self.recipient(x),
                                })
                                .collect();
                            slots.push((text(n)?.to_string(), r?));
                        }
                        _ => return Err("targets of another form".into()),
                    }
                }
                Move::Targets(slots)
            }
            "AnnounceTargets" => {
                let mut slots = Vec::new();
                for s in list(Some(v))? {
                    match list(Some(s))? {
                        [n, k] => slots.push((text(n)?.to_string(), count(k)?)),
                        _ => return Err("a number of targets".into()),
                    }
                }
                Move::TargetCounts(slots)
            }
            "ChooseAttackTarget" => Move::AttackTarget(self.recipient(v)?),
            "ChooseDivision" | "ChooseDistribution" => {
                say(Topic::Divide, Said::Amounts(self.amounts(v)?))
            }
            "AssignCombatDamage" => Move::AssignDamage(self.amounts(v)?),
            "DeclareAttackers" => Move::Attack(self.many(v)?),
            "OrderCostComponents" => say(Topic::CostOrder, Said::Indices(indices(v)?)),
            _ => unread(),
        }))
    }

    fn many(&self, v: &Value) -> Res<Vec<Ref>> {
        list(Some(v))?.iter().map(|x| self.recipient(x)).collect()
    }

    fn amounts(&self, v: &Value) -> Res<Vec<(Ref, u32)>> {
        list(Some(v))?
            .iter()
            .map(|x| match list(Some(x))? {
                [r, n] => Ok((self.recipient(r)?, count(n)?)),
                _ => Err("an amount".into()),
            })
            .collect()
    }

    fn fact(&self, v: &Value) -> Res<Fact> {
        let (k, x) = single(object(v)?)?;
        let o = object(x)?;
        let player = || self.player(field(o, "player")?);
        let obj = || self.reference(field(o, "object")?);
        Ok(match k {
            "Count" => Fact::Count(
                player()?,
                place(field(o, "zone")?)?,
                text(field(o, "card")?)?.to_string(),
                count(field(o, "count")?)?,
            ),
            "Life" => Fact::Life(player()?, number(field(o, "life")?)? as i32),
            "PowerToughness" => {
                let n = |k: &str| match o.get(k) {
                    None | Some(Value::Null) => Ok(None),
                    Some(v) => number(v).map(|n| Some(n as i32)),
                };
                let pt = match (n("power")?, n("toughness")?) {
                    (Some(p), Some(t)) => Some((p, t)),
                    (None, None) => None,
                    _ => return Err("power without toughness".into()),
                };
                Fact::PowerToughness(obj()?, pt)
            }
            "Tapped" => {
                let t = field(o, "tapped")?.as_bool().ok_or("tapped")?;
                Fact::Tapped(obj()?, t)
            }
            "Damage" => Fact::Damage(obj()?, count(field(o, "damage")?)?),
            "Counters" => Fact::Counters(
                obj()?,
                counter(field(o, "kind")?)?,
                count(field(o, "count")?)?,
            ),
            "PlayerCounters" => Fact::PlayerCounters(
                player()?,
                words(text(field(o, "kind")?)?),
                count(field(o, "count")?)?,
            ),
            "Types" => Fact::Types(obj()?, texts(field(o, "types")?)?),
            "Subtypes" => Fact::Subtypes(obj()?, texts(field(o, "subtypes")?)?),
            "Names" => Fact::Names(obj()?, texts(field(o, "names")?)?),
            "Keywords" => Fact::Keyword(
                obj()?,
                keyword(field(o, "keyword")?)?,
                count(field(o, "count")?)?,
            ),
            "ManaValue" => Fact::ManaValue(obj()?, count(field(o, "value")?)?),
            "Attackers" => {
                let a = object(field(o, "attackers")?)?;
                let a: Res<_> = a
                    .iter()
                    .map(|(k, v)| Ok((self.reference_in(k)?, self.named(v)?)))
                    .collect();
                Fact::Attackers(a?)
            }
            "Blockers" => {
                let b = match o.get("blockers") {
                    None | Some(Value::Null) => None,
                    Some(b) => Some(self.references(b)?),
                };
                Fact::Blockers(self.reference(field(o, "attacker")?)?, b)
            }
            "Defenders" => {
                let p: Res<_> = list(o.get("players"))?
                    .iter()
                    .map(|p| self.player(p))
                    .collect();
                Fact::Defenders(p?)
            }
            "Monarch" => match o.keys().all(|k| k == "player") {
                true => Fact::Monarch(self.maybe_player(field(o, "player")?)?),
                false => return Err("check Monarch of a crown".into()),
            },
            "View" => self.view(o)?,
            k => return Err(format!("check {k}")),
        })
    }

    fn view(&self, o: &Object) -> Res<Fact> {
        let of = field(o, "of")?;
        let of = match of.as_str() {
            Some(s) => s,
            None => tagged(of)?.0,
        };
        let is = field(o, "is")?;
        let player = || self.player(field(o, "player")?);
        let obj = || self.reference(field(o, "object")?);
        Ok(match of {
            "Stack" => Fact::Stack(self.references(is)?),
            "Zone" => Fact::Zone(player()?, place(field(o, "zone")?)?, self.references(is)?),
            "Controller" => Fact::Controller(obj()?, self.maybe_player(is)?),
            "Owner" => Fact::Owner(obj()?, self.player(is)?),
            "ManaPool" => Fact::ManaPool(player()?, mana(is)?),
            "Colors" => {
                let c: Option<String> = texts(is)?.iter().map(|c| colour(c)).collect();
                Fact::Colors(obj()?, c.ok_or("check of a colour")?)
            }
            "AttachedTo" => {
                let to = match is.is_null() {
                    true => None,
                    false => Some(self.named(is)?),
                };
                Fact::Attached(obj()?, to)
            }
            "ActivePlayer" => Fact::Active(self.player(is)?),
            "Priority" => Fact::Priority(self.maybe_player(is)?),
            "Step" => Fact::Step(step(is)?),
            "Supertypes" => Fact::Supertypes(obj()?, texts(is)?),
            "RingBearer" => Fact::RingBearer(obj()?, self.maybe_player(is)?),
            "Protector" => Fact::Protector(obj()?, self.maybe_player(is)?),
            "Speed" => Fact::Speed(player()?, is.as_u64().map(|n| n as u32)),
            "Daytime" => Fact::Day(is.as_str().map(|s| s == "Day")),
            "Result" => Fact::Result(match is {
                Value::Null => None,
                Value::String(s) if s == "Drawn" => Some(Outcome::Drawn),
                Value::Object(x) => match single(x)? {
                    ("won", p) => Some(Outcome::Won(self.player(p)?)),
                    ("teamWon", t) => Some(Outcome::TeamWon(count(t)?)),
                    (k, _) => return Err(format!("result {k}")),
                },
                _ => return Err("a result".into()),
            }),
            "Designations" if o.contains_key("player") => {
                Fact::PlayerDesignations(player()?, texts(is)?)
            }
            "Designations" => Fact::Designations(obj()?, texts(is)?),
            "Offered" => {
                let mut out = Vec::new();
                for l in texts(is)? {
                    let (w, rest) = l.split_once(' ').unwrap_or((&l, ""));
                    if rest.contains('{') {
                        return Err("an offer with details".into());
                    }
                    let (r, n) = match w {
                        "Activate" | "ActivateManaAbility" | "EndEffect" => last_number(rest),
                        _ => (rest, None),
                    };
                    // "$x A Face"
                    let (r, face) = match procedure(r) {
                        Some((r, _)) if w == "TurnFaceUp" => {
                            let way = r.len() + 1;
                            (r.to_string(), Some(rest[way..].to_string()))
                        }
                        _ => faced(r),
                    };
                    let r = r.as_str();
                    let object = match r.is_empty() {
                        true => None,
                        false => Some(self.reference_in(r)?),
                    };
                    out.push(Offer {
                        what: w.to_string(),
                        object,
                        face,
                        index: n,
                    });
                }
                Fact::Offered(player()?, out)
            }
            "Prompt" => Fact::Question(self.asked(is)?),
            k => return Err(format!("view {k}")),
        })
    }

    /// What one of their prompts offers, where it's a choice among things or of a number.
    fn asked(&self, v: &Value) -> Res<Asked> {
        let o = object(v)?;
        let kind = text(field(o, "kind")?)?;
        let other = || format!("view Prompt {kind}");
        let offer = object(field(o, "offer")?).map_err(|_| other())?;
        // (What is of the question itself, or told by the cards offered.)
        let known = |more: &[&str]| {
            let all = ["source", "purpose", "names", "variable"];
            offer.iter().all(|(k, v)| {
                let k = k.as_str();
                let none = k == "earlier" && v.as_array().is_some_and(Vec::is_empty);
                none || all.contains(&k) || more.contains(&k)
            })
        };
        let n = |k: &str| offer.get(k).map(count).transpose();
        let among = |k: &str, least, most| {
            let of = self.many(field(offer, k)?)?;
            Ok::<_, String>(Asked::Among { of, least, most })
        };
        Ok(match kind {
            "ChooseCardFromAmong"
            | "ChoosePermanent"
            | "ChooseCardInGraveyard"
            | "ChooseCardInHand"
            | "ChooseAttachment"
            | "ChooseAttackTarget"
            | "ChooseCopyTarget"
                if known(&["options"]) =>
            {
                among("options", None, None)?
            }
            "ChooseOpponent" | "ChoosePlayer" | "ChooseDefender" if known(&["players"]) => {
                among("players", None, None)?
            }
            "ChooseAnyNumberOfPermanents"
            | "ChooseSacrifices"
            | "ChooseCardsFromAmong"
            | "ChooseAnyNumberToReveal"
            | "ChooseAnyNumberToSacrifice"
            | "ChooseAnyNumberToDiscard"
                if known(&["among", "least", "most"]) =>
            {
                let of = list(Some(field(offer, "among")?))?.len() as u32;
                among("among", n("least")?, Some(n("most")?.unwrap_or(of)))?
            }
            "Search" if known(&["from", "count"]) => among("from", None, n("count")?)?,
            "ChooseDiscard" if known(&["from", "count"]) => {
                among("from", n("count")?, n("count")?)?
            }
            "ChooseScry" | "ChooseSurveil" if known(&["from"]) => among("from", None, None)?,
            "ChooseTargets" if known(&["slots"]) => {
                // (Several targets are asked for one after the other here.)
                let slots = list(Some(field(offer, "slots")?))?;
                let [slot] = slots else {
                    return Err("view Prompt of several targets".into());
                };
                match list(Some(slot))? {
                    [_, x] => match list(Some(x))? {
                        [most, of] => Asked::Among {
                            of: self.many(of)?,
                            least: None,
                            most: Some(count(most)?),
                        },
                        _ => return Err(other()),
                    },
                    _ => return Err(other()),
                }
            }
            "ChooseX" | "ChooseNumber" if known(&["least", "greatest"]) => Asked::Number {
                least: number(field(offer, "least")?)?,
                most: offer.get("greatest").map(number).transpose()?,
            },
            "ChooseModes" if known(&["among", "least", "most"]) => Asked::Modes {
                of: list(Some(field(offer, "among")?))?
                    .iter()
                    .map(|v| count(v).map(|n| n as usize))
                    .collect::<Res<_>>()?,
                least: count(field(offer, "least")?)?,
                most: count(field(offer, "most")?)?,
            },
            "OfferedCast" if known(&["name", "options"]) => Asked::YesNo,
            "ChooseOptional" if known(&["options"]) => Asked::YesNo,
            "DeclareAttackers" if known(&["attackers"]) => {
                Asked::Attackers(self.many(field(offer, "attackers")?)?)
            }
            "DeclareBlockers" if known(&["blockers", "attackers"]) => {
                let v = list(Some(field(offer, "blockers")?))?;
                let one = |x: &Value| match list(Some(x))? {
                    [b, a] => Ok((self.recipient(b)?, self.many(a)?)),
                    _ => Err(other()),
                };
                Asked::Blockers(v.iter().map(one).collect::<Res<_>>()?)
            }
            _ => return Err(other()),
        })
    }
}

/// "$x 1": the reference and the place of the ability.
fn last_number(s: &str) -> (&str, Option<usize>) {
    match s.rsplit_once(' ').map(|(r, n)| (r, n.parse())) {
        Some((r, Ok(n))) => (r, Some(n)),
        _ => (s, None),
    }
}

fn yes_no(v: &Value) -> Res<Said> {
    Ok(match text(v)? {
        "Exercises" | "Pays" | "Returns" | "BuysBack" | "Entwines" => Said::Yes,
        "Declines" | "Leaves" => Said::No,
        s => return Err(format!("yes or no: {s}")),
    })
}

fn heads(v: &Value) -> Res<Said> {
    Ok(match text(v)? {
        "Heads" => Said::Yes,
        "Tails" => Said::No,
        s => return Err(format!("a coin: {s}")),
    })
}

/// A word a text change replaces: a colour, a land type or a creature type.
fn swap_word(v: &Value) -> Res<&str> {
    match tagged(v)? {
        (_, Some(x)) => text(x),
        (t, None) => Ok(t),
    }
}

/// A keyword as the rules write it: "protection from red", "ward {2}", "toxic 1".
fn keyword(v: &Value) -> Res<String> {
    let (k, x) = tagged(v)?;
    let name = words(k);
    let Some(x) = x else { return Ok(name) };
    let quality = |v: &Value| -> Res<String> {
        let (t, q) = tagged(v)?;
        let q = q.and_then(Value::as_str).unwrap_or("");
        match t {
            "HasColor" => Ok(q.to_lowercase()),
            "HasCardType" => Ok(plural(&q.to_lowercase())),
            "HasSubtype" => Ok(plural(q)),
            t => Err(format!("keyword {k} of {t}")),
        }
    };
    if k == "Protection" {
        let o = object(x)?;
        if o.get("spares").is_some_and(|s| !s.is_null()) {
            return Err("keyword Protection with an exception".into());
        }
        return Ok(format!(
            "protection from {}",
            quality(field(o, "quality")?)?
        ));
    }
    if k == "Hexproof" {
        return Ok(format!("hexproof from {}", quality(x)?));
    }
    if k == "Landwalk" {
        return match tagged(x)? {
            ("HasSubtype", Some(s)) => Ok(format!("{}walk", text(s)?.to_lowercase())),
            (t, _) => Err(format!("keyword Landwalk of {t}")),
        };
    }
    let fixed = |v: &Value| match tagged(v) {
        Ok(("Fixed", Some(n))) => n.as_u64(),
        _ => v.as_u64(),
    };
    if let Some(n) = fixed(x) {
        return Ok(format!("{name} {n}"));
    }
    let o = object(x)?;
    if let Some(n) = o.get("power").or(o.get("amount")).and_then(fixed) {
        return Ok(format!("{name} {n}"));
    }
    let c = o.get("cost").and_then(Value::as_object).unwrap_or(o);
    let parts = c
        .get("components")
        .is_some_and(|c| !c.is_null() && *c != Value::Array(vec![]));
    let extra = o
        .keys()
        .any(|k| k != "cost" && k != "mana" && !o[k].is_null());
    match c.get("mana").and_then(cost) {
        Some(m) if !parts && !extra => Ok(format!("{name} {m}")),
        _ => Err(format!("keyword {k} of another form")),
    }
}

fn plural(s: &str) -> String {
    match s {
        "sorcery" => "sorceries".into(),
        "Elf" => "Elves".into(),
        "Wolf" => "Wolves".into(),
        "Werewolf" => "Werewolves".into(),
        s => format!("{s}s"),
    }
}
