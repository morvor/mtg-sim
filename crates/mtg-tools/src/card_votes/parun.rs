//! Parun's card files (`data/cards/*.json`) as facets.
//!
//! Nodes are `{"type", "value"}` (a unit one without a value). Objects are named by *slots*:
//! `self`, the ability's target slots, `that...` (what the trigger is about), and others that
//! earlier effects bound.

use super::facet::{self, turn, Ab, Amt, Cx, Face, Feat};
use super::ours::{owner_of, pt_text, step, zone_event};
use serde_json::Value as J;
use std::collections::{HashMap, HashSet};

/// The faces of each card with their Oracle texts, by the name of the card's file.
pub fn load(path: &str) -> HashMap<String, Vec<(Face, String)>> {
    let dir = format!("{path}/data/cards");
    let mut out = HashMap::new();
    let rd = std::fs::read_dir(&dir).unwrap_or_else(|e| panic!("{dir}: {e}"));
    for e in rd.flatten() {
        let p = e.path();
        if p.extension().is_none_or(|x| x != "json") {
            continue;
        }
        let Some(j) = std::fs::read_to_string(&p)
            .ok()
            .and_then(|t| serde_json::from_str::<J>(&t).ok())
        else {
            continue;
        };
        let faces: Vec<(Face, String)> = arr(&j["faces"]).iter().map(face).collect();
        out.insert(e.file_name().to_string_lossy().into_owned(), faces);
    }
    out
}

fn arr(j: &J) -> &[J] {
    j.as_array().map(Vec::as_slice).unwrap_or(&[])
}
/// A node's type (or the string itself: some fields are bare words).
fn t(j: &J) -> &str {
    j["type"].as_str().or(j.as_str()).unwrap_or("")
}
fn val(j: &J) -> &J {
    &j["value"]
}
fn s(j: &J) -> &str {
    j.as_str().unwrap_or("")
}

fn face(j: &J) -> (Face, String) {
    let mut r = Reader::default();
    r.face(j, false);
    let f = Face::new(&s(&j["name"]), r.out);
    (f, s(&j["oracleText"]).to_string())
}

#[derive(Default)]
struct Reader {
    out: Vec<Ab>,
    inner: Vec<J>,
    targets: HashSet<String>,
}

fn prefixed(p: &str, f: Feat) -> Feat {
    Feat {
        set: f
            .set
            .into_iter()
            .filter(|s| s != "any" && s != "each")
            .map(|s| format!("{p}{s}"))
            .collect(),
        open: f.open,
    }
}
fn prefixed_all(p: &str, f: Feat) -> Feat {
    Feat {
        set: f.set.into_iter().map(|s| format!("{p}{s}")).collect(),
        open: f.open,
    }
}
fn all(mut w: Feat) -> Feat {
    if w.set.remove("any") || w.set.is_empty() {
        w.add("each");
    }
    w
}
fn by(cx: &Cx, mut w: Feat) -> Feat {
    if let Some(b) = &cx.who {
        if w.set.remove("iter") {
            w.add(b.clone());
        }
    }
    w
}
fn rel(x: &str) -> Feat {
    match x {
        "You" => Feat::one("you"),
        "Opponent" => Feat::one("opp"),
        "AnyPlayer" => Feat::one("any"),
        "AnotherPlayer" => Feat::one("opp"),
        _ => Feat::unknown(),
    }
}
fn int(j: &J) -> Option<i64> {
    match t(j) {
        "Literal" | "Fixed" => val(j).as_i64(),
        "" => j.as_i64(),
        _ => None,
    }
}
fn amt(j: &J) -> Amt {
    match int(j) {
        Some(n) => Amt::N(n),
        None if j.is_null() => Amt::Unknown,
        None => Amt::Dyn,
    }
}
fn walk<'a>(j: &'a J, f: &mut dyn FnMut(&'a J) -> bool) {
    match j {
        J::Object(m) => {
            if f(j) {
                for x in m.values() {
                    walk(x, f);
                }
            }
        }
        J::Array(a) => {
            for x in a {
                walk(x, f);
            }
        }
        _ => {}
    }
}
fn op(c: &str) -> Option<&'static str> {
    Some(match c {
        "AtMost" => "<=",
        "AtLeast" => ">=",
        "Exactly" => "=",
        "LessThan" => "<",
        "GreaterThan" => ">",
        _ => return None,
    })
}

const KEYWORDS: &[&str] = &[
    "Flying",
    "Defender",
    "FirstStrike",
    "DoubleStrike",
    "Trample",
    "Haste",
    "Vigilance",
    "Deathtouch",
    "Lifelink",
    "Reach",
    "Menace",
    "Indestructible",
    "Hexproof",
    "Shroud",
    "Flash",
    "Shadow",
    "Horsemanship",
    "Fear",
    "Infect",
    "Landwalk",
    "Intimidate",
    "Skulk",
];

impl Reader {
    fn face(&mut self, j: &J, nested: bool) {
        for a in arr(&j["triggeredAbilities"]) {
            self.triggered(a, nested);
        }
        for a in arr(&j["activatedAbilities"]) {
            self.activated(a, nested);
        }
        if !j["spell"].is_null() {
            let mut ab = Ab::new("spell", nested, "");
            self.modal(&j["spell"], &Cx::default(), &mut ab);
            self.push(ab);
        }
        for a in arr(&j["staticAbilities"]) {
            self.stat(a, nested);
        }
        for a in arr(&j["playerAbilities"]) {
            self.player_ability(a, nested);
        }
        for a in arr(&j["replacementEffects"]) {
            self.replacement(a, nested);
        }
        for a in arr(&j["combatRestrictions"]) {
            let mut ab = Ab::new("static", nested, "");
            self.combat(a, &Cx::default(), &mut ab);
            self.push(ab);
        }
        for a in arr(&j["untapRestrictions"]) {
            let mut ab = Ab::new("static", nested, "");
            let o = self.affected(&a["affected"], &mut ab);
            if a["hold"].is_null() {
                ab.eff(&Cx::default(), "cantuntap", None, Some(o), None);
            } else {
                ab.doubt("eff");
                ab.doubt("flt");
            }
            self.sif(&a["while"], &mut ab);
            self.push(ab);
        }
        for a in arr(&j["attackRequirements"]) {
            let mut ab = Ab::new("static", nested, "");
            let o = self.affected(&a["subject"], &mut ab);
            ab.eff(&Cx::default(), "mustattack", None, Some(o), None);
            self.sif(&a["while"], &mut ab);
            self.push(ab);
        }
        for a in arr(&j["counterability"]) {
            if t(a) == "CantBeCountered" {
                let mut ab = Ab::new("static", nested, "");
                ab.eff(
                    &Cx::default(),
                    "uncounterable",
                    None,
                    Some(Feat::one("self")),
                    None,
                );
                self.push(ab);
            }
        }
        for a in arr(&j["costReductions"]) {
            let mut ab = Ab::new("static", nested, "");
            self.sif(&a["condition"], &mut ab);
            if !a["perEach"].is_null() {
                let f = self.number(&a["perEach"]);
                ab.feat("flt", f);
            }
            if !a["whichTargets"].is_null() {
                ab.doubt("flt");
                ab.doubt("sif");
            }
            ab.doubt("flt");
            ab.eff(&Cx::default(), "costmod", None, None, None);
            self.push(ab);
        }
        for k in [
            "blockRequirements",
            "castingRestrictions",
            "characteristicPT",
            "rulePermissions",
        ] {
            if let J::Array(l) = &j[k] {
                for _ in l {
                    let mut ab = Ab::new("static", nested, "");
                    for o in ["eff", "flt", "sif"] {
                        ab.doubt(o);
                    }
                    self.push(ab);
                }
            }
        }
    }

    fn push(&mut self, ab: Ab) {
        self.out.push(ab);
        self.targets.clear();
        for r in std::mem::take(&mut self.inner) {
            match t(&r) {
                "Triggered" => self.triggered(val(&r), true),
                "Activated" => self.activated(val(&r), true),
                "Static" => self.stat(val(&r), true),
                "Player" => self.player_ability(val(&r), true),
                "Replacement" => self.replacement(val(&r), true),
                "Rules" => self.face(val(&r), true),
                "Face" => self.face(val(&r), true),
                _ => {}
            }
        }
    }

