//! Our compiled abilities as facets, through forge-compare's typed tree of the AST.

use super::facet::{self, turn, Ab, Amt, Cx, Face, Feat};
use crate::forge_compare::tree::{to_node, Node};
use mtg_engine::ability::{AbilityDef, AbilityKind, Body, Cost};
use mtg_engine::card::CardDef;

const UNIT: &Node = &Node::Unit;

pub fn read(def: &CardDef) -> Vec<Face> {
    def.faces
        .iter()
        .map(|f| {
            let mut r = Reader::default();
            for a in &f.chars.abilities {
                r.ability(a, false);
            }
            Face::new(&f.chars.name, one_per_text(r.out))
        })
        .collect()
}

#[derive(Default)]
struct Reader {
    out: Vec<Ab>,
    /// Abilities met inside other abilities, read after the one that grants them.
    inner: Vec<Node>,
}

fn var(n: &Node) -> &str {
    n.variant().map(|(_, v)| v).unwrap_or("?")
}
/// A variant's `i`th payload field: of a tuple, or of a newtype for 0.
fn arg(n: &Node, i: usize) -> &Node {
    match n.payload() {
        Some(Node::Seq(v)) if !matches!(n, Node::Seq(_)) => v.get(i).unwrap_or(UNIT),
        Some(p) if i == 0 => p,
        _ => UNIT,
    }
}
/// The payload of a newtype variant whose value may itself be a list (`And(Vec<..>)`).
fn inner(n: &Node) -> &Node {
    n.payload().unwrap_or(UNIT)
}
fn fld<'a>(n: &'a Node, k: &str) -> &'a Node {
    n.field(k).unwrap_or(UNIT)
}
fn seq(n: &Node) -> &[Node] {
    match n {
        Node::Seq(v) => v,
        _ => &[],
    }
}
fn is_true(n: &Node) -> bool {
    matches!(n, Node::Bool(true))
}
fn text(n: &Node) -> String {
    match n {
        Node::Str(s) => s.to_lowercase(),
        Node::Variant { variant, .. } => match n.payload() {
            Some(Node::Str(s)) => s.to_lowercase(),
            _ => variant.to_lowercase(),
        },
        _ => {
            let mut out = String::new();
            n.walk(&mut |x| {
                if out.is_empty() {
                    if let Node::Str(s) = x {
                        out = s.to_lowercase();
                    }
                }
                out.is_empty()
            });
            out
        }
    }
}
fn cmp_op(n: &Node) -> &'static str {
    match var(n) {
        "Eq" => "=",
        "Ne" => "!=",
        "Lt" => "<",
        "Le" => "<=",
        "Gt" => ">",
        _ => ">=",
    }
}
fn konst(n: &Node) -> Option<i64> {
    if n.is_variant("Value", "Const") {
        return n.payload().and_then(Node::as_int);
    }
    None
}

/// A constant, also as "+0 for each".
fn per_each(n: &Node) -> Option<i64> {
    if n.is_variant("Value", "Mul") && konst(arg(n, 0)) == Some(0) {
        return Some(0);
    }
    konst(n)
}

pub(super) fn rel(n: &Node) -> Feat {
    match var(n) {
        "You" | "Controller" => Feat::one("you"),
        "Opponent" | "NotYou" => Feat::one("opp"),
        "Any" => Feat::one("any"),
        "TriggerPlayer" | "Defending" | "Active" => Feat::one("that-player"),
        "Target" | "TargetOrController" => Feat::one("target"),
        "Iterated" => Feat::one("iter"),
        _ => Feat::unknown(),
    }
}

/// A filter's features.
pub(super) fn filt(n: &Node) -> Feat {
    let v = var(n);
    let sel_or = |tok: &str| {
        let mut f = Feat::one(tok);
        f.join(sel_feats(arg(n, 0)));
        f
    };
    match v {
        "Any" | "Permanent" | "PermanentCard" | "Spell" | "SpellOnStack" | "Card" | "InZone" => {
            Feat::none()
        }
        "And" | "Or" => {
            let mut f = Feat::none();
            let l = seq(inner(n));
            for x in l {
                f.join(filt(x));
            }
            // A card in a hand is its owner's: the sources name the hand.
            if l.iter()
                .any(|x| var(x) == "InZone" && var(inner(x)) == "Hand")
            {
                f.set.remove("own:you");
                f.set.remove("ctrl:you");
            }
            f
        }
        "Not" => filt(inner(n)).negated(),
        "Type" | "Supertype" | "Color" | "Subtype" => Feat::one(text(inner(n))),
        "ExactColors" => Feat::unknown(),
        "Colorless" | "Multicolored" | "Monocolored" | "Token" | "Tapped" | "Untapped"
        | "Attacking" | "Blocking" | "Blocked" | "Unblocked" | "Historic" | "Commander"
        | "Modified" | "Enchanted" | "Equipped" | "FaceDown" => Feat::one(v.to_lowercase()),
        "ControlledBy" | "CastBy" => prefix("ctrl:", rel(inner(n))),
        "OwnedBy" => prefix("own:", rel(inner(n))),
        "ControlledByPlayer" => prefix("ctrl:", who(inner(n))),
        "OwnedByPlayer" => prefix("own:", who(inner(n))),
        "ControllerMatches" => prefix("ctrl:", pfilt(inner(n)).0),
        "AttackingPlayer" => Feat::one("attacking"),
        "Power" | "Toughness" | "ManaValue" | "Loyalty" => {
            let what = match v {
                "ManaValue" => "mv".to_string(),
                x => x.to_lowercase(),
            };
            let mut f = Feat::one(facet::cmp(&what, cmp_op(arg(n, 0)), konst(arg(n, 1))));
            f.join(value_feats(arg(n, 1)));
            f
        }
        "Named" => Feat::one("named"),
        "HasKeyword" => Feat::one(format!("kw:{}", facet::kw(var(inner(n))))),
        "HasCounter" | "CounterCount" => Feat::one("counter"),
        "Source" => Feat::one("self"),
        "Other" => Feat::one("other"),
        "AttachedToSource" | "AttachedTo" => Feat::one("attached"),
        "EnteredThisTurn" => Feat::one("entered"),
        "ChosenColor"
        | "ChosenType"
        | "ChosenName"
        | "ChosenCardType"
        | "LinkedChosenColor"
        | "LinkedChosenCreatureType" => Feat::one("chosen"),
        "SameNameAs" | "SharesCreatureType" | "SharesCardType" | "SharesColor"
        | "SharesManaValue" | "DifferentNameFrom" => sel_or("shares"),
        "Custom" if text(inner(n)).starts_with("the source or the object") => Feat::one("self"),
        "In" | "Together" | "History" | "Targets" | "StackTargets" | "CastFrom" => Feat::unknown(),
        _ => Feat::unknown(),
    }
}

