//! `referent-sweep`: who acts, who chooses, who pays, and from which zone, in every
//! compiled ability (`docs/agents/reports/referent-sweep-1.md`).
//!
//! * `referent-sweep --dump-ast OUT.jsonl` — every card's compiled abilities as JSON, one
//!   line per face (`{"card", "face", "abilities", "unsupported", "manual"}`), with the
//!   process-wide ability uids left out, for a whole-pool AST diff before and after a
//!   compiler change (`diff <(sort before) <(sort after)`).
//! * `referent-sweep --report OUT.tsv [--summary] [--card NAME]` — one row per player or
//!   zone referent phrase of the Oracle text of every compiled ability (of the cards
//!   `card-coverage` counts with every ability compiled), with the referents the compiled
//!   ability holds (`PlayerRef` values with their AST paths, or the ability's function
//!   zone) and the result of the mechanical checks of its class:
//!   - `other`: "each other player", "each other opponent", "other players", "each player
//!     other than": the excluded player against the nearest player noun phrase before it
//!     (CR 608.2c; the controller only when that is "you", CR 109.5);
//!   - `anaphor`: "that player", "they", "their", "its controller", "its owner", "[that
//!     object]'s controller/owner", "defending player", "the chosen player", "target
//!     player's": that some referent of the right kind is there; that a trigger's "that
//!     player" of "an opponent controls" is fixed as it triggered and "its controller" is
//!     read as it resolves (`that-opponent-fixed-as-it-triggers`); that the loop variable
//!     (`Iterated`) is only used inside a construct iterating over players;
//!   - `payer`: "unless [someone] pays", "[someone] may", "[someone] chooses": the payer or
//!     chooser against the subject (CR 118.12a);
//!   - `activator`: abilities any player, or only opponents, may activate (CR 602.2,
//!     109.5: "you" is the activating player);
//!   - `zone`: the zone each ability functions from against the zone phrases of its text
//!     (CR 113.6 and subrules).
//!
//!   A row's `flag` names the check that failed (empty: none did). `--summary` prints per
//!   class the rows, the flagged rows and the flags.

use crate::forge_compare::tree::{to_node, Node};
use mtg_engine::ability::{AbilityDef, AbilityKind};
use mtg_engine::card::CardDef;
use regex::Regex;
use serde_json::Value as Json;
use std::collections::{BTreeMap, HashSet};
use std::io::Write;
use std::sync::OnceLock;

/// Every card the data has, compiled, each name once: the card, where a token, an emblem or an
/// art card has the same name.
pub fn all_defs() -> Vec<CardDef> {
    let mut seen = HashSet::new();
    let (cards, others): (Vec<_>, Vec<_>) =
        mtg_data::cards().iter().partition(|c| c.is_playable_card());
    (cards.into_iter().chain(others))
        .filter(|c| seen.insert(c.name.to_lowercase()))
        .map(CardDef::from_scryfall)
        .collect()
}

/// `v` without any `"uid"` field (they come from a process-wide counter).
fn strip_uids(v: &mut Json) {
    match v {
        Json::Object(m) => {
            m.remove("uid");
            for x in m.values_mut() {
                strip_uids(x);
            }
        }
        Json::Array(a) => a.iter_mut().for_each(strip_uids),
        _ => {}
    }
}

/// One JSON line per face of `def`.
pub fn dump_lines(def: &CardDef) -> Vec<String> {
    def.faces
        .iter()
        .map(|f| {
            let mut abilities = serde_json::to_value(&f.chars.abilities).unwrap_or(Json::Null);
            strip_uids(&mut abilities);
            serde_json::json!({
                "card": def.name.as_str(),
                "face": f.chars.name.as_str(),
                "abilities": abilities,
                "unsupported": f.unsupported,
                "manual": f.manual,
            })
            .to_string()
        })
        .collect()
}

fn dump_ast(path: &str) {
    let defs = all_defs();
    let mut out = std::io::BufWriter::new(std::fs::File::create(path).unwrap_or_else(|e| {
        eprintln!("referent-sweep: can't write {path}: {e}");
        std::process::exit(1)
    }));
    let mut n = 0;
    for d in &defs {
        for l in dump_lines(d) {
            let _ = writeln!(out, "{l}");
            n += 1;
        }
    }
    eprintln!("{n} faces of {} cards written to {path}", defs.len());
}

// ---------------------------------------------------------------------------------------
// The compiled referents of an ability.

/// A `PlayerRef` value in a compiled ability.
#[derive(Clone, Debug)]
pub struct PlayerNode {
    /// `PlayerRef`, or `PlayerRel` / `PlayerFilter` (relations and filters naming players:
    /// "a creature that player controls").
    pub ty: &'static str,
    /// Where: the variants and fields from the ability's kind down to it.
    pub path: String,
    /// The variant ("TriggerPlayer", "ControllerOf", ...).
    pub variant: &'static str,
    /// The value, compactly written ("ControllerOf(TriggerObject)").
    pub value: String,
    /// Whether a construct above it iterates over players (so `Iterated` names one).
    pub in_loop: bool,
}

/// A compact rendering of a node: variants with their payloads, structs by their fields'
/// values, at most `depth` levels down.
pub fn compact(n: &Node, depth: usize) -> String {
    if depth == 0 {
        return "…".into();
    }
    match n {
        Node::Unit => String::new(),
        Node::Bool(b) => b.to_string(),
        Node::Int(i) => i.to_string(),
        Node::Float(f) => f.to_string(),
        Node::Str(s) => format!("{s:?}"),
        Node::Seq(v) => v
            .iter()
            .map(|x| compact(x, depth - 1))
            .collect::<Vec<_>>()
            .join(", "),
        Node::Map(_) => "{…}".into(),
        Node::Struct { fields, .. } => fields
            .iter()
            .map(|(k, v)| format!("{k}: {}", compact(v, depth - 1)))
            .collect::<Vec<_>>()
            .join(", "),
        Node::Variant {
            variant, payload, ..
        } => {
            let p = compact(payload, depth - 1);
            if p.is_empty() {
                variant.to_string()
            } else {
                format!("{variant}({p})")
            }
        }
    }
}