    fn triggered(&mut self, a: &J, nested: bool) {
        let mut ab = Ab::new("triggered", nested, "");
        self.note_targets(&a["modal"]);
        self.trigger(&a["condition"], &mut ab, "");
        let c = &a["intervening"];
        ab.add("iif", if c.is_null() { "no" } else { "yes" });
        if !c.is_null() {
            let f = self.cond(c);
            ab.feat("flt", f);
        }
        if !a["limit"].is_null() {
            ab.add("act", "perturn1");
        }
        match &a["functionsFrom"] {
            J::Array(l) => {
                for z in l {
                    ab.add("zone", s(z).to_lowercase());
                }
            }
            _ => ab.add("zone", "battlefield"),
        }
        self.modal(&a["modal"], &Cx::default(), &mut ab);
        self.push(ab);
    }

    fn activated(&mut self, a: &J, nested: bool) {
        let mut ab = Ab::new("activated", nested, "");
        self.note_targets(&a["modal"]);
        self.cost(&a["cost"], &mut ab, "cost");
        if !a["costChoices"].is_null() {
            ab.doubt("cost");
        }
        if let Some(z) = arr(&a["cost"]["components"])
            .iter()
            .find(|c| t(c) == "MoveThisFrom")
        {
            ab.add("zone", s(&val(z)["zone"]).to_lowercase());
        } else {
            ab.doubt("zone");
        }
        for r in arr(&a["restrictions"]) {
            match t(r) {
                "SorcerySpeed" => ab.add("act", "sorcery"),
                "TimesEachTurn" => {
                    ab.add("act", format!("perturn{}", val(r).as_i64().unwrap_or(0)))
                }
                "TimesEver" => ab.add("act", "total"),
                "DuringTurn" => ab.add("act", "yourturn"),
                "OnlyIf" => {
                    ab.add("act", "if");
                    let f = self.cond(val(r));
                    ab.feat("flt", f);
                }
                _ => ab.add("act", "window"),
            }
        }
        match t(&a["activator"]) {
            "AnyPlayer" => ab.add("act", "anyplayer"),
            "" => {}
            _ => ab.doubt("act"),
        }
        if !a["keyword"].is_null() || !a["condition"].is_null() {
            ab.doubt("act");
            ab.doubt("flt");
        }
        self.modal(&a["modal"], &Cx::default(), &mut ab);
        self.push(ab);
    }

    fn sif(&mut self, c: &J, ab: &mut Ab) {
        ab.add("sif", if c.is_null() { "no" } else { "yes" });
        if !c.is_null() {
            let f = self.cond(c);
            ab.feat("flt", f);
        }
    }

    fn stat(&mut self, a: &J, nested: bool) {
        let mut ab = Ab::new("static", nested, "");
        self.sif(&a["condition"], &mut ab);
        let o = self.affected(&a["affected"], &mut ab);
        if let J::Array(l) = &a["functionsFrom"] {
            for z in l {
                ab.add("zone", s(z).to_lowercase());
            }
        }
        for m in arr(&a["modifications"]) {
            self.modification(m, &o, &Cx::default(), &mut ab);
        }
        self.push(ab);
    }

    /// The objects a static ability affects.
    fn affected(&mut self, a: &J, ab: &mut Ab) -> Feat {
        match t(a) {
            "Attached" => Feat::one("attached"),
            "Self" => Feat::one("self"),
            "Matching" | "MatchingAnywhere" => {
                let (o, f) = self.each(val(a));
                ab.feat("flt", f);
                o
            }
            "MatchingOffBattlefield" => {
                let (o, f) = self.each(&val(a)["matching"]);
                ab.feat("flt", f);
                ab.doubt("flt");
                o
            }
            _ => {
                ab.doubt("flt");
                Feat::unknown()
            }
        }
    }

    /// "Each [filter]" as a role: this object, the enchanted one, or each.
    fn each(&mut self, f: &J) -> (Feat, Feat) {
        match t(f) {
            "IsSource" => (Feat::one("self"), Feat::none()),
            "IsHostOfSource" => (Feat::one("attached"), Feat::none()),
            "HasAttached" if t(val(f)) == "IsSource" => (Feat::one("attached"), Feat::none()),
            "Or" | "And" => {
                let feats = self.filt(f);
                let l = arr(val(f));
                if t(f) == "And" {
                    if let Some(x) = l.iter().find(|x| {
                        matches!(t(x), "IsSource" | "IsHostOfSource")
                            || (t(x) == "HasAttached" && t(val(x)) == "IsSource")
                    }) {
                        let mut g = feats;
                        g.set.remove("self");
                        if g.set.remove("attached") {
                            // The kind of permanent the Aura or Equipment is on.
                            for k in ["creature", "land", "artifact", "planeswalker"] {
                                g.set.remove(k);
                            }
                        }
                        return (self.each(x).0, g);
                    }
                    return (Feat::one("each"), feats);
                }
                let mut o = Feat::none();
                for x in l {
                    o.join(self.each(x).0);
                }
                (o, feats)
            }
            _ => (Feat::one("each"), self.filt(f)),
        }
    }

    fn filt(&mut self, f: &J) -> Feat {
        let v = val(f);
        let k = t(f);
        match k {
            "" | "IsCard" | "Any" | "IsInZone" | "IsPermanent" => Feat::none(),
            "And" | "Or" => {
                let mut o = Feat::none();
                for x in arr(v) {
                    let g = self.filt(x);
                    o.join(g);
                }
                o
            }
            "Not" => self.filt(v).negated(),
            "HasCardType" | "HasSubtype" | "HasSupertype" | "HasColor" => match v.as_str() {
                Some(x) => Feat::one(x.to_lowercase()),
                None => Feat::unknown(),
            },
            "HeldBy" => {
                let p = if s(&v["holder"]) == "Owner" {
                    "own:"
                } else {
                    "ctrl:"
                };
                let r = &v["relation"];
                prefixed(p, rel(r.as_str().unwrap_or("?")))
            }
            "HeldByBound" => {
                let p = if s(&v["holder"]) == "Owner" {
                    "own:"
                } else {
                    "ctrl:"
                };
                prefixed(p, self.player_slot(s(&v["slot"])))
            }
            "HeldByRecipient" => Feat::unknown(),
            "ControlledByRole" => Feat::one("ctrl:that-player"),
            "IsPlayer" => match v.as_str() {
                Some("Opponent") => Feat::one("p:opp"),
                _ => Feat::none(),
            },
            "IsSource" => Feat::one("self"),
            "IsHostOfSource" => Feat::one("attached"),
            "HasAttached" => match t(v) {
                "IsSource" => Feat::one("attached"),
                "HasSubtype" if s(val(v)) == "Aura" => Feat::one("enchanted"),
                "HasSubtype" if s(val(v)) == "Equipment" => Feat::one("equipped"),
                _ => Feat::unknown(),
            },
            "HasName" => Feat::one("named"),
            "Measures" => {
                let what = match s(&v["measure"]) {
                    "Power" => "power",
                    "Toughness" => "toughness",
                    "ManaValue" => "mv",
                    "ColorCount" => {
                        return match (s(&v["comparison"]), int(&v["operand"])) {
                            ("Exactly", Some(0)) => Feat::one("colorless"),
                            ("Exactly", Some(1)) => Feat::one("monocolored"),
                            ("AtLeast", Some(2)) => Feat::one("multicolored"),
                            _ => Feat::unknown(),
                        }
                    }
                    _ => return Feat::unknown(),
                };
                let Some(o) = op(s(&v["comparison"])) else {
                    return Feat::unknown();
                };
                let n = int(&v["operand"]);
                let mut out = Feat::one(facet::cmp(what, o, n));
                if n.is_none() {
                    out.join(self.number(&v["operand"]));
                    out.open = true;
                }
                out
            }
            "IsBound" => match self.slot(s(v)) {
                o if o.set.contains("self") => Feat::one("self"),
                // "other than that one": a reference, not a feature.
                _ => Feat::unknown(),
            },
            "IsAttacking" => Feat::one("attacking"),
            "IsBlocking" => Feat::one("blocking"),
            "IsTapped" => Feat::one("tapped"),
            "IsToken" => Feat::one("token"),
            "IsCommander" => Feat::one("commander"),
            "IsFaceDown" => Feat::one("facedown"),
            "Shares" => {
                let mut o = Feat::one("shares");
                o.open = true;
                o
            }
            "HasKeyword" => Feat::one(format!("kw:{}", facet::kw(t(v)))),
            "HasKeywordFamily" => Feat::one(format!("kw:{}", facet::kw(t(v)))),
            "HasCounters" | "HasCountersOfAnyKind" => Feat::one("counter"),
            "HasChosenName" | "HasChosenColor" | "HasChosenSubtype" | "HasChosenCardType" => {
                Feat::one("chosen")
            }
            _ if KEYWORDS.contains(&k) => Feat::one(format!("kw:{}", facet::kw(k))),
            _ => Feat::unknown(),
        }
    }

