//! mtgish's typed trees (`data/mtgish.lines.json`) as facets.
//!
//! A node is `{"_Union": "Variant", "args": ...}`; the unions' names say what an argument is
//! (`_Permanents` a filter, `_Permanent` one object, `_GameNumber` an amount).

use super::facet::{self, turn, Ab, Amt, Cx, Face, Feat};
use super::ours::{owner_of, pt_text, zone_event};
use serde_json::Value as J;
use std::collections::HashMap;

/// The faces of each card, by the card's line.
pub fn load(path: &str) -> HashMap<String, Vec<Face>> {
    let text = std::fs::read_to_string(path).unwrap_or_else(|e| panic!("{path}: {e}"));
    let mut out = HashMap::new();
    for (i, line) in text.lines().enumerate() {
        let Ok(j) = serde_json::from_str::<J>(line) else {
            continue;
        };
        let mut faces = Vec::new();
        faces_of(&j, &mut faces);
        out.insert(format!("{i:06}"), faces);
    }
    out
}

fn faces_of(j: &J, out: &mut Vec<Face>) {
    match j {
        J::Object(m) => {
            if let (Some(J::String(name)), Some(J::Array(rules))) = (m.get("Name"), m.get("Rules"))
            {
                let mut r = Reader::default();
                for x in rules {
                    r.rule(x, &RuleCx::default());
                }
                out.push(Face::new(&name, r.out));
                return;
            }
            for v in m.values() {
                faces_of(v, out);
            }
        }
        J::Array(a) => {
            for v in a {
                faces_of(v, out);
            }
        }
        _ => {}
    }
}

const NULL: &J = &J::Null;

/// The union and the variant of a node.
fn node(j: &J) -> (&str, &str) {
    if let J::Object(m) = j {
        for (k, v) in m {
            if let (true, J::String(s)) = (k.starts_with('_'), v) {
                return (k, s);
            }
        }
    }
    ("", "")
}
fn v(j: &J) -> &str {
    node(j).1
}
fn args(j: &J) -> &J {
    j.get("args").unwrap_or(NULL)
}
/// The `i`th argument of a variant with several.
fn arg(j: &J, i: usize) -> &J {
    args(j).get(i).unwrap_or(NULL)
}
fn list(j: &J) -> &[J] {
    j.as_array().map(Vec::as_slice).unwrap_or(&[])
}
fn txt(j: &J) -> String {
    match args(j) {
        J::String(s) => s.to_lowercase(),
        _ => String::new(),
    }
}
/// The first argument of the union `u`, one level down.
fn of<'a>(j: &'a J, u: &str) -> &'a J {
    let a = args(j);
    if node(a).0 == u {
        return a;
    }
    list(a).iter().find(|x| node(x).0 == u).unwrap_or(NULL)
}