/// Player references that name several players: a construct holding one performs its
/// instruction once for each of them, and `Iterated` below it is each in turn.
const MANY: &[&str] = &[
    "EachPlayer",
    "EachOpponent",
    "EachOtherPlayer",
    "Each",
    "TriggerPlayers",
];

/// Whether the variant node `n` iterates over players: its variant's name says so, or one
/// of its own fields is a player reference naming several players or a player filter.
fn iterates(n: &Node) -> bool {
    let Node::Variant {
        variant, payload, ..
    } = n
    else {
        return false;
    };
    let v = variant.to_lowercase();
    // (A search is performed by each searcher in turn, `search_rules::searcher_ctx`; a
    // villainous choice's option by the player facing it, `kwa::villainous::face`.)
    if [
        "foreach",
        "each",
        "overplayers",
        "players",
        "vote",
        "perplayer",
        "apnap",
        "search",
        "keywordactionex",
    ]
    .iter()
    .any(|w| v.contains(w))
    {
        return true;
    }
    let direct: Vec<&Node> = match payload.as_ref() {
        Node::Struct { fields, .. } => fields.iter().map(|(_, v)| v).collect(),
        Node::Seq(v) => v.iter().collect(),
        other => vec![other],
    };
    direct.iter().any(|c| match c {
        Node::Variant { ty, variant, .. } => {
            (*ty == "PlayerRef" && MANY.contains(variant)) || *ty == "PlayerFilter"
        }
        _ => false,
    }) || payload.field("who").is_some_and(|w| {
        matches!(
            w,
            Node::Variant {
                ty: "PlayerRef",
                ..
            }
        )
    })
    // (A player instruction is performed by each of its players in turn, the player
    // being the iterated one while it is, `simultaneous.rs`.)
}

/// Whether the struct node `n` makes its contents per player: a target slot "for each
/// player" (`TargetSpec::per_player`, `per_player_targets::ctx_for`).
fn per_player_struct(n: &Node) -> bool {
    n.field("per_player")
        .is_some_and(|p| !matches!(p, Node::Unit))
}

/// Where a walk is: inside a construct iterating over players, and inside an instruction
/// performed as another player (`Effect::AsPlayer`, whose "you" is that player).
#[derive(Clone, Default)]
struct Cx {
    in_loop: bool,
    as_player: Option<String>,
}

fn collect_players(n: &Node, path: &mut Vec<String>, cx: &Cx, out: &mut Vec<PlayerNode>) {
    match n {
        Node::Variant {
            ty: ty @ ("PlayerRef" | "PlayerRel" | "PlayerFilter"),
            variant,
            ..
        } => {
            let mut value = compact(n, 6);
            let mut variant: &'static str = variant;
            // "You" in an instruction performed as another player is that player.
            if let Some(a) = cx.as_player.as_ref().filter(|a| *a != "You") {
                if variant == "You" {
                    variant = "AsPlayerYou";
                    value = format!("You[as {a}]");
                }
            }
            out.push(PlayerNode {
                ty,
                path: path.join("."),
                variant,
                value,
                in_loop: cx.in_loop,
            });
            // (Nested player references, a seat's "of" and a filter's player, are part
            // of the value.)
        }
        Node::Variant {
            variant, payload, ..
        } => {
            let mut c = cx.clone();
            c.in_loop |= iterates(n);
            path.push(variant.to_string());
            if *variant == "AsPlayer" {
                if let Node::Struct { fields, .. } = payload.as_ref() {
                    let who = payload.field("who").map(|w| compact(w, 6));
                    for (k, v) in fields {
                        path.push(k.to_string());
                        let mut ci = c.clone();
                        if *k == "effect" {
                            ci.as_player = who.clone().map(|w| match &cx.as_player {
                                Some(outer) if w == "You" => outer.clone(),
                                _ => w,
                            });
                        }
                        collect_players(v, path, &ci, out);
                        path.pop();
                    }
                    path.pop();
                    return;
                }
            }
            collect_players(payload, path, &c, out);
            path.pop();
        }
        Node::Struct { fields, .. } => {
            let mut c = cx.clone();
            c.in_loop |= per_player_struct(n);
            for (k, v) in fields {
                path.push(k.to_string());
                collect_players(v, path, &c, out);
                path.pop();
            }
        }
        Node::Seq(v) => {
            for (i, x) in v.iter().enumerate() {
                path.push(i.to_string());
                collect_players(x, path, cx, out);
                path.pop();
            }
        }
        Node::Map(v) => {
            for (_, x) in v {
                collect_players(x, path, cx, out);
            }
        }
        _ => {}
    }
}

/// Every player reference, relation and filter of `a` (outermost: those inside a player
/// reference are part of its value).
pub fn players_of(a: &AbilityDef) -> Vec<PlayerNode> {
    let mut out = Vec::new();
    collect_players(&to_node(&a.kind), &mut Vec::new(), &Cx::default(), &mut out);
    out
}