    /// What an amount measures, and the filters in it.
    fn number(&mut self, j: &J) -> Feat {
        let mut out = Feat::none();
        let mut subs: Vec<&J> = Vec::new();
        walk(j, &mut |x| {
            match t(x) {
                "Count" => {
                    let c = val(x);
                    if !c["filter"].is_null() {
                        subs.push(&c["filter"]);
                    }
                    match t(&c["scope"]) {
                        "InZone" => {
                            let z = val(&c["scope"]);
                            if s(&z["zone"]) == "Hand" && c["filter"].is_null() {
                                out.add("q:hand");
                            }
                            if s(&z["zone"]) != "Battlefield" {
                                let r = s(val(&z["player"]));
                                if r == "You" {
                                    out.add("own:you");
                                } else if r == "Opponent" {
                                    out.add("own:opp");
                                }
                            }
                        }
                        _ => out.open = true,
                    }
                    subs.push(&c["aggregation"]);
                    return false;
                }
                "Measure" => {
                    match s(val(x)) {
                        "Power" => out.add("q:power"),
                        "Toughness" => out.add("q:toughness"),
                        "ManaValue" => out.add("q:mv"),
                        _ => {}
                    }
                    return false;
                }
                "LifeTotal" => out.add("q:life"),
                "ObjectCounters" => out.add("q:counters"),
                _ => {}
            }
            true
        });
        for x in subs {
            if matches!(t(x), "Members" | "Total" | "Greatest" | "Distinct") {
                let g = self.number(val(x));
                out.join(g);
            } else {
                let g = self.filt(x);
                out.join(g);
            }
        }
        out
    }

    fn cond(&mut self, c: &J) -> Feat {
        match t(c) {
            "All" | "Any" => {
                let mut f = Feat::none();
                for x in arr(val(c)) {
                    let g = self.cond(x);
                    f.join(g);
                }
                f
            }
            "Compares" => {
                let v = val(c);
                let m = &v["measured"];
                let mut f = self.number(m);
                f.join(self.number(&v["threshold"]));
                match t(m) {
                    "IsActivePlayer" => {
                        let w = turn(match s(val(val(m))) {
                            "You" => "you",
                            "Opponent" => "opp",
                            _ => "that",
                        });
                        let not = t(&v["comparison"]) == "Exactly"
                            && v["threshold"]["value"].as_i64() == Some(0);
                        f.join(if not { w.another_turn() } else { w });
                    }
                    "Count" | "LifeTotal" | "ObjectCounters" => {}
                    _ => f.open = true,
                }
                f
            }
            _ => Feat::unknown(),
        }
    }

    fn note_targets(&mut self, m: &J) {
        for mode in arr(&m["modes"]) {
            if let J::Object(o) = &mode["targetSlots"] {
                self.targets.extend(o.keys().cloned());
            }
        }
    }

    fn slot(&self, n: &str) -> Feat {
        if n == "self" {
            Feat::one("self")
        } else if self.targets.contains(n) {
            Feat::one("target")
        } else if n.starts_with("that") {
            Feat::one("that")
        } else {
            Feat::one("prev")
        }
    }
    fn player_slot(&self, n: &str) -> Feat {
        if self.targets.contains(n) {
            Feat::one("target")
        } else if n.starts_with("that") {
            Feat::one("that-player")
        } else if matches!(n, "player" | "opponent" | "eachPlayer") {
            Feat::one("iter")
        } else {
            Feat::unknown()
        }
    }

    fn who(&mut self, p: &J) -> Feat {
        let v = val(p);
        match t(p) {
            "Relative" => rel(s(v)),
            "You" | "TheController" => Feat::one("you"),
            "Opponent" => Feat::one("opp"),
            "AnyPlayer" => Feat::one("any"),
            "Scoped" => rel(t(v)),
            "InSlot" | "EachInSlot" => self.player_slot(s(v)),
            "HolderOfBound" => {
                if s(&v["hop"]) == "Host" {
                    return Feat::one("a-ctrl");
                }
                let sl = s(&v["slot"]);
                owner_of(&self.slot(sl))
            }
            "EachPlayerExcept" => {
                if s(v) == "you" {
                    Feat::one("opp")
                } else if s(v).starts_with("that") {
                    Feat::one("not-that")
                } else {
                    Feat::unknown()
                }
            }
            _ => Feat::unknown(),
        }
    }

    /// An object reference: its role and its filter's features.
    fn obj(&mut self, r: &J) -> (Feat, Feat) {
        let v = val(r);
        if let Some(n) = r.as_str() {
            return (self.slot(n), Feat::none());
        }
        match t(r) {
            "InSlot" => (self.slot(s(v)), Feat::none()),
            "EachMatching" => self.each(v),
            "AllOf" => {
                let (mut a, mut b) = (Feat::none(), Feat::none());
                for x in arr(v) {
                    let (p, q) = self.obj(x);
                    a.join(p);
                    b.join(q);
                }
                (a, b)
            }
            "Players" => {
                let w = self.who(&v["players"]);
                let mut w = all(w);
                if w.set.remove("each") {
                    w.add("all");
                }
                let mut f = Feat::none();
                if !v["who"].is_null() || !v["whose"].is_null() {
                    f.open = true;
                }
                (prefixed_all("p:", w), f)
            }
            "ChosenPermanents"
            | "ChosenCardInHand"
            | "ChosenCardInGraveyard"
            | "ChosenCardFromAmong" => {
                let f = if v["filter"].is_null() {
                    Feat::none()
                } else {
                    self.filt(&v["filter"])
                };
                (Feat::one("some"), f)
            }
            "EachCardInGraveyard" | "EachCardInHiddenZone" => {
                let mut f = if v["filter"].is_null() {
                    Feat::none()
                } else {
                    self.filt(&v["filter"])
                };
                let sc = if v["graveyards"].is_null() {
                    &v["scope"]
                } else {
                    &v["graveyards"]
                };
                let w = self.who(sc);
                f.join(prefixed("own:", w));
                (Feat::one("each"), f)
            }
            "TopOfLibrary" | "TopOfLibraryUntil" => (Feat::one("top"), Feat::unknown()),
            _ => (Feat::unknown(), Feat::unknown()),
        }
    }

    fn modal(&mut self, m: &J, cx: &Cx, ab: &mut Ab) {
        self.note_targets(m);
        let modes = arr(&m["modes"]);
        if modes.len() > 1 {
            ab.add("modes", modes.len().to_string());
        }
        if !m["memory"].is_null() || !m["shared"].is_null() {
            ab.doubt("flt");
            ab.doubt("eff");
        }
        for mode in modes {
            if let J::Object(o) = &mode["targetSlots"] {
                for x in o.values() {
                    self.target(x, ab);
                }
            }
            if arr(&mode["clauses"])
                .iter()
                .any(|c| c["effects"].is_null() && c.as_object().is_some_and(|o| o.len() == 1))
            {
                ab.doubt("flt");
            }
            self.clauses(arr(&mode["clauses"]), cx, ab);
        }
    }

