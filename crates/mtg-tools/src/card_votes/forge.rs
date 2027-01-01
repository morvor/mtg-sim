//! Forge's card scripts as facets, over forge-compare's parser of the script format.
//!
//! forge-compare's own summary of a script isn't used here: it has no way to say "unknown",
//! and it merges who does what. `Remembered`, `ChosenCard` and the like are the script's
//! plumbing, whose meaning we don't follow: they abstain.

use super::facet::{self, Ab, Amt, Cx, Face, Feat};
use super::ours::{pt_text, step, zone_event};
use crate::forge_compare::forge::{self, ForgeFace, P};
use std::collections::HashMap;

/// A face with its Oracle text, by lower-case front name.
pub fn load(path: &str) -> HashMap<String, Vec<(Face, String)>> {
    let cards = forge::load_all(std::path::Path::new(path))
        .unwrap_or_else(|e| panic!("reading Forge's cards at {path}: {e}"));
    forge::load_tokens(std::path::Path::new(path));
    cards
        .into_iter()
        .map(|(k, c)| {
            let faces = c
                .faces
                .iter()
                .map(|f| (read(f), f.oracle.clone()))
                .collect();
            (k, faces)
        })
        .collect()
}

fn read(f: &ForgeFace) -> Face {
    let mut r = Reader {
        sv: &f.svars,
        out: Vec::new(),
        inner: Vec::new(),
        targets: 0,
        depth: 0,
    };
    for t in &f.triggers {
        r.trig(&params_of(t), false);
    }
    for k in &f.keywords {
        r.printed_keyword(k);
    }
    for a in &f.abilities {
        r.ability(&params_of(a), false);
    }
    for a in &f.statics {
        r.stat(&params_of(a), false);
    }
    for a in &f.replacements {
        r.repl(&params_of(a));
    }
    Face::new(&f.name, r.out)
}

fn params_of(s: &str) -> P {
    P(forge::params(s))
}

struct Reader<'a> {
    sv: &'a HashMap<String, String>,
    out: Vec<Ab>,
    inner: Vec<(char, String)>,
    targets: usize,
    depth: usize,
}

fn plain(w: &str) -> String {
    w.to_lowercase()
}

/// One property of a `Type.prop+prop` selector.
fn prop(p: &str) -> Feat {
    if let Some(q) = p.strip_prefix('!') {
        return prop(q).negated();
    }
    let num = |what: &str, r: &str| {
        for (o, t) in [
            ("LE", "<="),
            ("GE", ">="),
            ("EQ", "="),
            ("LT", "<"),
            ("GT", ">"),
        ] {
            if let Some(n) = r.strip_prefix(o) {
                let mut f = Feat::one(facet::cmp(what, t, n.parse().ok()));
                f.open |= n.parse::<i64>().is_err();
                return f;
            }
        }
        Feat::unknown()
    };
    match p {
        "Self" | "StrictlySelf" => Feat::one("self"),
        "Other" | "StrictlyOther" => Feat::one("other"),
        "YouCtrl" => Feat::one("ctrl:you"),
        "OppCtrl" | "YouDontCtrl" | "OpponentCtrl" => Feat::one("ctrl:opp"),
        "YouOwn" => Feat::one("own:you"),
        "OppOwn" | "YouDontOwn" => Feat::one("own:opp"),
        "TargetedPlayerCtrl" => Feat::one("ctrl:target"),
        "DefenderCtrl" => Feat::one("ctrl:that-player"),
        "EnchantedBy" | "EquippedBy" | "AttachedBy" => Feat::one("attached"),
        "attacking" | "attackingYou" => Feat::one("attacking"),
        "blocking" | "blockingSource" => Feat::one("blocking"),
        "blocked" | "tapped" | "untapped" | "token" | "equipped" | "enchanted" | "modified"
        | "Historic" | "Colorless" => Feat::one(plain(p)),
        "unblocked" => Feat::one("unblocked"),
        "MultiColor" => Feat::one("multicolored"),
        "MonoColor" => Feat::one("monocolored"),
        "faceDown" => Feat::one("facedown"),
        "IsCommander" => Feat::one("commander"),
        "NamedCard" | "ChosenType" | "ChosenColor" | "ChosenCard" => Feat::one("chosen"),
        "ThisTurnEntered" => Feat::one("entered"),
        "HasCounters" => Feat::one("counter"),
        "TopLibrary" | "inZoneBattlefield" | "inZoneGraveyard" | "inZoneStack" => Feat::none(),
        _ => {
            if let Some(r) = p.strip_prefix("cmc") {
                return num("mv", r);
            }
            if p.starts_with("powerLTtoughness") {
                return Feat::unknown();
            }
            if let Some(r) = p.strip_prefix("power") {
                return num("power", r);
            }
            if let Some(r) = p.strip_prefix("toughness") {
                return num("toughness", r);
            }
            if p.starts_with("counters_") {
                return Feat::one("counter");
            }
            if let Some(r) = p.strip_prefix("without") {
                return Feat::one(format!("!kw:{}", facet::kw(r)));
            }
            if let Some(r) = p.strip_prefix("with") {
                return Feat::one(format!("kw:{}", facet::kw(r)));
            }
            if p.starts_with("named") {
                return Feat::one("named");
            }
            if let Some(r) = p.strip_prefix("non") {
                return word(r).negated();
            }
            if p.contains("Remembered")
                || p.contains("Imprinted")
                || p.contains(' ')
                || p.contains('_')
                || p.chars().next().is_none_or(|c| c.is_lowercase())
                || p.contains("Target")
                || p.contains("Source")
                || p.contains("Ctrl")
                || p.contains("Own")
                || p.contains("This")
                || p.contains("Cast")
            {
                return Feat::unknown();
            }
            word(p)
        }
    }
}

/// A type, colour or other plain word.
fn word(w: &str) -> Feat {
    match w {
        "" | "Card" | "Permanent" | "Any" | "Spell" | "SpellAbility" | "Activated"
        | "Triggered" => Feat::none(),
        "token" => Feat::one("token"),
        w if w.chars().next().is_some_and(char::is_uppercase)
            && w.chars()
                .all(|c| c.is_alphabetic() || c == '-' || c == '\'') =>
        {
            Feat::one(plain(w))
        }
        _ => Feat::unknown(),
    }
}

/// A selector: `Creature.YouCtrl+Other,Land`.
fn filt(v: &str) -> Feat {
    let mut f = Feat::none();
    for alt in v.split(',').map(str::trim) {
        let (head, rest) = alt.split_once('.').unwrap_or((alt, ""));
        match head {
            "Player" | "Opponent" | "You" => {
                f.add(match head {
                    "Opponent" => "p:opp",
                    _ => "player",
                });
                if !rest.is_empty() || head == "You" {
                    f.open = true;
                }
                if rest == "Opponent" {
                    f.set.remove("player");
                    f.add("p:opp");
                }
                continue;
            }
            "Any" => f.add("any"),
            h => f.join(word(h.trim_start_matches('!'))),
        }
        for p in rest.split('+').filter(|p| !p.is_empty()) {
            f.join(prop(p));
        }
    }
    f
}

/// A `ValidPlayer$`-like player of a trigger.
fn event_player(v: Option<&str>) -> Feat {
    match v {
        None | Some("Player") | Some("Player.Any") => Feat::one("any"),
        Some("You") => Feat::one("you"),
        Some("Opponent" | "Player.Opponent" | "Player.Other") => Feat::one("opp"),
        Some("Player.EnchantedController") => Feat::one("a-ctrl"),
        Some("Player.EnchantedBy") => Feat::one("attached"),
        _ => Feat::unknown(),
    }
}