fn int(j: &J) -> Option<i64> {
    match v(j) {
        "Integer" => args(j).as_i64(),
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

fn comparison(what: &str, j: &J) -> Feat {
    let op = match v(j) {
        "GreaterThanOrEqualTo" => ">=",
        "LessThanOrEqualTo" => "<=",
        "EqualTo" => "=",
        "LessThan" => "<",
        "GreaterThan" => ">",
        "NotEqualTo" => "!=",
        _ => return Feat::unknown(),
    };
    let mut f = Feat::one(facet::cmp(what, op, int(args(j))));
    f.join(number(args(j)));
    f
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

const PLAIN: &[(&str, &str)] = &[
    ("IsAttacking", "attacking"),
    ("IsNonToken", "!token"),
    ("IsToken", "token"),
    ("IsUntapped", "untapped"),
    ("IsTapped", "tapped"),
    ("IsBlocking", "blocking"),
    ("IsBlocked", "blocked"),
    ("IsUnblocked", "unblocked"),
    ("IsACommander", "commander"),
    ("IsYourCommander", "commander"),
    ("IsEquipped", "equipped"),
    ("IsEnchanted", "enchanted"),
    ("IsModified", "modified"),
    ("IsFaceDown", "facedown"),
    ("IsColorless", "colorless"),
    ("IsMulticolored", "multicolored"),
    ("IsMonocolored", "monocolored"),
    ("IsHistoric", "historic"),
    ("HasACounter", "counter"),
    ("EnteredTheBattlefieldThisTurn", "entered"),
];

/// A filter's features: every union of objects (`_Permanents`, `_Spells`, `_Cards`, ...)
/// names its variants the same way.
fn filt(j: &J) -> Feat {
    let n = v(j);
    if let Some((_, t)) = PLAIN.iter().find(|p| p.0 == n) {
        return Feat::one(*t);
    }
    match n {
        "AnyPermanent"
        | "IsPermanent"
        | "OnTheBattlefield"
        | "AnySpell"
        | "AnyCard"
        | "AnyCardInAnyGraveyard"
        | "AnyCardInHand"
        | "AnyCardInLibrary"
        | "AnyDamageSource" => Feat::none(),
        "And" | "Or" => {
            let mut f = Feat::none();
            for x in list(args(j)) {
                f.join(filt(x));
            }
            f
        }
        "Not" | "ExceptFor" => filt(args(j)).negated(),
        "IsCardtype" | "IsCreatureType" | "IsLandType" | "IsArtifactType" | "IsSupertype"
        | "IsEnchantmentType" | "IsPlaneswalkerType" | "IsSpellType" | "IsBattleType" => {
            Feat::one(txt(j))
        }
        "IsNonCardtype"
        | "IsNonCreatureType"
        | "IsNonSupertype"
        | "IsNonLandType"
        | "IsNonArtifactType"
        | "IsNonEnchantmentType" => Feat::one(format!("!{}", txt(j))),
        "IsColor" | "IsNonColor" => {
            let c = v(args(j)).to_lowercase();
            if !["white", "blue", "black", "red", "green"].contains(&c.as_str()) {
                return if c.contains("chosen") {
                    Feat::one("chosen")
                } else {
                    Feat::unknown()
                };
            }
            Feat::one(if n == "IsColor" { c } else { format!("!{c}") })
        }
        "ControlledByAPlayer" | "CastByAPlayer" => prefixed("ctrl:", players(args(j)).0),
        "ControlledByPlayer" | "CastByPlayer" => prefixed("ctrl:", who(args(j))),
        "OwnedByAPlayer" | "InAPlayersGraveyard" | "InAPlayersHand" => {
            prefixed("own:", players(args(j)).0)
        }
        "OwnedByPlayer" => prefixed("own:", who(args(j))),
        "PowerIs" => comparison("power", args(j)),
        "ToughnessIs" => comparison("toughness", args(j)),
        "ManaValueIs" => comparison("mv", args(j)),
        "IsNamed" => Feat::one("named"),
        "HasAbility" => {
            let k = v(args(j)).trim_start_matches("Any").to_string();
            if k.contains("Ability") || k == "Or" || k == "And" {
                Feat::unknown()
            } else {
                Feat::one(format!("kw:{}", facet::kw(&k)))
            }
        }
        "DoesntHaveAbility" => Feat::one(format!(
            "!kw:{}",
            facet::kw(v(args(j)).trim_start_matches("Any"))
        )),
        "HasACounterOfType" | "HasNumberCountersOfType" => Feat::one("counter"),
        "IsCreatureTypeVariable"
        | "IsCardtypeVariable"
        | "IsColorVariable"
        | "IsLandTypeVariable" => Feat::one("chosen"),
        "Other" => match v(args(j)) {
            "ThisPermanent" | "ThisSpell" | "ThisGraveyardCard" | "ThisCard" => Feat::one("other"),
            _ => Feat::one("other"),
        },
        "SinglePermanent" => match v(args(j)) {
            "ThisPermanent" => Feat::one("self"),
            "HostPermanent" => Feat::one("attached"),
            _ => Feat::unknown(),
        },
        "SingleSpell" if v(args(j)) == "ThisSpell" => Feat::one("self"),
        "SingleGraveyardCard" if v(args(j)) == "ThisGraveyardCard" => Feat::one("self"),
        "AttachedToPermanent" => Feat::one("attached"),
        _ if n.starts_with("Shares") => {
            let mut f = Feat::one("shares");
            f.join(filt_args(j));
            f
        }
        _ if n.starts_with("Ref_Target") => Feat::none(),
        _ => Feat::unknown(),
    }
}

fn filt_args(j: &J) -> Feat {
    let a = args(j);
    let (u, _) = node(a);
    if is_filter(u) {
        filt(a)
    } else {
        Feat::none()
    }
}

fn is_filter(u: &str) -> bool {
    matches!(
        u,
        "_Permanents"
            | "_Spells"
            | "_Cards"
            | "_CardsInGraveyards"
            | "_CardsInHand"
            | "_CardsInLibrary"
            | "_CardsInExile"
            | "_DamageSources"
    )
}

/// Players: which ones, and the features of what they must have.
fn players(j: &J) -> (Feat, Feat) {
    let n = v(j);
    match n {
        "SinglePlayer" => (who(args(j)), Feat::none()),
        "Opponent" => (Feat::one("opp"), Feat::none()),
        "AnyPlayer" => (Feat::one("any"), Feat::none()),
        "Other" => (
            Feat::one(match v(args(j)) {
                "You" => "opp",
                t if t.starts_with("Trigger") => "not-that",
                _ => "other",
            }),
            Feat::none(),
        ),
        "OpponentOf" => (Feat::one("opp-of"), Feat::none()),
        "And" => {
            let mut a = Feat::none();
            let mut b = Feat::none();
            for x in list(args(j)) {
                let (p, q) = players(x);
                a.join(p);
                b.join(q);
            }
            if a.set.len() > 1 {
                a.set.remove("any");
            }
            (a, b)
        }
        "ControlsA" | "ControlsNo" | "ControlsNum" => {
            let mut f = filt(of_any(j));
            f.add("p-controls");
            (Feat::none(), f)
        }
        "NumCardsInHandIs" => (Feat::none(), Feat::one("p-hand")),
        "LifeTotalIs" => (Feat::none(), Feat::one("p-life")),
        _ => (Feat::none(), Feat::unknown()),
    }
}

/// The first filter among a node's arguments.
fn of_any(j: &J) -> &J {
    let a = args(j);
    if is_filter(node(a).0) {
        return a;
    }
    list(a)
        .iter()
        .find(|x| is_filter(node(x).0))
        .unwrap_or(NULL)
}

fn who(j: &J) -> Feat {
    let n = v(j);
    match n {
        "You" => Feat::one("you"),
        "EachablePlayer" | "ActionPlayer" | "PlayerAction_ThatPlayer" => Feat::one("iter"),
        "ControllerOfPermanent" | "OwnerOfPermanent" | "ControllerOfSpell" => {
            owner_of(&obj(args(j)))
        }
        "ControllerOfTargetPermanent" | "ControllerOfTargetSpell" => Feat::one("t-ctrl"),
        "HostController" => Feat::one("a-ctrl"),
        "TheChosenPlayer" => Feat::one("chosen"),
        "HostPlayer" => Feat::one("attached"),
        "DefendingPlayer" | "TheActivePlayer" => Feat::one("that-player"),
        _ if n.starts_with("Ref_TargetPlayer") => Feat::one("target"),
        _ if n.starts_with("Trigger_") => Feat::one("that-player"),
        _ => Feat::unknown(),
    }
}

/// One object.
fn obj(j: &J) -> Feat {
    let n = v(j);
    match n {
        "ThisPermanent" | "ThisSpell" | "ThisGraveyardCard" | "ThisExiledCard" | "Self_It"
        | "ThisCardInHand" => Feat::one("self"),
        "HostPermanent" => Feat::one("attached"),
        "ThatEnteringPermanent" => Feat::one("that"),
        _ if n.starts_with("Ref_Target") || n.starts_with("Ref_AnyTarget") => Feat::one("target"),
        _ if n.starts_with("Trigger_") => Feat::one("that"),
        _ => Feat::one("prev"),
    }
}

/// An object, or "each [filter]", with its filter's features.
fn objs(j: &J) -> (Feat, Feat) {
    let (u, n) = node(j);
    if is_filter(u) {
        if n.starts_with("Ref_Target") {
            return (Feat::one("target"), Feat::none());
        }
        if n.starts_with("The") || n.starts_with("Trigger_") {
            return (Feat::one("prev"), Feat::none());
        }
        return (Feat::one("each"), filt(j));
    }
    (obj(j), Feat::none())
}

/// What an amount measures and the filters in it.
fn number(j: &J) -> Feat {
    let mut f = Feat::none();
    walk(j, &mut |x| {
        let (u, n) = node(x);
        if is_filter(u) {
            f.join(filt(x));
            return false;
        }
        if u == "_Players" {
            f.join(players(x).1);
            return false;
        }
        if u == "_GameNumber" {
            if n.starts_with("PowerOf") || n.starts_with("TheGreatestPower") {
                f.add("q:power");
            } else if n.starts_with("ToughnessOf") || n.starts_with("TheGreatestToughness") {
                f.add("q:toughness");
            } else if n.starts_with("ManaValueOf") || n.starts_with("TheHighestManaValue") {
                f.add("q:mv");
            } else if n == "LifeTotalOfPlayer" {
                f.add("q:life");
            } else if n == "TheNumberOfCardsInPlayersHand" {
                f.add("q:hand");
            } else if n.starts_with("TheTotalNumberOfCounters") {
                f.add("q:counters");
                // "counters on this": not a filter.
                let a = of_any(x);
                if v(a) == "SinglePermanent" {
                    return false;
                }
            }
        }
        true
    });
    f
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

fn cond(j: &J) -> Feat {
    let n = v(j);
    match n {
        "And" | "Or" => {
            let mut f = Feat::none();
            for x in list(args(j)) {
                f.join(cond(x));
            }
            f
        }
        "Not" => cond(args(j)).another_turn(),
        "CostWasPaid" | "CostWasntPaid" => Feat::none(),
        "IsPlayersTurn" | "IsAPlayersTurn" => {
            let p = args(j);
            turn(match (v(p), v(args(p))) {
                ("You", _) | ("SinglePlayer", "You") => "you",
                ("Other", "You") => "notyou",
                ("Opponent", _) => "opp",
                _ => "that",
            })
        }
        "PlayerPassesFilter" => players(arg(j, 1)).1,
        "APlayerPassesFilter" => {
            let mut f = players(arg(j, 1)).1;
            f.join(players(arg(j, 0)).1);
            f
        }
        "PermanentPassesFilter"
        | "EnteringPermanentPassesFilter"
        | "SpellPassesFilter"
        | "DeadPermanentPassesFilter"
        | "GraveyardCardPassesFilter"
        | "ExiledCardPassesFilter"
        | "CastSpellPassesFilter" => filt(of_any(j)),
        _ => {
            let mut f = number(j);
            f.open = true;
            f
        }
    }
}

fn expiration(j: &J, ab: &mut Ab) {
    let you = || v(args(j)) == "You";
    let t = match v(j) {
        "UntilEndOfTurn" => "eot",
        "UntilEndOfCombat" => "combat",
        "UntilPlayersNextTurn" if you() => "yournextturn",
        "UntilTheEndOfPlayersNextTurn" if you() => "endofyournext",
        "UntilPermanentLeavesBattlefield" if v(args(j)) == "ThisPermanent" => "whilesource",
        "UntilPermanentChangesControl" | "ForAsLongAsPlayerControlsPermanent" => "whilecontrol",
        "UntilEndOfGame" | "" => return,
        _ => {
            ab.doubt("dur");
            return;
        }
    };
    ab.add("dur", t);
}

#[derive(Clone, Default)]
struct RuleCx {
    zone: Option<&'static str>,
    cond: Option<Feat>,
    nested: bool,
}

#[derive(Default)]
struct Reader {
    out: Vec<Ab>,
    inner: Vec<J>,
}

impl Reader {
    fn rule(&mut self, j: &J, rc: &RuleCx) {
        let n = v(j);
        let wrap = match n {
            "FromGraveyard" | "FromGraveyardIf" => Some("graveyard"),
            "FromHand" => Some("hand"),
            "FromStack" | "FromStackIf" => Some("stack"),
            "FromExile" => Some("exile"),
            "FromAnyZone" => Some("any"),
            "FromCommandZoneOrBattlefield" => Some("?"),
            _ => None,
        };
        if let Some(z) = wrap {
            let mut rc = rc.clone();
            rc.zone = Some(z);
            self.rule(of(j, "_Rule"), &rc);
            return;
        }
        let mut ab;
        match n {
            "If" | "Unless" | "IfElse" => {
                let mut rc = rc.clone();
                let mut c = cond(arg(j, 0));
                if let Some(p) = &rc.cond {
                    c.join(p.clone());
                }
                rc.cond = Some(c);
                for x in list(arg(j, 1)).iter().chain(list(arg(j, 2))) {
                    self.rule(x, &rc);
                }
                return;
            }
            "MaxSpeed" => {
                self.rule(args(j), rc);
                return;
            }
            "TriggerA"
            | "TriggerI"
            | "TriggerOnceEachTurn"
            | "TriggerMayOnceEachTurn"
            | "TriggerOnce" => {
                ab = Ab::new("triggered", rc.nested, "");
                ab.add("iif", if n == "TriggerI" { "yes" } else { "no" });
                if n == "TriggerI" {
                    ab.feat("flt", cond(arg(j, 1)));
                }
                if n.contains("OnceEachTurn") {
                    ab.add("act", "perturn1");
                }
                trigger(arg(j, 0), &mut ab, "");
                zone(rc, &mut ab);
                self.actions(of(j, "_Actions"), &Cx::default(), &mut ab);
            }
            "Activated" | "ActivatedWithModifiers" => {
                ab = Ab::new("activated", rc.nested, "");
                cost(arg(j, 0), &mut ab, "cost");
                zone(rc, &mut ab);
                self.modifier(arg(j, 2), &mut ab);
                self.actions(arg(j, 1), &Cx::default(), &mut ab);
            }
            "SpellActions" => {
                ab = Ab::new("spell", rc.nested, "");
                self.actions(args(j), &Cx::default(), &mut ab);
            }
            _ if n.starts_with("SpellActions_") => {
                ab = Ab::new("spell", rc.nested, "");
                for x in list(args(j)) {
                    if node(x).0 == "_Actions" {
                        self.actions(x, &Cx::default(), &mut ab);
                    }
                }
                for k in ["eff", "flt", "tgt", "tnum", "modes"] {
                    ab.doubt(k);
                }
                open_all(&mut ab);
            }
            "PermanentLayerEffect" | "EachPermanentLayerEffect" => {
                ab = Ab::new("static", rc.nested, "");
                let (o, f) = objs(arg(j, 0));
                ab.feat("flt", f);
                for l in list(arg(j, 1)) {
                    self.layer(l, &o, &Cx::default(), &mut ab);
                }
            }
            "PermanentRuleEffect" | "EachPermanentRuleEffect" => {
                ab = Ab::new("static", rc.nested, "");
                let (o, f) = objs(arg(j, 0));
                ab.feat("flt", f);
                for l in list(arg(j, 1)) {
                    self.perm_rule(l, &o, &Cx::default(), &mut ab);
                }
            }
            "PlayerEffect" | "EachPlayerEffect" => {
                ab = Ab::new("static", rc.nested, "");
                let w = if n == "PlayerEffect" {
                    who(arg(j, 0))
                } else {
                    let (w, f) = players(arg(j, 0));
                    ab.feat("flt", f);
                    all(w)
                };
                for l in list(arg(j, 1)) {
                    player_effect(l, w.clone(), &Cx::default(), &mut ab);
                }
            }
            "AsPermanentEnters" => {
                ab = Ab::new("replacement", rc.nested, "");
                ab.add("rev", "r:enter");
                ab.add("flt", "self");
                for x in list(arg(j, 1)) {
                    self.enter(x, &Cx::default(), &mut ab);
                }
            }
            "ReplaceWouldEnter" => {
                ab = Ab::new("replacement", rc.nested, "");
                ab.add("rev", "r:enter");
                let f = of_any(arg(j, 0));
                if f.is_null() {
                    ab.doubt("flt");
                } else {
                    ab.feat("flt", filt(f));
                }
                for x in list(arg(j, 1)) {
                    self.enter(x, &Cx::default(), &mut ab);
                }
            }
            "ReplaceWouldPutIntoGraveyard" => {
                ab = Ab::new("replacement", rc.nested, "");
                ab.add("rev", "r:move");
                let f = of_any(arg(j, 0));
                if f.is_null() {
                    ab.doubt("flt");
                } else {
                    ab.feat("flt", filt(f));
                }
                ab.doubt("eff");
            }
            "ReplaceWouldDealDamage" | "PreventDamage" => {
                ab = Ab::new("replacement", rc.nested, "");
                ab.add("rev", "r:damage");
                let mut f = Feat::none();
                walk(arg(j, 0), &mut |x| {
                    if is_filter(node(x).0) {
                        f.join(filt(x));
                        return false;
                    }
                    true
                });
                f.set.remove("self");
                f.open = true;
                ab.feat("flt", f);
                if n == "PreventDamage" {
                    ab.add("eff", "prevent");
                }
                ab.doubt("eff");
            }
            _ if n.starts_with("Replace") => {
                ab = Ab::new("replacement", rc.nested, "");
                ab.doubt("rev");
                ab.doubt("flt");
                ab.doubt("eff");
            }
            "SagaChapters" => {
                for c in list(args(j)) {
                    let mut ab = Ab::new("triggered", rc.nested, "");
                    ab.add("ev", "chapter");
                    self.actions(arg(c, 1), &Cx::default(), &mut ab);
                    self.push(ab);
                }
                return;
            }
            // Abilities this reader doesn't compare: keywords, deck construction, and
            // structures each source splits its own way.
            _ => return,
        }
        if let Some(c) = &rc.cond {
            if matches!(ab.kind, "static" | "replacement") {
                ab.add("sif", "yes");
            }
            ab.feat("flt", c.clone());
        } else if matches!(ab.kind, "static" | "replacement") {
            ab.add("sif", "no");
        }
        self.push(ab);
    }

    fn push(&mut self, ab: Ab) {
        self.out.push(ab);
        for r in std::mem::take(&mut self.inner) {
            self.rule(
                &r,
                &RuleCx {
                    nested: true,
                    ..RuleCx::default()
                },
            );
        }
    }

    fn modifier(&mut self, j: &J, ab: &mut Ab) {
        match v(j) {
            "" | "XCantBeZero" | "PowerUp" => {}
            "And" => {
                for x in list(args(j)) {
                    self.modifier(x, ab);
                }
            }
            "ActivateOnlyAsASorcery" => ab.add("act", "sorcery"),
            "ActivateOnlyOnceEachTurn" => ab.add("act", "perturn1"),
            "ActivateOnlyOnce" => ab.add("act", "total"),
            "OtherPlayersMayActivate" => ab.add("act", "anyplayer"),
            "ActivateOnlyIf" => {
                let c = args(j);
                match v(c) {
                    "IsPlayersTurn" => ab.add("act", "yourturn"),
                    x if x.starts_with("Is") => ab.doubt("act"),
                    _ => {
                        ab.add("act", "if");
                        ab.feat("flt", cond(c));
                    }
                }
                // "During your turn" and the like may be a window or a condition.
                ab.doubt("act");
            }
            _ => ab.doubt("act"),
        }
    }

    fn actions(&mut self, j: &J, cx: &Cx, ab: &mut Ab) {
        let n = v(j);
        match n {
            "ActionList" => self.run(list(args(j)), cx, ab),
            "Targeted" => {
                for t in list(arg(j, 0)) {
                    target(t, ab);
                }
                self.actions(arg(j, 1), cx, ab);
            }
            "TargetedDistributed" => {
                for t in list(arg(j, 0)) {
                    ab.feat("tgt", Feat::unknown());
                    ab.doubt("tnum");
                    ab.feat("flt", filt(of_any(t)));
                }
                self.actions(arg(j, 2), cx, ab);
            }
            _ if n.starts_with("Modal_") => {
                let modes: Vec<&J> = list(args(j))
                    .iter()
                    .flat_map(|x| match x {
                        J::Array(a) => a.iter().collect::<Vec<_>>(),
                        x => vec![x],
                    })
                    .filter(|x| node(x).0 == "_Actions")
                    .collect();
                if modes.is_empty() {
                    ab.doubt("eff");
                    ab.doubt("flt");
                } else {
                    ab.add("modes", modes.len().to_string());
                }
                for m in modes {
                    self.actions(m, cx, ab);
                }
            }
            "" => {}
            _ => {
                ab.eff_unknown(&format!("As:{n}"));
                ab.doubt("flt");
                ab.doubt("tgt");
                ab.doubt("tnum");
            }
        }
    }

    fn run(&mut self, l: &[J], cx: &Cx, ab: &mut Ab) {
        for (i, a) in l.iter().enumerate() {
            // "you may pay. If you do": the consequences are as optional as the cost.
            let mut cx2 = cx.clone();
            if i > 0 && matches!(v(a), "If" | "Unless" | "IfElse") {
                let c = v(arg(a, 0));
                if c == "CostWasPaid" {
                    cx2.may = true;
                    self.run(list(arg(a, 1)), &cx2, ab);
                    self.run(list(arg(a, 2)), cx, ab);
                    continue;
                }
                if c == "CostWasntPaid" || (v(a) == "Unless" && c == "CostWasPaid") {
                    self.run(list(arg(a, 1)), cx, ab);
                    continue;
                }
            }
            self.action(a, &cx2, ab);
        }
    }

    fn action(&mut self, j: &J, cx: &Cx, ab: &mut Ab) {
        let n = v(j);
        let a = args(j);
        let you = || Some(Feat::one("you"));
        // Verbs on one object, or on each object of a filter.
        const OBJ: &[(&str, &str)] = &[
            ("DestroyPermanent", "destroy"),
            ("DestroyEachPermanent", "destroy"),
            ("DestroyPermanentNoRegen", "destroy"),
            ("DestroyEachPermanentNoRegen", "destroy"),
            ("TapPermanent", "tap"),
            ("TapEachPermanent", "tap"),
            ("UntapPermanent", "untap"),
            ("UntapEachPermanent", "untap"),
            ("PutPermanentIntoItsOwnersHand", "tohand"),
            ("PutEachPermanentIntoItsOwnersHand", "tohand"),
            ("SacrificePermanent", "sacrifice"),
            ("SacrificeEachPermanent", "sacrifice"),
            ("CounterSpell", "counter"),
            ("CounterAbility", "counter"),
            ("CounterSpellOrAbility", "counter"),
            ("RegeneratePermanent", "regenerate"),
            ("RegenerateEachPermanent", "regenerate"),
            ("TransformPermanent", "transform"),
            ("ConvertPermanent", "transform"),
            ("PutGraveyardCardIntoHand", "tohand"),
            ("ReturnGraveyardCardToHand", "tohand"),
            ("PutEachGraveyardCardIntoHand", "tohand"),
            ("PutExiledCardIntoOwnersHand", "tohand"),
            ("PutExiledCardsIntoOwnersHand", "tohand"),
            ("ReturnSpellToOwnersHand", "tohand"),
            ("PutPermanentOnTopOfOwnersLibrary", "tolib"),
            ("PutPermanentOnBottomOfOwnersLibrary", "tolib"),
            ("PutGraveyardCardOnTopOfLibrary", "tolib"),
            ("PutGraveyardCardOnBottomOfLibrary", "tolib"),
            ("CopySpellAndMayChooseNewTargets", "copyspell"),
            ("CopySpell", "copyspell"),
            ("PhaseOutPermanent", "phaseout"),
            ("PhaseOutEachPermanent", "phaseout"),
            ("GoadCreature", "goad"),
            ("GoadEachCreature", "goad"),
            ("RemoveCreatureFromCombat", "removecombat"),
            ("ShufflePermanentIntoLibrary", "shuffleinto"),
            ("ShuffleEachGraveyardCardIntoLibrary", "shuffleinto"),
            (
                "PermanentDoesntUntapDuringControllersNextUntap",
                "cantuntap",
            ),
            (
                "EachPermanentDoesntUntapDuringControllersNextUntap",
                "cantuntap",
            ),
        ];
        if let Some((_, k)) = OBJ.iter().find(|o| o.0 == n) {
            let (o, f) = objs(a);
            ab.feat("flt", f);
            ab.eff(cx, k, None, Some(o), None);
            return;
        }
        // Verbs of a player with an amount.
        const PLAYER: &[(&str, &str, i64)] = &[
            ("DrawACard", "draw", 1),
            ("DrawNumberCards", "draw", 0),
            ("DiscardACard", "discard", 1),
            ("DiscardNumberCards", "discard", 0),
            ("DiscardACardAtRandom", "discard", 1),
            ("DiscardHand", "discard", -1),
            ("GainLife", "gainlife", 0),
            ("GainLifeForEach", "gainlife", -2),
            ("LoseLife", "loselife", 0),
            ("LoseLifeForEach", "loselife", -2),
            ("MillNumberCards", "mill", 0),
            ("MillACard", "mill", 1),
            ("Scry", "scry", 0),
            ("Surveil", "surveil", 0),
            ("SetLifeTotal", "setlife", 0),
            ("TakeAnExtraTurn", "extraturn", -1),
            ("WinTheGame", "win", -1),
            ("LoseTheGame", "lose", -1),
            ("BecomeTheMonarch", "monarch", -1),
            ("TakeTheInitiative", "initiative", -1),
            ("RevealHand", "revealhand", -1),
        ];
        if let Some((_, k, d)) = PLAYER.iter().find(|p| p.0 == n) {
            let am = match d {
                0 => {
                    ab.feat("flt", number(a));
                    Some(amt(a))
                }
                -2 => {
                    ab.feat("flt", number(a));
                    Some(Amt::Dyn)
                }
                -1 => None,
                d => Some(Amt::N(*d)),
            };
            ab.eff(cx, k, you(), None, am);
            return;
        }
        const KWA: &[(&str, &str)] = &[
            ("Proliferate", "proliferate"),
            ("Investigate", "investigate"),
            ("Populate", "populate"),
            ("TemptWithRing", "ringtempts"),
            ("VentureIntoTheDungeon", "venture"),
            ("ManifestDread", "manifestdread"),
            ("Amass", "amass"),
            ("Bolster", "bolster"),
            ("Adapt", "adapt"),
            ("Monstrosity", "monstrosity"),
            ("CreatureConnives", "connive"),
            ("ExploreWithPermanent", "explore"),
            ("Discover", "discover"),
            ("Incubate", "incubate"),
            ("Support", "support"),
            ("Learn", "learn"),
        ];
        if let Some((_, k)) = KWA.iter().find(|p| p.0 == n) {
            ab.eff(cx, k, None, None, None);
            return;
        }
        match n {
            "MayAction" | "MayActions" | "MayActionOnceEachTurn" => {
                let mut c = cx.clone();
                c.may = true;
                ab.feat("mayby", by(cx, Feat::one("you")));
                match a {
                    J::Array(l) => self.run(l, &c, ab),
                    a => self.action(a, &c, ab),
                }
            }
            "PlayerMayAction" | "EachPlayerMayAction" | "AnyPlayerMayAction" => {
                let mut c = cx.clone();
                c.may = true;
                let w = self.subject(arg(j, 0), cx, ab);
                ab.feat("mayby", w.clone());
                set_who(&mut c, w);
                self.action(arg(j, 1), &c, ab);
            }
            "MayCost" => {
                ab.feat("payer", by(cx, Feat::one("you")));
                self.pay(a, cx, ab);
            }
            "PlayerMayCost" | "AnyPlayerMayCost" | "EachPlayerMayCost" => {
                let w = self.subject(arg(j, 0), cx, ab);
                ab.feat("payer", w);
                self.pay(arg(j, 1), cx, ab);
            }
            "MustCost" | "PlayerMustCost" => {
                let c = if n == "MustCost" { a } else { arg(j, 1) };
                self.pay(c, cx, ab);
                ab.doubt("payer");
            }
            "If" | "Unless" | "IfElse" => {
                let mut c = cx.clone();
                let k = arg(j, 0);
                if matches!(v(k), "CostWasPaid") {
                    c.may = true;
                } else {
                    c.cond = true;
                    ab.feat("flt", cond(k));
                }
                self.run(list(arg(j, 1)), &c, ab);
                self.run(list(arg(j, 2)), &c, ab);
            }
            "PlayerAction"
            | "PlayerActions"
            | "EachPlayerAction"
            | "EachPlayerActions"
            | "APlayerAction"
            | "HavePlayerTakeAction" => {
                let mut c = cx.clone();
                let w = self.subject(arg(j, 0), cx, ab);
                set_who(&mut c, w);
                match arg(j, 1) {
                    J::Array(l) => self.run(l, &c, ab),
                    x => self.action(x, &c, ab),
                }
            }
            "PermanentDealsDamage"
            | "SpellDealsDamage"
            | "HavePermanentDealDamage"
            | "DeadPermanentDealsDamage"
            | "EachPermanentDealsDamage" => {
                let (am, to) = (of(j, "_GameNumber"), of(j, "_DamageRecipient"));
                ab.feat("flt", number(am));
                let o = recipient(to, cx, ab);
                let mut c = cx.clone();
                c.may |= n.starts_with("Have");
                ab.eff(&c, "damage", None, Some(o), Some(amt(am)));
            }
            "SpellDealsMultipleDamage" | "PermanentDealsMultipleDamage" => {
                for d in list(arg(j, 1)) {
                    let (am, to) = (of(d, "_GameNumber"), of(d, "_DamageRecipient"));
                    ab.feat("flt", number(am));
                    let o = recipient(to, cx, ab);
                    ab.eff(cx, "damage", None, Some(o), Some(amt(am)));
                }
            }
            "SpellDealsDistributedDamage" | "PermanentDealsDistributedDamage" => {
                ab.eff(cx, "damage", None, Some(Feat::one("target")), None)
            }
            "Exile" => {
                let mut o = Feat::none();
                for e in list(arg(j, 0)) {
                    let (u, n) = node(args(e));
                    if v(e).contains("Library") {
                        o.join(Feat::one("top"));
                    } else if u.is_empty() || (v(e).starts_with("A") && is_filter(u)) {
                        o.join(Feat::one("some"));
                        ab.feat("flt", filt(args(e)));
                    } else if v(e).starts_with("Each") || !is_filter(u) {
                        let _ = n;
                        let (p, f) = objs(args(e));
                        o.join(p);
                        ab.feat("flt", f);
                    } else {
                        o.open = true;
                        ab.doubt("flt");
                    }
                }
                for f in list(arg(j, 1)) {
                    if v(f).contains("Until") {
                        walk(f, &mut |x| {
                            if node(x).0 == "_Expiration" {
                                expiration(x, ab);
                            }
                            true
                        });
                        ab.doubt("dur");
                    }
                }
                ab.eff(cx, "exile", None, Some(o), None);
            }
            "PutOnBattlefield" => {
                let mut o = Feat::none();
                for e in list(arg(j, 0)) {
                    let (u, _) = node(args(e));
                    let k = v(e);
                    if k.contains("Library") {
                        o.join(Feat::one("top"));
                        o.open = true;
                        ab.doubt("flt");
                    } else if k.starts_with("Each") {
                        let (p, f) = objs(args(e));
                        o.join(p);
                        ab.feat("flt", f);
                    } else if is_filter(u) {
                        o.join(Feat::one("some"));
                        ab.feat("flt", filt(args(e)));
                    } else if u.is_empty() {
                        o.open = true;
                        ab.doubt("flt");
                    } else {
                        o.join(obj(args(e)));
                    }
                }
                for f in list(arg(j, 1)) {
                    match v(f) {
                        "EntersUnderOwnersControl" => ab.doubt("under"),
                        "EntersUnderPlayersControl" => ab.feat("under", who(args(f))),
                        _ => {}
                    }
                }
                ab.eff(cx, "tobf", None, Some(o), None);
            }
            "PutAPermanentIntoItsOwnersHand" | "PutACardFromGraveyardIntoHand" => {
                ab.feat("flt", filt(a));
                ab.eff(cx, "tohand", None, Some(Feat::one("some")), None);
            }
            "SacrificeAPermanent" => {
                ab.feat("flt", filt(a));
                ab.eff(cx, "sacrifice", you(), None, Some(Amt::N(1)));
            }
            "SacrificeNumberPermanents" => {
                ab.feat("flt", filt(arg(j, 1)));
                ab.feat("flt", number(arg(j, 0)));
                ab.eff(cx, "sacrifice", you(), None, Some(amt(arg(j, 0))));
            }
            "PutCounters" => {
                for c in list(a) {
                    let k = v(c);
                    let num = of(c, "_GameNumber");
                    let am = if k.starts_with("Number") {
                        ab.feat("flt", number(num));
                        Some(amt(num))
                    } else if k.starts_with("ACounter") {
                        Some(Amt::N(1))
                    } else {
                        None
                    };
                    let p = of(c, "_Permanent");
                    if k.ends_with("OnPlayer") {
                        let w = who(of(c, "_Player"));
                        ab.eff(cx, "pcounters", Some(w), None, am);
                        continue;
                    }
                    let o = if !p.is_null() {
                        obj(p)
                    } else if k.contains("OnEach") {
                        let (o, f) = objs(of(c, "_Permanents"));
                        ab.feat("flt", f);
                        o
                    } else if k.contains("OnA") {
                        ab.feat("flt", filt(of(c, "_Permanents")));
                        Feat::one("some")
                    } else if k == "DistributedCounters" {
                        Feat::one("target")
                    } else {
                        Feat::unknown()
                    };
                    ab.eff(cx, "counters+", None, Some(o), am);
                }
            }
            "RemoveCounters" => {
                for c in list(a) {
                    let p = of(c, "_Permanent");
                    let num = of(c, "_GameNumber");
                    let am = if v(c).starts_with("ACounter") {
                        Some(Amt::N(1))
                    } else if v(c).starts_with("Number") {
                        Some(amt(num))
                    } else {
                        None
                    };
                    let o = if p.is_null() { Feat::unknown() } else { obj(p) };
                    ab.eff(cx, "counters-", None, Some(o), am);
                }
            }
            "GetEnergy" => {
                ab.feat("flt", number(a));
                ab.eff(cx, "pcounters", you(), None, Some(amt(a)));
            }
            "CreateTokens" | "EachPlayerCreatesTokens" => {
                let mut c = cx.clone();
                let l = if n == "CreateTokens" {
                    arg(j, 0)
                } else {
                    let w = self.subject(arg(j, 0), cx, ab);
                    set_who(&mut c, w);
                    arg(j, 1)
                };
                for t in list(l) {
                    self.token(t, Amt::N(1), &c, ab);
                }
            }
            "CreatePermanentLayerEffectUntil"
            | "CreateEachPermanentLayerEffectUntil"
            | "CreatePermanentLayerEffect"
            | "CreateEachPermanentLayerEffect" => {
                let (o, f) = objs(arg(j, 0));
                ab.feat("flt", f);
                for l in list(arg(j, 1)) {
                    self.layer(l, &o, cx, ab);
                }
                expiration(arg(j, 2), ab);
            }
            "CreatePermanentRuleEffectUntil" | "CreateEachPermanentRuleEffectUntil" => {
                let (o, f) = objs(arg(j, 0));
                ab.feat("flt", f);
                for l in list(arg(j, 1)) {
                    self.perm_rule(l, &o, cx, ab);
                }
                expiration(arg(j, 2), ab);
            }
            "CreatePlayerEffectUntil" | "CreateEachPlayerEffectUntil" => {
                let w = self.subject(arg(j, 0), cx, ab);
                for l in list(arg(j, 1)) {
                    player_effect(l, w.clone(), cx, ab);
                }
                expiration(arg(j, 2), ab);
            }
            "CreateFutureTrigger" => {
                let mut c = cx.clone();
                c.later = true;
                let t = v(arg(j, 0));
                let step = if t.contains("EndStep") {
                    "step:end"
                } else if t.contains("Upkeep") {
                    "step:upkeep"
                } else if t.contains("EndOfCombat") || t.contains("EndOfThisCombat") {
                    "step:endcombat"
                } else {
                    ""
                };
                if step.is_empty() {
                    ab.doubt("d-ev");
                    ab.doubt("d-tw");
                    ab.doubt("d-ts");
                    ab.doubt("flt");
                } else {
                    ab.add("d-ev", step);
                }
                self.actions(arg(j, 1), &c, ab);
            }
            "CreateTriggerUntil" => {
                let mut c = cx.clone();
                c.later = true;
                trigger(arg(j, 0), ab, "d-");
                ab.doubt("flt");
                expiration(arg(j, 2), ab);
                self.actions(arg(j, 1), &c, ab);
            }
            _ if n.starts_with("Reflexive_") => {
                let mut c = cx.clone();
                c.may = true;
                ab.doubt("eff");
                open_all(ab);
                self.actions(of(j, "_Actions"), &c, ab);
            }
            "GainControlOfPermanent"
            | "GainControlOfPermanentUntil"
            | "GainControlOfEachPermanent"
            | "GainControlOfEachPermanentUntil" => {
                let x = if n.ends_with("Until") { arg(j, 0) } else { a };
                let (o, f) = objs(x);
                ab.feat("flt", f);
                ab.eff(cx, "gaincontrol", you(), Some(o), None);
                if n.ends_with("Until") {
                    expiration(arg(j, 1), ab);
                }
            }
            "Fight" => ab.eff(cx, "fight", None, None, None),
            "AttachPermanentToPermanent" | "AttachPermanentToAPermanent" => {
                ab.eff(cx, "attach", None, None, None)
            }
            "ExchangeControl" => ab.eff(cx, "exchangecontrol", None, None, None),
            "AddMana"
            | "AddManaRepeated"
            | "AddManaWithModifiers"
            | "AddCombinationMana"
            | "AddManaRepeatedWithModifiers"
            | "AddCombinationManaWithModifers" => {
                ab.feat("flt", number(of(j, "_GameNumber")));
                ab.eff(cx, "mana", you(), None, None);
            }
            "SearchLibrary" | "SearchPlayersLibrary" | "SearchLibraryAndOrGraveyard" => {
                let (w, l) = if n == "SearchPlayersLibrary" {
                    (who(arg(j, 0)), arg(j, 1))
                } else {
                    (Feat::one("you"), a)
                };
                let mut f = Feat::none();
                walk(l, &mut |x| {
                    if is_filter(node(x).0) {
                        f.join(filt(x));
                        return false;
                    }
                    true
                });
                ab.feat("flt", f);
                ab.eff(cx, "search", Some(w), None, None);
                for k in ["tohand", "tobf", "togy", "exile", "tolib", "reveal"] {
                    ab.doubt(&format!("eff:{k}"));
                }
            }
            _ if n.starts_with("LookAt") || n.starts_with("Reveal") => {
                if n == "LookAtPlayersHand" {
                    ab.eff(cx, "revealhand", None, None, None);
                    return;
                }
                let mut f = Feat::none();
                walk(a, &mut |x| {
                    if is_filter(node(x).0) {
                        f.join(filt(x));
                        return false;
                    }
                    true
                });
                f.open = true;
                ab.feat("flt", f);
                ab.add("eff", "look");
                for k in [
                    "tohand", "tobf", "togy", "exile", "tolib", "reveal", "look", "play",
                ] {
                    ab.doubt(&format!("eff:{k}"));
                }
                if n.contains("Discard") {
                    ab.eff(cx, "revealhand", None, None, None);
                    ab.doubt("eff");
                }
            }
            "CreatePreventDamageUntil" | "CreateFuturePreventDamage" => {
                ab.eff(cx, "prevent", None, None, None);
                ab.doubt("flt");
                ab.doubt("dur");
                // Further actions inside.
                if list(arg(j, 1)).len() > 1 {
                    ab.doubt("eff");
                }
            }
            "GetAnEmblem" => {
                ab.eff(cx, "emblem", you(), None, None);
                self.inner.extend(list(a).iter().cloned());
            }
            "ThereIsAnAdditionalCombatPhase" => ab.eff(cx, "extracombat", None, None, None),
            "CreateValueX" => ab.feat("flt", number(a)),
            "ChooseAColor"
            | "ChooseACreatureType"
            | "ChooseACardName"
            | "ChooseAPlayer"
            | "Shuffle"
            | "DoNothing"
            | "RepeatThisProcess"
            | "ChooseADamageSource" => {}
            "ChooseAPermanent" => ab.feat("flt", filt(a)),
            "ChooseAnAction" => {
                for o in list(a) {
                    self.run(list(o), cx, ab);
                }
            }
            "RepeatableActions" => self.run(list(a), cx, ab),
            _ => {
                ab.eff_unknown(&format!("A:{n}"));
                ab.doubt("flt");
                open_all(ab);
            }
        }
    }

    /// The player(s) who act, filed under the ability's filters.
    fn subject(&mut self, j: &J, cx: &Cx, ab: &mut Ab) -> Feat {
        let w = if node(j).0 == "_Players" {
            let (w, f) = players(j);
            ab.feat("flt", f);
            if v(j).starts_with("Ref_Target") {
                Feat::one("target")
            } else {
                all(w)
            }
        } else {
            who(j)
        };
        by(cx, w)
    }

    fn pay(&mut self, c: &J, cx: &Cx, ab: &mut Ab) {
        // Costs that are instructions of their own ("you may draw a card. If you do").
        let mut c2 = cx.clone();
        c2.may = true;
        match v(c) {
            "DrawACard" => ab.eff(&c2, "draw", Some(Feat::one("you")), None, Some(Amt::N(1))),
            _ => {
                let before = ab.open.contains("pay");
                cost(c, ab, "pay");
                let _ = before;
                // Whether a payment is a cost ("pay") or an instruction ("sacrifice it. If
                // you do") differs between sources.
                ab.doubt("pay");
                ab.doubt("payer");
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
                    "tobf",
                    "draw",
                    "reveal",
                    "untap",
                    "togy",
                ] {
                    ab.doubt(&format!("eff:{k}"));
                }
            }
        }
    }

    fn token(&mut self, t: &J, am: Amt, cx: &Cx, ab: &mut Ab) {
        let n = v(t);
        match n {
            "NumberTokens" | "NumberTokensForEach" => {
                let k = of(t, "_GameNumber");
                ab.feat("flt", number(t));
                let am = if n == "NumberTokens" {
                    amt(k)
                } else {
                    Amt::Dyn
                };
                let it = list(args(t))
                    .iter()
                    .find(|x| node(x).0 == "_CreatableToken")
                    .unwrap_or(NULL);
                self.token(it, am, cx, ab);
            }
            _ if n.starts_with("TokenCopyOf") => {
                let (_, f) = objs(args(t));
                ab.feat("flt", f);
                let o = match node(args(t)).0 {
                    "_Permanent" | "_CardInGraveyards" | "_CardInExile" => obj(args(t)),
                    _ => Feat::unknown(),
                };
                ab.eff(cx, "copytoken", Some(Feat::one("you")), Some(o), None);
            }
            "ThoseTokens" => {}
            _ => {
                ab.eff(cx, "token", Some(Feat::one("you")), None, Some(am));
                walk(args(t), &mut |x| {
                    let (u, n) = node(x);
                    if u == "_PT" && n == "PT" {
                        let l = list(args(x));
                        if let (Some(p), Some(q)) = (l[0].as_i64(), l[1].as_i64()) {
                            ab.add("tpt", format!("{p}/{q}"));
                        }
                    }
                    if u == "_Rule" {
                        if is_keyword(x) {
                            ab.add("tkw", facet::kw(n));
                        } else {
                            self.inner.push(x.clone());
                        }
                        return false;
                    }
                    true
                });
            }
        }
    }

    fn layer(&mut self, l: &J, o: &Feat, cx: &Cx, ab: &mut Ab) {
        let n = v(l);
        let a = args(l);
        let o = Some(o.clone());
        match n {
            "AdjustPT" => {
                let i = |k: usize| a.get(k).and_then(J::as_i64);
                ab.add("pt", pt_text(i(0), i(1)));
                ab.eff(cx, "pump", None, o, None);
            }
            "AdjustPTX" | "AdjustPTForEach" | "AdjustPTXY" => {
                ab.feat("flt", number(a));
                let side = |k: usize| match a.get(k) {
                    Some(J::Number(x)) if x.as_i64() == Some(0) => Some(0),
                    Some(x) if v(x) == "Integer" && args(x).as_i64() == Some(0) => Some(0),
                    _ => None,
                };
                ab.add("pt", pt_text(side(0), side(1)));
                ab.eff(cx, "pump", None, o, None);
            }
            "SetPT"
            | "SetPower"
            | "SetToughness"
            | "SetPowerAndToughnessBoth"
            | "SetCopiablePT" => {
                ab.feat("flt", number(a));
                ab.eff(cx, "setpt", None, o, None);
            }
            "SwitchPT" => ab.eff(cx, "switchpt", None, o, None),
            "AddAbility" => {
                for r in list(a) {
                    if is_keyword(r) {
                        ab.add("kw", facet::kw(v(r)));
                        ab.eff(cx, "grant", None, o.clone(), None);
                    } else {
                        self.inner.push(r.clone());
                        ab.eff(cx, "grantability", None, o.clone(), None);
                    }
                }
            }
            "LosesAbility" => {
                ab.add("lose", facet::kw(v(a).trim_start_matches("Any")));
                ab.eff(cx, "losekw", None, o, None);
            }
            "LosesAllAbilities" => ab.eff(cx, "loseall", None, o, None),
            "SetController" => ab.eff(cx, "gaincontrol", Some(who(a)), o, None),
            _ if n.contains("Type") || n.contains("Cardtype") || n.contains("Supertype") => {
                ab.eff(cx, "types", None, o, None)
            }
            _ if n.contains("Color") => ab.eff(cx, "color", None, o, None),
            _ if n.starts_with("IsACopy") => ab.eff(cx, "becomecopy", None, o, None),
            _ => {
                ab.eff_unknown(&format!("L:{n}"));
                ab.doubt("flt");
            }
        }
    }

    fn perm_rule(&mut self, l: &J, o: &Feat, cx: &Cx, ab: &mut Ab) {
        const T: &[(&str, &str)] = &[
            ("CantBlock", "cantblock"),
            ("CanBlockOnly", "cantblock"),
            ("CantBeBlocked", "unblockable"),
            ("CantBeBlockedByDefenders", "unblockable"),
            ("CantBeBlockedExceptByDefenders", "unblockable"),
            ("CantBeBlockedByMoreThanOne", "unblockable"),
            ("DoesntUntapDuringControllersUntap", "cantuntap"),
            ("CantAttack", "cantattack"),
            ("MustAttack", "mustattack"),
            ("MustAttackPlayer", "mustattack"),
            ("MustBlockAttacker", "mustblock"),
            ("MustBlock", "mustblock"),
            ("MustBeBlocked", "mustbeblocked"),
            ("CanAttackAsThoughItDidntHaveDefender", "attackdefender"),
            ("AssignsNoCombatDamage", "nocombatdamage"),
            ("CanBlockAnAdditionalCreature", "extrablocks"),
            ("IsGoadedByPlayer", "goad"),
            ("CantBeSacrificed", "cantsacrifice"),
        ];
        let n = v(l);
        match T.iter().find(|t| t.0 == n) {
            Some((_, k)) => {
                let f = of_any(l);
                if !f.is_null() {
                    let f = filt(f);
                    ab.feat(
                        "flt",
                        if n.contains("Except") || n == "CanBlockOnly" {
                            f.negated()
                        } else {
                            f
                        },
                    );
                }
                ab.eff(cx, k, None, Some(o.clone()), None);
            }
            None => {
                ab.eff_unknown(&format!("PR:{n}"));
                ab.doubt("flt");
            }
        }
    }

    fn enter(&mut self, j: &J, cx: &Cx, ab: &mut Ab) {
        let a = args(j);
        match v(j) {
            "EntersTapped" => ab.eff(cx, "etapped", None, None, None),
            "EntersWithNumberCounters" => {
                ab.feat("flt", number(arg(j, 0)));
                ab.eff(cx, "ecounters", None, None, Some(amt(arg(j, 0))));
            }
            "EntersWithACounter" => ab.eff(cx, "ecounters", None, None, Some(Amt::N(1))),
            "If" | "Unless" | "IfElse" => {
                let mut c = cx.clone();
                c.cond = true;
                ab.feat("flt", cond(arg(j, 0)));
                // A condition of the whole ability or of this part of it.
                ab.doubt("sif");
                for k in ["etapped", "ecounters"] {
                    ab.doubt(&format!("if:{k}"));
                }
                for x in list(arg(j, 1)).iter().chain(list(arg(j, 2))) {
                    self.enter(x, &c, ab);
                }
            }
            "IfPassesFilter" => {
                let mut c = cx.clone();
                c.cond = true;
                ab.doubt("sif");
                ab.feat("flt", filt(arg(j, 0)));
                for x in list(arg(j, 1)) {
                    self.enter(x, &c, ab);
                }
            }
            "MayActions" => {
                let mut c = cx.clone();
                c.may = true;
                for x in list(a) {
                    self.enter(x, &c, ab);
                }
            }
            "EnterAsACopyOfAPermanent" => {
                ab.feat("flt", filt(arg(j, 0)));
                ab.eff(cx, "ecopy", None, None, None);
            }
            "EntersNormally" => {}
            n if n.starts_with("Choose") => {}
            n => {
                ab.eff_unknown(&format!("En:{n}"));
                ab.doubt("flt");
                open_all(ab);
            }
        }
    }
}

/// Everything about how the instructions are done is open (an unknown construct may hold
/// or wrap them).
fn open_all(ab: &mut Ab) {
    ab.doubt("*");
}

fn all(mut w: Feat) -> Feat {
    if w.set.remove("any") || w.set.is_empty() {
        w.add("each");
    }
    w
}

/// The player, seen from inside "each player ..."/"target player ...".
fn by(cx: &Cx, mut w: Feat) -> Feat {
    if let Some(b) = &cx.who {
        if w.set.remove("iter") || w.set.remove("you") {
            w.add(b.clone());
        }
    }
    w
}
fn set_who(c: &mut Cx, w: Feat) {
    c.who = if w.open || w.set.len() != 1 {
        Some("?".into())
    } else {
        w.set.into_iter().next()
    };
}

fn is_keyword(r: &J) -> bool {
    let n = v(r);
    !(n.contains("Trigger")
        || n.starts_with("Activated")
        || n.contains("Effect")
        || n.contains("Replace")
        || n == "If"
        || n == "AsPermanentEnters"
        || n.starts_with("From")
        || n.starts_with("SpellActions")
        || n == "PreventDamage"
        || n.starts_with("CDA"))
}

fn recipient(to: &J, cx: &Cx, ab: &mut Ab) -> Feat {
    let a = args(to);
    match v(to) {
        "Permanent" => obj(a),
        "Player" => prefixed_all("p:", by(cx, who(a))),
        "EachPermanent" => {
            let (o, f) = objs(a);
            ab.feat("flt", f);
            o
        }
        "EachPlayer" => {
            let (w, f) = players(a);
            ab.feat("flt", f);
            let mut w = all(w);
            if w.set.remove("each") {
                w.add("all");
            }
            prefixed_all("p:", w)
        }
        "MultipleRecipients" => {
            let mut o = Feat::none();
            for x in list(a) {
                o.join(recipient(x, cx, ab));
            }
            o
        }
        x if x.starts_with("Ref_") => Feat::one("target"),
        _ => Feat::unknown(),
    }
}

fn prefixed_all(p: &str, f: Feat) -> Feat {
    Feat {
        set: f.set.into_iter().map(|s| format!("{p}{s}")).collect(),
        open: f.open,
    }
}

fn player_effect(l: &J, w: Feat, cx: &Cx, ab: &mut Ab) {
    let n = v(l);
    let k = match n {
        "DecreaseSpellCost" | "IncreaseSpellCost" | "DecreaseSpellCostForEach" => {
            ab.feat("flt", filt(of_any(l)));
            ab.feat("flt", number(of(l, "_GameNumber")));
            ab.feat("flt", prefixed("ctrl:", w));
            ab.eff(cx, "costmod", None, None, None);
            return;
        }
        "HasNoMaximumHandSize" | "SetMaximumHandSize" | "ReduceMaximumHandSize" => "handsize",
        "MayPlayAnAdditionalLand" => "landplays",
        "CantGainLife" => "cantgainlife",
        "CantCastSpells" => {
            ab.feat("flt", filt(of_any(l)));
            "cantcast"
        }
        "Hexproof" | "Shroud" | "Protection" => "playerkw",
        _ => {
            ab.eff_unknown(&format!("PE:{n}"));
            ab.doubt("flt");
            return;
        }
    };
    ab.eff(cx, k, Some(w), None, None);
}

fn target(t: &J, ab: &mut Ab) {
    let n = v(t);
    let mut f = Feat::none();
    if n.contains("Group") || n.contains("Choice") || n.contains("Random") || n.contains("Each") {
        f.open = true;
    }
    if n.contains("AnyTarget") || n == "AnyOtherTarget" {
        f.add("any");
        if n != "AnyTarget" {
            f.open = true;
        }
    } else {
        let p = of(t, "_Players");
        if !p.is_null() && !n.contains("EachPlayer") {
            let (a, b) = players(p);
            f.add(if a.set.contains("opp") {
                "p:opp"
            } else {
                "player"
            });
            f.join(b);
        }
        let o = of_any(t);
        if !o.is_null() {
            f.join(filt(o));
        } else if p.is_null() {
            f.open = true;
        }
    }
    let num = || match int(of(t, "_GameNumber")) {
        Some(n) => n.to_string(),
        None => "dyn".into(),
    };
    let c = if n.contains("Each") {
        "each".to_string()
    } else if n.starts_with("UptoOne") {
        "0..1".into()
    } else if n.starts_with("UptoNumber") {
        format!("0..{}", num())
    } else if n.starts_with("AnyNumber") {
        "0..n".into()
    } else if n.starts_with("OneOrTwo") {
        "1..2".into()
    } else if n.starts_with("OneOrMore") {
        "1..n".into()
    } else if n.starts_with("Number") {
        format!("{0}..{0}", num())
    } else {
        "1..1".into()
    };
    ab.add("tnum", c);
    ab.feat("flt", f.clone());
    ab.feat("tgt", f);
}

fn zone(rc: &RuleCx, ab: &mut Ab) {
    match rc.zone {
        None => ab.add("zone", "battlefield"),
        Some("?") => ab.doubt("zone"),
        Some(z) => ab.add("zone", z),
    }
}

fn mana(l: &J, ab: &mut Ab, key: &str) {
    let mut g = 0;
    let mut syms = Vec::new();
    for s in list(l) {
        let n = v(s);
        match n {
            "ManaCostGeneric" => g += args(s).as_i64().unwrap_or(0),
            _ => match n.strip_prefix("ManaCost") {
                Some(x) if x.len() <= 3 => syms.push(x.to_string()),
                _ => {
                    ab.doubt(key);
                    return;
                }
            },
        }
    }
    ab.add(key, format!("mana:{}", facet::mana_text(g, syms)));
}

fn cost(j: &J, ab: &mut Ab, key: &str) {
    let n = v(j);
    let a = args(j);
    let num = |j: &J| match int(of(j, "_GameNumber")) {
        Some(n) => n.to_string(),
        None => "dyn".into(),
    };
    let is_self = |x: &J| {
        matches!(
            v(x),
            "ThisPermanent" | "ThisGraveyardCard" | "ThisCardInHand"
        )
    };
    let t = match n {
        "" => return,
        "And" => {
            for x in list(a) {
                cost(x, ab, key);
            }
            return;
        }
        "PayMana" => {
            mana(a, ab, key);
            return;
        }
        "PayManaX" => {
            ab.doubt(key);
            return;
        }
        "TapPermanent" if is_self(a) => "tap".to_string(),
        "UntapPermanent" if is_self(a) => "untap".into(),
        "SacrificePermanent" if is_self(a) => "sac-self".into(),
        "SacrificeAPermanent" => {
            ab.feat("cflt", filt(a));
            "sac1".into()
        }
        "SacrificeNumberPermanents" => {
            ab.feat("cflt", filt(of_any(j)));
            format!("sac{}", num(j))
        }
        "Loyalty" => format!("loyalty{}", a.as_i64().unwrap_or(0)),
        "DiscardACard" | "DiscardACardAtRandom" => "discard1".into(),
        "DiscardACardOfType" => {
            ab.feat("cflt", filt(a));
            "discard1".into()
        }
        "DiscardNumberCards" => format!("discard{}", num(j)),
        "DiscardHand" => "discardhand".into(),
        "DiscardCard" if is_self(a) => "discard-self".into(),
        "PayLife" => format!("life{}", num(j)),
        "PayEnergy" => format!("energy{}", num(j)),
        "TapAPermanent" => {
            ab.feat("cflt", filt(a));
            "tapother1".into()
        }
        "TapNumberPermanents" => {
            ab.feat("cflt", filt(of_any(j)));
            format!("tapother{}", num(j))
        }
        "PutAPermanentIntoItsOwnersHand" => {
            ab.feat("cflt", filt(a));
            "return1".into()
        }
        "PutPermanentIntoItsOwnersHand" if is_self(a) => "return-self".into(),
        "RemoveCounters" => {
            for c in list(a) {
                let k = v(c);
                let n = if k.starts_with("A") && !k.starts_with("Any") && !k.starts_with("All") {
                    "1".to_string()
                } else if k.starts_with("Number") {
                    num(c)
                } else {
                    "dyn".into()
                };
                ab.add(key, format!("counters-{n}"));
            }
            return;
        }
        "PutCounters" => {
            for c in list(a) {
                let n = if v(c).starts_with("Number") {
                    num(c)
                } else {
                    "1".into()
                };
                ab.add(key, format!("counters+{n}"));
            }
            return;
        }
        "Exile" => {
            for e in list(arg(j, 0)) {
                let x = args(e);
                if is_self(x) {
                    ab.add(key, "exile-self");
                } else if v(e).starts_with("A") {
                    if is_filter(node(x).0) {
                        ab.feat("cflt", filt(x));
                    }
                    ab.add(key, "exile1");
                } else if v(e).starts_with("Number") {
                    ab.feat("cflt", filt(of_any(e)));
                    ab.add(key, format!("exile{}", num(e)));
                } else {
                    ab.doubt(key);
                }
            }
            return;
        }
        _ => {
            ab.doubt(key);
            return;
        }
    };
    ab.add(key, t);
}

fn trigger(t: &J, ab: &mut Ab, pre: &str) {
    let k = |s: &str| format!("{pre}{s}");
    let n = v(t);
    if n == "Or" {
        for x in list(args(t)) {
            trigger(x, ab, pre);
        }
        return;
    }
    if n == "If" {
        ab.doubt("iif");
        ab.feat("flt", cond(arg(t, 0)));
        trigger(arg(t, 1), ab, pre);
        return;
    }
    // (variant, event, the trigger names the player, the number of its filter arguments
    // that say what the subject is: 1 the first, 0 none)
    const T: &[(&str, &str, bool, u8)] = &[
        ("WhenAPermanentEntersTheBattlefield", "etb", false, 1),
        (
            "WhenAnyNumberOfPermanentsEnterTheBattlefield",
            "etb",
            false,
            1,
        ),
        (
            "WhenAPermanentEntersTheBattlefieldUnderAPlayersControl",
            "etb",
            false,
            1,
        ),
        ("WhenACreatureAttacks", "attacks", false, 1),
        ("WhenACreatureAttacksAlone", "attacks", false, 1),
        ("WhenAnyNumberOfCreaturesAttack", "attacks", false, 1),
        ("WhenACreatureAttacksAndIsntBlocked", "attacks", false, 1),
        ("WhenACreatureAttacksAPlayer", "attacks", false, 1),
        (
            "WhenACreatureAttacksAPlayerOrPlaneswalkerTheyControl",
            "attacks",
            false,
            1,
        ),
        ("WhenAPlayerAttacks", "attacks", true, 0),
        (
            "WhenAPlayerAttacksWithAnyNumberOfCreatures",
            "attacks",
            true,
            1,
        ),
        (
            "WhenAPlayerAttacksWithANumberOfCreatures",
            "attacks",
            true,
            1,
        ),
        ("WhenAPlayerCastsASpell", "cast", true, 1),
        ("WhenAPlayerCastsTheirNthSpellInATurn", "cast", true, 0),
        ("WhenAPermanentDies", "dies", false, 1),
        (
            "WhenAnyNumberOfCreaturesOrPlaneswalkersDie",
            "dies",
            false,
            1,
        ),
        ("WhenAPermanentIsPutIntoAPlayersGraveyard", "dies", false, 1),
        ("WhenAPermanentLeavesTheBattlefield", "ltb", false, 1),
        ("AtTheBeginningOfAPlayersUpkeep", "step:upkeep", true, 0),
        ("AtTheBeginningOfAPlayersEndStep", "step:end", true, 0),
        ("AtTheBeginningOfAPlayersDrawStep", "step:draw", true, 0),
        (
            "AtTheBeginningOfCombatDuringAPlayersTurn",
            "step:combat",
            true,
            0,
        ),
        (
            "AtTheBeginningOfAPlayersFirstMainPhase",
            "step:main1",
            true,
            0,
        ),
        (
            "AtTheBeginningOfAPlayersSecondMainPhase",
            "step:main2",
            true,
            0,
        ),
        (
            "AtTheBeginningOfAPlayersPostcombatMainPhase",
            "step:main2",
            true,
            0,
        ),
        (
            "WhenACreatureDealsCombatDamageToAPlayer",
            "combatdamage",
            false,
            1,
        ),
        (
            "WhenAnyNumberOfCreaturesDealCombatDamageToAPlayer",
            "combatdamage",
            false,
            1,
        ),
        ("WhenACreatureDealsCombatDamage", "combatdamage", false, 1),
        ("WhenAPermanentDealsDamageToAPlayer", "damage", false, 1),
        ("WhenAPermanentDealsDamage", "damage", false, 1),
        ("WhenASourceDealsDamageToAPlayer", "damage", false, 1),
        (
            "WhenACreatureDealsCombatDamageToAPermanent",
            "combatdamage",
            false,
            1,
        ),
        ("WhenAPermanentDealsDamageToAPermanent", "damage", false, 1),
        ("WhenAPermanentIsTurnedFaceUp", "faceup", false, 1),
        ("WhenAPermanentTransforms", "transforms", false, 1),
        ("WhenACreatureBlocks", "blocks", false, 1),
        ("WhenACreatureBlocksACreature", "blocks", false, 2),
        ("WhenACreatureBecomesBlocked", "blocked", false, 1),
        (
            "WhenACreatureBecomesBlockedByACreature",
            "blocked",
            false,
            2,
        ),
        ("WhenAPlayerSacrificesAPermanent", "sacrificed", true, 1),
        ("WhenAPermanentBecomesTapped", "tapped", false, 1),
        ("WhenAPermanentBecomesUntapped", "untapped", false, 1),
        ("WhenAPermanentIsDealtDamage", "dealtdamage", false, 1),
        ("WhenAPlayerIsDealtDamage", "dealtdamage", true, 0),
        ("WhenAPlayerGainsLife", "gainlife", true, 0),
        ("WhenAPlayerLosesLife", "loselife", true, 0),
        ("WhenAPlayerCyclesACard", "cycled", true, 1),
        ("WhenAPlayerDrawsACard", "draw", true, 0),
        ("WhenAPlayerDrawsTheirNthCardEachTurn", "draw", true, 0),
        ("WhenAPlayerDiscardsACard", "discard", true, 1),
        ("WhenAPlayerDiscardsAnyNumberOfCards", "discard", true, 1),
        (
            "WhenAPermanentBecomesTheTargetOfASpellOrAbility",
            "target",
            false,
            1,
        ),
        ("WhenAPermanentBecomesTheTargetOfASpell", "target", false, 1),
        ("WhenAPlayerTapsAPermanentForMana", "tapmana", true, 1),
        ("WhenAPermanentIsTappedForMana", "tapmana", false, 1),
        ("WhenAPlayerPlaysALand", "playland", true, 1),
        (
            "WhenAnyNumberOfCountersOfTypeArePutOnAPermanent",
            "counters+",
            false,
            1,
        ),
        (
            "WhenAPlayerPutsAnyNumberOfCountersOfTypeOnAPermanent",
            "counters+",
            true,
            1,
        ),
        ("WhenAPlayerActivatesAnAbility", "activated", true, 0),
        ("WhenAPlayerControlsNoPermanents", "state", false, 0),
    ];
    if let Some((_, ev, has_who, subj)) = T.iter().find(|x| x.0 == n) {
        ab.add(&k("ev"), *ev);
        if *has_who {
            let p = of(t, "_Players");
            let (w, f) = players(p);
            ab.feat(&k("tw"), w);
            ab.feat("flt", f);
        }
        let fs: Vec<&J> = match args(t) {
            J::Array(l) => l.iter().filter(|x| is_filter(node(x).0)).collect(),
            x if is_filter(node(x).0) => vec![x],
            _ => vec![],
        };
        if *subj > 0 {
            if let Some(f) = fs.first() {
                let mut x = filt(f);
                if n.ends_with("UnderAPlayersControl") {
                    x.join(prefixed("ctrl:", players(of(t, "_Players")).0));
                }
                if pre.is_empty() {
                    ab.feat("flt", x.clone());
                }
                ab.feat(&k("ts"), x);
            }
        } else {
            ab.doubt(&k("ts"));
            for f in &fs {
                ab.feat("flt", filt(f));
            }
        }
        if *subj == 2 {
            if let Some(f) = fs.get(1) {
                ab.feat("flt", filt(f));
            }
        }
        if matches!(*ev, "combatdamage" | "damage") {
            if n.contains("ToAPlayer") {
                let (mut w, f) = players(of(t, "_Players"));
                ab.feat("flt", f);
                if w.set.is_empty() {
                    w.add("any");
                }
                ab.feat(&k("to"), prefixed_all("p:", w));
            } else if n.contains("ToAPermanent") {
                ab.add(&k("to"), "object");
                if let Some(f) = fs.get(1) {
                    ab.feat("flt", filt(f));
                }
            } else {
                ab.add(&k("to"), "any");
            }
        }
        return;
    }
    if n == "WhenACardIsPutIntoAPlayersGraveyardFromAnywhere" {
        ab.add(&k("ev"), zone_event("any", "graveyard"));
        ab.doubt(&k("ts"));
        ab.doubt("flt");
        return;
    }
    ab.doubt(&k("ev"));
    ab.doubt(&k("tw"));
    ab.doubt(&k("ts"));
    ab.doubt("flt");
    ab.add("?", format!("T:{n}"));
}