    fn target(&mut self, x: &J, ab: &mut Ab) {
        let mut f = if x["filter"].is_null() {
            Feat::none()
        } else {
            self.filt(&x["filter"])
        };
        match t(&x["pool"]) {
            "Creatures" => f.add("creature"),
            "Players" => {
                if !f.set.contains("p:opp") {
                    f.add("player");
                }
            }
            "AnyTarget" => f.add("any"),
            "CardsInGraveyard" => {
                let w = self.who(val(&x["pool"]));
                f.join(prefixed("own:", w));
            }
            "PlayersAndPlaneswalkers" => {
                f.add("planeswalker");
                if !f.set.contains("p:opp") {
                    f.add("player");
                }
            }
            "Permanents" | "Spells" => {}
            "PermanentsAndPlayers" => f.add("player"),
            _ => f.open = true,
        }
        if !x["together"].is_null() || !x["total"].is_null() || !x["asCast"].is_null() {
            f.open = true;
        }
        ab.feat("flt", f.clone());
        ab.feat("tgt", f);
        let c = &x["count"];
        let tok = if !x["perPlayer"].is_null() {
            "each".to_string()
        } else {
            match t(c) {
                "" => "1..1".into(),
                "Printed" => {
                    let l = val(c)["least"].as_i64().unwrap_or(0);
                    match val(c)["most"].as_i64() {
                        Some(m) => format!("{l}..{m}"),
                        None => format!("{l}..n"),
                    }
                }
                "AnnouncedX" => "dyn..dyn".into(),
                "UpToAnnouncedX" => "0..dyn".into(),
                "Computed" if t(val(c)) == "UpTo" => "0..dyn".into(),
                "Computed" => "dyn..dyn".into(),
                _ => {
                    ab.doubt("tnum");
                    return;
                }
            }
        };
        ab.add("tnum", tok);
    }

    fn clauses(&mut self, l: &[J], cx: &Cx, ab: &mut Ab) {
        for c in l {
            let mut cx2 = cx.clone();
            match t(&c["ifTaken"]) {
                "" => {}
                "AnyTaken" => cx2.may = true,
                // "If you don't": depends on an optional instruction too.
                _ => ab.doubt("may"),
            }
            if !c["condition"].is_null() {
                cx2.cond = true;
                let f = self.cond(&c["condition"]);
                ab.feat("flt", f);
            }
            if !c["optionality"].is_null() {
                cx2.may = true;
                let p = val(&c["optionality"]);
                let w = if p.is_null() {
                    Feat::one("you")
                } else {
                    self.who(p)
                };
                ab.feat("mayby", by(cx, w));
            }
            let g = &c["payGate"];
            if !g.is_null() {
                let w = if g["payer"].is_null() {
                    Feat::one("you")
                } else {
                    self.who(&g["payer"])
                };
                ab.feat("payer", by(cx, w));
                self.cost(&g["cost"], ab, "pay");
                if !g["orCosts"].is_null() || !g["perEach"].is_null() {
                    ab.doubt("pay");
                }
                if arr(&g["cost"]["components"]).iter().any(|_| true) {
                    // An action as a price: others write it as an instruction.
                    for k in [
                        "sacrifice",
                        "discard",
                        "exile",
                        "counters-",
                        "counters+",
                        "tap",
                        "tohand",
                        "loselife",
                        "mill",
                        "damage",
                        "reveal",
                        "untap",
                    ] {
                        ab.doubt(&format!("eff:{k}"));
                    }
                    ab.doubt("pay");
                    ab.doubt("payer");
                }
                if s(&g["branch"]) != "IfNotPaid" {
                    cx2.may = true;
                }
            }
            if !c["orElse"].is_null() && t(&c["ifTaken"]).is_empty() {
                // "... or ...": one of several clauses.
                ab.doubt("may");
            }
            for k in ["counters", "exceptions"] {
                if !c[k].is_null() {
                    ab.doubt("eff");
                }
            }
            for e in arr(&c["effects"]) {
                self.effect(e, &cx2, ab);
            }
        }
    }

