//! One ability reduced to *facets*: named sets of short tokens, each of which every source
//! can say the same way (`who:draw` = {`you`}, `flt` = {`creature`, `ctrl:opp`}, ...).
//!
//! Unlike forge-compare's [`Summary`](crate::forge_compare::summary), a facet can be *open*:
//! the reader met a construct it doesn't know there. An open facet still says what it has,
//! but never that something is missing, so an unknown construct abstains instead of
//! disagreeing (see [`super::vote`]).

use std::collections::{BTreeMap, BTreeSet};

/// A set of tokens, possibly incomplete.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Feat {
    pub set: BTreeSet<String>,
    pub open: bool,
}

impl Feat {
    pub fn unknown() -> Feat {
        Feat {
            set: BTreeSet::new(),
            open: true,
        }
    }
    pub fn one(s: impl Into<String>) -> Feat {
        Feat {
            set: [s.into()].into(),
            open: false,
        }
    }
    pub fn none() -> Feat {
        Feat::default()
    }
    pub fn add(&mut self, s: impl Into<String>) {
        self.set.insert(s.into());
    }
    pub fn join(&mut self, o: Feat) {
        self.set.extend(o.set);
        self.open |= o.open;
    }
    /// The features of "not ...".
    pub fn negated(self) -> Feat {
        let mut out = Feat {
            set: BTreeSet::new(),
            open: self.open,
        };
        for s in self.set {
            match s.as_str() {
                "self" => out.add("other"),
                "other" => out.add("self"),
                "ctrl:you" => out.add("ctrl:opp"),
                "ctrl:opp" => out.add("ctrl:you"),
                "own:you" => out.add("own:opp"),
                "tapped" => out.add("untapped"),
                "untapped" => out.add("tapped"),
                "blocked" => out.add("unblocked"),
                _ => match s.strip_prefix('!') {
                    Some(p) => out.add(p),
                    None => match flip(&s) {
                        Some(f) => out.add(f),
                        None => out.add(format!("!{s}")),
                    },
                },
            }
        }
        out
    }
    /// Of a condition that must not hold, only whose turn it is not is told.
    pub fn another_turn(self) -> Feat {
        let not = |s: String| match s.strip_prefix("turn:") {
            Some("you") => "turn:notyou".into(),
            Some("notyou") => "turn:you".into(),
            Some(w) => format!("turn:not{w}"),
            None => s,
        };
        Feat {
            set: self.set.into_iter().map(not).collect(),
            open: self.open,
        }
    }
}

/// A condition on whose turn it is: "as long as it's your turn" (`you`), "during an
/// opponent's turn" (`opp`), "during turns other than yours" (`notyou`), another player's
/// (`that`).
pub fn turn(whose: &str) -> Feat {
    let mut f = Feat::one("turn");
    f.add(format!("turn:{whose}"));
    f
}

/// "power>=4" negated is "power<=3".
fn flip(s: &str) -> Option<String> {
    for (a, b, d) in [(">=", "<=", -1), ("<=", ">=", 1)] {
        if let Some((l, r)) = s.split_once(a) {
            let n: i64 = r.parse().ok()?;
            return Some(format!("{l}{b}{}", n + d));
        }
    }
    None
}

/// A comparison with a number, strict ones turned into inclusive ones: `power>=4`.
/// `n` None: compared with something that isn't a fixed number.
pub fn cmp(what: &str, op: &str, n: Option<i64>) -> String {
    let (op, d) = match op {
        ">" => (">=", 1),
        "<" => ("<=", -1),
        o => (o, 0),
    };
    match n {
        Some(n) => format!("{what}{op}{}", n + d),
        None => format!("{what}{op}?"),
    }
}

/// What an instruction's amount is: a fixed number, or `dyn` (X, a count, "that much").
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Amt {
    N(i64),
    Dyn,
    Unknown,
}

/// How an instruction is done: under a "you may", a condition, a delayed trigger.
#[derive(Clone, Debug, Default)]
pub struct Cx {
    pub may: bool,
    pub cond: bool,
    pub later: bool,
    /// The player an enclosing construct makes act ("each player ...", "target player ...").
    pub who: Option<String>,
    /// That player is only whom the instruction names ("for each opponent, you ..."), not
    /// the one who acts.
    pub iter_only: bool,
    /// Done once for each of something: how many in all is told elsewhere.
    pub many: bool,
}