/// The kind of ability and the zone it functions from.
pub fn kind_and_zone(a: &AbilityDef) -> (&'static str, String) {
    match &a.kind {
        AbilityKind::Spell(_) => ("spell", "Stack".into()),
        AbilityKind::Activated(x) => (
            if x.is_mana_ability {
                "mana"
            } else {
                "activated"
            },
            format!("{:?}", x.zone),
        ),
        AbilityKind::Triggered(t) => ("triggered", format!("{:?}", t.zone)),
        AbilityKind::Static(s) => ("static", format!("{:?}", s.zone)),
        AbilityKind::Keyword(_) => ("keyword", String::new()),
        AbilityKind::Unsupported(_) => ("unsupported", String::new()),
    }
}

// ---------------------------------------------------------------------------------------
// Oracle phrases.

/// Player noun phrases a later "other" or pronoun can refer back to, in a lowercase
/// normalized ability text.
fn player_np() -> &'static Regex {
    static R: OnceLock<Regex> = OnceLock::new();
    R.get_or_init(|| {
        Regex::new(
            r"\b(you|target player|target opponent|that player|that opponent|they|their|its controller|its owner|[a-z~]+'s controller|[a-z~]+'s owner|a player|an opponent|another player|another opponent|each player|each opponent|defending player|the chosen player|the chosen opponent|enchanted player|the active player|that spell's controller|any player|any opponent)\b",
        )
        .unwrap()
    })
}

/// The last player noun phrase in `before` that can be a subject or antecedent: "you" in
/// "you control", "you own", "your" or "you've" is a relation, not one (it still counts
/// when it's the subject: "you draw a card and each other player ...").
pub fn nearest_player(before: &str) -> Option<String> {
    let mut last = None;
    for m in player_np().find_iter(before) {
        let after = &before[m.end()..];
        if m.as_str() == "you"
            && (after.starts_with(" control")
                || after.starts_with(" own")
                || after.starts_with(" don't control")
                || after.starts_with(" cast")
                    && !before[..m.start()].trim_end().ends_with(',')
                    && !before[..m.start()].is_empty()
                    && !before[..m.start()].trim_end().ends_with("when")
                    && !before[..m.start()].trim_end().ends_with("whenever"))
        {
            continue;
        }
        last = Some(m.as_str().to_string());
    }
    last
}

/// Splits a triggered ability's text into its trigger condition and its effect.
pub fn split_trigger(text: &str) -> (&str, &str) {
    let l = text.to_lowercase();
    if !(l.starts_with("when") || l.starts_with("at ")) {
        return ("", text);
    }
    match text.find(", ") {
        Some(i) => (&text[..i], &text[i + 2..]),
        None => ("", text),
    }
}

/// The sentence of `text` around byte `at`.
fn sentence_at(text: &str, at: usize) -> (usize, &str) {
    let start = text[..at].rfind(". ").map(|i| i + 2).unwrap_or(0);
    let end = text[at..]
        .find(". ")
        .map(|i| at + i + 1)
        .unwrap_or(text.len());
    (start, &text[start..end])
}

/// One row of the sweep.
#[derive(Clone, Debug, Default)]
pub struct Row {
    pub class: &'static str,
    pub flag: String,
    pub card: String,
    pub face: String,
    pub kind: &'static str,
    pub zone: String,
    pub phrase: String,
    /// The nearest player noun phrase before the phrase (`other`, `payer`), or the
    /// trigger condition's subject (`anaphor`).
    pub antecedent: String,
    /// The compiled referents the check looked at.
    pub referents: String,
    pub text: String,
}

impl Row {
    fn tsv(&self) -> String {
        let c = |s: &str| s.replace(['\t', '\n'], " ");
        [
            self.class,
            &c(&self.flag),
            &c(&self.card),
            &c(&self.face),
            self.kind,
            &c(&self.zone),
            &c(&self.phrase),
            &c(&self.antecedent),
            &c(&self.referents),
            &c(&self.text),
        ]
        .join("\t")
    }
}

const HEADER: &str = "class\tflag\tcard\tface\tkind\tzone\tphrase\tantecedent\treferents\ttext";

fn re(s: &str) -> Regex {
    Regex::new(s).unwrap()
}

fn list(ps: &[&PlayerNode]) -> String {
    ps.iter()
        .map(|p| format!("{}={}", p.path, p.value))
        .collect::<Vec<_>>()
        .join("; ")
}

/// Whether `p` is a player reference that excludes some player from all players or
/// opponents: "each other player" of some kind.
fn is_other_form(p: &PlayerNode) -> bool {
    p.variant == "EachOtherPlayer"
        || p.variant == "NotYou"
        || p.variant == "Not"
        || p.value.contains("Not(")
        || p.value.contains("NotYou")
}

/// What player a noun phrase names, as the compiled form its "other" should exclude:
/// "you" (the controller), or another player.
fn is_you(np: &str) -> bool {
    matches!(np, "you")
}