    fn effect(&mut self, e: &J, cx: &Cx, ab: &mut Ab) {
        let v = val(e);
        let k = t(e);
        let num = |r: &mut Reader, ab: &mut Ab, j: &J| {
            let f = r.number(j);
            ab.feat("flt", f);
            Some(amt(j))
        };
        // Verbs of a player with an amount.
        const PLAYER: &[(&str, &str)] = &[
            ("Draw", "draw"),
            ("GainLife", "gainlife"),
            ("LoseLife", "loselife"),
            ("Mill", "mill"),
            ("Scry", "scry"),
            ("Surveil", "surveil"),
            ("GainPlayerCounters", "pcounters"),
            ("SetLifeTotal", "setlife"),
        ];
        if let Some((_, n)) = PLAYER.iter().find(|p| p.0 == k) {
            let w = by(cx, self.who(&v["player"]));
            let am = num(self, ab, &v["quantity"]);
            ab.eff(cx, n, Some(all(w)), None, am);
            return;
        }
        const BARE: &[(&str, &str)] = &[
            ("WinGame", "win"),
            ("LoseGame", "lose"),
            ("TakeExtraTurn", "extraturn"),
            ("BecomeMonarch", "monarch"),
            ("TakeTheInitiative", "initiative"),
        ];
        if let Some((_, n)) = BARE.iter().find(|p| p.0 == k) {
            let p = if v["player"].is_null() {
                v
            } else {
                &v["player"]
            };
            let w = if p.is_null() {
                Feat::one("you")
            } else {
                by(cx, self.who(p))
            };
            ab.eff(cx, n, Some(all(w)), None, None);
            return;
        }
        // Verbs of an object.
        const OBJ: &[(&str, &str)] = &[
            ("Destroy", "destroy"),
            ("Tap", "tap"),
            ("Untap", "untap"),
            ("Counter", "counter"),
            ("CopyStackObject", "copyspell"),
            ("Transform", "transform"),
            ("Convert", "transform"),
            ("PhaseOut", "phaseout"),
            ("Goad", "goad"),
            ("RemoveFromCombat", "removecombat"),
            ("DoesNotUntapNext", "cantuntap"),
            ("TurnFaceUp", "faceup"),
            ("TurnFaceDown", "facedown"),
            ("ShuffleIntoLibrary", "shuffleinto"),
        ];
        if let Some((_, n)) = OBJ.iter().find(|p| p.0 == k) {
            let r = if v["ref"].is_null() { v } else { &v["ref"] };
            let (o, f) = self.obj(r);
            ab.feat("flt", f);
            ab.eff(cx, n, None, Some(o), None);
            if k == "Counter" && !v["instead"].is_null() {
                ab.doubt("eff");
            }
            return;
        }
        const KWA: &[(&str, &str)] = &[
            ("Proliferate", "proliferate"),
            ("Populate", "populate"),
            ("TemptWithTheRing", "ringtempts"),
            ("Venture", "venture"),
            ("ManifestDread", "manifestdread"),
            ("Amass", "amass"),
            ("Bolster", "bolster"),
            ("Adapt", "adapt"),
            ("Connive", "connive"),
            ("Explore", "explore"),
            ("Discover", "discover"),
            ("Learn", "learn"),
        ];
        if let Some((_, n)) = KWA.iter().find(|p| p.0 == k) {
            ab.eff(cx, n, None, None, None);
            if k == "Amass" {
                ab.doubt("eff");
            }
            return;
        }
        match k {
            "MoveToZone" => {
                let (o, f) = self.obj(&v["ref"]);
                ab.feat("flt", f);
                let kind = match s(&v["zone"]) {
                    "Hand" => "tohand",
                    "Exile" => "exile",
                    "Battlefield" => "tobf",
                    "Library" => "tolib",
                    "Graveyard" => "togy",
                    z => {
                        ab.eff_unknown(&format!("A:MoveTo{z}"));
                        return;
                    }
                };
                let mut c = cx.clone();
                // "up to one": a choice as good as "you may".
                if val(&v["ref"])["count"]["type"].as_str() == Some("UpTo") {
                    ab.doubt(&format!("may:{kind}"));
                    c.may = cx.may;
                }
                ab.eff(&c, kind, None, Some(o), None);
                let u = &v["riders"]["under"];
                if !u.is_null() {
                    let w = self.who(u);
                    ab.feat("under", w);
                    if s(u) == "You" || t(u).is_empty() {
                        ab.doubt("under");
                    }
                }
                if !v["duration"].is_null() {
                    self.dur(&v["duration"], ab);
                }
            }
            "DealDamage" => {
                for p in arr(&v["parts"]) {
                    let am = num(self, ab, &p["quantity"]);
                    let (o, f) = self.obj(&p["ref"]);
                    let o = self.damage_to(&p["ref"], o, cx);
                    ab.feat("flt", f);
                    ab.eff(cx, "damage", None, Some(o), am);
                }
            }
            "Discard" => {
                let c = val(v);
                match t(v) {
                    "Counted" => {
                        let w = by(cx, self.who(&c["player"]));
                        let am = num(self, ab, &c["quantity"]);
                        ab.eff(cx, "discard", Some(all(w)), None, am);
                    }
                    _ => {
                        ab.eff(cx, "discard", None, None, None);
                        ab.doubt("flt");
                    }
                }
            }
            "Create" => {
                let w = if v["creator"].is_null() {
                    Feat::one("you")
                } else {
                    by(cx, self.who(&v["creator"]))
                };
                let am = num(self, ab, &v["quantity"]);
                if v["investigate"].as_bool() == Some(true) {
                    ab.eff(cx, "investigate", None, None, None);
                    return;
                }
                ab.eff(cx, "token", Some(w), None, am);
                let f = &v["card"]["faces"][0];
                if let (Some(p), Some(q)) = (int(&f["power"]), int(&f["toughness"])) {
                    ab.add("tpt", format!("{p}/{q}"));
                }
                for x in arr(&f["keywords"]) {
                    ab.add("tkw", facet::kw(t(x)));
                }
                self.inner
                    .push(serde_json::json!({"type": "Face", "value": f}));
            }
            "CreateCopy" => {
                let (o, f) = match t(&v["original"]) {
                    "OfObject" => self.obj(val(&v["original"])),
                    _ => (Feat::unknown(), Feat::unknown()),
                };
                ab.feat("flt", f);
                ab.eff(cx, "copytoken", Some(Feat::unknown()), Some(o), None);
            }
            "PutCounters" => {
                let (o, f) = self.obj(&v["ref"]);
                ab.feat("flt", f);
                let am = if t(&v["quantity"]) == "Share" {
                    None
                } else {
                    num(self, ab, &v["quantity"])
                };
                ab.eff(cx, "counters+", None, Some(o), am);
                if !v["also"].is_null() {
                    ab.doubt("amt:counters+");
                }
            }
            "RemoveCounters" => {
                let (o, f) = self.obj(&v["ref"]);
                ab.feat("flt", f);
                ab.eff(cx, "counters-", None, Some(o), None);
            }
            "Sacrifice" => {
                let (o, f) = self.obj(&v["ref"]);
                ab.feat("flt", f);
                ab.eff(cx, "sacrifice", None, Some(o), None);
            }
            "PlayerSacrifices" => {
                let w = by(cx, self.who(&v["players"]));
                let f = self.filt(&v["filter"]);
                ab.feat("flt", f);
                let am = num(self, ab, &v["quantity"]);
                ab.eff(cx, "sacrifice", Some(all(w)), None, am);
            }
            "GainControl" => {
                let (o, f) = self.obj(&v["ref"]);
                ab.feat("flt", f);
                let w = if v["to"].is_null() {
                    Feat::one("you")
                } else {
                    self.who(&v["to"])
                };
                ab.eff(cx, "gaincontrol", Some(w), Some(o), None);
                self.dur(&v["duration"], ab);
            }
            "ModifyTarget" => {
                let (o, f) = self.obj(&v["ref"]);
                ab.feat("flt", f);
                let p = &v["modification"];
                if t(p) == "GainAbility" && arr(&v["each"]).is_empty() {
                    self.inner.push(val(p).clone());
                    ab.eff(cx, "grantability", None, Some(o), None);
                } else {
                    self.modification(p, &o, cx, ab);
                }
                self.dur(&v["duration"], ab);
            }
            "AddMana" => {
                let w = if v["player"].is_null() {
                    Feat::one("you")
                } else {
                    by(cx, self.who(&v["player"]))
                };
                let f = self.number(&v["count"]);
                ab.feat("flt", f);
                ab.eff(cx, "mana", Some(w), None, None);
            }
            "Search" => {
                let f = if v["filter"].is_null() {
                    Feat::none()
                } else {
                    self.filt(&v["filter"])
                };
                ab.feat("flt", f);
                let w = by(cx, self.who(&v["searcher"]));
                ab.eff(cx, "search", Some(all(w)), None, None);
                for k in ["tohand", "tobf", "togy", "exile", "tolib", "reveal"] {
                    ab.doubt(&format!("eff:{k}"));
                }
            }
            "Reveal" | "LookAt" => {
                let (_, f) = self.obj(&v["ref"]);
                let hand = s(&val(&v["ref"])["zone"]) == "Hand";
                ab.feat("flt", f);
                if hand {
                    ab.eff(cx, "revealhand", None, None, None);
                } else {
                    ab.add("eff", "look");
                    ab.doubt("eff:look");
                    for k in ["tohand", "tobf", "togy", "exile", "tolib", "reveal", "play"] {
                        ab.doubt(&format!("eff:{k}"));
                    }
                }
            }
            "Fight" => ab.eff(cx, "fight", None, None, None),
            "Attach" | "AttachBound" | "AttachTarget" | "AttachAll" => {
                ab.eff(cx, "attach", None, None, None)
            }
            "ExchangeControl" => ab.eff(cx, "exchangecontrol", None, None, None),
            "MoveCounters" => ab.eff(cx, "movecounters", None, None, None),
            "CreateEmblem" => {
                ab.eff(cx, "emblem", None, None, None);
                self.inner
                    .push(serde_json::json!({"type": "Face", "value": v["card"]["faces"][0]}));
            }
            "AddPhases" => ab.eff(cx, "extracombat", None, None, None),
            "PreventAllDamage" | "PreventNextDamage" => {
                ab.eff(cx, "prevent", None, None, None);
                ab.doubt("flt");
                self.dur(&v["duration"], ab);
                if !v["riders"].is_null() {
                    ab.doubt("eff");
                }
            }
            "Replace" => {
                let r = &v["effect"];
                if t(r) == "DestructionR" && t(&val(r)["rewrite"]) == "Regenerate" {
                    ab.eff(cx, "regenerate", None, None, None);
                    return;
                }
                ab.doubt("eff");
                ab.doubt("flt");
                ab.doubt("dur");
            }
            "ForbidBeingBlocked" => {
                let (o, f) = match t(&v["affected"]) {
                    "IsBound" => (self.slot(s(val(&v["affected"]))), Feat::none()),
                    _ => self.each(&v["affected"]),
                };
                ab.feat("flt", f);
                if t(&v["blockers"]) != "And" || !arr(val(&v["blockers"])).is_empty() {
                    let f = self.filt(&v["blockers"]);
                    ab.feat("flt", f);
                }
                ab.eff(cx, "unblockable", None, Some(o), None);
                self.dur(&v["duration"], ab);
            }
            "Prohibit" => {
                let kind = match t(&v["what"]) {
                    "Block" => "cantblock",
                    "Untap" => "cantuntap",
                    "Attack" => "cantattack",
                    _ => {
                        ab.eff_unknown("A:Prohibit");
                        return;
                    }
                };
                let o = self.named(&v["affected"], ab);
                ab.eff(cx, kind, None, Some(o), None);
                self.dur(&v["duration"], ab);
            }
            "ForbidAttack" => {
                ab.eff_unknown("A:ForbidAttack");
            }
            "RequireAttack" => {
                let o = self.named(&v["attacker"], ab);
                ab.eff(cx, "mustattack", None, Some(o), None);
                self.dur(&v["duration"], ab);
            }
            "RequireBlock" => {
                let o = self.named(&v["blocker"], ab);
                ab.eff(cx, "mustblock", None, Some(o), None);
                ab.doubt("eff");
                self.dur(&v["duration"], ab);
            }
            "GrantPlayFromExile" | "OfferCast" => {
                let mut c = cx.clone();
                c.may = true;
                ab.eff(&c, "play", None, None, None);
                ab.doubt("flt");
                if k == "GrantPlayFromExile" {
                    self.dur(&v["duration"], ab);
                }
            }
            "BindAmount" => {
                let f = self.number(&v["quantity"]);
                ab.feat("flt", f);
            }
            "ChoosePermanents" => {
                let f = self.filt(&v["permanents"]["filter"]);
                ab.feat("flt", f);
                match t(&v["act"]) {
                    "" if v["act"].is_null() => {}
                    "Destroy" => ab.eff(cx, "destroy", None, Some(Feat::one("some")), None),
                    "Exile" => ab.eff(cx, "exile", None, Some(Feat::one("some")), None),
                    "Sacrifice" => ab.eff(cx, "sacrifice", None, None, None),
                    _ => ab.doubt("eff"),
                }
            }
            "ChooseQuality" | "Shuffle" | "ChooseCardName" | "ChoosePlayer" | "ChooseNumber" => {}
            "BindObjects" | "BindPlayers" => {
                ab.doubt("flt");
                if !v["act"].is_null() {
                    ab.doubt("eff");
                }
            }
            "ForEach" => {
                let r = &v["ref"];
                let mut c = cx.clone();
                if t(r) == "Players" {
                    let w = by(cx, self.who(&val(r)["players"]));
                    let w = all(w);
                    c.who = if w.open || w.set.len() != 1 {
                        Some("?".into())
                    } else {
                        w.set.into_iter().next()
                    };
                    if !val(r)["who"].is_null() || !val(r)["whose"].is_null() {
                        ab.doubt("flt");
                    }
                } else {
                    let (_, f) = self.obj(r);
                    ab.feat("flt", f);
                }
                if !v["members"].is_null() {
                    c.may = true;
                    ab.doubt("mayby");
                }
                for x in arr(&v["body"]) {
                    // The body holds effects, or clauses.
                    if x["effects"].is_null() {
                        self.effect(x, &c, ab);
                    } else {
                        self.clauses(std::slice::from_ref(x), &c, ab);
                    }
                }
            }
            "ArmDelayedTrigger" => {
                let mut c = cx.clone();
                let a = val(&v["ability"]);
                let cond = &a["condition"];
                if t(cond) == "Reflexive" {
                    c.may = true;
                    ab.doubt("d-ev");
                } else {
                    c.later = true;
                    self.trigger(cond, ab, "d-");
                    for k in ["d-tw", "d-ts"] {
                        ab.doubt(k);
                    }
                }
                if !a["intervening"].is_null() {
                    let f = self.cond(&a["intervening"]);
                    ab.feat("flt", f);
                }
                self.modal(&a["modal"], &c, ab);
            }
            "AffectPlayers" => {
                let w = match t(&v["players"]) {
                    "Scoped" => rel(t(val(&v["players"]))),
                    "Named" => self.who(val(&v["players"])),
                    _ => Feat::unknown(),
                };
                self.player_effect(&v["effect"], all(w), cx, ab);
                self.dur(&v["duration"], ab);
            }
            "BecomeCopy" => {
                let (o, _) = self.obj(&v["subject"]);
                ab.eff(cx, "becomecopy", None, Some(o), None);
                self.dur(&v["duration"], ab);
            }
            "ExileThisSpell" => {
                ab.eff(cx, "exile", None, Some(Feat::one("self")), None);
            }
            _ => {
                ab.eff_unknown(&format!("A:{k}"));
                ab.doubt("flt");
                ab.doubt("*");
            }
        }
    }