fn prefix(p: &str, f: Feat) -> Feat {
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

/// A player filter: which players, and the other features it has.
fn pfilt(n: &Node) -> (Feat, Feat) {
    match var(n) {
        "Any" => (Feat::one("any"), Feat::none()),
        "You" | "Controller" => (Feat::one("you"), Feat::none()),
        "Opponent" | "NotYou" => (Feat::one("opp"), Feat::none()),
        "Defending" | "Active" => (Feat::one("that-player"), Feat::none()),
        "Ref" => (who(inner(n)), Feat::none()),
        "OpponentOf" => (Feat::one("opp-of"), Feat::none()),
        "And" | "Or" => {
            let mut a = Feat::none();
            let mut b = Feat::none();
            for x in seq(inner(n)) {
                let (p, q) = pfilt(x);
                a.join(p);
                b.join(q);
            }
            if a.set.len() > 1 {
                a.set.remove("any");
            }
            (a, b)
        }
        "Not" => {
            let (a, b) = pfilt(inner(n));
            let mut w = Feat {
                set: Default::default(),
                open: a.open,
            };
            for s in a.set {
                match s.as_str() {
                    "you" => w.add("opp"),
                    "opp" => w.add("you"),
                    "any" => w.open = true,
                    "that-player" => w.add("not-that"),
                    _ => w.add("other"),
                }
            }
            (w, b.negated())
        }
        "Controls" => {
            let mut f = filt(arg(n, 0));
            f.add("p-controls");
            (Feat::none(), f)
        }
        "Life" => (Feat::none(), Feat::one("p-life")),
        "HandSize" => (Feat::none(), Feat::one("p-hand")),
        _ => (Feat::none(), Feat::unknown()),
    }
}

/// Who a player reference is.
pub(super) fn who(n: &Node) -> Feat {
    match var(n) {
        "You" => Feat::one("you"),
        "EachOpponent" => Feat::one("opp"),
        "EachPlayer" => Feat::one("each"),
        "EachOtherPlayer" => Feat::one("opp"),
        "Target" => Feat::one("target"),
        "ControllerOf" | "ControllerAsTriggered" | "OwnerOf" => {
            let s = sel(inner(n));
            owner_of(&s)
        }
        "TriggerPlayer" | "TriggerPlayers" | "TriggerMover" | "ActivePlayer"
        | "AttackingPlayer" | "DefendingPlayer" => Feat::one("that-player"),
        "Iterated" => Feat::one("iter"),
        "ChosenPlayer" | "ChosenOpponent" => Feat::one("chosen"),
        "Each" => {
            let (mut w, rest) = pfilt(inner(n));
            if w.set.is_empty() || w.set.contains("any") {
                w.set = ["each".to_string()].into();
            }
            w.open |= rest.open || !rest.set.is_empty();
            w
        }
        _ => Feat::unknown(),
    }
}

/// The controller or owner of an object that is one of the `sel` tokens.
pub(super) fn owner_of(s: &Feat) -> Feat {
    let mut out = Feat {
        set: Default::default(),
        open: s.open,
    };
    for t in &s.set {
        match t.as_str() {
            "target" => out.add("t-ctrl"),
            "that" => out.add("that-player"),
            "self" => out.add("you"),
            "attached" => out.add("a-ctrl"),
            _ => out.open = true,
        }
    }
    out
}

/// What a selection is, as an object role.
fn sel(n: &Node) -> Feat {
    match var(n) {
        "None" => Feat::none(),
        "This" => Feat::one("self"),
        "Target" | "AllTargets" => Feat::one("target"),
        "TriggerObject" | "TriggerLki" | "TriggerOtherObject" | "TriggerObjects"
        | "TriggerSpell" => Feat::one("that"),
        "TriggerPlayer" => Feat::one("p:that-player"),
        "AttachedTo" | "AttachedAsItLeft" => Feat::one("attached"),
        "All" => {
            let f = filt(inner(n));
            filter_role(inner(n), &f)
        }
        "Players" => prefix("p:", players_role(inner(n))),
        "AtRandom" | "Choose" => Feat::one("some"),
        "TopOfLibrary" | "BottomOfLibrary" => Feat::one("top"),
        "Union" => {
            let mut f = Feat::none();
            for x in seq(inner(n)) {
                f.join(sel(x));
            }
            f
        }
        "Matching" => sel(arg(n, 0)),
        "Before" | "Last" => sel(inner(n)),
        _ => Feat::one("prev"),
    }
}

fn players_role(n: &Node) -> Feat {
    let mut f = who(n);
    if f.set.remove("each") {
        // `p:` + each player: kept distinct from "each" objects by the prefix.
        f.add("all");
    }
    f
}

/// The role of "each [filter]": this object, the enchanted one, a selection's, or each.
fn filter_role(n: &Node, _f: &Feat) -> Feat {
    match var(n) {
        "Source" => Feat::one("self"),
        "AttachedToSource" => Feat::one("attached"),
        "AttachedTo" => match var(inner(n)) {
            "This" => Feat::one("attached"),
            _ => Feat::unknown(),
        },
        "In" => sel(inner(n)),
        "Custom" if text(inner(n)).starts_with("the source or the object") => Feat::one("self"),
        "And" => {
            for x in seq(inner(n)) {
                if matches!(
                    var(x),
                    "Custom" | "Source" | "AttachedToSource" | "In" | "AttachedTo"
                ) {
                    return filter_role(x, _f);
                }
            }
            Feat::one("each")
        }
        "Or" => {
            let mut f = Feat::none();
            for x in seq(inner(n)) {
                f.join(filter_role(x, _f));
            }
            f
        }
        _ => Feat::one("each"),
    }
}

/// The filters inside a selection.
fn sel_feats(n: &Node) -> Feat {
    match var(n) {
        "All" => {
            let mut f = filt(inner(n));
            // Something already picked out ("sacrifice it"): a check, not a choice.
            if seq(inner(inner(n))).iter().any(|x| var(x) == "In") {
                f.set.remove("ctrl:you");
            }
            f
        }
        "AtRandom" | "Choose" => filt(fld(n, "filter")),
        "Matching" => {
            let mut f = filt(arg(n, 1));
            f.set.remove("ctrl:you");
            f.join(sel_feats(arg(n, 0)));
            f
        }
        "Union" => {
            let mut f = Feat::none();
            for x in seq(inner(n)) {
                f.join(sel_feats(x));
            }
            f
        }
        "TopOfLibrary" | "BottomOfLibrary" => value_feats(arg(n, 1)),
        "Players" => who_feats(inner(n)),
        _ => Feat::none(),
    }
}

fn who_feats(n: &Node) -> Feat {
    match var(n) {
        "Each" => pfilt(inner(n)).1,
        _ => Feat::none(),
    }
}

/// The filters in a value (what it counts), and what it measures (`q:power`).
fn value_feats(n: &Node) -> Feat {
    let mut f = Feat::none();
    n.walk(&mut |x| {
        match x.variant() {
            Some(("Filter", _)) => {
                f.join(filt(x));
                return false;
            }
            Some(("Condition", _)) => {
                f.join(cond_feats(x));
                return false;
            }
            Some(("PlayerFilter", _)) => {
                f.join(pfilt(x).1);
                return false;
            }
            Some(("TriggerCond", _)) => {
                f.open = true;
                return false;
            }
            Some(("Value", v)) => match v {
                "PowerOf" | "GreatestPower" => f.add("q:power"),
                "ToughnessOf" => f.add("q:toughness"),
                "ManaValueOf" | "GreatestManaValue" => f.add("q:mv"),
                "LifeTotal" => f.add("q:life"),
                "HandSize" | "LibrarySize" | "GraveyardSize" => {
                    if v == "HandSize" {
                        f.add("q:hand");
                    }
                    f.join(prefix("own:", who(inner(x))));
                }
                "CountersOn" => f.add("q:counters"),
                "CardsInGraveyard" => f.join(prefix("own:", who(arg(x, 0)))),
                "CreaturesDiedThisTurn" => f.add("creature"),
                "Const" | "X" | "Count" | "CountSel" | "CountPlayers" | "EventAmount" | "Prev"
                | "Var" | "ManaValuesAmong" | "BasePowerOf" | "Aggregate" | "Sum" | "Diff"
                | "Mul" | "Div" | "DivBy" | "Min" | "Max" | "Pow" | "Extreme" | "XOf"
                | "Chosen" => {}
                // What these count is in their name.
                _ => f.open = true,
            },
            Some(("Stat", v)) => match v {
                "Power" => f.add("q:power"),
                "Toughness" => f.add("q:toughness"),
                "ManaValue" => f.add("q:mv"),
                _ => {}
            },
            _ => {}
        }
        true
    });
    f
}

/// The features a condition tests.
fn cond_feats(n: &Node) -> Feat {
    match var(n) {
        "Always" | "Never" => Feat::none(),
        "Not" => match var(inner(n)) {
            // "All of them are X" is "none of them is not X".
            "SelMatches" => {
                let m = inner(n);
                let mut f = filt(arg(m, 1)).negated();
                f.join(sel_feats(arg(m, 0)));
                f
            }
            _ => cond_feats(inner(n)).another_turn(),
        },
        "And" | "Or" => {
            let mut f = Feat::none();
            for x in seq(inner(n)) {
                f.join(cond_feats(x));
            }
            f
        }
        "Compare" => {
            // "If its mana value is 3 or less".
            let what = match var(arg(n, 0)) {
                "ManaValueOf" => "mv",
                "PowerOf" => "power",
                "ToughnessOf" => "toughness",
                _ => "",
            };
            if !what.is_empty() {
                let mut f = Feat::one(facet::cmp(what, cmp_op(arg(n, 1)), konst(arg(n, 2))));
                f.join(value_feats(arg(n, 2)));
                return f;
            }
            let mut f = value_feats(arg(n, 0));
            f.join(value_feats(arg(n, 2)));
            f
        }
        "Exists" => filt(inner(n)),
        "SelNonEmpty" => sel_feats(inner(n)),
        "SelMatches" => {
            let mut f = filt(arg(n, 1));
            f.join(sel_feats(arg(n, 0)));
            f
        }
        // "During an opponent's turn" (`Condition::opponents_turn`).
        "PlayerMatches" if var(arg(n, 0)) == "ActivePlayer" => turn(match var(arg(n, 1)) {
            "You" | "Controller" => "you",
            "Opponent" => "opp",
            "NotYou" => "notyou",
            _ => "that",
        }),
        // "If it's not their turn", "during their turn".
        "PlayerMatches" if var(arg(n, 1)) == "Active" => turn("that"),
        "PlayerMatches" => {
            let mut f = pfilt(arg(n, 1)).1;
            if f.set.remove("p-hand") {
                f.add("q:hand");
                f.join(prefix("own:", who(arg(n, 0))));
            }
            f
        }
        "YourTurn" => turn("you"),
        "NotYourTurn" => turn("notyou"),
        "CostPaid" | "WasCast" | "PrevHappened" | "PrevChosen" | "PrevAffectedAny"
        | "IsMonarch" | "HasInitiative" | "CitysBlessing" | "IsDay" | "IsNight" | "MaxSpeed"
        | "Chose" | "PutThisWay" | "ByYou" => Feat::none(),
        _ => Feat::unknown(),
    }
}

fn mentions_note(c: &Node) -> bool {
    let mut yes = false;
    c.walk(&mut |x| {
        yes |= matches!(
            x.variant(),
            Some(("Sel" | "Value", "Var" | "Last" | "Linked"))
        );
        !yes
    });
    yes
}

/// "Equipped creature has hexproof and can't be blocked." is two static abilities to us and
/// one to the others: put together what one sentence says.
fn one_per_text(abs: Vec<Ab>) -> Vec<Ab> {
    let fixed = |k: &str| matches!(k, "static" | "replacement");
    let mut out: Vec<Ab> = Vec::new();
    for a in abs {
        match out.last_mut() {
            Some(b)
                if fixed(a.kind)
                    && fixed(b.kind)
                    && a.nested == b.nested
                    && !a.text.is_empty()
                    && a.text == b.text =>
            {
                b.absorb(a, None)
            }
            _ => out.push(a),
        }
    }
    out
}

/// When, how often and by whom an activated ability may be activated.
fn restrictions(x: &Node, ab: &mut Ab) {
    let loyalty = is_true(fld(x, "is_loyalty"));
    match var(fld(x, "timing")) {
        "Instant" | "AsInstant" => {}
        "Sorcery" if loyalty => {}
        "Sorcery" => ab.add("act", "sorcery"),
        "YourTurn" => ab.add("act", "yourturn"),
        "YourUpkeep" => ab.add("act", "upkeep"),
        _ => ab.add("act", "window"),
    }
    if let Some(n) = fld(x, "max_per_turn").as_int() {
        if !loyalty {
            ab.add("act", format!("perturn{n}"));
        }
    }
    if fld(x, "max_total").as_int().is_some() {
        ab.add("act", "total");
    }
    let c = fld(x, "condition");
    if var(c) == "YourTurn" {
        ab.add("act", "yourturn");
    } else if var(c) == "Compare" && var(arg(c, 0)) == "X" {
        // "Remove all counters", "one or more", "X can't be 0": what X may be.
    } else if !matches!(c, Node::Unit) {
        ab.add("act", "if");
        ab.feat("flt", cond_feats(c));
    }
    if is_true(fld(x, "any_player")) {
        ab.add("act", "anyplayer");
    }
    if is_true(fld(x, "only_opponents")) {
        ab.add("act", "opponents");
    }
}

/// A condition on the affected object itself ("as long as enchanted creature is red"):
/// other sources make it part of which objects are affected.
fn about_host(c: &Node) -> bool {
    let mut yes = false;
    c.walk(&mut |x| {
        yes |= matches!(x.variant(), Some(("Sel", "AttachedTo" | "Target")));
        !yes
    });
    yes
}

fn amt(n: &Node) -> Amt {
    // "That card": as many as were chosen.
    if n.is_variant("Value", "CountSel") && var(inner(n)) == "Var" {
        return Amt::Unknown;
    }
    match n.variant() {
        Some(("Value", "Const")) => Amt::N(konst(n).unwrap_or(0)),
        Some(("Value", "Custom")) => Amt::Unknown,
        Some(("Value", _)) => Amt::Dyn,
        _ => Amt::Unknown,
    }
}

fn dest_kind(z: &str) -> &'static str {
    match z {
        "Hand" => "tohand",
        "Library" => "tolib",
        "Battlefield" => "tobf",
        "Graveyard" => "togy",
        "Exile" => "exile",
        _ => "move",
    }
}