/// One ability.
#[derive(Clone, Debug, Default)]
pub struct Ab {
    /// `spell`, `activated`, `triggered`, `static` or `replacement`.
    pub kind: &'static str,
    /// Granted by another ability, or an ability of a token or an emblem.
    pub nested: bool,
    pub text: String,
    pub f: BTreeMap<String, BTreeSet<String>>,
    pub open: BTreeSet<String>,
}

impl Ab {
    pub fn new(kind: &'static str, nested: bool, text: &str) -> Ab {
        Ab {
            kind,
            nested,
            text: text.to_string(),
            ..Ab::default()
        }
    }
    pub fn add(&mut self, key: &str, val: impl Into<String>) {
        self.f.entry(key.into()).or_default().insert(val.into());
    }
    pub fn doubt(&mut self, key: &str) {
        self.open.insert(key.into());
    }
    pub fn feat(&mut self, key: &str, f: Feat) {
        if f.open {
            self.doubt(key);
        }
        if !f.set.is_empty() {
            self.f.entry(key.into()).or_default().extend(f.set);
        }
    }
    pub fn get(&self, key: &str) -> Option<&BTreeSet<String>> {
        self.f.get(key)
    }
    pub fn has(&self, key: &str, val: &str) -> bool {
        self.f.get(key).is_some_and(|s| s.contains(val))
    }

    /// Records an instruction. `who`: the player who does it (or has it done to them);
    /// `obj`: what it is done to. None: this kind has no such role here.
    pub fn eff(
        &mut self,
        cx: &Cx,
        kind: &str,
        who: Option<Feat>,
        obj: Option<Feat>,
        amt: Option<Amt>,
    ) {
        self.add("eff", kind);
        if let Some(mut w) = who {
            if let Some(by) = &cx.who {
                // "Target player draws": the enclosing subject is the player.
                if !cx.iter_only && w.set.remove("you") || w.set.remove("iter") {
                    if by == "?" {
                        w.open = true;
                    } else {
                        w.add(by.clone());
                    }
                }
            }
            self.feat(&format!("who:{kind}"), w);
        }
        if let Some(o) = obj {
            self.feat(&format!("obj:{kind}"), o);
        }
        match amt {
            Some(Amt::N(n)) => self.add(&format!("amt:{kind}"), n.abs().to_string()),
            Some(Amt::Dyn) => self.add(&format!("amt:{kind}"), "dyn"),
            Some(Amt::Unknown) => self.doubt(&format!("amt:{kind}")),
            None => {}
        }
        if cx.many {
            self.doubt(&format!("amt:{kind}"));
        }
        let yn = |b: bool| if b { "yes" } else { "no" };
        // "You may ... If you do, ..." is an option to one source and a condition to
        // another: whether the instruction always happens is what all can say.
        self.add(&format!("may:{kind}"), yn(cx.may || cx.cond));
        self.add(&format!("later:{kind}"), yn(cx.later));
    }

    /// An instruction the reader doesn't know: the ability's effects are open.
    pub fn eff_unknown(&mut self, what: &str) {
        self.doubt("eff");
        self.add("?", what);
    }

    /// Takes in what was read apart, with `you` renamed to the player who acts there.
    pub fn absorb(&mut self, o: Ab, who: Option<&str>) {
        for (k, s) in o.f {
            let e = self.f.entry(k.clone()).or_default();
            for x in s {
                match (who, k.as_str(), x.as_str()) {
                    (Some(w), "flt" | "tgt", "ctrl:you") => e.insert(format!("ctrl:{w}")),
                    (Some(w), "flt" | "tgt", "own:you") => e.insert(format!("own:{w}")),
                    (Some(w), "mayby" | "payer", "you") => e.insert(w.to_string()),
                    _ => e.insert(x),
                };
            }
        }
        self.open.extend(o.open);
    }