/// The rows of class `other` for ability `a`.
fn other_rows(text: &str, kind: &'static str, all: &[PlayerNode], base: &Row) -> Vec<Row> {
    static R: OnceLock<Regex> = OnceLock::new();
    let r = R.get_or_init(|| {
        re(r"\b(each other player|each other opponent|every other player|all other players|each player other than|each opponent other than|other players|another player|each of the other players)\b")
    });
    let l = text.to_lowercase();
    let (cond, _) = split_trigger(&l);
    let mut rows = Vec::new();
    for m in r.find_iter(&l) {
        let (s0, sent) = sentence_at(&l, m.start());
        let phrase = m.as_str();
        let before = &l[s0..m.start()];
        let mut ante = if phrase.ends_with(" other than") {
            // "each player other than its controller": the player named after it.
            player_np()
                .find(&l[m.end()..])
                .filter(|x| x.start() <= 1)
                .map(|x| x.as_str().to_string())
        } else {
            nearest_player(before)
        };
        // Nothing earlier in the sentence: the trigger condition's player.
        if ante.is_none() && !cond.is_empty() && s0 == 0 {
            ante = nearest_player(cond);
        }
        // "each other opponent" can only contrast with an opponent ("you" isn't one).
        if phrase == "each other opponent" && ante.as_deref() == Some("you") {
            ante = player_np()
                .find_iter(&l[..m.start()])
                .filter(|x| x.as_str().contains("opponent") || x.as_str() == "that player")
                .last()
                .map(|x| x.as_str().to_string());
        }
        let others: Vec<&PlayerNode> = all.iter().filter(|p| is_other_form(p)).collect();
        let mut flag = String::new();
        let comparative = sent.contains(" than each other player")
            || sent.contains(" than each other opponent")
            || sent.contains(" than any other player");
        if phrase == "another player"
            || phrase == "other players" && sent.contains("other players control")
        {
            // A filter ("a creature another player controls"): sample only.
        } else if comparative {
            // "more ... than each other player": sample only.
        } else if others.is_empty() {
            flag = "no-other-form".into();
        } else {
            let ante_s = ante.clone().unwrap_or_else(|| "you".into());
            let excl_you = others.iter().any(|p| {
                p.variant == "EachOtherPlayer"
                    || p.value.contains("NotYou")
                    || p.value.contains("Ref(You)")
            });
            let excl_other = others
                .iter()
                .any(|p| p.value.contains("Not(") && !p.value.contains("Ref(You)"));
            if is_you(&ante_s) && !excl_you {
                flag = "antecedent-you-excludes-other".into();
            } else if !is_you(&ante_s)
                && !ante_s.starts_with("each ")
                && !ante_s.starts_with("any ")
                && !excl_other
            {
                flag = format!("antecedent-{}-excludes-you", ante_s.replace(' ', "-"));
            }
        }
        let mut row = base.clone();
        row.class = "other";
        row.kind = kind;
        row.phrase = phrase.into();
        row.antecedent = ante.unwrap_or_default();
        row.referents = if others.is_empty() {
            list(&all.iter().collect::<Vec<_>>())
        } else {
            list(&others)
        };
        row.flag = flag;
        rows.push(row);
    }
    rows
}

/// "that player", "they", "their", "its controller", ... (class `anaphor`).
fn anaphor_rows(
    text: &str,
    kind: &'static str,
    players: &[PlayerNode],
    all: &[PlayerNode],
    json: &str,
    base: &Row,
) -> Vec<Row> {
    static R: OnceLock<Regex> = OnceLock::new();
    let r = R.get_or_init(|| {
        re(r"\b(that player's|that player|that opponent's|that opponent|they (?:draw|discard|lose|gain \d+ life|gain life|sacrifice|pay|may|create|search|shuffle|mill|reveal|cast|choose|get|skip|scry|surveil|look|play|win|exile|put|return|control|own)|their (?:hand|library|graveyard|life total|next|upkeep|turn|first|second|opponents?)|its controller's|its controller|its owner's|its owner|[a-z~]+'s controller|[a-z~]+'s owner|defending player's|defending player|the chosen player's|the chosen player|the chosen opponent|target player's|target opponent's)\b")
    });
    let l = text.to_lowercase();
    let (cond, _) = split_trigger(&l);
    let mut rows = Vec::new();
    // Referents other than the controller or all players / all opponents (references,
    // relations and filters alike: "target artifact that player controls").
    let non_you: Vec<&PlayerNode> = all
        .iter()
        .filter(|p| {
            !matches!(
                p.variant,
                "You" | "EachPlayer" | "EachOpponent" | "Controller" | "Opponent" | "Any"
            )
        })
        .collect();
    for m in r.find_iter(&l) {
        if m.start() < cond.len() {
            // In the trigger condition itself ("whenever a creature an opponent controls
            // ...", "its controller" of the triggering object): part of the event, not a
            // referent of the effect.
            continue;
        }
        let phrase = m.as_str();
        let head = if phrase.starts_with("they ") {
            "they"
        } else if phrase.starts_with("their ") {
            "their"
        } else {
            phrase.trim_end_matches("'s")
        };
        let has = |v: &str| all.iter().any(|p| p.variant == v);
        let any_val = |s: &str| all.iter().any(|p| p.value.contains(s));
        let mut flag = String::new();
        // The loop's player outside any loop names no one.
        if all.iter().any(|p| p.variant == "Iterated" && !p.in_loop) {
            flag = "iterated-outside-loop".into();
        } else {
            match head {
                "that player" | "that opponent" | "they" | "their" => {
                    // The pronoun as the subject of an instruction ("that player draws",
                    // "they sacrifice"): some instruction is performed by a player other
                    // than you (a `who`), unless a named procedure or a replacement's event
                    // supplies the player.
                    let after = l[m.end()..].trim_start();
                    let not_verbs = ["controls", "owns", "has", "is", "was", "control", "own"];
                    let next_word = |t: &str| t.split(' ').next().unwrap_or("").to_string();
                    let subject = (head == "they"
                        && !not_verbs.contains(&phrase.rsplit(' ').next().unwrap_or("")))
                        || (matches!(head, "that player" | "that opponent")
                            && !phrase.ends_with("'s")
                            && {
                                let w = next_word(after);
                                (w.ends_with('s') || w == "may") && !not_verbs.contains(&w.as_str())
                            });
                    let whos: Vec<&PlayerNode> = all
                        .iter()
                        .filter(|p| p.path.ends_with(".who") || p.path.ends_with(".chooser"))
                        .collect();
                    if subject
                        && !whos.is_empty()
                        && whos.iter().all(|p| p.variant == "You")
                        && !json.contains("Procedure")
                        && !json.contains("Replacement")
                    {
                        flag = "pronoun-subject-performed-by-you-or-all".into();
                    } else if !cond.is_empty()
                        && (cond.contains("an opponent controls")
                            || cond.contains("a player controls")
                            || cond.contains("enchanted player controls"))
                        && !cond.contains("one or more")
                        // (The controller of the object's last known information, as it
                        // left the battlefield, can't change.)
                        && players.iter().any(|p| {
                            p.variant == "ControllerOf"
                                && p.value.contains("Trigger")
                                && !p.value.contains("TriggerLki")
                        })
                        && matches!(head, "that player" | "that opponent")
                        && !has("ControllerAsTriggered")
                        && !has("TriggerPlayer")
                    {
                        flag = "that-player-of-an-opponent-controls-read-on-resolution".into();
                    }
                }
                // ("doesn't untap during its controller's untap step", "except during its
                // controller's turn": the restriction's own player.)
                "its controller"
                    if phrase.ends_with("'s")
                        && ["untap", "next", "turn"]
                            .iter()
                            .any(|w| l[m.end()..].trim_start().starts_with(w)) => {}
                "its controller" => {
                    if !has("ControllerOf") && !has("ControllerAsTriggered") {
                        if !json.contains("Controller") {
                            flag = "no-controller-referent".into();
                        }
                    } else if has("ControllerAsTriggered") && !has("ControllerOf") {
                        flag = "its-controller-fixed-as-triggered".into();
                    }
                }
                // ("its owner's hand": a card goes to its owner's zone anyway, CR 400.3.)
                "its owner" if !phrase.ends_with("'s") => {
                    if !has("OwnerOf") && !has("Owner") && !json.contains("Owner") {
                        flag = "no-owner-referent".into();
                    }
                }
                "defending player" => {
                    if !json.contains("Defending") && !json.contains("\"defender\"") {
                        flag = "no-defending-player".into();
                    }
                }
                "the chosen player" | "the chosen opponent" => {
                    if !has("ChosenPlayer")
                        && !has("ChosenOpponent")
                        && !has("Var")
                        && !json.contains("Chosen")
                    {
                        flag = "no-chosen-player".into();
                    }
                }
                "target player" | "target opponent" => {
                    if !has("Target") && !any_val("Target") {
                        flag = "no-target-player".into();
                    }
                }
                _ => {
                    // "[that creature]'s controller/owner".
                    if head.ends_with(" controller")
                        && !json.contains("Controller")
                        && !head.starts_with("~'s")
                    {
                        flag = "no-controller-referent".into();
                    } else if head.ends_with(" owner")
                        && !phrase.ends_with("'s")
                        && !json.contains("Owner")
                    {
                        flag = "no-owner-referent".into();
                    }
                }
            }
        }
        let mut row = base.clone();
        row.class = "anaphor";
        row.kind = kind;
        row.phrase = phrase.into();
        row.antecedent = nearest_player(cond).unwrap_or_default();
        row.referents = list(&non_you);
        row.flag = flag;
        rows.push(row);
    }
    rows
}