fn duration(n: &Node) -> Option<&'static str> {
    Some(match var(n) {
        "EndOfTurn" | "ThisTurn" => "eot",
        "EndOfCombat" => "combat",
        "UntilYourNextTurn" => "yournextturn",
        "UntilEndOfYourNextTurn" => "endofyournext",
        "WhileSourceOnBattlefield" | "UntilSourceLeavesBattlefield" => "whilesource",
        "WhileYouControlSource" => "whilecontrol",
        "Permanent" => return None,
        _ => "other",
    })
}

/// Effects that are one instruction: kind, and the fields that hold who, what and how many.
const SIMPLE: &[(&str, &str, &str, &str, &str)] = &[
    ("Destroy", "destroy", "", "what", ""),
    ("Exile", "exile", "", "what", ""),
    ("SacrificeObjects", "sacrifice", "", "what", ""),
    ("Tap", "tap", "", "what", ""),
    ("Untap", "untap", "", "what", ""),
    ("DealDamage", "damage", "", "to", "amount"),
    ("DealDamageExcess", "damage", "", "to", "amount"),
    ("AddCounters", "counters+", "", "what", "n"),
    ("RemoveCounters", "counters-", "", "what", "n"),
    ("RemoveCountersUpTo", "counters-", "", "what", ""),
    ("CounterSpell", "counter", "", "what", ""),
    ("CopySpell", "copyspell", "", "what", ""),
    ("CopySpellExcept", "copyspell", "", "what", ""),
    ("CopySpellRetargeted", "copyspell", "", "what", ""),
    ("Transform", "transform", "", "what", ""),
    ("Regenerate", "regenerate", "", "what", ""),
    ("RegenerateWith", "regenerate", "", "what", ""),
    ("PhaseOut", "phaseout", "", "what", ""),
    ("RemoveFromCombat", "removecombat", "", "what", ""),
    ("TurnFaceUp", "faceup", "", "what", ""),
    ("TurnFaceDown", "facedown", "", "what", ""),
    ("GainControl", "gaincontrol", "who", "what", ""),
    ("CreateToken", "token", "controller", "", "count"),
    ("CreateTokenWithPT", "token", "controller", "", "count"),
    ("CreateTokenAttached", "token", "controller", "", "count"),
    ("CreateTokenCopy", "copytoken", "controller", "of", ""),
    ("Draw", "draw", "who", "", "n"),
    ("Discard", "discard", "who", "", "n"),
    ("DiscardHand", "discard", "who", "", ""),
    ("Mill", "mill", "who", "", "n"),
    ("GainLife", "gainlife", "who", "", "n"),
    ("LoseLife", "loselife", "who", "", "n"),
    ("SetLife", "setlife", "who", "", "n"),
    ("AddPlayerCounters", "pcounters", "who", "", "n"),
    ("Scry", "scry", "who", "", "n"),
    ("Surveil", "surveil", "who", "", "n"),
    ("Sacrifice", "sacrifice", "who", "", "count"),
    ("ExtraTurn", "extraturn", "who", "", ""),
    ("ExtraTurnWith", "extraturn", "who", "", ""),
    ("WinGame", "win", "who", "", ""),
    ("LoseGame", "lose", "who", "", ""),
    ("BecomeMonarch", "monarch", "who", "", ""),
    ("TakeInitiative", "initiative", "who", "", ""),
    ("CreateEmblem", "emblem", "who", "", ""),
    ("RevealHand", "revealhand", "who", "", ""),
    ("LookAtHand", "revealhand", "who", "", ""),
    ("ShuffleInto", "tolib", "", "what", ""),
    ("ShuffleIntoLibrary", "tolib", "", "what", ""),
];

/// Effects with no facet worth comparing: bookkeeping, choices, flags of a larger one.
const SILENT: &[&str] = &[
    "Noop",
    "ResolvesDespiteIllegalTargets",
    "Store",
    "StoreValue",
    "AddToPlayerTally",
    "Note",
    "NoteManaSpent",
    "SetX",
    "Choose",
    "Shuffle",
    "ChooseSource",
    "NoteLinked",
    "RepeatThisProcess",
    "EnterCopyExceptions",
    "EnterAs",
    "PutEventCounters",
];

/// `n` with each `Sel::Var` of `notes` replaced by what it notes.
fn with_notes(n: &Node, notes: &[(i64, Node)]) -> Node {
    if let Node::Variant {
        ty: "Sel",
        variant: "Var",
        payload,
    } = n
    {
        if let Some((_, s)) = notes.iter().find(|(v, _)| Some(*v) == payload.as_int()) {
            return s.clone();
        }
    }
    match n {
        Node::Seq(v) => Node::Seq(v.iter().map(|x| with_notes(x, notes)).collect()),
        Node::Map(v) => Node::Map(
            v.iter()
                .map(|(k, x)| (k.clone(), with_notes(x, notes)))
                .collect(),
        ),
        Node::Struct { ty, fields } => Node::Struct {
            ty,
            fields: fields
                .iter()
                .map(|(k, x)| (*k, with_notes(x, notes)))
                .collect(),
        },
        Node::Variant {
            ty,
            variant,
            payload,
        } => Node::Variant {
            ty,
            variant,
            payload: Box::new(with_notes(payload, notes)),
        },
        n => n.clone(),
    }
}

impl Reader {
    fn ability(&mut self, a: &AbilityDef, nested: bool) {
        let t = a.text.as_str();
        let ab = match &a.kind {
            AbilityKind::Spell(s) => {
                let mut ab = Ab::new("spell", nested, t);
                self.body(&s.body, &mut ab);
                ab
            }
            AbilityKind::Activated(x) => {
                let mut ab = Ab::new("activated", nested, t);
                self.cost(&x.cost, &mut ab, "cost");
                zone(&format!("{:?}", x.zone), &mut ab);
                restrictions(&to_node(x), &mut ab);
                self.body(&x.body, &mut ab);
                ab
            }
            AbilityKind::Triggered(x) => {
                let mut ab = Ab::new("triggered", nested, t);
                self.trigger(&to_node(&x.trigger), &mut ab, "");
                if let Some(c) = &x.intervening_if {
                    ab.add("iif", "yes");
                    ab.feat("flt", cond_feats(&to_node(c)));
                } else {
                    ab.add("iif", "no");
                }
                if x.once_per_turn || x.do_once_per_turn || x.limit.is_some() {
                    ab.add("act", "perturn1");
                }
                zone(&format!("{:?}", x.zone), &mut ab);
                self.body(&x.body, &mut ab);
                ab
            }
            AbilityKind::Static(s) => {
                let n = to_node(&s.effect);
                let repl = var(&n) == "Replacement";
                let mut ab = Ab::new(if repl { "replacement" } else { "static" }, nested, t);
                if !s.is_cda && !repl {
                    zone(&format!("{:?}", s.zone), &mut ab);
                }
                let mut cx = Cx::default();
                if let Some(c) = &s.condition {
                    ab.add("sif", "yes");
                    if about_host(&to_node(c)) {
                        ab.doubt("sif");
                    }
                    ab.feat("flt", cond_feats(&to_node(c)));
                    cx.cond = true;
                } else {
                    ab.add("sif", "no");
                }
                if repl {
                    self.replacement(inner(&n), &cx, &mut ab);
                } else {
                    self.stat(&n, &mut ab);
                }
                ab
            }
            AbilityKind::Keyword(_) => return,
            AbilityKind::Unsupported(_) => {
                let mut ab = Ab::new("unsupported", nested, t);
                ab.doubt("eff");
                ab
            }
        };
        self.out.push(ab);
        for n in std::mem::take(&mut self.inner) {
            self.nested(&n);
        }
    }