    /// A damage recipient: a slot holding a player is a player.
    fn damage_to(&mut self, r: &J, o: Feat, cx: &Cx) -> Feat {
        if t(r) == "InSlot" && !o.set.contains("target") {
            let n = s(val(r));
            if n == "thatPlayer" || n.ends_with("layer") || n == "opponent" {
                return prefixed_all("p:", by(cx, self.player_slot(n)));
            }
        }
        if t(r) == "HolderOfBound" || t(r) == "Relative" {
            return prefixed_all("p:", self.who(r));
        }
        o
    }

    /// "Named" (a slot) or "Matching" (a filter).
    fn named(&mut self, a: &J, ab: &mut Ab) -> Feat {
        let (o, f) = match t(a) {
            "Named" => self.obj(val(a)),
            "Matching" => self.each(val(a)),
            _ => (Feat::unknown(), Feat::unknown()),
        };
        ab.feat("flt", f);
        o
    }

    fn dur(&mut self, d: &J, ab: &mut Ab) {
        let tok = match t(d) {
            "UntilEndOfTurn" => "eot",
            "UntilEndOfCombat" => "combat",
            "UntilEndOfYourNextTurn" => "endofyournext",
            "UntilNextTurnOf" => {
                if t(val(d)) == "Relative" || val(d).as_str() == Some("You") || t(val(d)) == "You" {
                    "yournextturn"
                } else {
                    ab.doubt("dur");
                    return;
                }
            }
            "Indefinite" | "" => return,
            _ => {
                ab.doubt("dur");
                return;
            }
        };
        ab.add("dur", tok);
    }

    fn modification(&mut self, m: &J, o: &Feat, cx: &Cx, ab: &mut Ab) {
        let v = val(m);
        let o = Some(o.clone());
        match t(m) {
            "ModifyPowerToughness" => {
                let neg = |j: &J| match t(j) {
                    "Negate" => int(val(j)).map(|n| -n),
                    _ => int(j),
                };
                ab.add("pt", pt_text(neg(&v["power"]), neg(&v["toughness"])));
                for k in ["power", "toughness"] {
                    let f = self.number(&v[k]);
                    ab.feat("flt", f);
                }
                ab.eff(cx, "pump", None, o, None);
            }
            "SetBasePowerToughness" => {
                for k in ["power", "toughness"] {
                    let f = self.number(&v[k]);
                    ab.feat("flt", f);
                }
                ab.eff(cx, "setpt", None, o, None);
            }
            "GainKeyword" => {
                ab.add("kw", facet::kw(t(v)));
                ab.eff(cx, "grant", None, o, None);
            }
            "LoseKeyword" => {
                ab.add("lose", facet::kw(t(v)));
                ab.eff(cx, "losekw", None, o, None);
            }
            "GainAbility" => {
                self.inner.push(v.clone());
                ab.eff(cx, "grantability", None, o, None);
            }
            "LoseAllAbilities" => ab.eff(cx, "loseall", None, o, None),
            "SwitchPowerToughness" => ab.eff(cx, "switchpt", None, o, None),
            "SetControllerToSource" => ab.eff(cx, "gaincontrol", Some(Feat::one("you")), o, None),
            "Goaded" => ab.eff(cx, "goad", None, o, None),
            "AssignCombatDamage" if s(v) == "NoCombatDamage" => {
                ab.eff(cx, "nocombatdamage", None, o, None)
            }
            "Colors" | "ChosenColor" => ab.eff(cx, "color", None, o, None),
            k if k.contains("Subtype") || k.contains("CardType") || k.contains("Supertype") => {
                ab.eff(cx, "types", None, o, None)
            }
            k => {
                ab.eff_unknown(&format!("M:{k}"));
                ab.doubt("flt");
            }
        }
    }

    fn combat(&mut self, a: &J, cx: &Cx, ab: &mut Ab) {
        let v = val(a);
        let (k, other) = match t(a) {
            "CantBeBlockedBy" => ("unblockable", "blockers"),
            "CantBlock" => ("cantblock", ""),
            "CantAttack" => ("cantattack", ""),
            "CantBlockCreatures" => ("cantblock", "attackers"),
            "CantBlockMoreThan" => ("unblockable", ""),
            _ => {
                for o in ["eff", "flt", "sif"] {
                    ab.doubt(o);
                }
                return;
            }
        };
        if t(a) == "CantBlockMoreThan" {
            let o = self.affected(&v["attackers"], ab);
            ab.eff(cx, k, None, Some(o), None);
        } else {
            let o = self.affected(&v["affected"], ab);
            if !other.is_empty() {
                let b = &v[other];
                if !(t(b) == "And" && arr(val(b)).is_empty()) {
                    let f = self.filt(b);
                    ab.feat("flt", f);
                }
            }
            ab.eff(cx, k, None, Some(o), None);
        }
        self.sif(&v["unless"], ab);
    }