/// The player a payer/chooser phrase names, as a coarse class for comparison.
fn subject_class(s: &str) -> &'static str {
    match s {
        "you" => "you",
        "any player" | "each player" | "a player" => "any",
        "an opponent"
        | "any opponent"
        | "each opponent"
        | "target opponent"
        | "one of your opponents" => "opponent",
        _ => "other",
    }
}

/// "unless [someone] pays", "[someone] may", "[someone] chooses" (class `payer`).
fn payer_rows(text: &str, kind: &'static str, players: &[PlayerNode], base: &Row) -> Vec<Row> {
    static R: OnceLock<Regex> = OnceLock::new();
    let r = R.get_or_init(|| {
        re(r"\b(unless (you|they|that player|its controller|its owner|any player|an opponent|any opponent|target player|target opponent|[a-z~]+'s controller|[a-z~]+'s owner|defending player|enchanted player|he or she) (?:pays?|sacrifices?|discards?|puts?|exiles?|returns?|reveals?|has|have|removes?|taps?|draws?|loses?|gains?|tells?|does|names?|chooses?)|(you|that player|that opponent|they|an opponent|any opponent|each opponent|target opponent|target player|any player|each player|its controller|its owner|defending player|enchanted player|[a-z~]+'s controller|[a-z~]+'s owner) may\b|(you|an opponent|that player|that opponent|target opponent|target player|each opponent|each player|its controller|its owner|they|defending player|an opponent of your choice) (?:chooses|choose)\b)")
    });
    let l = text.to_lowercase();
    let mut rows = Vec::new();
    for c in r.captures_iter(&l) {
        let m = c.get(0).unwrap();
        let (subject, what) = if let Some(s) = c.get(2) {
            (s.as_str(), "unless")
        } else if let Some(s) = c.get(3) {
            (s.as_str(), "may")
        } else if let Some(s) = c.get(4) {
            (s.as_str(), "chooses")
        } else {
            continue;
        };
        // The constructs whose player is the payer/chooser.
        let field = |p: &PlayerNode| {
            let last = p.path.rsplit('.').next().unwrap_or("");
            let parent = p.path.rsplit('.').nth(1).unwrap_or("");
            match what {
                "unless" => {
                    parent.contains("PayOptional")
                        || parent.contains("Unless")
                        || last == "payer"
                        || parent.contains("Counter")
                }
                "may" => {
                    parent.contains("May")
                        || parent.contains("PayOptional")
                        || parent.contains("Optional")
                        || last == "who" && parent.contains("Opt")
                }
                _ => {
                    last.contains("chooser")
                        || parent.contains("Choose")
                        || parent.contains("Choice")
                }
            }
        };
        let cands: Vec<&PlayerNode> = players.iter().filter(|p| field(p)).collect();
        let mut flag = String::new();
        let sc = subject_class(subject);
        if cands.is_empty() {
            // Many "may" are an `optional` flag of the instruction, or a permission; the
            // instruction's own player is then the actor.
            if what == "unless" {
                flag = "no-payer-node".into();
            }
        } else {
            let you = cands.iter().all(|p| p.variant == "You");
            let all_you_or_many = cands
                .iter()
                .all(|p| p.variant == "You" || MANY.contains(&p.variant));
            match sc {
                "you" => {
                    if !cands.iter().any(|p| p.variant == "You") {
                        flag = format!("{what}-you-but-{}", cands[0].variant);
                    }
                }
                "other" => {
                    if you {
                        flag = format!("{what}-{}-but-you", subject.replace(' ', "-"));
                    } else if all_you_or_many && !matches!(subject, "they" | "that player") {
                        flag = format!("{what}-{}-but-many", subject.replace(' ', "-"));
                    }
                }
                "opponent" | "any" => {
                    if you {
                        flag = format!("{what}-{}-but-you", subject.replace(' ', "-"));
                    }
                }
                _ => {}
            }
        }
        // "an opponent chooses": the controller picks the opponent (standing policy), so
        // a chooser that is each opponent in turn is worth reading.
        if what == "chooses"
            && subject == "an opponent"
            && cands.iter().any(|p| MANY.contains(&p.variant))
        {
            flag = "an-opponent-chooses-each-opponent".into();
        }
        let (s0, _) = sentence_at(&l, m.start());
        let mut row = base.clone();
        row.class = "payer";
        row.kind = kind;
        row.phrase = m.as_str().into();
        row.antecedent = nearest_player(&l[s0..m.start()]).unwrap_or_default();
        row.referents = if cands.is_empty() {
            list(&players.iter().collect::<Vec<_>>())
        } else {
            list(&cands)
        };
        row.flag = flag;
        rows.push(row);
    }
    rows
}