    /// An ability met as a tree node (the AST below a static or an effect).
    fn nested(&mut self, n: &Node) {
        let t = fld(n, "text").as_str().unwrap_or("").to_string();
        let k = fld(n, "kind");
        let p = inner(k);
        let ab = match var(k) {
            "Activated" => {
                let mut ab = Ab::new("activated", true, &t);
                self.cost_node(fld(p, "cost"), &mut ab, "cost");
                restrictions(p, &mut ab);
                self.body_node(fld(p, "body"), &mut ab);
                ab
            }
            "Triggered" => {
                let mut ab = Ab::new("triggered", true, &t);
                if is_true(fld(p, "once_per_turn"))
                    || is_true(fld(p, "do_once_per_turn"))
                    || !matches!(fld(p, "limit"), Node::Unit)
                {
                    ab.add("act", "perturn1");
                }
                self.trigger(fld(p, "trigger"), &mut ab, "");
                let c = fld(p, "intervening_if");
                ab.add("iif", if matches!(c, Node::Unit) { "no" } else { "yes" });
                if !matches!(c, Node::Unit) {
                    ab.feat("flt", cond_feats(c));
                }
                self.body_node(fld(p, "body"), &mut ab);
                ab
            }
            "Static" => {
                let e = fld(p, "effect");
                let repl = var(e) == "Replacement";
                let mut ab = Ab::new(if repl { "replacement" } else { "static" }, true, &t);
                let c = fld(p, "condition");
                ab.add("sif", if matches!(c, Node::Unit) { "no" } else { "yes" });
                if about_host(c) {
                    ab.doubt("sif");
                }
                if !matches!(c, Node::Unit) {
                    ab.feat("flt", cond_feats(c));
                }
                if repl {
                    self.replacement(inner(e), &Cx::default(), &mut ab);
                } else {
                    self.stat(e, &mut ab);
                }
                ab
            }
            _ => return,
        };
        self.out.push(ab);
        for n in std::mem::take(&mut self.inner) {
            self.nested(&n);
        }
    }

    fn body(&mut self, b: &Body, ab: &mut Ab) {
        let n = to_node(b);
        self.body_node(&n, ab);
    }

    fn body_node(&mut self, b: &Node, ab: &mut Ab) {
        self.body_cx(b, &Cx::default(), ab);
    }

    fn body_cx(&mut self, b: &Node, cx: &Cx, ab: &mut Ab) {
        // "Creatures you control" noted first so that later ones don't join them: read the
        // note where it is used.
        let mut notes = Vec::new();
        b.walk(&mut |x| {
            if let Some(("Effect", "Store")) = x.variant() {
                let s = fld(x, "sel");
                if var(s) == "All" {
                    if let Some(v) = fld(x, "var").as_int() {
                        notes.push((v, s.clone()));
                    }
                }
            }
            true
        });
        let read;
        let b = if notes.is_empty() {
            b
        } else {
            read = with_notes(b, &notes);
            &read
        };
        for t in seq(fld(b, "targets")) {
            self.target(t, ab);
        }
        // "Each player may ...": the players are asked first, the instruction is for those
        // who chose to.
        let mut asked = false;
        b.walk(&mut |x| {
            asked |= x.is_variant("Effect", "Custom") && text(inner(x)) == "look: opt in";
            !asked
        });
        if asked {
            ab.doubt("may");
        }
        self.effect(fld(b, "effect"), cx, ab);
        let m = fld(b, "modal");
        if !matches!(m, Node::Unit) {
            let modes = seq(fld(m, "modes"));
            ab.add("modes", modes.len().to_string());
            for mode in modes {
                for t in seq(fld(mode, "targets")) {
                    self.target(t, ab);
                }
                self.effect(fld(mode, "effect"), cx, ab);
            }
        }
    }

    fn target(&mut self, t: &Node, ab: &mut Ab) {
        let w = fld(t, "what");
        let mut f = Feat::none();
        match var(w) {
            "AnyTarget" => f.add("any"),
            "Player" => {
                let (p, q) = pfilt(inner(w));
                f.add(if p.set.contains("opp") {
                    "p:opp"
                } else {
                    "player"
                });
                f.join(q);
            }
            "ObjectOrPlayer" => {
                f.join(filt(arg(w, 0)));
                let (p, q) = pfilt(arg(w, 1));
                f.add(if p.set.contains("opp") {
                    "p:opp"
                } else {
                    "player"
                });
                f.join(q);
            }
            "Object" | "Spell" | "Ability" | "SpellOrAbility" => f.join(filt(inner(w))),
            _ => f.open = true,
        }
        if !seq(fld(t, "distinct_from")).is_empty() {
            f.add("other");
        }
        ab.feat("flt", f.clone());
        ab.feat("tgt", f);
        let num = |k: &str| match konst(fld(t, k)) {
            Some(n) if n >= 20 => "n".to_string(),
            Some(n) => n.to_string(),
            None => "dyn".into(),
        };
        let per = !matches!(fld(t, "per_player"), Node::Unit);
        ab.add(
            "tnum",
            if per {
                "each".into()
            } else {
                format!("{}..{}", num("min"), num("max"))
            },
        );
    }

    fn cost(&mut self, c: &Cost, ab: &mut Ab, key: &str) {
        self.cost_node(&to_node(c), ab, key);
    }

    fn cost_node(&mut self, c: &Node, ab: &mut Ab, key: &str) {
        let m = fld(c, "mana");
        if !matches!(m, Node::Unit) {
            let mut generic = 0;
            let mut syms = Vec::new();
            for s in crate::forge_compare::ours::mana_symbols(m) {
                let s = s.trim_matches(['{', '}']).to_string();
                match s.parse::<i64>() {
                    Ok(n) => generic += n,
                    Err(_) => syms.push(s.replace('/', "")),
                }
            }
            ab.add(key, format!("mana:{}", facet::mana_text(generic, syms)));
        }
        for p in seq(fld(c, "parts")) {
            self.cost_part(p, ab, key);
        }
    }

    fn cost_part(&mut self, p: &Node, ab: &mut Ab, key: &str) {
        let v = var(p);
        let n = |x: &Node| match konst(x) {
            Some(n) => n.to_string(),
            None => "dyn".into(),
        };
        let cf = |ab: &mut Ab| {
            let f = filt(fld(p, "filter"));
            ab.feat("cflt", f);
        };
        let one = |s: &str| s.to_string();
        let tok = match v {
            "Tap" => one("tap"),
            "Untap" => one("untap"),
            "PayLife" => format!("life{}", n(inner(p))),
            "Loyalty" => format!("loyalty{}", inner(p).as_int().unwrap_or(0)),
            "SacrificeSelf" => one("sac-self"),
            "Sacrifice" => {
                cf(ab);
                format!("sac{}", n(fld(p, "count")))
            }
            "DiscardSelf" => one("discard-self"),
            "Discard" => {
                cf(ab);
                format!("discard{}", n(fld(p, "count")))
            }
            "DiscardHand" => one("discardhand"),
            "ExileSelf" => one("exile-self"),
            "Exile" => {
                cf(ab);
                format!("exile{}", n(fld(p, "count")))
            }
            "ReturnToHand" => {
                cf(ab);
                format!("return{}", n(fld(p, "count")))
            }
            "ReturnSelfToHand" => one("return-self"),
            "RemoveCounters" | "RemoveCountersFromAmong" | "RemoveCountersFromOne" => {
                format!("counters-{}", n(fld(p, "count")))
            }
            "AddCounters" => format!("counters+{}", n(fld(p, "count"))),
            "TapUntapped" => {
                cf(ab);
                format!("tapother{}", n(fld(p, "count")))
            }
            "PayEnergy" => format!("energy{}", n(inner(p))),
            "Mill" => format!("mill{}", n(inner(p))),
            "RevealFromHand" | "RevealSelf" => one("reveal"),
            "And" => return,
            _ => {
                ab.doubt(key);
                return;
            }
        };
        ab.add(key, tok);
    }