    /// Settles the references whose meaning depends on the whole ability: "that creature"
    /// of a self trigger is this object, "that player" of a "you" trigger is you.
    pub fn finish(mut self) -> Ab {
        let only = |ab: &Ab, key: &str, v: &str| {
            ab.get(key).is_some_and(|s| s.len() == 1 && s.contains(v)) && !ab.open.contains(key)
        };
        let that_is = if self.has("ts", "self") && !self.has("ts", "other") {
            Some("self")
        } else if only(&self, "ts", "attached") {
            Some("attached")
        } else {
            None
        };
        // The trigger's player is its subject's controller when only the subject says whose.
        let you = only(&self, "tw", "you")
            || self.get("tw").is_none()
                && !self.open.contains("tw")
                && (self.has("ts", "ctrl:you") || that_is == Some("self"));
        // You pay with your own things.
        if let Some(s) = self.f.get_mut("cflt") {
            s.remove("ctrl:you");
            s.remove("own:you");
        }
        for k in ["mayby", "payer"] {
            if let Some(s) = self.f.get_mut(k) {
                if s.remove("any") {
                    s.insert("each".into());
                }
                if you && s.remove("that-player") {
                    s.insert("you".into());
                }
            }
        }
        // An ability of the card itself that functions on the stack or as it moves
        // somewhere (CR 113.6, 603.6c): most sources don't say where.
        if that_is == Some("self")
            && self.kind == "triggered"
            && self
                .get("ev")
                .is_some_and(|s| s.iter().any(|e| e == "cast" || e.starts_with("zone:")))
        {
            self.f.remove("zone");
            self.f.remove("tw");
        }
        for k in ["flt", "ts", "tgt"] {
            if let Some(s) = self.f.get_mut(k) {
                for x in ["enchantedplayerctr", "ctrl:attached"] {
                    if s.remove(x) {
                        s.insert("ctrl:a-ctrl".into());
                    }
                }
            }
        }
        if let Some(s) = self.f.get_mut("flt") {
            // "With a counter on it" as a quality, a number of counters or the lack of one.
            if s.remove("q:counters") | s.remove("!counter") {
                s.insert("counter".into());
            }
            for (x, y) in [("ctrl:each", "ctrl:iter"), ("own:each", "own:iter")] {
                if s.remove(x) {
                    s.insert(y.into());
                }
            }
        }
        for k in ["flt", "tgt"] {
            if let Some(s) = self.f.get_mut(k) {
                const ANY: [&str; 4] = ["battle", "creature", "planeswalker", "player"];
                if ANY.iter().all(|x| s.contains(*x)) {
                    s.retain(|x| !ANY.contains(&x.as_str()));
                    s.insert("any".into());
                }
            }
        }
        // A time window is a condition to some sources.
        if let Some(s) = self.f.get_mut("act") {
            if s.remove("window") | s.remove("upkeep") {
                s.insert("if".into());
            }
        }
        for k in ["ev", "d-ev"] {
            if let Some(s) = self.f.get_mut(k) {
                if s.remove("dealtdamage") {
                    s.insert("damage".into());
                }
                let n = s.len();
                s.retain(|e| !e.starts_with("zone:battlefield>"));
                if s.len() < n {
                    s.insert("ltb".into());
                }
            }
        }
        if let Some(s) = self.f.get_mut("eff") {
            if s.remove("populate") {
                s.insert("copytoken".into());
            }
        }
        for k in ["kw", "lose", "tkw"] {
            if let Some(s) = self.f.get_mut(k) {
                for x in ["bandswithother", "bandswithothers"] {
                    if s.remove(x) {
                        s.insert("banding".into());
                    }
                }
            }
        }
        for k in ["pay", "cost"] {
            if let Some(s) = self.f.get_mut(k) {
                s.remove("mana:0");
            }
        }
        if let Some(s) = self.f.get_mut("cflt") {
            // What is tapped or untapped for a cost is untapped or tapped (CR 118.12).
            s.remove("untapped");
            s.remove("tapped");
        }
        if self.has("ev", "blocks") || self.has("ev", "blocked") {
            // "That creature" is the other one or this one, as the source sees it.
            let keys: Vec<String> = self
                .f
                .keys()
                .filter(|k| k.starts_with("obj:"))
                .cloned()
                .collect();
            for k in keys {
                if self.has(&k, "that") || self.has(&k, "self") {
                    self.open.insert(k);
                }
            }
        }
        // "Under your control" is the default: only other players are told apart.
        if let Some(s) = self.f.get_mut("under") {
            s.remove("you");
        }
        // "Enters tapped unless ...": a condition of the ability, or of its only part.
        if self.has("rev", "r:enter") {
            for k in ["may:etapped", "may:ecounters"] {
                if self.f.remove(k).is_some_and(|s| s.contains("yes")) {
                    self.f.insert("sif".into(), ["yes".to_string()].into());
                }
            }
        }
        // A card moved by its own ability from where it functions is its owner's.
        let own = self
            .f
            .iter()
            .any(|(k, s)| k.starts_with("obj:") && s.contains("self"));
        if let Some(s) = self.f.get_mut("flt") {
            // This object is told by the roles (`ts`, `obj:`), not as a restriction.
            s.remove("self");
            if own && s.len() == 1 {
                s.remove("own:you");
                s.remove("ctrl:you");
            }
        }
        let keys: Vec<String> = self.f.keys().cloned().collect();
        for k in keys {
            let s = self.f.get_mut(&k).unwrap();
            if k.starts_with("obj:") {
                if let Some(t) = that_is {
                    if s.remove("that") {
                        s.insert(t.into());
                    }
                }
                // Something an earlier instruction affected: each source names it its own
                // way (the target, the exiled card, the token): no vote.
                if s.remove("prev") {
                    self.open.insert(k.clone());
                }
            }
            if (k.starts_with("who:") || k.starts_with("obj:")) && you && s.remove("that-player") {
                s.insert(
                    if k.starts_with("who:") {
                        "you"
                    } else {
                        "p:you"
                    }
                    .into(),
                );
            }
            if (k.starts_with("who:") || k.starts_with("obj:")) && you && s.remove("not-that") {
                s.insert(
                    if k.starts_with("who:") {
                        "opp"
                    } else {
                        "p:opp"
                    }
                    .into(),
                );
            }
            if s.is_empty() {
                self.f.remove(&k);
            }
        }
        self
    }
}