/// Abilities any player or only opponents may activate (class `activator`).
fn activator_rows(a: &AbilityDef, players: &[PlayerNode], base: &Row) -> Vec<Row> {
    let AbilityKind::Activated(x) = &a.kind else {
        return vec![];
    };
    let l = a.text.to_lowercase();
    let says_any = l.contains("any player may activate");
    let says_opp = l.contains("only your opponents may activate")
        || l.contains("an opponent may activate")
        || l.contains("only an opponent may activate")
        || l.contains("only opponents may activate");
    let says_other = l.contains("may activate") && !says_any && !says_opp;
    let ast_any = x.any_player;
    let ast_opp = x.only_opponents;
    let ast_other = x.activator.is_some();
    if !(says_any || says_opp || says_other || ast_any || ast_opp || ast_other) {
        return vec![];
    }
    let mut flags = Vec::new();
    if says_any != ast_any {
        flags.push("any-player-mismatch");
    }
    if says_opp != ast_opp && !(says_opp && ast_other) {
        flags.push("only-opponents-mismatch");
    }
    // "you" is the activating player (CR 109.5); "its controller"/"~'s controller" the
    // permanent's.
    let (_, eff) = l.split_once(": ").unwrap_or(("", &l));
    let words: Vec<&str> = eff
        .split(|c: char| !c.is_alphanumeric() && c != '\'')
        .collect();
    let says_you = words.iter().any(|w| matches!(*w, "you" | "your"));
    let says_ctrl = eff.contains("its controller") || eff.contains("~'s controller");
    let says_owner = eff.contains("its owner") || eff.contains("~'s owner");
    let has_ctrl_this = players.iter().any(|p| {
        p.value == "ControllerOf(This)" || p.value == "Owner" || p.value == "OwnerOf(This)"
    });
    let has_you = players.iter().any(|p| p.variant == "You");
    if has_ctrl_this && !says_ctrl && !says_owner {
        flags.push("controller-of-this-without-text");
    }
    if (says_ctrl || says_owner) && !has_ctrl_this {
        flags.push("text-controller-but-not-in-ast");
    }
    if has_you && !says_you {
        flags.push("you-in-ast-not-in-text");
    }
    let mut row = base.clone();
    row.class = "activator";
    row.kind = "activated";
    row.phrase = format!(
        "any_player={ast_any} only_opponents={ast_opp} activator={:?}",
        x.activator.as_ref().map(|f| compact(&to_node(f), 4))
    );
    row.referents = list(&players.iter().collect::<Vec<_>>());
    row.flag = flags.join(",");
    vec![row]
}