    /// A trigger's event (`ev`), whose (`tw`) and what its subject is (`ts`), into the
    /// ability (or into the facets of an ability it creates, with `pre` before the key).
    fn trigger(&mut self, t: &Node, ab: &mut Ab, pre: &str) {
        let k = |s: &str| format!("{pre}{s}");
        let v = var(t);
        let ev = |ab: &mut Ab, e: &str| ab.add(&k("ev"), e);
        let subj = |ab: &mut Ab, f: &Node| {
            let x = filt(f);
            if pre.is_empty() {
                ab.feat("flt", x.clone());
            }
            ab.feat(&k("ts"), x);
        };
        let tw = |ab: &mut Ab, r: &Node| ab.feat(&k("tw"), rel(r));
        match v {
            "AnyOf" => {
                for x in seq(inner(t)) {
                    self.trigger(x, ab, pre);
                }
            }
            "Batched" | "Noncombat" | "ThisTurn" | "UntilYourNextTurn" | "ForRestOfGame"
            | "ThisCombat" => {
                let i = match t.field("trigger") {
                    Some(x) => x,
                    None => inner(t),
                };
                self.trigger(i, ab, pre);
            }
            "FirstTimeEachTurn" => {
                self.trigger(inner(t), ab, pre);
            }
            "ForAsLongAs" => self.trigger(arg(t, 0), ab, pre),
            "Where" => {
                let c = cond_feats(fld(t, "cond"));
                ab.feat("flt", c);
                // Each source writes such a condition its own way (an intervening "if", the
                // trigger's own qualifier).
                ab.doubt("iif");
                // "The upkeep of enchanted creature's controller", "enchanted player casts".
                let mut whose = false;
                fld(t, "cond").walk(&mut |x| {
                    whose |= x.is_variant("Condition", "PlayerMatches")
                        && var(arg(x, 0)) != "ActivePlayer";
                    !whose
                });
                self.trigger(fld(t, "trigger"), ab, pre);
                if whose {
                    ab.doubt(&k("tw"));
                    if let Some(s) = ab.f.get_mut(&k("tw")) {
                        s.remove("any");
                    }
                }
            }
            "EntersBattlefield" => {
                ev(ab, "etb");
                subj(ab, inner(t));
            }
            "LeavesBattlefield" => {
                ev(ab, "ltb");
                subj(ab, inner(t));
            }
            "Dies" => {
                ev(ab, "dies");
                subj(ab, inner(t));
            }
            "ZoneChange" => {
                let z = |x: &str| match fld(t, x) {
                    Node::Unit => "any".to_string(),
                    z => var(z).to_lowercase(),
                };
                ev(ab, &zone_event(&z("from"), &z("to")));
                subj(ab, fld(t, "filter"));
            }
            "CastSpell" => {
                ev(ab, "cast");
                tw(ab, fld(t, "who"));
                subj(ab, fld(t, "filter"));
            }
            "NthSpellCast" => {
                ev(ab, "cast");
                tw(ab, fld(t, "who"));
                ab.doubt(&k("ts"));
            }
            "Attacks" | "AttacksAlone" | "AttacksUnblocked" => {
                ev(ab, "attacks");
                subj(ab, inner(t));
            }
            "AttacksRecipient" => {
                ev(ab, "attacks");
                subj(ab, fld(t, "attacker"));
            }
            "PlayerAttacks" => {
                ev(ab, "attacks");
                tw(ab, inner(t));
            }
            "PlayerAttacksWith" => {
                ev(ab, "attacks");
                tw(ab, fld(t, "who"));
                subj(ab, fld(t, "filter"));
            }
            "Blocks" => {
                ev(ab, "blocks");
                subj(ab, inner(t));
            }
            "BecomesBlocked" => {
                ev(ab, "blocked");
                subj(ab, inner(t));
            }
            "BlocksOrBecomesBlocked" => {
                ev(ab, "blocks");
                ev(ab, "blocked");
                subj(ab, inner(t));
            }
            "BlocksCreature" | "BlocksN" => {
                ev(ab, "blocks");
                subj(ab, fld(t, "blocker"));
                ab.feat("flt", filt(fld(t, "attacker")));
            }
            "BlockedByCreature" | "BlockedByN" => {
                ev(ab, "blocked");
                subj(ab, fld(t, "attacker"));
                ab.feat("flt", filt(fld(t, "blocker")));
            }
            "DealsDamage" => {
                let c = is_true(fld(t, "combat_only"));
                ev(ab, if c { "combatdamage" } else { "damage" });
                subj(ab, fld(t, "source"));
                let to = fld(t, "to");
                match var(to) {
                    "Any" => ab.add(&k("to"), "any"),
                    "Player" | "PlayerOrPlaneswalker" => {
                        ab.feat(&k("to"), prefix_all("p:", rel(inner(to))))
                    }
                    _ => {
                        ab.add(&k("to"), "object");
                        ab.feat("flt", filt(inner(to)));
                    }
                }
            }
            "IsDealtDamage" | "DealtExcessDamage" => {
                ev(ab, "dealtdamage");
                subj(ab, fld(t, "filter"));
            }
            "PlayerDealtDamage" => {
                ev(ab, "dealtdamage");
                tw(ab, fld(t, "who"));
            }
            "BeginningOf" => {
                let s = var(fld(t, "step"));
                ev(ab, &format!("step:{}", step(s)));
                tw(ab, fld(t, "whose"));
            }
            "Draws" => {
                ev(ab, "draw");
                tw(ab, fld(t, "who"));
            }
            "Discards" => {
                ev(ab, "discard");
                tw(ab, fld(t, "who"));
                subj(ab, fld(t, "filter"));
            }
            "GainsLife" | "LosesLife" => {
                ev(
                    ab,
                    if v == "GainsLife" {
                        "gainlife"
                    } else {
                        "loselife"
                    },
                );
                tw(ab, fld(t, "who"));
            }
            "CountersPut" | "CounterThreshold" => {
                ev(ab, "counters+");
                subj(ab, fld(t, "filter"));
            }
            "CountersPutBy" => {
                ev(ab, "counters+");
                tw(ab, fld(t, "who"));
                ab.feat("flt", filt(fld(t, "on_objects")));
                ab.doubt(&k("ts"));
            }
            "CountersRemoved" => {
                ev(ab, "counters-");
                subj(ab, fld(t, "filter"));
            }
            "BecomesTapped" => {
                ev(ab, "tapped");
                subj(ab, inner(t));
            }
            "BecomesUntapped" => {
                ev(ab, "untapped");
                subj(ab, inner(t));
            }
            "TappedForMana" => {
                ev(ab, "tapmana");
                // Only its controller taps a permanent for mana: "whenever you tap a land".
                let mine = filt(fld(t, "filter")).set.contains("ctrl:you");
                if mine && var(fld(t, "who")) == "Any" {
                    ab.add(&k("tw"), "you");
                } else {
                    tw(ab, fld(t, "who"));
                }
                subj(ab, fld(t, "filter"));
            }
            "TappedForManaOfType" => {
                ev(ab, "tapmana");
                subj(ab, fld(t, "filter"));
            }
            "BecomesTarget" => {
                ev(ab, "target");
                tw(ab, fld(t, "by"));
                subj(ab, fld(t, "filter"));
            }
            "Sacrificed" | "YouSacrifice" => {
                ev(ab, "sacrificed");
                if v == "YouSacrifice" {
                    ab.add(&k("tw"), "you");
                }
                subj(ab, inner(t));
            }
            "LandPlayed" => {
                ev(ab, "playland");
                tw(ab, fld(t, "who"));
                subj(ab, fld(t, "filter"));
            }
            "Cycled" => {
                ev(ab, "cycled");
                tw(ab, fld(t, "who"));
                subj(ab, fld(t, "filter"));
            }
            "TurnedFaceUp" => {
                ev(ab, "faceup");
                subj(ab, inner(t));
            }
            "Transforms" => {
                ev(ab, "transforms");
                subj(ab, inner(t));
            }
            "AbilityActivated" => {
                ev(ab, "activated");
                tw(ab, fld(t, "who"));
                ab.doubt(&k("ts"));
            }
            "State" | "StateOf" => {
                ev(ab, "state");
                if v == "State" {
                    ab.feat("flt", cond_feats(inner(t)));
                } else {
                    ab.feat("flt", filt(inner(t)));
                }
            }
            "Custom" if text(inner(t)).starts_with("chapter:") => ev(ab, "chapter"),
            _ => {
                ab.doubt(&k("ev"));
                ab.doubt(&k("tw"));
                ab.doubt(&k("ts"));
                ab.doubt("flt");
                ab.add("?", format!("T:{v}"));
            }
        }
    }