impl Reader<'_> {
    fn push(&mut self, ab: Ab) {
        self.out.push(ab);
        if self.depth > 3 {
            self.inner.clear();
            return;
        }
        self.depth += 1;
        for (k, s) in std::mem::take(&mut self.inner) {
            let p = params_of(&s);
            match k {
                't' => self.trig(&p, true),
                'a' => self.ability(&p, true),
                _ => self.stat(&p, true),
            }
        }
        self.depth -= 1;
    }

    /// Lines the script writes as keywords but the card as abilities.
    fn printed_keyword(&mut self, k: &str) {
        let mut a = k.split(':');
        match a.next().unwrap_or("") {
            "Chapter" => {
                let _ = a.next();
                for s in a.next().unwrap_or("").split(',') {
                    let Some(q) = self.sub(s) else { continue };
                    let mut ab =
                        Ab::new("triggered", false, q.get("SpellDescription").unwrap_or(""));
                    ab.add("ev", "chapter");
                    self.targets = 0;
                    self.chain(&q, &Cx::default(), &mut ab, 0);
                    self.push(ab);
                }
            }
            "etbCounter" => {
                let _ = a.next();
                let mut ab = Ab::new("replacement", false, k);
                ab.add("rev", "r:enter");
                let (n, f) = self.num(a.next(), 1);
                ab.feat("flt", f);
                let cond = a.next().unwrap_or("");
                let c = !cond.is_empty() && cond != "no Condition";
                ab.add("sif", if c { "yes" } else { "no" });
                if c {
                    ab.doubt("flt");
                }
                ab.eff(&Cx::default(), "ecounters", None, None, Some(n));
                self.push(ab);
            }
            _ => {}
        }
    }

    fn sub(&self, name: &str) -> Option<P> {
        self.sv.get(name.trim()).map(|s| params_of(s))
    }

    /// What a number is, and the features of what it counts.
    fn num(&self, v: Option<&str>, default: i64) -> (Amt, Feat) {
        let Some(v) = v else {
            return (Amt::N(default), Feat::none());
        };
        let v = v.trim();
        if let Ok(n) = v.trim_start_matches('+').parse::<i64>() {
            return (Amt::N(n), Feat::none());
        }
        let Some(sv) = self.sv.get(v.trim_start_matches(['+', '-'])) else {
            return (Amt::Dyn, Feat::unknown());
        };
        (Amt::Dyn, self.count(sv))
    }

    fn count(&self, sv: &str) -> Feat {
        let mut f = Feat::none();
        let s = sv.trim();
        if let Some(r) = s.strip_prefix("Count$") {
            let r = r.split('/').next().unwrap_or(r);
            if let Some(v) = r.strip_prefix("Valid") {
                // `Valid <selector>` and `ValidGraveyard <selector>`.
                if let Some((_, v)) = v.split_once(' ') {
                    let v = v.split('$').next().unwrap_or(v);
                    f.join(filt(v));
                }
                if r.contains('$') {
                    f.open = true;
                }
                return f;
            }
            match r {
                "xPaid" => {}
                "CardPower" => f.add("q:power"),
                "CardToughness" => f.add("q:toughness"),
                "YourLifeTotal" => f.add("q:life"),
                _ if r.starts_with("InYourHand") => f.add("q:hand"),
                _ if r.starts_with("CardCounters") => f.add("q:counters"),
                _ => f.open = true,
            }
            return f;
        }
        let tail = s.split('$').nth(1).unwrap_or("");
        let tail = tail.split('/').next().unwrap_or("");
        match tail {
            "CardPower" => f.add("q:power"),
            "CardToughness" => f.add("q:toughness"),
            "CardManaCost" => f.add("q:mv"),
            _ => f.open = true,
        }
        f
    }

    /// A player a `Defined$` names.
    fn who(&mut self, d: &str) -> Feat {
        let mut f = Feat::none();
        for d in d.split('&').map(str::trim) {
            f.join(match d {
                "You"
                | "Player.You"
                | "Activator"
                | "CardController"
                | "OriginalHostController" => Feat::one("you"),
                "Player" => Feat::one("each"),
                "Opponent" | "Player.Opponent" | "Player.Other" | "Player.NotYou" => {
                    Feat::one("opp")
                }
                "Targeted" | "TargetedPlayer" | "ParentTarget" | "ThisTargetedPlayer" => {
                    Feat::one("target")
                }
                "TargetedAndYou" => {
                    let mut f = Feat::one("target");
                    f.add("you");
                    f
                }
                "TargetedController"
                | "TargetedOwner"
                | "ThisTargetedController"
                | "ParentTargetedController" => Feat::one("t-ctrl"),
                "TriggeredPlayer"
                | "TriggeredActivator"
                | "TriggeredCardController"
                | "TriggeredTarget"
                | "TriggeredDefendingPlayer"
                | "TriggeredAttackingPlayer"
                | "TriggeredCardOwner"
                | "TriggeredAttackerController"
                | "TriggeredBlockerController"
                | "TriggeredSourceController" => Feat::one("that-player"),
                "EnchantedController" | "EquippedController" => Feat::one("a-ctrl"),
                "EnchantedPlayer" => Feat::one("attached"),
                "ChosenPlayer" | "Player.Chosen" | "Player.IsChosen" => Feat::one("chosen"),
                "Player.IsRemembered" | "Remembered" => Feat::one("iter"),
                _ => Feat::unknown(),
            });
        }
        f
    }

    fn obj_ref(&mut self, d: &str) -> Feat {
        let mut f = Feat::none();
        for d in d.split('&').map(str::trim) {
            f.join(match d {
                "Self" | "CorrectedSelf" | "OriginalHost" | "EffectSource" => Feat::one("self"),
                "Targeted" | "ParentTarget" | "ThisTargetedCard" | "TargetedCard" => {
                    Feat::one("target")
                }
                "Enchanted" | "Equipped" | "AttachedTo Self" => Feat::one("attached"),
                "TopOfLibrary" => Feat::one("top"),
                _ if d.starts_with("Triggered") => {
                    if d.contains("Player") || d.ends_with("Controller") || d.ends_with("Target") {
                        Feat::unknown()
                    } else {
                        Feat::one("that")
                    }
                }
                _ if d.starts_with("Valid ") => Feat::one("each"),
                _ => Feat::one("prev"),
            });
        }
        f
    }

    /// The player an instruction is done by or to: its own target, `Defined$`, or you.
    fn patient(&mut self, p: &P, own: bool) -> Feat {
        if own {
            return Feat::one("target");
        }
        match p.get("Defined").or(p.get("DefinedPlayer")) {
            Some(d) => {
                let d = d.to_string();
                self.who(&d)
            }
            None => Feat::one("you"),
        }
    }

    fn object(&mut self, p: &P, own: bool, ab: &mut Ab) -> Feat {
        if own {
            return Feat::one("target");
        }
        match p.get("Defined") {
            Some(d) => {
                if let Some(v) = d.strip_prefix("Valid ") {
                    ab.feat("flt", filt(v));
                }
                let d = d.to_string();
                self.obj_ref(&d)
            }
            None => Feat::one("self"),
        }
    }

    fn zones(&self, p: &P, ab: &mut Ab, key: &str, default: &str) {
        match p.get(key) {
            None => ab.add("zone", default),
            Some("All") => ab.doubt("zone"),
            Some(z) => {
                for z in z.split(',') {
                    ab.add("zone", z.trim().to_lowercase());
                }
            }
        }
    }

    fn ability(&mut self, p: &P, nested: bool) {
        let kind = if p.has("AB") { "activated" } else { "spell" };
        let text = p
            .get("SpellDescription")
            .or(p.get("StackDescription"))
            .unwrap_or("");
        let mut ab = Ab::new(kind, nested, text);
        self.targets = 0;
        if kind == "activated" {
            self.cost(p.get("Cost").unwrap_or("0"), &mut ab, "cost");
            self.zones(p, &mut ab, "ActivationZone", "battlefield");
            if p.is_true("SorcerySpeed") && !p.is_true("Planeswalker") {
                ab.add("act", "sorcery");
            }
            if p.is_true("PlayerTurn") {
                match p.get("ActivationPhases") {
                    Some("Upkeep") => ab.add("act", "upkeep"),
                    None => ab.add("act", "yourturn"),
                    _ => ab.add("act", "window"),
                }
            } else if p.has("ActivationPhases") || p.has("OpponentTurn") {
                ab.add("act", "window");
            }
            if let Some(n) = p.get("ActivationLimit") {
                ab.add("act", format!("perturn{n}"));
            }
            if p.has("GameActivationLimit") {
                ab.add("act", "total");
            }
            match p.get("Activator") {
                Some("Player") => ab.add("act", "anyplayer"),
                Some("You") | None => {}
                Some(_) => ab.doubt("act"),
            }
            if p.has("IsPresent") || p.has("CheckSVar") || p.has("Activation") {
                ab.add("act", "if");
                ab.doubt("flt");
            }
        } else if p.has("IsPresent") || p.has("CheckSVar") {
            ab.doubt("flt");
        }
        self.chain(p, &Cx::default(), &mut ab, 0);
        self.push(ab);
    }

    fn chain(&mut self, p: &P, cx: &Cx, ab: &mut Ab, depth: usize) {
        if depth > 20 {
            ab.doubt("*");
            return;
        }
        let mut here = cx.clone();
        // Whatever follows is done whether or not the option was taken, unless the script
        // says otherwise with `Remembered` conditions.
        here.may = p.is_true("Optional") || cx.may;
        if let Some(d) = p.get("OptionalDecider") {
            here.may = true;
            let d = d.to_string();
            let w = self.who(&d);
            ab.feat("mayby", w);
        } else if p.is_true("Optional") {
            ab.doubt("mayby");
        }
        if [
            "ConditionPresent",
            "ConditionCheckSVar",
            "Condition",
            "ConditionDefined",
            "ConditionPlayerTurn",
            "ConditionZone",
        ]
        .iter()
        .any(|k| p.has(k))
        {
            here.cond = true;
            let plumbing = p
                .get("ConditionDefined")
                .is_some_and(|d| d.contains("Remembered") || d.contains("Imprinted"));
            if plumbing {
                ab.doubt("may");
            }
            match p.get("ConditionPresent") {
                Some(v) => ab.feat("flt", filt(v)),
                None => ab.doubt("flt"),
            }
            if let Some(c) = p.get("ConditionCheckSVar").and_then(|v| self.sv.get(v)) {
                let f = self.count(c);
                ab.feat("flt", f);
            }
        }
        // Its own targets.
        let mut own = false;
        if let Some(v) = p.get("ValidTgts") {
            own = true;
            self.targets += 1;
            let f = filt(v);
            ab.feat("flt", f.clone());
            ab.feat("tgt", f);
            if p.has("TargetsWithDefinedController") || p.has("TargetsForEachPlayer") {
                ab.doubt("tgt");
                ab.doubt("flt");
            }
            let n = |k: &str| match p.get(k) {
                None => Some(1),
                Some(x) => x.parse::<i64>().ok(),
            };
            match (n("TargetMin"), n("TargetMax")) {
                (Some(a), Some(b)) if b >= 99 => ab.add("tnum", format!("{a}..n")),
                (Some(a), Some(b)) => ab.add("tnum", format!("{a}..{b}")),
                _ => ab.doubt("tnum"),
            }
        }
        if let Some(c) = p.get("UnlessCost") {
            self.cost(c, ab, "pay");
            let d = p.get("UnlessPayer").unwrap_or("You").to_string();
            let w = self.who(&d);
            ab.feat("payer", w);
            if p.is_true("UnlessSwitched") {
                // "You may pay ...: if you do": the instruction is what the payment buys.
                here.may = true;
                ab.doubt("may");
            }
            if c.contains('<') {
                pay_open(ab);
            }
        }
        if p.has("Cost") && p.has("DB") {
            ab.doubt("pay");
        }
        self.effect(p, own, &here, ab, depth);
        if let Some(d) = p.get("AtEOT") {
            let mut c = here.clone();
            c.later = true;
            ab.doubt("d-ev");
            let _ = d;
            ab.doubt("eff");
        }
        if let Some(s) = p.get("SubAbility") {
            match self.sub(s) {
                Some(q) => {
                    let mut c = cx.clone();
                    // "You may X. If you do, Y" in a trigger is one optional chain.
                    c.may = here.may && p.has("OptionalDecider") || cx.may;
                    self.chain(&q, &c, ab, depth + 1);
                }
                None => ab.doubt("*"),
            }
        }
    }

    fn effect(&mut self, p: &P, own: bool, cx: &Cx, ab: &mut Ab, depth: usize) {
        let api = p.api().unwrap_or("");
        // What the script leaves to the engine about lasting changes.
        let dur = |ab: &mut Ab| match p.get("Duration") {
            None | Some("EOT" | "UntilEndOfTurn" | "EndOfTurn") => ab.add("dur", "eot"),
            Some("Permanent") => {}
            Some("UntilYourNextTurn") => ab.add("dur", "yournextturn"),
            Some("UntilTheEndOfYourNextTurn") => ab.add("dur", "endofyournext"),
            Some("UntilEndOfCombat") => ab.add("dur", "combat"),
            Some("UntilHostLeavesPlay") => ab.add("dur", "whilesource"),
            _ => ab.doubt("dur"),
        };
        const PLAYER: &[(&str, &str, &str)] = &[
            ("Draw", "draw", "NumCards"),
            ("Mill", "mill", "NumCards"),
            ("Scry", "scry", "ScryNum"),
            ("Surveil", "surveil", "Amount"),
            ("LoseLife", "loselife", "LifeAmount"),
            ("GainLife", "gainlife", "LifeAmount"),
            ("Discard", "discard", "NumCards"),
            ("SetLife", "setlife", "LifeAmount"),
        ];
        if let Some((_, k, n)) = PLAYER.iter().find(|x| x.0 == api) {
            let w = self.patient(p, own);
            let (mut a, f) = self.num(p.get(n), 1);
            ab.feat("flt", f);
            if let Some(v) = p.get("DiscardValid") {
                ab.feat("flt", filt(v));
            }
            if api == "Discard" {
                match p.get("Mode") {
                    Some("Hand") => a = Amt::Dyn,
                    Some(m) if m.starts_with("Reveal") || m.starts_with("Look") => {
                        ab.doubt("eff:revealhand");
                        ab.doubt("flt");
                    }
                    _ => {}
                }
            }
            ab.eff(cx, k, Some(w), None, Some(a));
            return;
        }
        const BARE: &[(&str, &str)] = &[
            ("WinsGame", "win"),
            ("LosesGame", "lose"),
            ("AddTurn", "extraturn"),
            ("BecomeMonarch", "monarch"),
            ("TakeInitiative", "initiative"),
        ];
        if let Some((_, k)) = BARE.iter().find(|x| x.0 == api) {
            let w = self.patient(p, own);
            ab.eff(cx, k, Some(w), None, None);
            return;
        }
        const OBJ: &[(&str, &str)] = &[
            ("Destroy", "destroy"),
            ("Counter", "counter"),
            ("Regenerate", "regenerate"),
            ("Tap", "tap"),
            ("Untap", "untap"),
            ("Phases", "phaseout"),
            ("Goad", "goad"),
            ("CopySpellAbility", "copyspell"),
            ("RemoveFromCombat", "removecombat"),
        ];
        if let Some((_, k)) = OBJ.iter().find(|x| x.0 == api) {
            if p.is_true("ETB") {
                ab.eff(cx, "etapped", None, None, None);
                return;
            }
            let o = self.object(p, own, ab);
            ab.eff(cx, k, None, Some(o), None);
            return;
        }
        const EACH: &[(&str, &str)] = &[
            ("DestroyAll", "destroy"),
            ("TapAll", "tap"),
            ("UntapAll", "untap"),
            ("SacrificeAll", "sacrifice"),
        ];
        if let Some((_, k)) = EACH.iter().find(|x| x.0 == api) {
            self.valid_all(p, "ValidCards", own, ab);
            ab.eff(cx, k, None, Some(Feat::one("each")), None);
            return;
        }
        const KWA: &[(&str, &str)] = &[
            ("Proliferate", "proliferate"),
            ("Investigate", "investigate"),
            ("Explore", "explore"),
            ("Amass", "amass"),
            ("Connive", "connive"),
            ("RingTemptsYou", "ringtempts"),
            ("Discover", "discover"),
            ("Learn", "learn"),
            ("Populate", "populate"),
        ];
        if let Some((_, k)) = KWA.iter().find(|x| x.0 == api) {
            ab.eff(cx, k, None, None, None);
            return;
        }
        match api {
            "Cleanup" | "TargetOnly" | "StoreSVar" | "Bookkeeping" | "Nothing" | "ChooseType"
            | "ChooseColor" | "NameCard" | "Shuffle" | "ChooseNumber" | "EndOfTurn"
            | "DamageResolve" => {}
            "ChooseCard" | "ChoosePlayer" => ab.doubt("flt"),
            "ChangeZone" => {
                let dest = p.get("Destination").unwrap_or("");
                let origin = p.get("Origin").unwrap_or("");
                let kind = match dest {
                    "Hand" => "tohand",
                    "Exile" => "exile",
                    "Battlefield" => "tobf",
                    "Library" => "tolib",
                    "Graveyard" => "togy",
                    _ => {
                        ab.eff_unknown("A:ChangeZone");
                        return;
                    }
                };
                if origin.contains("Library") && !own {
                    ab.feat("flt", filt(p.get("ChangeType").unwrap_or("Card")));
                    let w = match p.get("DefinedPlayer") {
                        Some(d) => {
                            let d = d.to_string();
                            self.who(&d)
                        }
                        None => Feat::one("you"),
                    };
                    if p.is_true("Hidden") || p.has("ChangeType") {
                        ab.eff(cx, "search", Some(w), None, None);
                    }
                    ab.doubt(&format!("eff:{kind}"));
                    ab.eff(cx, kind, None, Some(Feat::unknown()), None);
                    return;
                }
                let hidden = p.has("ChangeType") || p.is_true("Hidden");
                let o = if hidden {
                    ab.feat("flt", filt(p.get("ChangeType").unwrap_or("Card")));
                    ab.doubt("may");
                    Feat::one("some")
                } else {
                    self.object(p, own, ab)
                };
                ab.eff(cx, kind, None, Some(o), None);
                if p.has("GainControl") {
                    ab.add("under", "you");
                }
                ab.doubt("under");
                if p.get("Duration") == Some("UntilHostLeavesPlay") {
                    ab.add("dur", "whilesource");
                }
                if p.is_true("Tapped") {
                    ab.doubt("eff:tap");
                }
            }
            "ChangeZoneAll" => {
                let kind = match p.get("Destination").unwrap_or("") {
                    "Hand" => "tohand",
                    "Exile" => "exile",
                    "Battlefield" => "tobf",
                    "Library" => "tolib",
                    "Graveyard" => "togy",
                    _ => return ab.eff_unknown("A:ChangeZoneAll"),
                };
                self.valid_all(p, "ChangeType", own, ab);
                ab.eff(cx, kind, None, Some(Feat::one("each")), None);
                ab.doubt("under");
                if p.is_true("Shuffle") {
                    ab.doubt("eff");
                }
            }
            "DealDamage" => {
                let (a, f) = self.num(p.get("NumDmg"), 1);
                ab.feat("flt", f);
                let o = if own {
                    Feat::one("target")
                } else {
                    match p.get("Defined") {
                        Some(d) => {
                            let d = d.to_string();
                            let w = self.who(&d);
                            if w.open || w.set.contains("target") || w.set.contains("iter") {
                                self.obj_ref(&d)
                            } else {
                                Feat {
                                    set: w
                                        .set
                                        .into_iter()
                                        .map(|s| {
                                            if s == "each" {
                                                "p:all".into()
                                            } else {
                                                format!("p:{s}")
                                            }
                                        })
                                        .collect(),
                                    open: false,
                                }
                            }
                        }
                        None => Feat::unknown(),
                    }
                };
                ab.eff(cx, "damage", None, Some(o), Some(a));
                if p.is_true("ReplaceDying") {
                    ab.doubt("eff");
                }
            }
            "DamageAll" => {
                let (a, f) = self.num(p.get("NumDmg"), 1);
                ab.feat("flt", f);
                let mut o = Feat::none();
                if p.has("ValidCards") {
                    self.valid_all(p, "ValidCards", own, ab);
                    o.add("each");
                }
                match p.get("ValidPlayers") {
                    None => {}
                    Some("Player") => o.add("p:all"),
                    Some("Player.Opponent" | "Opponent") => o.add("p:opp"),
                    Some("You" | "Player.You") => o.add("p:you"),
                    _ => o.open = true,
                }
                ab.eff(cx, "damage", None, Some(o), Some(a));
            }
            "PutCounter" | "PutCounterAll" | "RemoveCounter" | "RemoveCounterAll" => {
                let t = p.get("CounterType").unwrap_or("");
                let (a, f) = self.num(p.get("CounterNum"), 1);
                ab.feat("flt", f);
                if matches!(t, "ENERGY" | "POISON" | "EXPERIENCE" | "RAD" | "TICKET") {
                    let w = self.patient(p, own);
                    ab.eff(cx, "pcounters", Some(w), None, Some(a));
                    return;
                }
                if p.is_true("ETB") {
                    ab.eff(cx, "ecounters", None, None, Some(a));
                    return;
                }
                let each = api.ends_with("All");
                let o = if each {
                    self.valid_all(p, "ValidCards", own, ab);
                    Feat::one("each")
                } else if p.has("Choices") {
                    ab.feat("flt", filt(p.get("Choices").unwrap()));
                    Feat::one("some")
                } else {
                    self.object(p, own, ab)
                };
                let kind = if api.starts_with("Put") {
                    "counters+"
                } else {
                    "counters-"
                };
                let a = (kind == "counters+" && !p.is_true("DividedAsYouChoose")).then_some(a);
                ab.eff(cx, kind, None, Some(o), a);
            }
            "Token" => {
                let (a, f) = self.num(p.get("TokenAmount"), 1);
                ab.feat("flt", f);
                let w = match p.get("TokenOwner") {
                    Some(d) => {
                        let d = d.to_string();
                        self.who(&d)
                    }
                    None if own => Feat::one("target"),
                    None => Feat::one("you"),
                };
                ab.eff(cx, "token", Some(w), None, Some(a));
                // What the token is stands in its own script.
                ab.doubt("tpt");
                ab.doubt("tkw");
            }
            "CopyPermanent" => {
                let o = self.object(p, own, ab);
                ab.eff(cx, "copytoken", None, Some(o), None);
                ab.doubt("flt");
            }
            "Sacrifice" => match p.get("SacValid") {
                Some("Self") | None if !own => {
                    let o = self.object(p, own, ab);
                    ab.eff(cx, "sacrifice", None, Some(o), None);
                }
                v => {
                    ab.feat("flt", filt(v.unwrap_or("Card")));
                    let w = self.patient(p, own);
                    let (a, f) = self.num(p.get("Amount"), 1);
                    ab.feat("flt", f);
                    ab.eff(cx, "sacrifice", Some(w), None, Some(a));
                }
            },
            "Pump" | "PumpAll" | "Debuff" | "Protection" => {
                let o = if api == "PumpAll" {
                    self.valid_all(p, "ValidCards", own, ab);
                    Feat::one("each")
                } else {
                    self.object(p, own, ab)
                };
                let mut any = false;
                if p.has("NumAtt") || p.has("NumDef") {
                    let side = |r: &Self, k: &str, ab: &mut Ab| match p.get(k) {
                        None => Some(0),
                        Some(v) => {
                            let (a, f) = r.num(Some(v), 0);
                            ab.feat("flt", f);
                            match a {
                                Amt::N(n) => Some(n),
                                _ => None,
                            }
                        }
                    };
                    let (a, b) = (side(self, "NumAtt", ab), side(self, "NumDef", ab));
                    ab.add("pt", pt_text(a, b));
                    ab.eff(cx, "pump", None, Some(o.clone()), None);
                    any = true;
                }
                for k in p.get("KW").unwrap_or("").split('&').map(str::trim) {
                    if k.is_empty() {
                        continue;
                    }
                    any = true;
                    if api == "Debuff" {
                        ab.eff(cx, "losekw", None, Some(o.clone()), None);
                    } else {
                        self.keyword(k, &o, cx, ab);
                    }
                }
                if api == "Protection" {
                    ab.add("kw", "protection");
                    ab.eff(cx, "grant", None, Some(o.clone()), None);
                    any = true;
                }
                if !any {
                    // Used for its targets, or to remember things.
                    return;
                }
                dur(ab);
            }
            "Animate" | "AnimateAll" => {
                let o = if api == "AnimateAll" {
                    self.valid_all(p, "ValidCards", own, ab);
                    Feat::one("each")
                } else {
                    self.object(p, own, ab)
                };
                if p.has("Power") || p.has("Toughness") {
                    ab.eff(cx, "setpt", None, Some(o.clone()), None);
                }
                if p.has("Types") || p.has("RemoveCreatureTypes") || p.has("RemoveCardTypes") {
                    ab.eff(cx, "types", None, Some(o.clone()), None);
                }
                if p.has("Colors") {
                    ab.eff(cx, "color", None, Some(o.clone()), None);
                }
                if p.has("RemoveAllAbilities") {
                    ab.eff(cx, "loseall", None, Some(o.clone()), None);
                }
                for k in p.get("Keywords").unwrap_or("").split('&').map(str::trim) {
                    if !k.is_empty() {
                        self.keyword(k, &o, cx, ab);
                    }
                }
                self.granted(p, &o, cx, ab);
                dur(ab);
            }
            "GainControl" => {
                let o = if p.has("AllValid") {
                    ab.feat("flt", filt(p.get("AllValid").unwrap()));
                    Feat::one("each")
                } else {
                    self.object(p, own, ab)
                };
                let w = match p.get("NewController") {
                    Some(d) => {
                        let d = d.to_string();
                        self.who(&d)
                    }
                    None => Feat::one("you"),
                };
                ab.eff(cx, "gaincontrol", Some(w), Some(o), None);
                match p.get("LoseControl") {
                    Some("EOT") => ab.add("dur", "eot"),
                    None => {}
                    _ => ab.doubt("dur"),
                }
                if p.is_true("Untap") {
                    ab.eff(cx, "untap", None, Some(Feat::unknown()), None);
                }
                for k in p.get("AddKWs").unwrap_or("").split('&').map(str::trim) {
                    if !k.is_empty() {
                        self.keyword(k, &Feat::unknown(), cx, ab);
                    }
                }
            }
            "Mana" | "ManaReflected" => ab.eff(cx, "mana", None, None, None),
            "Fight" => ab.eff(cx, "fight", None, None, None),
            "Attach" => ab.eff(cx, "attach", None, None, None),
            "SetState" if p.get("Mode") == Some("Transform") => {
                let o = self.object(p, own, ab);
                ab.eff(cx, "transform", None, Some(o), None);
            }
            "AddPhase" => ab.eff(cx, "extracombat", None, None, None),
            "Clone" => {
                ab.eff(cx, "becomecopy", None, None, None);
                ab.doubt("flt");
            }
            "PreventDamage" | "Fog" | "PreventDamageAll" => {
                ab.eff(cx, "prevent", None, None, None);
                ab.doubt("flt");
                ab.doubt("dur");
            }
            "RevealHand" => {
                ab.eff(cx, "revealhand", None, None, None);
            }
            "Play" => {
                ab.eff(cx, "play", None, None, None);
                for k in ["play", "exile"] {
                    ab.doubt(&format!("may:{k}"));
                }
                ab.doubt("flt");
            }
            "Dig" | "DigUntil" | "PeekAndReveal" | "RearrangeTopOfLibrary" | "DigMultiple" => {
                ab.add("eff", "look");
                for k in [
                    "tohand", "tobf", "togy", "exile", "tolib", "reveal", "look", "play", "scry",
                ] {
                    ab.doubt(&format!("eff:{k}"));
                }
                if let Some(v) = p.get("ChangeValid").or(p.get("Valid")) {
                    ab.feat("flt", filt(v));
                }
                ab.doubt("flt");
            }
            "Charm" => {
                let ms: Vec<String> = p
                    .get("Choices")
                    .unwrap_or("")
                    .split(',')
                    .map(|s| s.trim().to_string())
                    .collect();
                ab.add("modes", ms.len().to_string());
                for m in ms {
                    match self.sub(&m) {
                        Some(q) => self.chain(&q, cx, ab, depth + 1),
                        None => ab.doubt("*"),
                    }
                }
            }
            "GenericChoice" | "Branch" | "Repeat" | "FlipCoin" | "RollDice" | "TwoPiles"
            | "Vote" | "Clash" => {
                ab.eff_unknown(&format!("A:{api}"));
                unsure(ab);
            }
            "RepeatEach" => {
                let mut c = cx.clone();
                match p.get("RepeatPlayers") {
                    Some(d) => {
                        let d = d.to_string();
                        let w = self.who(&d);
                        c.who = if w.open || w.set.len() != 1 {
                            Some("?".into())
                        } else {
                            w.set.into_iter().next()
                        };
                        if c.who.as_deref() == Some("?") {
                            unsure(ab);
                        }
                    }
                    None => unsure(ab),
                }
                match p.get("RepeatSubAbility").and_then(|s| self.sub(s)) {
                    Some(q) => {
                        // In the loop, `Remembered` is the player and `You` still you.
                        let before: Vec<String> =
                            ab.f.keys()
                                .filter(|k| k.starts_with("who:"))
                                .cloned()
                                .collect();
                        let mut inner = c.clone();
                        inner.who = None;
                        self.chain(&q, &inner, ab, depth + 1);
                        if let Some(w) = &c.who {
                            for (k, s) in ab.f.iter_mut() {
                                if (k.starts_with("who:") || k == "payer" || k == "mayby")
                                    && s.remove("iter")
                                {
                                    s.insert(w.clone());
                                }
                            }
                        }
                        let _ = before;
                    }
                    None => ab.doubt("*"),
                }
            }
            "DelayedTrigger" | "ImmediateTrigger" => {
                let mut c = cx.clone();
                c.later = api == "DelayedTrigger";
                if api == "DelayedTrigger" {
                    self.event(p, ab, "d-");
                    ab.doubt("d-ts");
                    ab.doubt("d-tw");
                } else {
                    // "When you do": only if the option was taken.
                    c.may = true;
                    ab.doubt("may");
                }
                match p.get("Execute").and_then(|s| self.sub(s)) {
                    Some(q) => {
                        let t = self.targets;
                        self.chain(&q, &c, ab, depth + 1);
                        self.targets = t;
                    }
                    None => ab.doubt("*"),
                }
            }
            "Effect" => {
                let emblem = p.get("Name").is_some_and(|n| n.contains("Emblem"));
                let mut known = true;
                for (k, c) in [
                    ("StaticAbilities", 's'),
                    ("Triggers", 't'),
                    ("Abilities", 'a'),
                ] {
                    for s in p.get(k).unwrap_or("").split(',').map(str::trim) {
                        if s.is_empty() {
                            continue;
                        }
                        let Some(q) = self.sv.get(s).cloned() else {
                            known = false;
                            continue;
                        };
                        if emblem {
                            self.inner.push((c, q));
                        } else if c == 's' {
                            let q = params_of(&q);
                            self.static_body(&q, cx, ab);
                            ab.doubt("flt");
                        } else if c == 't' {
                            let q = params_of(&q);
                            self.event(&q, ab, "d-");
                            ab.doubt("d-ts");
                            ab.doubt("d-tw");
                            let mut c = cx.clone();
                            c.later = true;
                            if let Some(e) = q.get("Execute").and_then(|s| self.sub(s)) {
                                self.chain(&e, &c, ab, depth + 1);
                            }
                            ab.doubt("flt");
                        } else {
                            known = false;
                        }
                    }
                }
                if emblem {
                    ab.eff(cx, "emblem", None, None, None);
                } else {
                    dur(ab);
                }
                if p.has("ReplacementEffects") || !known {
                    ab.eff_unknown("A:Effect");
                    unsure(ab);
                }
            }
            _ => {
                ab.eff_unknown(&format!("A:{api}"));
                unsure(ab);
            }
        }
    }

    fn valid_all(&mut self, p: &P, key: &str, own: bool, ab: &mut Ab) {
        let mut f = filt(p.get(key).unwrap_or("Permanent"));
        if own {
            f.add("ctrl:target");
            f.open = true;
        } else if p.has("Defined") {
            f.open = true;
        }
        ab.feat("flt", f);
    }

    /// A keyword given by `KW$` or `AddKeyword$`: many of the script's "keywords" are
    /// sentences.
    fn keyword(&mut self, k: &str, o: &Feat, cx: &Cx, ab: &mut Ab) {
        let k = k.strip_prefix("HIDDEN ").unwrap_or(k).trim();
        let kind = match k {
            "CARDNAME can't block." => Some("cantblock"),
            "CARDNAME can't attack." => Some("cantattack"),
            "CARDNAME can't be blocked." | "Unblockable" => Some("unblockable"),
            "CARDNAME attacks each combat if able." | "CARDNAME attacks each turn if able." => {
                Some("mustattack")
            }
            "CARDNAME can't attack or block." => {
                ab.eff(cx, "cantattack", None, Some(o.clone()), None);
                Some("cantblock")
            }
            "CARDNAME doesn't untap during your untap step."
            | "This card doesn't untap during your next untap step." => Some("cantuntap"),
            "CARDNAME can attack as though it didn't have defender." => Some("attackdefender"),
            _ => None,
        };
        if let Some(kind) = kind {
            ab.eff(cx, kind, None, Some(o.clone()), None);
            return;
        }
        let name = k.split(':').next().unwrap_or(k);
        if k.ends_with('.') || k.contains("CARDNAME") || k.contains("Chosen") {
            ab.eff_unknown(&format!("KW:{k}"));
            return;
        }
        let name = if name.starts_with("Protection") {
            "protection"
        } else if name.starts_with("Hexproof") {
            "hexproof"
        } else if name.starts_with("Landwalk") {
            "landwalk"
        } else {
            name.split(" from ").next().unwrap_or(name)
        };
        ab.add("kw", facet::kw(name));
        ab.eff(cx, "grant", None, Some(o.clone()), None);
    }

    fn granted(&mut self, p: &P, o: &Feat, cx: &Cx, ab: &mut Ab) {
        for (keys, c) in [
            (["Abilities", "AddAbility"], 'a'),
            (["Triggers", "AddTrigger"], 't'),
            (["staticAbilities", "AddStaticAbility"], 's'),
        ] {
            for k in keys {
                for s in p
                    .get(k)
                    .unwrap_or("")
                    .split([',', '&'])
                    .map(str::trim)
                    .filter(|s| !s.is_empty())
                {
                    match self.sv.get(s).cloned() {
                        Some(q) => {
                            self.inner.push((c, q));
                            ab.eff(cx, "grantability", None, Some(o.clone()), None);
                        }
                        None => ab.doubt("eff"),
                    }
                }
            }
        }
        if p.has("Replacements") || p.has("AddReplacementEffect") {
            ab.doubt("eff");
        }
    }

    fn event(&mut self, p: &P, ab: &mut Ab, pre: &str) {
        let k = |x: &str| format!("{pre}{x}");
        let subj = |ab: &mut Ab, v: Option<&str>| {
            let mut f = filt(v.unwrap_or("Card"));
            if f.set.remove("player") || f.set.remove("p:opp") {
                f.open = true;
            }
            if pre.is_empty() {
                ab.feat("flt", f.clone());
            }
            ab.feat(&k("ts"), f);
        };
        let m = p.get("Mode").unwrap_or("");
        let simple: Option<(&str, &str)> = match m {
            "Attacks" => Some(("attacks", "ValidCard")),
            "Blocks" => Some(("blocks", "ValidCard")),
            "AttackerBlocked" | "AttackerBlockedByCreature" => Some(("blocked", "ValidCard")),
            "AttackerUnblocked" => Some(("unblocked", "ValidCard")),
            "TurnFaceUp" => Some(("faceup", "ValidCard")),
            "Taps" => Some(("tapped", "ValidCard")),
            "Untaps" => Some(("untapped", "ValidCard")),
            "Transformed" => Some(("transforms", "ValidCard")),
            "CounterAdded" | "CounterAddedOnce" => Some(("counters+", "ValidCard")),
            "CounterRemoved" => Some(("counters-", "ValidCard")),
            _ => None,
        };
        if let Some((e, v)) = simple {
            ab.add(&k("ev"), e);
            subj(ab, p.get(v));
            if p.has("Alone") || p.has("Attacked") || p.has("ValidAttackers") {
                ab.doubt("flt");
            }
            if m == "AttackerBlockedByCreature" {
                ab.doubt("flt");
            }
            return;
        }
        match m {
            "ChangesZone" | "ChangesZoneAll" => {
                let o = p.get("Origin").unwrap_or("Any").to_lowercase();
                let d = p.get("Destination").unwrap_or("Any").to_lowercase();
                if o.contains(',') || d.contains(',') {
                    ab.doubt(&k("ev"));
                } else {
                    ab.add(&k("ev"), zone_event(&o, &d));
                }
                subj(ab, p.get("ValidCard").or(p.get("ValidCards")));
            }
            "Phase" => {
                let st = match p.get("Phase").unwrap_or("") {
                    "BeginCombat" => "combat",
                    "EndCombat" => "endcombat",
                    "Main1" | "Main1,Main2" => "main1",
                    "Main2" => "main2",
                    "End of Turn" | "End Of Turn" => "end",
                    s => step(s),
                };
                ab.add(&k("ev"), format!("step:{st}"));
                ab.feat(&k("tw"), event_player(p.get("ValidPlayer")));
                if p.get("Phase") == Some("Main1,Main2") {
                    ab.doubt(&k("ev"));
                }
            }
            "SpellCast" | "SpellCastOrCopy" => {
                ab.add(&k("ev"), "cast");
                if m == "SpellCastOrCopy" {
                    ab.doubt(&k("ev"));
                }
                let mut w = event_player(p.get("ValidActivatingPlayer"));
                let mut card = filt(p.get("ValidCard").unwrap_or("Card"));
                // "YouCtrl" on the spell says who cast it.
                if card.set.remove("ctrl:you") {
                    w = Feat::one("you");
                }
                if card.set.remove("ctrl:opp") {
                    w = Feat::one("opp");
                }
                ab.feat(&k("tw"), w);
                if pre.is_empty() {
                    ab.feat("flt", card.clone());
                }
                ab.feat(&k("ts"), card);
                if p.has("TargetsValid") || p.has("ValidSA") {
                    ab.doubt("flt");
                }
            }
            "DamageDone" | "DamageDoneOnce" | "DamageDealtOnce" => {
                let hurt = m == "DamageDoneOnce" && !p.has("ValidSource");
                if hurt {
                    ab.add(&k("ev"), "dealtdamage");
                    subj(ab, p.get("ValidTarget"));
                    return;
                }
                ab.add(
                    &k("ev"),
                    if p.is_true("CombatDamage") {
                        "combatdamage"
                    } else {
                        "damage"
                    },
                );
                subj(ab, p.get("ValidSource"));
                match p.get("ValidTarget") {
                    None => ab.add(&k("to"), "any"),
                    Some("Player") => ab.add(&k("to"), "p:any"),
                    Some("You") => ab.add(&k("to"), "p:you"),
                    Some("Opponent" | "Player.Opponent") => ab.add(&k("to"), "p:opp"),
                    Some(v) if !v.contains("Player") && !v.contains("Opponent") => {
                        ab.add(&k("to"), "object");
                        ab.feat("flt", filt(v));
                    }
                    _ => ab.doubt(&k("to")),
                }
            }
            "AttackersDeclared" | "AttackersDeclaredOneTarget" => {
                ab.add(&k("ev"), "attacks");
                ab.feat(&k("tw"), event_player(p.get("AttackingPlayer")));
                ab.doubt(&k("ts"));
                match p.get("ValidAttackers") {
                    Some(v) => ab.feat("flt", filt(v)),
                    None => ab.doubt("flt"),
                }
            }
            "Drawn" => {
                ab.add(&k("ev"), "draw");
                let c = p.get("ValidCard").unwrap_or("Card");
                let w = match c {
                    "Card.YouCtrl" | "Card.YouOwn" => Feat::one("you"),
                    "Card.OppOwn" | "Card.OppCtrl" => Feat::one("opp"),
                    "Card" => event_player(p.get("ValidPlayer")),
                    _ => Feat::unknown(),
                };
                ab.feat(&k("tw"), w);
            }
            "Discarded" | "DiscardedAll" | "Sacrificed" | "Cycled" | "LandPlayed"
            | "TapsForMana" => {
                ab.add(
                    &k("ev"),
                    match m {
                        "Sacrificed" => "sacrificed",
                        "Cycled" => "cycled",
                        "LandPlayed" => "playland",
                        "TapsForMana" => "tapmana",
                        _ => "discard",
                    },
                );
                let mut f = filt(p.get("ValidCard").unwrap_or("Card"));
                let mut w = match p.get("ValidPlayer").or(p.get("Activator")) {
                    Some(v) => event_player(Some(v)),
                    None => Feat::one("any"),
                };
                for (a, b) in [
                    ("ctrl:you", "you"),
                    ("own:you", "you"),
                    ("ctrl:opp", "opp"),
                    ("own:opp", "opp"),
                ] {
                    if f.set.remove(a) {
                        w = Feat::one(b);
                    }
                }
                if f.set.contains("self") && w.set.contains("any") {
                    w = Feat::unknown();
                }
                ab.feat(&k("tw"), w);
                if pre.is_empty() {
                    ab.feat("flt", f.clone());
                }
                ab.feat(&k("ts"), f);
            }
            "LifeGained" | "LifeLost" => {
                ab.add(
                    &k("ev"),
                    if m == "LifeGained" {
                        "gainlife"
                    } else {
                        "loselife"
                    },
                );
                ab.feat(&k("tw"), event_player(p.get("ValidPlayer")));
            }
            "BecomesTarget" => {
                ab.add(&k("ev"), "target");
                subj(ab, p.get("ValidTarget"));
                ab.doubt(&k("tw"));
            }
            "Always" => {
                ab.add(&k("ev"), "state");
            }
            _ => {
                for x in ["ev", "tw", "ts"] {
                    ab.doubt(&k(x));
                }
                ab.doubt("flt");
                ab.add("?", format!("T:{m}"));
            }
        }
    }

    fn trig(&mut self, p: &P, nested: bool) {
        // A second line for the same printed trigger.
        if p.is_true("Secondary") || p.is_true("Static") {
            return;
        }
        let mut ab = Ab::new(
            "triggered",
            nested,
            p.get("TriggerDescription").unwrap_or(""),
        );
        self.targets = 0;
        self.event(p, &mut ab, "");
        self.zones(p, &mut ab, "TriggerZones", "battlefield");
        if !p.has("TriggerZones") {
            ab.doubt("zone");
        }
        let cond = ["IsPresent", "CheckSVar", "Condition", "PresentDefined"]
            .iter()
            .any(|k| p.has(k));
        ab.add("iif", if cond { "yes" } else { "no" });
        if cond {
            if let Some(v) = p.get("IsPresent") {
                ab.feat("flt", filt(v));
            } else {
                ab.doubt("flt");
            }
            if p.is_true("NoResolvingCheck") {
                ab.doubt("iif");
            }
        }
        if p.has("PlayerTurn") || p.has("OpponentTurn") || p.has("ActivatorThisTurnCast") {
            ab.doubt("iif");
        }
        if let Some(n) = p.get("ActivationLimit") {
            ab.add("act", format!("perturn{n}"));
        }
        let mut cx = Cx::default();
        if let Some(d) = p.get("OptionalDecider") {
            cx.may = true;
            let d = d.to_string();
            let w = self.who(&d);
            ab.feat("mayby", w);
        }
        match p.get("Execute").and_then(|s| self.sub(s)) {
            Some(q) => self.chain(&q, &cx, &mut ab, 0),
            None => ab.doubt("*"),
        }
        self.push(ab);
    }

    fn static_body(&mut self, p: &P, cx: &Cx, ab: &mut Ab) {
        let m = p.get("Mode").unwrap_or("");
        let role = |f: &mut Feat| {
            if f.set.contains("self") {
                let more = f.set.contains("other") || f.set.contains("ctrl:you");
                let mut o = Feat::one("self");
                if more {
                    o.add("each");
                }
                return o;
            }
            if f.set.remove("attached") {
                for t in ["creature", "land", "artifact", "permanent", "planeswalker"] {
                    f.set.remove(t);
                }
                return Feat::one("attached");
            }
            Feat::one("each")
        };
        const RESTR: &[(&str, &str, &str)] = &[
            ("CantBlock", "cantblock", "ValidCard"),
            ("CantAttack", "cantattack", "ValidCard"),
            ("CantBlockBy", "unblockable", "ValidAttacker"),
            ("MustAttack", "mustattack", "ValidCreature"),
            ("MustBlock", "mustblock", "ValidCreature"),
            ("CanAttackDefender", "attackdefender", "ValidCard"),
            ("CantSacrifice", "cantsacrifice", "ValidCard"),
        ];
        if let Some((_, k, v)) = RESTR.iter().find(|x| x.0 == m) {
            let mut f = filt(p.get(v).unwrap_or("Creature"));
            let o = role(&mut f);
            f.open |= p.has("UnlessDefenderControls") || p.has("Target") || p.has("UnlessDefender");
            ab.feat("flt", f);
            if let Some(b) = p.get("ValidBlocker") {
                ab.feat("flt", filt(b));
                if !p.has("ValidAttacker") {
                    ab.doubt("eff");
                }
            }
            ab.eff(cx, k, None, Some(o), None);
            return;
        }
        match m {
            "Continuous" => {
                let mut f = match p.get("Affected") {
                    Some(v) => filt(v),
                    None => Feat::unknown(),
                };
                let player = f.set.remove("player") || f.set.remove("p:opp");
                let o = match p.get("AffectedDefined") {
                    Some("Self") => {
                        f = Feat::none();
                        Feat::one("self")
                    }
                    Some("Enchanted" | "Equipped") => {
                        f = Feat::none();
                        Feat::one("attached")
                    }
                    Some(_) => Feat::unknown(),
                    None => role(&mut f),
                };
                ab.feat("flt", f);
                if p.get("AffectedZone").is_some_and(|z| z != "Battlefield") {
                    ab.doubt("flt");
                }
                if p.has("AddPower") || p.has("AddToughness") {
                    let side = |r: &Self, k: &str, ab: &mut Ab| match p.get(k) {
                        None => Some(0),
                        Some(v) => {
                            let (a, f) = r.num(Some(v), 0);
                            ab.feat("flt", f);
                            match a {
                                Amt::N(n) => Some(n),
                                _ => None,
                            }
                        }
                    };
                    let (a, b) = (side(self, "AddPower", ab), side(self, "AddToughness", ab));
                    ab.add("pt", pt_text(a, b));
                    ab.eff(cx, "pump", None, Some(o.clone()), None);
                }
                if p.has("SetPower") || p.has("SetToughness") {
                    for k in ["SetPower", "SetToughness"] {
                        if let Some(v) = p.get(k) {
                            let (_, f) = self.num(Some(v), 0);
                            ab.feat("flt", f);
                        }
                    }
                    ab.eff(cx, "setpt", None, Some(o.clone()), None);
                }
                for k in p.get("AddKeyword").unwrap_or("").split('&').map(str::trim) {
                    if !k.is_empty() {
                        self.keyword(k, &o, cx, ab);
                    }
                }
                if p.has("AddType") || p.has("RemoveCreatureTypes") || p.has("RemoveCardTypes") {
                    ab.eff(cx, "types", None, Some(o.clone()), None);
                }
                if p.has("SetColor") || p.has("AddColor") {
                    ab.eff(cx, "color", None, Some(o.clone()), None);
                }
                if p.has("RemoveAllAbilities") {
                    ab.eff(cx, "loseall", None, Some(o.clone()), None);
                }
                if p.has("GainControl") {
                    ab.eff(
                        cx,
                        "gaincontrol",
                        Some(Feat::one("you")),
                        Some(o.clone()),
                        None,
                    );
                }
                if p.has("SetMaxHandSize") || p.has("RaiseMaxHandSize") {
                    ab.eff(cx, "handsize", None, None, None);
                }
                if p.has("AdjustLandPlays") {
                    ab.eff(cx, "landplays", None, None, None);
                }
                if p.has("MayPlay") {
                    ab.eff(cx, "play", None, None, None);
                    ab.doubt("may:play");
                    ab.doubt("flt");
                }
                self.granted(p, &o, cx, ab);
                let known = [
                    "AddPower",
                    "AddToughness",
                    "SetPower",
                    "SetToughness",
                    "AddKeyword",
                    "AddType",
                    "RemoveCreatureTypes",
                    "SetColor",
                    "AddColor",
                    "RemoveAllAbilities",
                    "GainControl",
                    "SetMaxHandSize",
                    "RaiseMaxHandSize",
                    "AdjustLandPlays",
                    "MayPlay",
                    "AddAbility",
                    "AddTrigger",
                    "AddStaticAbility",
                ];
                if player || !known.iter().any(|k| p.has(k)) {
                    ab.eff_unknown("S:Continuous");
                    ab.doubt("flt");
                }
                if p.has("RemoveKeyword") || p.has("CantHaveKeyword") || p.has("MayLookAt") {
                    ab.doubt("eff");
                }
            }
            "ReduceCost" | "RaiseCost" => {
                ab.eff(cx, "costmod", None, None, None);
                let mut f = filt(p.get("ValidCard").unwrap_or("Card"));
                f.open = true;
                ab.feat("flt", f);
            }
            "CantGainLife" => ab.eff(cx, "cantgainlife", None, None, None),
            "CantBeCast" => {
                ab.eff(cx, "cantcast", None, None, None);
                ab.doubt("flt");
            }
            "CantBeActivated" => {
                ab.eff(cx, "cantactivate", None, None, None);
                ab.doubt("flt");
            }
            "AlternativeCost" => {
                ab.eff(cx, "altcost", None, None, None);
                ab.doubt("flt");
            }
            "AssignNoCombatDamage" => ab.eff(cx, "nocombatdamage", None, None, None),
            _ => {
                ab.eff_unknown(&format!("S:{m}"));
                unsure(ab);
            }
        }
    }

    fn stat(&mut self, p: &P, nested: bool) {
        if p.is_true("Secondary") {
            return;
        }
        let mut ab = Ab::new("static", nested, p.get("Description").unwrap_or(""));
        self.targets = 0;
        let c = p.has("IsPresent") || p.has("CheckSVar") || p.has("Condition");
        ab.add("sif", if c { "yes" } else { "no" });
        if let Some(v) = p.get("IsPresent") {
            ab.feat("flt", filt(v));
        }
        if p.has("CheckSVar") || p.has("Condition") {
            ab.doubt("flt");
        }
        self.zones(p, &mut ab, "EffectZone", "battlefield");
        self.static_body(p, &Cx::default(), &mut ab);
        self.push(ab);
    }

    fn repl(&mut self, p: &P) {
        if p.is_true("Secondary") {
            return;
        }
        let mut ab = Ab::new("replacement", false, p.get("Description").unwrap_or(""));
        self.targets = 0;
        let ev = p.get("Event").unwrap_or("");
        let c = p.has("IsPresent") || p.has("CheckSVar") || p.has("Condition");
        ab.add("sif", if c { "yes" } else { "no" });
        match ev {
            "Untap" => {
                // "Doesn't untap during its controller's untap step": ours is a static.
                ab.kind = "static";
                let mut f = filt(p.get("ValidCard").unwrap_or("Card"));
                let o = if f.set.remove("self") {
                    Feat::one("self")
                } else if f.set.remove("attached") {
                    f.set.clear();
                    Feat::one("attached")
                } else {
                    Feat::one("each")
                };
                ab.feat("flt", f);
                ab.doubt("flt");
                ab.eff(&Cx::default(), "cantuntap", None, Some(o), None);
                self.push(ab);
                return;
            }
            "Counter" => {
                ab.kind = "static";
                ab.eff(&Cx::default(), "uncounterable", None, None, None);
                ab.doubt("flt");
                self.push(ab);
                return;
            }
            "Moved" if p.get("Destination") == Some("Battlefield") => {
                ab.add("rev", "r:enter");
                ab.feat("flt", filt(p.get("ValidCard").unwrap_or("Card")));
                if let Some(q) = p.get("ReplaceWith").and_then(|s| self.sub(s)) {
                    self.chain(&q, &Cx::default(), &mut ab, 0);
                }
            }
            "Moved" => ab.add("rev", "r:move"),
            "DamageDone" => ab.add("rev", "r:damage"),
            "Draw" | "DrawCards" => ab.add("rev", "r:draw"),
            "AddCounter" => ab.add("rev", "r:counters"),
            "CreateToken" => ab.add("rev", "r:token"),
            "GainLife" => ab.add("rev", "r:gainlife"),
            "Destroy" => ab.add("rev", "r:destroy"),
            _ => ab.doubt("rev"),
        }
        if !ab.has("rev", "r:enter") {
            ab.doubt("eff");
            ab.doubt("flt");
        }
        self.push(ab);
    }

    fn cost(&mut self, c: &str, ab: &mut Ab, key: &str) {
        let mut generic = 0;
        let mut syms = Vec::new();
        let mut mana = false;
        let (mut depth, mut cur, mut parts) = (0, String::new(), Vec::new());
        for ch in c.chars() {
            match ch {
                '<' => depth += 1,
                '>' => depth -= 1,
                ' ' if depth == 0 => {
                    parts.push(std::mem::take(&mut cur));
                    continue;
                }
                _ => {}
            }
            cur.push(ch);
        }
        parts.push(cur);
        for t in parts.iter().filter(|s| !s.is_empty()) {
            match t.as_str() {
                "T" => ab.add(key, "tap"),
                "Q" => ab.add(key, "untap"),
                "Mandatory" | "XMin1" => {}
                _ if t.contains('<') => {
                    let (head, args) = t.split_once('<').unwrap();
                    let mut a = args.trim_end_matches('>').split('/');
                    let n = a.next().unwrap_or("");
                    let what = a.next().unwrap_or("");
                    self.cost_part(head, n, what, ab, key);
                }
                _ if t.parse::<i64>().is_ok() => {
                    generic += t.parse::<i64>().unwrap();
                    mana = true;
                }
                _ if t.len() == 1 && "WUBRGCXS".contains(t.as_str()) => {
                    syms.push(t.clone());
                    mana = true;
                }
                _ => {
                    ab.doubt(key);
                    return;
                }
            }
        }
        if mana && (generic > 0 || !syms.is_empty() || parts.len() == 1) {
            ab.add(key, format!("mana:{}", facet::mana_text(generic, syms)));
        }
    }

    fn cost_part(&mut self, head: &str, n: &str, what: &str, ab: &mut Ab, key: &str) {
        let me = what == "CARDNAME" || what == "NICKNAME" || what.starts_with("Card.Self");
        let num = if n.parse::<i64>().is_ok() { n } else { "dyn" };
        let what = what.replace(';', ",");
        let other = |base: &str, this: &str, ab: &mut Ab| {
            if me {
                ab.add(key, this);
            } else if num == "dyn" {
                ab.doubt(key);
            } else {
                ab.add(key, format!("{base}{num}"));
                ab.feat("cflt", filt(&what));
            }
        };
        match head {
            "Sac" => other("sac", "sac-self", ab),
            "Discard" if what == "Hand" || what == "Random" => ab.doubt(key),
            "Discard" => other("discard", "discard-self", ab),
            "Exile" | "ExileFromGrave" | "ExileFromHand" => other("exile", "exile-self", ab),
            "Return" => other("return", "return-self", ab),
            "tapXType" => other("tapother", "tap", ab),
            "PayLife" => ab.add(key, format!("life{num}")),
            "PayEnergy" => ab.add(key, format!("energy{num}")),
            "SubCounter" if what == "LOYALTY" && n == "0" => ab.add(key, "loyalty0"),
            "SubCounter" if what == "LOYALTY" && num != "dyn" => {
                ab.add(key, format!("loyalty-{n}"))
            }
            "AddCounter" if what == "LOYALTY" && num != "dyn" => ab.add(key, format!("loyalty{n}")),
            "SubCounter" if num != "dyn" => ab.add(key, format!("counters-{n}")),
            _ => ab.doubt(key),
        }
    }
}

fn unsure(ab: &mut Ab) {
    for k in ["eff", "flt", "tgt", "tnum", "sif", "iif", "*"] {
        ab.doubt(k);
    }
}

fn pay_open(ab: &mut Ab) {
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
        "reveal",
        "untap",
    ] {
        ab.doubt(&format!("eff:{k}"));
    }
}