/// The zone the text's own words make an ability function from (CR 113.6b, 113.6m, 113.6k),
/// if they name one for the object itself.
pub fn text_zone(text: &str, kind: &str) -> Option<&'static str> {
    let l = text.to_lowercase();
    let me = ["~", "this card"];
    let any = |pats: &[&str]| {
        pats.iter()
            .any(|p| me.iter().any(|m| l.contains(&p.replace("{me}", m))))
    };
    if any(&[
        "when you cast {me}",
        "when you cast this spell",
        "{me} is on the stack",
        "{me} can't be countered",
        "{me} can't be copied",
        "it has split second",
    ]) {
        return Some("Stack");
    }
    if any(&[
        "{me} is in your graveyard",
        "{me} is in a graveyard",
        "{me} is put into",
    ]) && (l.contains("graveyard from anywhere")
        || l.contains("is in your graveyard")
        || l.contains("is in a graveyard")
        || l.contains("into your graveyard from your library")
        || l.contains("into your hand from your graveyard"))
    {
        return Some("Graveyard");
    }
    if any(&["{me} from your graveyard"]) && !l.contains("named ~ from your graveyard") {
        return Some("Graveyard");
    }
    // "Exile ~ and two other cards named ~ from your graveyard", "Return ~ and target land
    // card from your graveyard to the battlefield".
    static AND_OTHERS: OnceLock<Regex> = OnceLock::new();
    if AND_OTHERS
        .get_or_init(|| re(r"\b(exile|return) ~ and [^.:]* from your graveyard"))
        .is_match(&l)
    {
        return Some("Graveyard");
    }
    if kind != "spell"
        && any(&[
            "exile {me} from your hand",
            "reveal {me} from your hand",
            "put {me} from your hand",
            "return {me} from your hand",
            "discard {me}",
            "{me} is in your hand",
            "{me} is in your opening hand",
            "{me} from your hand onto",
        ])
    {
        return Some("Hand");
    }
    if any(&[
        "{me} from exile",
        "while {me} is in exile",
        "from {me} while it's exiled",
        "{me} is suspended",
        "{me} becomes plotted",
        "{me} haunts",
        "the creature it haunts",
    ]) || (l.contains("~ is exiled") && !l.contains("~ is exiled from the battlefield"))
    {
        return Some("Exile");
    }
    if any(&["{me} is in the command zone", "{me} from the command zone"]) {
        return Some("Command");
    }
    if any(&["reveal {me} from your deck", "{me} from your library"]) {
        return Some("Library");
    }
    None
}

/// The CR 113.6 subrule that makes an ability whose text names no zone function from
/// outside the battlefield, for the kinds of statics that do.
pub fn zone_explained(text: &str) -> Option<&'static str> {
    let l = text.to_lowercase();
    let has = |ps: &[&str]| ps.iter().any(|p| l.contains(p));
    if has(&[
        "power and toughness are each equal",
        "power is equal to",
        "toughness is equal to",
        "changeling",
        "~ is every",
        "~ is all colors",
        "~ is colorless",
        "~ is the chosen",
        "devoid",
    ]) {
        return Some("113.6a cda");
    }
    if has(&[
        "can be your commander",
        "a deck can have",
        "choose a background",
        "doctor's companion",
        "partner",
        "companion —",
        "draft ~",
        "before the game begins",
        "before you shuffle",
        "deck",
    ]) {
        return Some("113.6n deck/game start");
    }
    if has(&[
        "to cast ~",
        "to cast this spell",
        "cast ~ only",
        "~ costs",
        "~'s mana cost",
        "cast ~ as though",
        "cast ~ without paying",
        "you may cast ~",
        "cast ~",
        "as though it had flash",
        "~ has flash",
        "your commander",
    ]) {
        return Some("113.6d/e cast or cost");
    }
    if has(&[
        "can't be countered",
        "can't be copied",
        "split second",
        "~ has cascade",
    ]) {
        return Some("113.6g stack");
    }
    if has(&["from anywhere"]) {
        return Some("113.6 any zone (states it)");
    }
    if has(&["opening hand"]) {
        return Some("103.6 opening hand");
    }
    None
}

fn zone_rows(a: &AbilityDef, kind: &'static str, zone: &str, base: &Row) -> Vec<Row> {
    if matches!(kind, "spell" | "keyword" | "unsupported") {
        return vec![];
    }
    let tz = text_zone(&a.text, kind);
    if zone == "Battlefield" && tz.is_none() {
        return vec![];
    }
    let explained = zone_explained(&a.text);
    let flag = match (tz, zone) {
        (None, _) if explained.is_some() => String::new(),
        (None, z) => format!("zone-{z}-text-names-none"),
        (Some(t), z) if t == z => String::new(),
        (Some("Graveyard"), "GraveyardOrExile") | (Some("Exile"), "GraveyardOrExile") => {
            String::new()
        }
        (Some("Command"), "BattlefieldOrCommand") => String::new(),
        (Some(_), "Anywhere") if explained.is_some() => String::new(),
        (Some(t), z) => format!("text-{t}-ast-{z}"),
    };
    let mut row = base.clone();
    row.class = "zone";
    row.kind = kind;
    row.phrase = format!(
        "{}{}",
        tz.unwrap_or(""),
        explained.map(|e| format!(" ({e})")).unwrap_or_default()
    );
    row.referents = zone.into();
    row.flag = flag;
    vec![row]
}