    fn effect(&mut self, n: &Node, cx: &Cx, ab: &mut Ab) {
        let v = var(n);
        if matches!(n, Node::Unit) || SILENT.contains(&v) {
            // "Choose a creature you control", "where X is the number of Elves".
            match v {
                "Store" => {
                    let s = fld(n, "sel");
                    if matches!(var(s), "Choose" | "AtRandom" | "All") {
                        ab.feat("flt", sel_feats(s));
                    }
                }
                "StoreValue" => ab.feat("flt", value_feats(fld(n, "value"))),
                _ => {}
            }
            return;
        }
        if let Some((_, kind, w, o, a)) = SIMPLE.iter().find(|s| s.0 == v) {
            let wf = (!w.is_empty()).then(|| who(fld(n, w)));
            let of = (!o.is_empty()).then(|| {
                let s = fld(n, o);
                ab.feat("flt", sel_feats(s));
                sel(s)
            });
            if !w.is_empty() {
                ab.feat("flt", who_feats(fld(n, w)));
            }
            let am = (!a.is_empty()).then(|| {
                if *kind != "counters-" {
                    ab.feat("flt", value_feats(fld(n, a)));
                }
                amt(fld(n, a))
            });
            ab.eff(cx, kind, wf, of, am);
            match v {
                "Sacrifice" | "Discard" => ab.feat("flt", filt(fld(n, "filter"))),
                "GainControl" => self.dur(fld(n, "duration"), ab),
                "CreateToken" | "CreateTokenWithPT" | "CreateTokenAttached" => {
                    self.token(fld(n, "spec"), ab)
                }
                "CreateEmblem" => {
                    for a in seq(fld(n, "abilities")) {
                        self.inner_ability(a);
                    }
                }
                _ => {}
            }
            // Further instructions inside ("when that creature regenerates this way").
            for k in ["then", "at_start"] {
                if let Some(x) = n.field(k) {
                    self.effect(x, cx, ab);
                }
            }
            return;
        }
        match v {
            "Seq" => {
                for x in seq(inner(n)) {
                    self.effect(x, cx, ab);
                }
            }
            "If" => {
                let c = fld(n, "cond");
                let mut cx2 = cx.clone();
                if matches!(
                    var(c),
                    "PrevHappened" | "PrevChosen" | "PrevAffectedAny" | "PutThisWay"
                ) {
                    // "If you do": depends on the optional instruction before it.
                    cx2.may = true;
                } else if var(c) == "Not"
                    && matches!(
                        var(inner(c)),
                        "PrevHappened" | "PrevChosen" | "PrevAffectedAny" | "PutThisWay"
                    )
                {
                    // "If you don't".
                    ab.doubt("may");
                } else if mentions_note(c) {
                    // "If one is still there", "if it was moved": our bookkeeping, or a
                    // condition on what an earlier instruction did.
                    ab.doubt("may");
                    ab.feat("flt", cond_feats(c));
                } else {
                    cx2.cond = true;
                    ab.feat("flt", cond_feats(c));
                }
                self.effect(fld(n, "then"), &cx2, ab);
                self.effect(fld(n, "otherwise"), &cx2, ab);
            }
            "May" => {
                let mut cx2 = cx.clone();
                cx2.may = true;
                ab.feat("mayby", sub_who(who(fld(n, "who")), cx));
                self.effect(fld(n, "effect"), &cx2, ab);
            }
            "PayOptional" => {
                let w = sub_who(who(fld(n, "who")), cx);
                ab.feat("payer", w);
                self.cost_node(fld(n, "cost"), ab, "pay");
                let mut cx2 = cx.clone();
                cx2.may = true;
                self.effect(fld(n, "then"), &cx2, ab);
                let mut cx3 = cx.clone();
                cx3.may = cx.may;
                self.effect(fld(n, "otherwise"), &cx3, ab);
            }
            "PayAnyNumberOfTimes" => self.cost_node(fld(n, "cost"), ab, "pay"),
            "ForEach" => {
                ab.feat("flt", sel_feats(fld(n, "sel")));
                let mut cx2 = cx.clone();
                cx2.many = true;
                self.effect(fld(n, "effect"), &cx2, ab);
            }
            "ForEachPlayer" | "AsPlayer" => {
                let mut cx2 = cx.clone();
                let w = sub_who(who(fld(n, "who")), cx);
                ab.feat("flt", who_feats(fld(n, "who")));
                cx2.who = if w.open || w.set.len() != 1 {
                    Some("?".into())
                } else {
                    w.set.into_iter().next()
                };
                cx2.iter_only = v == "ForEachPlayer";
                // "Each opponent loses 2 life" is no loop to the other sources, "for each
                // opponent, create a token" is.
                cx2.many |= v == "ForEachPlayer" && var(fld(n, "effect")) != "AsPlayer";
                let mut inner = Ab::default();
                self.effect(fld(n, "effect"), &cx2, &mut inner);
                let w = cx2.who.filter(|w| v == "AsPlayer" && w != "?");
                ab.absorb(inner, w.as_deref());
            }
            "InTurnOrder" => {
                let (w, f) = pfilt(fld(n, "who"));
                ab.feat("flt", f);
                let mut cx2 = cx.clone();
                cx2.who = Some(match w.set.iter().next().map(String::as_str) {
                    Some("any") | None => "each".into(),
                    Some(x) => x.to_string(),
                });
                self.effect(fld(n, "effect"), &cx2, ab);
            }
            "Repeat" => {
                ab.feat("flt", value_feats(fld(n, "times")));
                let mut cx2 = cx.clone();
                cx2.many = true;
                self.effect(fld(n, "effect"), &cx2, ab);
            }
            "OneMove" | "PersistentMana" | "CombatMana" | "OnEntry" => {
                self.effect(inner(n), cx, ab)
            }
            "RepeatProcess" => self.effect(fld(n, "body"), cx, ab),
            "TokensEnterWithCounters"
            | "TokensEnterAttached"
            | "TokensJoinCombat"
            | "WithPlayTerms" => self.effect(fld(n, "effect"), cx, ab),
            "SelfReplace" => {
                self.effect(fld(n, "effect"), cx, ab);
                self.replacement(fld(n, "replacement"), cx, ab);
            }
            "ChooseOne" => {
                for o in seq(fld(n, "options")) {
                    if let Some(x) = seq(o).get(1) {
                        self.effect(x, cx, ab);
                    }
                }
            }
            "Move" => {
                let to = fld(n, "to");
                let k = dest_kind(var(fld(to, "zone")));
                let s = fld(n, "what");
                ab.feat("flt", sel_feats(s));
                ab.eff(cx, k, None, Some(sel(s)), None);
                if k == "tobf" {
                    if let c @ Node::Variant { .. } = fld(to, "controller") {
                        ab.feat("under", who(c));
                    }
                }
            }
            "Search" | "SearchCards" => {
                let p = if v == "Search" { n } else { inner(n) };
                let mut f = Feat::none();
                p.walk(&mut |x| {
                    if let Some(("Filter", _)) = x.variant() {
                        f.join(filt(x));
                        return false;
                    }
                    true
                });
                f.set.remove("other");
                ab.feat("flt", f);
                ab.eff(cx, "search", Some(who(fld(p, "who"))), None, None);
                for k in ["tohand", "tobf", "togy", "exile", "tolib", "reveal"] {
                    ab.doubt(&format!("eff:{k}"));
                }
            }
            "Dig" | "DigStep" | "RevealUntil" => {
                let mut f = Feat::none();
                n.walk(&mut |x| {
                    if let Some(("Filter", _)) = x.variant() {
                        f.join(filt(x));
                        return false;
                    }
                    true
                });
                ab.feat("flt", f);
                ab.add("eff", "look");
                for k in ["tohand", "tobf", "togy", "exile", "tolib", "reveal", "look"] {
                    ab.doubt(&format!("eff:{k}"));
                }
            }
            "DealDividedDamage" => ab.eff(cx, "damage", None, Some(Feat::one("target")), None),
            "DealDamageDividedAmong" => {
                ab.eff(cx, "damage", None, Some(sel(fld(n, "among"))), None)
            }
            "Fight" => ab.eff(cx, "fight", None, None, None),
            "Attach" => ab.eff(cx, "attach", None, None, None),
            "Unattach" => ab.eff(cx, "unattach", None, None, None),
            "DistributeCounters" | "CountersFromAmong" | "PutCountersOf" => {
                ab.eff(cx, "counters+", None, Some(sel(fld(n, "among"))), None)
            }
            "MoveCounters" => ab.eff(cx, "movecounters", None, None, None),
            "Modify" => {
                let s = fld(n, "what");
                ab.feat("flt", sel_feats(s));
                let o = sel(s);
                self.mods(seq(fld(n, "mods")), &o, cx, ab);
                self.dur(fld(n, "duration"), ab);
            }
            "AddRestriction" => {
                self.restriction(fld(n, "restriction"), cx, ab);
                self.dur(fld(n, "duration"), ab);
            }
            "AddReplacement" => {
                self.replacement(fld(n, "def"), cx, ab);
                self.dur(fld(n, "duration"), ab);
            }
            "AddPlayerEffect" => {
                let e = fld(n, "effect");
                self.player_mod(e, who(fld(n, "who")), cx, ab);
                self.dur(fld(n, "duration"), ab);
            }
            "ExchangeControl" => ab.eff(cx, "exchangecontrol", None, None, None),
            "BecomeCopy" | "BecomeCopyExcept" => {
                ab.eff(cx, "becomecopy", None, Some(sel(fld(n, "what"))), None);
                self.dur(fld(n, "duration"), ab);
            }
            "AddMana" | "AddManaWithSpentTrigger" => {
                if v == "AddMana" {
                    ab.eff(cx, "mana", Some(who(fld(n, "who"))), None, None);
                } else {
                    self.effect(fld(n, "add"), cx, ab);
                }
            }
            "ExtraCombat" => ab.eff(cx, "extracombat", None, None, None),
            "AddTurnParts" => {
                ab.eff(cx, "extracombat", None, None, None);
                ab.doubt("eff:extracombat");
            }
            "Skip" => ab.eff(cx, "skip", Some(who(fld(n, "who"))), None, None),
            "DelayedTrigger" => {
                let mut cx2 = cx.clone();
                cx2.later = true;
                self.trigger(fld(n, "trigger"), ab, "d-");
                self.body_cx(fld(n, "body"), &cx2, ab);
                ab.doubt("dur");
            }
            "AtNext" => {
                let mut cx2 = cx.clone();
                cx2.later = true;
                ab.add("d-ev", format!("step:{}", step(var(fld(n, "step")))));
                self.effect(fld(n, "effect"), &cx2, ab);
            }
            "DuringNext" => {
                self.effect(fld(n, "effect"), cx, ab);
                ab.doubt("dur");
            }
            "Reflexive" => {
                let mut cx2 = cx.clone();
                cx2.may = true;
                self.body_cx(fld(n, "body"), &cx2, ab);
            }
            "CastCard" | "PlayCard" | "GrantPlayPermission" => {
                let mut cx2 = cx.clone();
                cx2.may = true;
                ab.eff(
                    &cx2,
                    "play",
                    Some(who(fld(n, "who"))),
                    Some(sel(fld(n, "what"))),
                    None,
                );
                ab.add("free", if is_true(fld(n, "free")) { "yes" } else { "no" });
                if v == "GrantPlayPermission" {
                    self.dur(fld(n, "duration"), ab);
                }
            }
            "PreventDamage" | "PreventDividedDamage" => {
                ab.eff(cx, "prevent", None, None, None);
                ab.doubt("dur");
                if let Some(x) = n.field("then") {
                    self.effect(x, cx, ab);
                }
            }
            "KeywordAction" | "KeywordActionEx" => {
                let p = if v == "KeywordAction" { n } else { inner(n) };
                let a = var(fld(p, "action")).to_lowercase();
                let k = match a.as_str() {
                    "theringtemptsyou" => "ringtempts".to_string(),
                    "convert" => "transform".into(),
                    "?" => {
                        ab.eff_unknown("E:KeywordActionEx");
                        return;
                    }
                    a => a.to_string(),
                };
                ab.eff(cx, &k, None, None, None);
            }
            "ExileUntil" => {
                let s = fld(n, "what");
                ab.feat("flt", sel_feats(s));
                ab.eff(cx, "exile", None, Some(sel(s)), None);
                ab.add("dur", "whilesource");
            }
            "PhaseOutUntil" => ab.eff(cx, "phaseout", None, Some(sel(fld(n, "what"))), None),
            "EnterTapped" => ab.eff(cx, "etapped", None, None, None),
            "EnterWithCounters" => {
                ab.feat("flt", value_feats(fld(n, "n")));
                ab.eff(cx, "ecounters", None, None, Some(amt(fld(n, "n"))));
            }
            _ => {
                ab.eff_unknown(&format!("E:{v}"));
                ab.doubt("flt");
                // Still read the instructions inside, so that what they do is known.
                n.walk(&mut |x| {
                    if std::ptr::eq(x, n) {
                        return true;
                    }
                    if let Some(("Effect", _)) = x.variant() {
                        self.effect(x, cx, ab);
                        return false;
                    }
                    !matches!(
                        x,
                        Node::Struct {
                            ty: "AbilityDef",
                            ..
                        }
                    )
                });
            }
        }
    }