    fn player_ability(&mut self, a: &J, nested: bool) {
        let mut ab = Ab::new("static", nested, "");
        self.sif(&a["condition"], &mut ab);
        let w = rel(t(&a["scope"]));
        self.player_effect(&a["effect"], all(w), &Cx::default(), &mut ab);
        self.push(ab);
    }

    fn player_effect(&mut self, e: &J, w: Feat, cx: &Cx, ab: &mut Ab) {
        let v = val(e);
        match t(e) {
            "ModifyCost" => {
                if !v["matching"].is_null() {
                    let f = self.filt(&v["matching"]);
                    ab.feat("flt", f);
                }
                if !v["perEach"].is_null() {
                    let f = self.number(&v["perEach"]);
                    ab.feat("flt", f);
                }
                ab.feat("flt", prefixed("ctrl:", w));
                ab.doubt("flt");
                ab.eff(cx, "costmod", None, None, None);
            }
            "CantCastMatching" | "CantCastSpells" => {
                if !v["matching"].is_null() {
                    let f = self.filt(&v["matching"]);
                    ab.feat("flt", f);
                }
                ab.eff(cx, "cantcast", Some(w), None, None);
            }
            "NoMaximumHandSize" => ab.eff(cx, "handsize", Some(w), None, None),
            "PlayAdditionalLands" => ab.eff(cx, "landplays", Some(w), None, None),
            "Cant" if t(v) == "GainLife" => ab.eff(cx, "cantgainlife", Some(w), None, None),
            k => {
                ab.eff_unknown(&format!("PE:{k}"));
                ab.doubt("flt");
            }
        }
    }

    fn replacement(&mut self, a: &J, nested: bool) {
        let mut ab = Ab::new("replacement", nested, "");
        self.sif(&a["condition"], &mut ab);
        let e = &a["effect"];
        let v = val(e);
        let cx = Cx::default();
        match t(e) {
            "EntryR" => {
                ab.add("rev", "r:enter");
                let (o, mut f) = self.each(&v["matching"]);
                if o.set.contains("self") {
                    f.add("self");
                }
                ab.feat("flt", f);
                let r = &v["rewrite"];
                match t(r) {
                    "Tapped" => ab.eff(&cx, "etapped", None, None, None),
                    "WithCounters" => {
                        for c in arr(val(r)) {
                            let f = self.number(&c["count"]);
                            ab.feat("flt", f);
                            ab.eff(&cx, "ecounters", None, None, Some(amt(&c["count"])));
                        }
                    }
                    "AsCopy" => {
                        let mut c = cx.clone();
                        c.may = true;
                        let f = self.filt(&val(r)["eligible"]);
                        ab.feat("flt", f);
                        ab.doubt("may:ecopy");
                        ab.eff(&c, "ecopy", None, None, None);
                    }
                    "OrTapped" => {
                        ab.eff(&cx, "etapped", None, None, None);
                        for k in ["sif", "flt", "eff", "if:etapped", "may:etapped"] {
                            ab.doubt(k);
                        }
                    }
                    "ChooseQuality" | "ChoosePlayer" => {}
                    k => {
                        ab.eff_unknown(&format!("En:{k}"));
                        ab.doubt("flt");
                        ab.doubt("*");
                    }
                }
            }
            k => {
                let r = match k {
                    "DamageR" => "r:damage",
                    "ZoneChangeR" => "r:move",
                    "DrawR" => "r:draw",
                    "TokenR" => "r:token",
                    "CounterR" => "r:counters",
                    "LifeGainR" => "r:gainlife",
                    _ => "",
                };
                if r.is_empty() {
                    ab.doubt("rev");
                } else {
                    ab.add("rev", r);
                }
                ab.doubt("eff");
                ab.doubt("flt");
            }
        }
        self.push(ab);
    }

    fn cost(&mut self, c: &J, ab: &mut Ab, key: &str) {
        let m = &c["mana"];
        if !m.is_null() {
            let mut g = 0;
            let mut syms = Vec::new();
            for x in arr(m) {
                let v = val(x);
                let col = |x: &J| match s(x) {
                    "White" => "W",
                    "Blue" => "U",
                    "Black" => "B",
                    "Red" => "R",
                    "Green" => "G",
                    _ => "?",
                };
                match t(x) {
                    "Generic" => g += v.as_i64().unwrap_or(0),
                    "OfType" if t(v) == "Colored" => syms.push(col(val(v)).to_string()),
                    "OfType" if t(v) == "Colorless" => syms.push("C".into()),
                    "Variable" => syms.push("X".into()),
                    _ => ab.doubt(key),
                }
            }
            ab.add(key, format!("mana:{}", facet::mana_text(g, syms)));
        }
        for p in arr(&c["components"]) {
            let v = val(p);
            let n = |j: &J| match t(j) {
                "Fixed" => val(j).as_i64().unwrap_or(0).to_string(),
                "" => j.as_i64().map(|n| n.to_string()).unwrap_or("dyn".into()),
                _ => "dyn".into(),
            };
            let tok = match t(p) {
                "TapThis" => "tap".to_string(),
                "UntapThis" => "untap".into(),
                "SacrificeThis" => "sac-self".into(),
                "Sacrifice" => {
                    let f = self.filt(&v["whichPermanents"]);
                    ab.feat("cflt", f);
                    format!("sac{}", n(&v["count"]))
                }
                "RemoveLoyaltyFromThis" => match t(v) {
                    "Fixed" => format!("loyalty-{}", val(v).as_i64().unwrap_or(0)),
                    _ => {
                        ab.doubt(key);
                        continue;
                    }
                },
                "AddLoyaltyToThis" => format!("loyalty{}", v.as_i64().unwrap_or(0)),
                "DiscardCards" => {
                    let f = self.filt(&v["whichCards"]);
                    ab.feat("cflt", f);
                    match t(&v["count"]) {
                        "Every" => "discardhand".into(),
                        _ => format!("discard{}", n(&v["count"])),
                    }
                }
                "DiscardThis" => "discard-self".into(),
                "PayLife" => format!("life{}", n(v)),
                "PayEnergy" => format!("energy{}", n(v)),
                "TapPermanents" => {
                    let f = self.filt(&v["whichPermanents"]);
                    ab.feat("cflt", f);
                    format!("tapother{}", n(&v["count"]))
                }
                "RemoveCountersFromThis" | "RemoveCounters" => {
                    format!("counters-{}", n(&v["count"]))
                }
                "PutCountersOnThis" => format!("counters+{}", n(&v["count"])),
                "MoveThisFrom" if v["destination"].is_null() => "exile-self".into(),
                "ReturnThis" => "return-self".into(),
                "ReturnPermanents" => {
                    let f = self.filt(&v["whichPermanents"]);
                    ab.feat("cflt", f);
                    format!("return{}", n(&v["count"]))
                }
                "MoveCardsFromGraveyard" | "MoveCardsFromHand" if v["destination"].is_null() => {
                    let f = self.filt(&v["whichCards"]);
                    ab.feat("cflt", f);
                    ab.doubt("cflt");
                    format!("exile{}", n(&v["count"]))
                }
                _ => {
                    ab.doubt(key);
                    continue;
                }
            };
            ab.add(key, tok);
        }
    }

    /// "This permanent", "a permanent matching ...": a trigger's subject.
    fn subject(&mut self, p: &J, ab: &mut Ab, pre: &str) {
        let f = match t(p) {
            "Self" => Feat::one("self"),
            "Attached" => Feat::one("attached"),
            "Matching" => self.filt(val(p)),
            // Some conditions leave out "this".
            "" => Feat::one("self"),
            "Bound" => Feat::unknown(),
            _ => self.filt(p),
        };
        if pre.is_empty() {
            ab.feat("flt", f.clone());
        }
        ab.feat(&format!("{pre}ts"), f);
    }