#[derive(Clone, Debug, Default)]
pub struct Face {
    pub name: String,
    pub abs: Vec<Ab>,
}

impl Face {
    /// The face with its spell abilities put together: some sources have one for each
    /// paragraph, others one for the card.
    pub fn new(name: &str, abs: Vec<Ab>) -> Face {
        let mut out: Vec<Ab> = Vec::new();
        for a in abs.into_iter().map(Ab::finish) {
            let first = (a.kind == "spell" && !a.nested)
                .then(|| out.iter().position(|b| b.kind == "spell" && !b.nested))
                .flatten();
            match first {
                Some(i) => {
                    let b = &mut out[i];
                    if !a.text.is_empty() {
                        b.text = format!("{}\n{}", b.text, a.text);
                    }
                    for (k, s) in a.f {
                        b.f.entry(k).or_default().extend(s);
                    }
                    b.open.extend(a.open);
                }
                None => out.push(a),
            }
        }
        Face {
            name: name.to_string(),
            abs: out,
        }
    }
}

pub fn fmt_set(s: &BTreeSet<String>) -> String {
    if s.is_empty() {
        return "-".into();
    }
    s.iter().map(String::as_str).collect::<Vec<_>>().join(",")
}

/// A printable dump of a face.
pub fn dump(f: &Face) -> String {
    let mut s = format!("  face {}\n", f.name);
    for (i, a) in f.abs.iter().enumerate() {
        s.push_str(&format!(
            "   [{i}] {}{} :: {}\n",
            a.kind,
            if a.nested { " (nested)" } else { "" },
            a.text
        ));
        for (k, v) in &a.f {
            let o = if a.open.contains(k) { " ~open" } else { "" };
            s.push_str(&format!("       {k}: {}{o}\n", fmt_set(v)));
        }
        let only_open: Vec<&String> = a.open.iter().filter(|k| !a.f.contains_key(*k)).collect();
        if !only_open.is_empty() {
            s.push_str(&format!("       open: {only_open:?}\n"));
        }
    }
    s
}

/// A mana cost's canonical text: generic total and sorted coloured symbols (`2UU`).
pub fn mana_text(generic: i64, mut syms: Vec<String>) -> String {
    syms.sort();
    let mut s = String::new();
    if generic > 0 || syms.is_empty() {
        s.push_str(&generic.to_string());
    }
    s.push_str(&syms.join(""));
    s
}

/// A keyword's name as every source writes it: lower-case letters only.
pub fn kw(n: &str) -> String {
    let s: String = n
        .chars()
        .filter(|c| c.is_ascii_alphanumeric())
        .collect::<String>()
        .to_lowercase();
    match s.as_str() {
        "protectionandsoon" | "protectionfrom" => "protection".into(),
        "hexprooffrom" => "hexproof".into(),
        "plainswalk" | "islandwalk" | "swampwalk" | "mountainwalk" | "forestwalk" => {
            "landwalk".into()
        }
        _ => s,
    }
}