    fn inner_ability(&mut self, a: &Node) {
        let mut found = Vec::new();
        a.walk(&mut |x| {
            if let Node::Struct {
                ty: "AbilityDef", ..
            } = x
            {
                found.push(x.clone());
                return false;
            }
            true
        });
        self.inner.extend(found);
    }

    fn token(&mut self, spec: &Node, ab: &mut Ab) {
        for a in seq(fld(spec, "abilities")) {
            match keyword(a) {
                Some(k) => ab.add("tkw", k),
                None => self.inner_ability(a),
            }
        }
        let pt = |k: &str| fld(spec, k).as_int();
        if let (Some(p), Some(t)) = (pt("power"), pt("toughness")) {
            ab.add("tpt", format!("{p}/{t}"));
        }
    }

    fn dur(&mut self, d: &Node, ab: &mut Ab) {
        if let Some(t) = duration(d) {
            if t == "other" {
                ab.doubt("dur");
            } else {
                ab.add("dur", t);
            }
        }
    }

    fn mods(&mut self, mods: &[Node], obj: &Feat, cx: &Cx, ab: &mut Ab) {
        for m in mods {
            let v = var(m);
            let o = Some(obj.clone());
            match v {
                "ModifyPT" => {
                    ab.feat("flt", value_feats(arg(m, 0)));
                    ab.feat("flt", value_feats(arg(m, 1)));
                    ab.add("pt", pt_text(per_each(arg(m, 0)), per_each(arg(m, 1))));
                    ab.eff(cx, "pump", None, o, None);
                }
                "SetPT" | "CdaPT" => {
                    let val = |x: &Node| match x {
                        Node::Unit => None,
                        x => Some(x.clone()),
                    };
                    for i in [0, 1] {
                        if let Some(x) = val(arg(m, i)) {
                            ab.feat("flt", value_feats(&x));
                        }
                    }
                    ab.eff(cx, "setpt", None, o, None);
                }
                "SwitchPT" => ab.eff(cx, "switchpt", None, o, None),
                "AddKeyword" | "AddKeywordX" | "AddKeywordOwnCost" => {
                    match keyword(m) {
                        Some(k) => ab.add("kw", k),
                        None => ab.doubt("kw"),
                    }
                    ab.eff(cx, "grant", None, o, None);
                }
                "AddAbility" => match keyword(inner(m)) {
                    Some(k) => {
                        ab.add("kw", k);
                        ab.eff(cx, "grant", None, o, None);
                    }
                    None => {
                        self.inner_ability(m);
                        ab.eff(cx, "grantability", None, o, None);
                    }
                },
                "RemoveKeyword" | "LoseKeyword" | "LoseKeywordWithQuality" => {
                    let mut k = None;
                    m.walk(&mut |x| {
                        if let Some(("KeywordKind", n)) = x.variant() {
                            k.get_or_insert(facet::kw(n));
                        }
                        k.is_none()
                    });
                    match k {
                        Some(k) => ab.add("lose", k),
                        None => ab.doubt("lose"),
                    }
                    ab.eff(cx, "losekw", None, o, None);
                }
                "CantHaveKeyword" => ab.doubt("eff"),
                "RemoveAllAbilities" => ab.eff(cx, "loseall", None, o, None),
                "AddTypes"
                | "AddSubtypes"
                | "SetTypes"
                | "SetSubtypes"
                | "RemoveTypes"
                | "AddSupertypes"
                | "RemoveSupertypes"
                | "RemoveSubtypes"
                | "AllCreatureTypes"
                | "RemoveAllCreatureTypes"
                | "SetBasicLandType"
                | "AddChosenType"
                | "SetChosenBasicLandType"
                | "CreatureTypesOf" => ab.eff(cx, "types", None, o, None),
                "SetColors"
                | "AddColors"
                | "SetChosenColor"
                | "SetChosenColors"
                | "AddChosenColor"
                | "SetLinkedChosenColor" => ab.eff(cx, "color", None, o, None),
                "SetController" => {
                    ab.eff(cx, "gaincontrol", Some(who(inner(m))), o, None);
                }
                "CopyOf" => ab.eff(cx, "becomecopy", None, o, None),
                _ => {
                    ab.eff_unknown(&format!("M:{v}"));
                    ab.doubt("flt");
                }
            }
        }
    }

    fn player_mod(&mut self, e: &Node, w: Feat, cx: &Cx, ab: &mut Ab) {
        match var(e) {
            "MaxHandSize" | "HandSizeDelta" => ab.eff(cx, "handsize", Some(w), None, None),
            "AdditionalLandPlays" => ab.eff(cx, "landplays", Some(w), None, None),
            "Hexproof" | "HexproofFrom" | "Shroud" | "ProtectionFrom" => {
                ab.doubt("kw");
                ab.eff(cx, "playerkw", Some(w), None, None)
            }
            x => {
                ab.eff_unknown(&format!("P:{x}"));
                ab.doubt("flt");
            }
        }
    }

    fn restriction(&mut self, r: &Node, cx: &Cx, ab: &mut Ab) {
        let v = var(r);
        // (ours, kind, the field with the restricted object)
        const T: &[(&str, &str, &str)] = &[
            ("CantAttack", "cantattack", ""),
            ("CantBlock", "cantblock", ""),
            ("CantAttackPlayer", "cantattack", "attackers"),
            ("MustAttack", "mustattack", ""),
            ("MustAttackPlayer", "mustattack", "attackers"),
            ("MustBlock", "mustblock", ""),
            ("MustBlockAttacker", "mustblock", "blocker"),
            ("MustBeBlocked", "mustbeblocked", ""),
            ("MustBeBlockedByAll", "mustbeblocked", ""),
            ("CantBeBlocked", "unblockable", ""),
            ("CantBeBlockedBy", "unblockable", "attacker"),
            ("MinBlockers", "unblockable", "attacker"),
            ("MaxBlockedBy", "unblockable", "attacker"),
            ("CanBlockOnly", "cantblock", "blocker"),
            ("DoesntUntap", "cantuntap", ""),
            ("CantBeCountered", "uncounterable", ""),
            ("AttackDespiteDefender", "attackdefender", ""),
            ("AssignsNoCombatDamage", "nocombatdamage", ""),
            ("ExtraBlocks", "extrablocks", "blocker"),
            ("Goaded", "goad", ""),
            ("CantBeSacrificed", "cantsacrifice", ""),
        ];
        if v == "CantAttackOrBlock" {
            let f = inner(r);
            let o = self.restricted(f, ab);
            ab.eff(cx, "cantattack", None, Some(o.clone()), None);
            ab.eff(cx, "cantblock", None, Some(o), None);
            return;
        }
        if let Some((_, k, fl)) = T.iter().find(|t| t.0 == v) {
            let f = if fl.is_empty() { inner(r) } else { fld(r, fl) };
            let o = self.restricted(f, ab);
            ab.eff(cx, k, None, Some(o), None);
            for other in ["blocker", "attackers", "attacker"] {
                if other != *fl {
                    if let Some(x) = r.field(other) {
                        // "Can block only creatures with flying": can't block the others.
                        let f = filt(x);
                        let only = v == "CanBlockOnly";
                        ab.feat("flt", if only { f.negated() } else { f });
                    }
                }
            }
            return;
        }
        let p = |k: &str| pfilt(fld(r, k));
        match v {
            "CantCast" => {
                let (w, f) = p("who");
                ab.feat("flt", f);
                ab.feat("flt", filt(fld(r, "what")));
                ab.eff(cx, "cantcast", Some(all(w)), None, None);
            }
            "CantActivate" => {
                let (w, f) = p("who");
                ab.feat("flt", f);
                ab.feat("flt", filt(fld(r, "sources")));
                let _ = w;
                ab.eff(cx, "cantactivate", None, None, None);
            }
            "CantGainLife" => {
                let (w, f) = pfilt(inner(r));
                ab.feat("flt", f);
                ab.eff(cx, "cantgainlife", Some(all(w)), None, None);
            }
            _ => {
                ab.eff_unknown(&format!("R:{v}"));
                ab.doubt("flt");
            }
        }
    }