    fn trigger(&mut self, c: &J, ab: &mut Ab, pre: &str) {
        let k = |x: &str| format!("{pre}{x}");
        let v = val(c);
        let players_turn = |x: &J| rel(s(val(val(x))));
        if !v["frequency"].is_null() {
            ab.add("act", "perturn1");
        }
        match t(c) {
            "AnyOf" => {
                for x in arr(v) {
                    self.trigger(x, ab, pre);
                }
            }
            "Enters" => {
                ab.add(&k("ev"), "etb");
                self.subject(&v["permanent"], ab, pre);
            }
            "Leaves" => {
                let d = arr(&v["destinations"]);
                let ev = if d.len() == 1 && s(&d[0]["zone"]) == "Graveyard" {
                    "dies"
                } else if d.is_empty() {
                    "ltb"
                } else {
                    ab.doubt(&k("ev"));
                    "ltb"
                };
                ab.add(&k("ev"), ev);
                self.subject(&v["permanent"], ab, pre);
            }
            "StepBegins" => {
                let p = &v["phase"];
                let inner = val(p);
                let st = match t(p) {
                    "PrecombatMain" => "main1",
                    "PostcombatMain" => "main2",
                    _ => step(t(inner)),
                };
                ab.add(&k("ev"), format!("step:{st}"));
                let w = players_turn(&v["scope"]);
                ab.feat(&k("tw"), w);
            }
            "Attacks" => {
                ab.add(&k("ev"), "attacks");
                let a = val(v);
                match t(v) {
                    "Attacker" | "Unblocked" => {
                        self.subject(&a["creature"], ab, pre);
                        if !a["while"].is_null() {
                            ab.doubt("iif");
                            ab.doubt("flt");
                        }
                    }
                    "Declaration" => {
                        let w = rel(s(&a["player"]));
                        ab.feat(&k("tw"), w);
                        if !a["attackers"]["filter"].is_null() {
                            let f = self.filt(&a["attackers"]["filter"]);
                            ab.feat("flt", f.clone());
                            ab.feat(&k("ts"), f);
                        }
                    }
                    _ => {
                        ab.doubt(&k("ts"));
                        ab.doubt(&k("tw"));
                        ab.doubt("flt");
                    }
                }
            }
            "SpellCast" => {
                ab.add(&k("ev"), "cast");
                let mut w = players_turn(&v["scope"]);
                let sp = &v["spell"];
                match t(sp) {
                    "Self" => {
                        w = Feat::one("you");
                        ab.feat(&k("ts"), Feat::one("self"));
                        ab.feat("flt", Feat::one("self"));
                    }
                    "Matching" => {
                        let mut f = self.filt(val(sp));
                        // The caster is the spell's controller.
                        for (a, b) in [("ctrl:you", "you"), ("ctrl:opp", "opp")] {
                            if f.set.remove(a) {
                                w = Feat::one(b);
                            }
                        }
                        ab.feat("flt", f.clone());
                        ab.feat(&k("ts"), f);
                    }
                    _ => {}
                }
                ab.feat(&k("tw"), w);
                if !v["ordinal"].is_null() || !v["zone"].is_null() || !v["while"].is_null() {
                    ab.doubt(&k("ts"));
                    ab.doubt("flt");
                }
            }
            "DealsDamage" => {
                ab.add(
                    &k("ev"),
                    if s(&v["kind"]) == "Combat" {
                        "combatdamage"
                    } else {
                        "damage"
                    },
                );
                self.subject(&v["actor"], ab, pre);
                let r = arr(&v["recipients"]);
                if r.is_empty() {
                    ab.add(&k("to"), "any");
                }
                for x in r {
                    match t(x) {
                        "Player" => ab.feat(&k("to"), prefixed_all("p:", rel(s(val(val(x)))))),
                        _ => ab.add(&k("to"), "object"),
                    }
                }
            }
            "PermanentsDealDamageToPlayer" => {
                ab.add(
                    &k("ev"),
                    if s(&v["kind"]) == "Combat" {
                        "combatdamage"
                    } else {
                        "damage"
                    },
                );
                let f = self.filt(&v["filter"]);
                ab.feat("flt", f.clone());
                ab.feat(&k("ts"), f);
                ab.feat(&k("to"), prefixed_all("p:", rel(s(&v["recipient"]))));
            }
            "Blocks" => {
                ab.add(
                    &k("ev"),
                    if s(&v["role"]) == "Attacker" {
                        "blocked"
                    } else {
                        "blocks"
                    },
                );
                self.subject(&v["creature"], ab, pre);
                if t(&v["count"]) == "EachCreature" {
                    let f = self.filt(val(&v["count"]));
                    ab.feat("flt", f);
                }
            }
            "CountersChange" => {
                let put = t(&v["motion"]) == "Put";
                if v["threshold"].is_number() && t(val(&v["kind"])) == "Lore" {
                    ab.add(&k("ev"), "chapter");
                    return;
                }
                ab.add(&k("ev"), if put { "counters+" } else { "counters-" });
                ab.doubt(&k("ts"));
                ab.doubt(&k("tw"));
                ab.doubt("flt");
            }
            "Discards" => {
                ab.add(
                    &k("ev"),
                    if s(&v["way"]) == "Cycled" {
                        "cycled"
                    } else {
                        "discard"
                    },
                );
                ab.doubt(&k("ts"));
                ab.doubt(&k("tw"));
                ab.doubt("flt");
            }
            "PlayerDrawsNthCard" => {
                ab.add(&k("ev"), "draw");
                let w = rel(t(&v["player"]));
                ab.feat(&k("tw"), w);
            }
            "BecomesTapState" => {
                ab.add(
                    &k("ev"),
                    if s(&v["status"]) == "Tapped" {
                        "tapped"
                    } else {
                        "untapped"
                    },
                );
                self.subject(&v["actor"], ab, pre);
            }
            "LifeChanges" => {
                ab.add(
                    &k("ev"),
                    if s(&v["direction"]) == "Gained" {
                        "gainlife"
                    } else {
                        "loselife"
                    },
                );
                ab.feat(&k("tw"), rel(s(&v["player"])));
                if !v["scope"].is_null() {
                    ab.doubt("iif");
                    ab.doubt("flt");
                }
            }
            "BecomesTargeted" => {
                ab.add(&k("ev"), "target");
                match t(&v["subject"]) {
                    "Permanent" => self.subject(val(&v["subject"]), ab, pre),
                    "" => self.subject(&v["subject"], ab, pre),
                    _ => ab.doubt(&k("ts")),
                }
                if !v["relation"].is_null() {
                    ab.feat(&k("tw"), rel(s(&v["relation"])));
                }
            }
            "TurnedFaceUp" => {
                ab.add(&k("ev"), "faceup");
                self.subject(&v["permanent"], ab, pre);
            }
            "PermanentSacrificed" => {
                ab.add(&k("ev"), "sacrificed");
                ab.feat(&k("tw"), rel(s(&v["player"])));
                let f = self.filt(&v["filter"]);
                ab.feat("flt", f.clone());
                ab.feat(&k("ts"), f);
            }
            "IsDealtDamage" => {
                ab.add(&k("ev"), "dealtdamage");
                self.subject(&v["dealt"]["recipient"], ab, pre);
            }
            "PlayerPlaysLand" => {
                ab.add(&k("ev"), "playland");
                ab.feat(&k("tw"), rel(s(&v["player"])));
                let f = self.filt(&v["filter"]);
                ab.feat("flt", f.clone());
                ab.feat(&k("ts"), f);
            }
            "TappedForMana" => {
                ab.add(&k("ev"), "tapmana");
                ab.feat(&k("tw"), rel(s(&v["player"])));
                self.subject(&v["permanent"], ab, pre);
            }
            "PutIntoZone" => {
                let from = arr(&v["from"]);
                let from = match from.len() {
                    0 => "any".to_string(),
                    1 => s(&from[0]).to_lowercase(),
                    _ => "?".into(),
                };
                let to = s(&v["to"]).to_lowercase();
                ab.add(&k("ev"), zone_event(&from, &to));
                ab.doubt(&k("ts"));
                ab.doubt("flt");
            }
            "StateIs" => {
                ab.add(&k("ev"), "state");
                let f = self.cond(&v["condition"]);
                ab.feat("flt", f);
            }
            "Transforms" => {
                ab.add(&k("ev"), "transforms");
                self.subject(&v["permanent"], ab, pre);
            }
            x => {
                ab.doubt(&k("ev"));
                ab.doubt(&k("tw"));
                ab.doubt(&k("ts"));
                ab.doubt("flt");
                ab.add("?", format!("T:{x}"));
            }
        }
    }
}