/// Every row of every compiled ability of `def` (only for a card every ability of which
/// compiled).
pub fn rows_of(def: &CardDef) -> Vec<Row> {
    let mut rows = Vec::new();
    for f in &def.faces {
        // One text block can compile to several abilities ("~ attacks each combat if able
        // and can't attack its owner"): the phrase classes look at all of them together.
        let mut groups: Vec<(&str, Vec<&AbilityDef>)> = Vec::new();
        for a in &f.chars.abilities {
            let (kind, _) = kind_and_zone(a);
            if matches!(kind, "keyword" | "unsupported") {
                continue;
            }
            match groups.iter_mut().find(|(t, _)| *t == a.text.as_str()) {
                Some((_, v)) => v.push(a),
                None => groups.push((a.text.as_str(), vec![a])),
            }
        }
        for (text, abilities) in groups {
            let (kind, zone) = kind_and_zone(abilities[0]);
            let all: Vec<PlayerNode> = abilities.iter().flat_map(|a| players_of(a)).collect();
            let players: Vec<PlayerNode> = all
                .iter()
                .filter(|p| p.ty == "PlayerRef")
                .cloned()
                .collect();
            let json = abilities
                .iter()
                .map(|a| serde_json::to_string(&a.kind).unwrap_or_default())
                .collect::<Vec<_>>()
                .join("\n");
            let base = Row {
                card: def.name.to_string(),
                face: f.chars.name.to_string(),
                zone: zone.clone(),
                text: text.to_string(),
                ..Default::default()
            };
            rows.extend(other_rows(text, kind, &all, &base));
            rows.extend(anaphor_rows(text, kind, &players, &all, &json, &base));
            rows.extend(payer_rows(text, kind, &players, &base));
            for a in &abilities {
                let (kind, zone) = kind_and_zone(a);
                let mut base = base.clone();
                base.zone = zone.clone();
                let own = players_of(a);
                let own: Vec<PlayerNode> =
                    own.into_iter().filter(|p| p.ty == "PlayerRef").collect();
                rows.extend(activator_rows(a, &own, &base));
                rows.extend(zone_rows(a, kind, &zone, &base));
            }
            // The loop's player outside any loop, wherever the text has no phrase row
            // for it.
            if all.iter().any(|p| p.variant == "Iterated" && !p.in_loop) {
                let mut r = base.clone();
                r.class = "iterated";
                r.kind = kind;
                r.flag = "iterated-outside-loop".into();
                r.referents = list(
                    &all.iter()
                        .filter(|p| p.variant == "Iterated")
                        .collect::<Vec<_>>(),
                );
                rows.push(r);
            }
        }
    }
    rows
}

fn report(path: Option<&str>, summary: bool, card: Option<&str>) {
    let mut seen = HashSet::new();
    let mut rows = Vec::new();
    let mut cards = 0usize;
    for c in mtg_data::cards().iter() {
        if !crate::roundtrip::counted(c) || !seen.insert(c.name.to_lowercase()) {
            continue;
        }
        if let Some(n) = card {
            if !c.name.eq_ignore_ascii_case(n) {
                continue;
            }
        }
        let def = CardDef::from_scryfall(c);
        if !def.is_fully_supported() {
            continue;
        }
        cards += 1;
        rows.extend(rows_of(&def));
    }
    if let Some(p) = path {
        let mut out = std::io::BufWriter::new(std::fs::File::create(p).unwrap_or_else(|e| {
            eprintln!("referent-sweep: can't write {p}: {e}");
            std::process::exit(1)
        }));
        let _ = writeln!(out, "{HEADER}");
        for r in &rows {
            let _ = writeln!(out, "{}", r.tsv());
        }
    } else if !summary {
        println!("{HEADER}");
        for r in &rows {
            println!("{}", r.tsv());
        }
    }
    if summary {
        println!("{cards} compiled cards, {} rows", rows.len());
        let mut per: BTreeMap<&str, (usize, usize, BTreeMap<String, usize>)> = BTreeMap::new();
        for r in &rows {
            let e = per.entry(r.class).or_default();
            e.0 += 1;
            if !r.flag.is_empty() {
                e.1 += 1;
                for f in r.flag.split(',') {
                    *e.2.entry(f.to_string()).or_default() += 1;
                }
            }
        }
        for (c, (n, f, flags)) in per {
            println!("{c}: {n} rows, {f} flagged");
            for (k, v) in flags {
                println!("    {v:6} {k}");
            }
        }
    }
}

pub fn run(args: &[String]) {
    let mut it = args.iter();
    let mut out = None;
    let mut summary = false;
    let mut card = None;
    while let Some(a) = it.next() {
        match a.as_str() {
            "--dump-ast" => {
                let Some(p) = it.next() else {
                    eprintln!("usage: mtg-tools referent-sweep --dump-ast OUT.jsonl");
                    std::process::exit(2);
                };
                dump_ast(p);
                return;
            }
            "--report" => out = it.next().cloned(),
            "--summary" => summary = true,
            "--card" => card = it.next().cloned(),
            _ => {
                eprintln!("usage: mtg-tools referent-sweep [--dump-ast OUT.jsonl] [--report OUT.tsv] [--summary] [--card NAME]");
                std::process::exit(2);
            }
        }
    }
    report(out.as_deref(), summary, card.as_deref());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nearest_player_skips_you_as_a_relation() {
        assert_eq!(
            nearest_player("whenever a creature you control dies, ").as_deref(),
            None
        );
        assert_eq!(
            nearest_player("its owner draws that many cards and ").as_deref(),
            Some("its owner")
        );
        assert_eq!(
            nearest_player("you draw a card and ").as_deref(),
            Some("you")
        );
        assert_eq!(
            nearest_player("whenever a player casts their first multicolored spell each turn")
                .as_deref(),
            Some("their")
        );
    }

    #[test]
    fn rows_of_real_cards() {
        let c = |n: &str| {
            let sc = mtg_data::cards().iter().find(|c| c.name == n).unwrap();
            rows_of(&CardDef::from_scryfall(sc))
        };
        // Zenith Chronicler: "each other player" excludes the casting player.
        let z = c("Zenith Chronicler");
        let r = z.iter().find(|r| r.class == "other").unwrap();
        assert_eq!(r.flag, "", "{r:?}");
        // Say Its Name: its activated ability functions from the graveyard.
        let s = c("Say Its Name");
        assert!(
            s.iter()
                .any(|r| r.class == "zone" && r.zone == "Graveyard" && r.flag.is_empty()),
            "{s:?}"
        );
        // Elesh Norn: the payer is the source's controller.
        let e = c("Elesh Norn // The Argent Etchings");
        let r = e.iter().find(|r| r.class == "payer").unwrap();
        assert_eq!(r.flag, "", "{r:?}");
        assert!(
            r.referents.contains("ControllerOf(TriggerOtherObject)"),
            "{r:?}"
        );
    }
}