    fn restricted(&mut self, f: &Node, ab: &mut Ab) -> Feat {
        let fe = filt(f);
        let o = filter_role(f, &fe);
        if o.set.contains("each") {
            ab.feat("flt", fe);
        }
        o
    }

    fn stat(&mut self, n: &Node, ab: &mut Ab) {
        let cx = Cx::default();
        match var(n) {
            "Continuous" => {
                let f = fld(n, "affected");
                let fe = filt(f);
                let o = filter_role(f, &fe);
                if o.set.contains("each") {
                    ab.feat("flt", fe);
                }
                self.mods(seq(fld(n, "mods")), &o, &cx, ab);
            }
            "Restriction" => {
                // "Can't attack unless defending player ...": part of the restriction.
                ab.doubt("sif");
                self.restriction(inner(n), &cx, ab);
            }
            "PlayerEffect" => {
                let (w, f) = pfilt(fld(n, "affected"));
                ab.feat("flt", f);
                self.player_mod(fld(n, "effect"), all(w), &cx, ab);
            }
            "AdditionalLandPlays" => {
                ab.eff(&cx, "landplays", Some(all(rel(arg(n, 0)))), None, None)
            }
            "CostModifier" => {
                ab.doubt("sif");
                let p = inner(n);
                let t = fld(p, "applies_to");
                let c = var(fld(p, "change"));
                if c.contains("AdditionalCost") || c.contains("Alternative") {
                    ab.eff(&cx, "altcost", None, None, None);
                    ab.doubt("eff");
                    ab.doubt("flt");
                } else {
                    ab.eff(&cx, "costmod", None, None, None);
                    match var(t) {
                        "ThisSpell" => {}
                        "Spells" | "Abilities" => ab.feat("flt", filt(inner(t))),
                        _ => ab.doubt("flt"),
                    }
                    ab.feat("flt", prefix("ctrl:", rel(fld(p, "who"))));
                    fld(p, "change").walk(&mut |x| {
                        if let Some(("Value", _)) = x.variant() {
                            ab.feat("flt", value_feats(x));
                            return false;
                        }
                        true
                    });
                }
            }
            v => {
                ab.eff_unknown(&format!("S:{v}"));
                ab.doubt("flt");
            }
        }
    }

    fn replacement(&mut self, d: &Node, cx: &Cx, ab: &mut Ab) {
        let mut ev = fld(d, "event");
        while var(ev) == "Where" {
            ab.feat("flt", cond_feats(fld(ev, "cond")));
            ev = fld(ev, "event");
        }
        let e = var(ev);
        let (tok, fs): (&str, Vec<&Node>) = match e {
            "EntersBattlefield" => ("r:enter", vec![inner(ev)]),
            "ZoneChange" => {
                let t = var(fld(ev, "to"));
                (
                    if t == "Battlefield" {
                        "r:enter"
                    } else {
                        "r:move"
                    },
                    vec![fld(ev, "filter")],
                )
            }
            "Dies" => ("r:move", vec![inner(ev)]),
            "Draw" | "DrawCards" => ("r:draw", vec![]),
            "Damage" | "NoncombatDamage" => {
                ("r:damage", vec![fld(ev, "source"), fld(ev, "to_objects")])
            }
            "GainLife" => ("r:gainlife", vec![]),
            "PutCounters" | "PutCountersMatching" => ("r:counters", vec![fld(ev, "on_objects")]),
            "CreateTokens"
            | "CreateTokensByEffect"
            | "CreateTokensMatching"
            | "TokensCreatedBy" => ("r:token", vec![]),
            "Destroy" => ("r:destroy", vec![inner(ev)]),
            _ => ("", vec![]),
        };
        if tok.is_empty() {
            ab.doubt("rev");
            ab.doubt("flt");
        } else {
            ab.add("rev", tok);
        }
        for f in fs {
            if !matches!(f, Node::Unit) {
                let x = filt(f);
                ab.feat("flt", x);
            }
        }
        let mut cx = cx.clone();
        if is_true(fld(d, "optional")) {
            cx.may = true;
        }
        self.repl_action(fld(d, "action"), &cx, ab);
    }

    fn repl_action(&mut self, a: &Node, cx: &Cx, ab: &mut Ab) {
        match var(a) {
            "EnterTapped" => ab.eff(cx, "etapped", None, None, None),
            "EnterWithCounters" => {
                ab.feat("flt", value_feats(arg(a, 1)));
                ab.eff(cx, "ecounters", None, None, Some(amt(arg(a, 1))));
            }
            "AsEnters" | "Instead" | "Also" | "AlsoFirst" => self.effect(inner(a), cx, ab),
            "EnterAsCopy" => {
                let mut c = cx.clone();
                c.may |= is_true(fld(a, "optional"));
                ab.feat("flt", filt(fld(a, "filter")));
                ab.eff(&c, "ecopy", None, None, None);
            }
            "MoveInstead" | "RevealAndMoveInstead" => {
                let k = dest_kind(var(fld(inner(a), "zone")));
                ab.eff(cx, k, None, None, None);
            }
            "Prevent" | "PreventAmount" | "PreventPerSource" | "PreventPortion" => {
                ab.eff(cx, "prevent", None, None, None)
            }
            "PreventAndThen" => {
                ab.eff(cx, "prevent", None, None, None);
                self.effect(arg(a, 1), cx, ab);
            }
            "Multiply" => ab.eff(cx, "multiply", None, None, None),
            "Add" => ab.eff(cx, "plus", None, None, None),
            "Regenerate" => ab.eff(cx, "regenerate", None, None, None),
            "Redirect" | "RedirectNext" => ab.eff(cx, "redirect", None, None, None),
            "Then" => {
                self.repl_action(arg(a, 0), cx, ab);
                self.effect(arg(a, 1), cx, ab);
            }
            v => ab.eff_unknown(&format!("RA:{v}")),
        }
    }
}

/// "An enclosing subject is the player" for a who read on its own.
fn sub_who(mut w: Feat, cx: &Cx) -> Feat {
    if let Some(by) = &cx.who {
        if w.set.remove("iter") || !cx.iter_only && w.set.remove("you") {
            if by == "?" {
                w.open = true;
            } else {
                w.add(by.clone());
            }
        }
    }
    w
}

fn all(mut w: Feat) -> Feat {
    if w.set.remove("any") || w.set.is_empty() {
        w.add("each");
    }
    w
}

fn prefix_all(p: &str, f: Feat) -> Feat {
    Feat {
        set: f.set.into_iter().map(|s| format!("{p}{s}")).collect(),
        open: f.open,
    }
}

pub(super) fn pt_text(p: Option<i64>, t: Option<i64>) -> String {
    let s = |x: Option<i64>| match x {
        Some(n) => format!("{n:+}"),
        None => "?".into(),
    };
    format!("{}/{}", s(p), s(t))
}

pub(super) fn step(s: &str) -> &'static str {
    match s.to_lowercase().as_str() {
        "upkeep" => "upkeep",
        "draw" | "drawstep" => "draw",
        "end" | "endstep" => "end",
        "precombatmain" | "main1" => "main1",
        "postcombatmain" | "main2" => "main2",
        "beginningofcombat" | "begincombat" => "combat",
        "endofcombat" | "endcombat" => "endcombat",
        "cleanup" => "cleanup",
        "untap" => "untap",
        _ => "other",
    }
}

pub(super) fn zone_event(from: &str, to: &str) -> String {
    match (from, to) {
        (_, "battlefield") => "etb".into(),
        ("battlefield", "graveyard") => "dies".into(),
        ("battlefield", "any") => "ltb".into(),
        _ => format!("zone:{from}>{to}"),
    }
}

/// The keyword an ability or a modification is, if it is one.
fn keyword(n: &Node) -> Option<String> {
    let mut out = None;
    let mut other = false;
    n.walk(&mut |x| {
        if out.is_some() || other {
            return false;
        }
        if let Node::Struct { ty: "Keyword", .. } = x {
            out = x
                .field("kind")
                .and_then(Node::variant)
                .map(|(_, k)| facet::kw(k));
            return false;
        }
        if let Some(("AbilityKind", k)) = x.variant() {
            if k != "Keyword" {
                other = true;
                return false;
            }
        }
        true
    });
    out
}

fn zone(z: &str, ab: &mut Ab) {
    let z = z.to_lowercase();
    if z == "anywhere" {
        ab.doubt("zone");
    } else if z != "battlefield" {
        ab.add("zone", z);
    } else {
        ab.add("zone", "battlefield");
    }
}
