//! Legal-action exactness (CR 117.1, 601.2, 602.2, 305, 116.2; `docs/PROPERTIES.md`,
//! property 9): what a player is offered at priority can be taken, and what isn't offered
//! can't be, for a reason the rules give. Checked by `mtg-sim --properties --property
//! actions`, by `mtg-sim --every-card --exact N` and by `tests/exact_actions.rs`.
//!
//! [`check`] looks at one priority decision. For everything the player could try (casting
//! each card of theirs in a public zone or their hand, activating each activated ability of
//! each object, playing each land, turning permanents face up, suspending, foretelling and
//! plotting) it compares three things, on copies of the game:
//!
//! * whether the action is **listed** (`Game::legal_actions`, and the mana abilities);
//! * whether it can be **taken**: performed with the engine's own payment and several ways of
//!   making the choices. An activation skips the check the list uses
//!   (`Game::activate_ability_unchecked`), which would make the two agree whatever the check
//!   says;
//! * the **reasons** the rules give against it ([`Reasons`]), worked out here from the Oracle
//!   text, the printed types and the public state of the game (whose turn it is, the step,
//!   the stack, what's tapped), never from the engine's compiled abilities or its checks.
//!   A *hard* reason rules the action out (a sorcery on another player's turn, CR 307.1); a
//!   *soft* one may (an object says "can't cast"), and is only counted.
//!
//! Reasons are read for the ways of casting a card its faces and keywords give it. For the
//! other ways the engine knows of (an alternative cost, without paying, face down) and for
//! everything else that's listed (a card of a library or of another player's, other special
//! actions) only the first two are compared.
//!
//! It does so twice: in the game as it is, and in a copy whose player has plenty of mana of
//! every type in their pool, so that what's in every hand is judged on more than its cost.
//! When only the mana makes the difference, the player's mana abilities are activated one by
//! one instead (CR 605.3a), in several orders: a spell or ability that can then be paid for
//! should have been listed.

use crate::legal::{can_take, mana_ability_actions, sandbox, AssistedAgent, CheapestAgent};
use mtg_engine::ability::{Ability, AbilityKind, ZoneKind};
use mtg_engine::agents::RandomAgent;
use mtg_engine::card::CardDef;
use mtg_engine::casting::{castable_faces, face_method};
use mtg_engine::decision::{Action, Agent, Answer, Decision, PassiveAgent, SpecialAction};
use mtg_engine::keywords::KeywordKind;
use mtg_engine::mana::{Mana, ManaType};
use mtg_engine::object::{CastMethod, Characteristics, FaceState, Zone};
use mtg_engine::properties::layer_order;
use mtg_engine::turn::Step;
use mtg_engine::types::CardType;
use mtg_engine::{Game, GameConfig, ObjectId, PlayerId};
use rand::seq::SliceRandom;
use rand::SeedableRng;
use rand_chacha::ChaCha8Rng;
use std::collections::BTreeMap;
use std::sync::{Arc, Mutex};

/// How many differently-seeded random choosers an action is tried with after the engine's
/// defaults and the cheapest choices.
const TRIES: u64 = 4;
/// Orders in which the player's mana abilities are activated by hand.
const MANA_ORDERS: u64 = 4;

/// Something the property finds wrong.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Finding {
    pub kind: Kind,
    /// The card and what was tried with it.
    pub subject: String,
    pub detail: String,
}

/// What's wrong.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Kind {
    /// It can be taken, isn't listed, and nothing in the rules is against it.
    NotOffered,
    /// It isn't listed, but can be paid for once mana abilities are activated by hand.
    NotOfferedForItsCost,
    /// Neither listed nor possible, and no reason for that was found.
    Unexplained,
    /// It's listed, and a rule forbids it.
    OfferedAgainstARule,
    /// It's listed and can't be taken, even with plenty of mana.
    OfferedButImpossible,
    /// It's listed, and only plenty of mana would pay for it.
    OfferedButUnpayable,
    /// It's listed and can be taken, but `mtg_api::legal` leaves it out.
    DroppedByTheApi,
    /// It could be taken though a rule forbids it.
    TakenAgainstARule,
    /// Characteristics depend on the order objects and effects are listed in (property 10,
    /// `mtg_engine::properties::layer_order`).
    OrderDependent,
}

/// What was checked.
#[derive(Clone, Debug, Default)]
pub struct Summary {
    pub decisions: u64,
    /// Things tried, in both copies.
    pub tried: u64,
    pub listed: u64,
    /// The listed ones the engine's default choices complete.
    pub by_default: u64,
    /// Objects whose characteristics were computed again in another order (property 10).
    pub reordered: u64,
    /// Why unlisted ones aren't possible: counts by reason.
    pub reasons: BTreeMap<String, u64>,
    /// For the reasons that need a look at the card: the cards.
    pub to_look_at: BTreeMap<(String, String), u64>,
}

impl Summary {
    pub fn merge(&mut self, o: &Summary) {
        self.decisions += o.decisions;
        self.tried += o.tried;
        self.listed += o.listed;
        self.by_default += o.by_default;
        self.reordered += o.reordered;
        for (k, n) in &o.reasons {
            *self.reasons.entry(k.clone()).or_default() += n;
        }
        for (k, n) in &o.to_look_at {
            *self.to_look_at.entry(k.clone()).or_default() += n;
        }
    }

    fn because(&mut self, reason: &str, subject: &str, look: bool) {
        *self.reasons.entry(reason.to_string()).or_default() += 1;
        if look {
            let k = (reason.to_string(), subject.to_string());
            *self.to_look_at.entry(k).or_default() += 1;
        }
    }
}

/// The reasons the rules give against an action.
#[derive(Clone, Debug, Default)]
struct Reasons {
    hard: Vec<&'static str>,
    soft: Vec<&'static str>,
}

/// One thing to try.
struct Candidate {
    action: Action,
    subject: String,
    /// Its Oracle text, lowercased: the ability's, or the face's.
    text: String,
    reasons: Reasons,
    /// A spell that becomes a permanent: only an Aura's has a target (CR 115.1a–b).
    permanent: bool,
    /// The text has a cost, or a choice that must be made, other than mana.
    other_cost: bool,
    /// A cast or activation whose absence of a reason can be judged (not one the keyword's
    /// own rules, unread here, may forbid).
    judged: bool,
}

/// Plenty of mana in `p`'s pool.
fn enrich(g: &mut Game, p: PlayerId) {
    for ty in ManaType::ALL {
        for _ in 0..25 {
            let mut m = Mana::new(ty);
            m.snow = true;
            g.players[p.0 as usize].mana_pool.add(m);
        }
    }
}

fn perform(g: &mut Game, p: PlayerId, a: &Action) -> bool {
    match a {
        Action::Activate { source, ability } => {
            g.activate_ability_unchecked(p, *source, *ability).is_ok()
        }
        _ => g.perform_action(p, a.clone()).is_ok(),
    }
}

/// Whether another player might help pay for the spell that `a` casts (CR 702.132a): the card has
/// assist, or a permanent might give it to the spell (Yume, Chronicler of Valor).
fn may_be_assisted(g: &Game, a: &Action) -> bool {
    let Action::Cast { card, .. } = a else {
        return false;
    };
    let says_so = |a: &Ability| a.text.to_lowercase().contains("assist");
    g.obj(*card).has_keyword(KeywordKind::Assist)
        || g.permanents()
            .any(|o| o.chars.abilities.iter().any(says_so))
}

/// Whether the engine's defaults complete the action, and whether anything tried does: with
/// another player's help if the spell may have assist.
fn take(g: &Game, p: PlayerId, a: &Action, tries: u64) -> (bool, bool) {
    if perform(&mut sandbox(g, |_| Box::new(PassiveAgent)), p, a) {
        return (true, true);
    }
    for optional_costs in [false, true] {
        let mut c = sandbox(g, |q| -> Box<dyn Agent> {
            if q == p {
                Box::new(CheapestAgent { optional_costs })
            } else {
                Box::new(PassiveAgent)
            }
        });
        if perform(&mut c, p, a) {
            return (false, true);
        }
    }
    if may_be_assisted(g, a) {
        let mut c = sandbox(g, |_| Box::new(AssistedAgent));
        if perform(&mut c, p, a) {
            return (false, true);
        }
    }
    let any = (0..tries).any(|s| {
        let mut c = sandbox(g, |q| {
            Box::new(RandomAgent::new(7_000 + s * 13 + u64::from(q.0)))
        });
        perform(&mut c, p, a)
    });
    (false, any)
}

/// Whether the mana ability can be activated only when an instant could be cast, or exerts its
/// permanent, which the automatic payment never does (register
/// `never-exerted-for-mana-automatically`).
fn only_with_priority(g: &Game, a: &Action) -> bool {
    let Action::Activate { source, ability } = a else {
        return false;
    };
    g.obj(*source)
        .chars
        .abilities
        .iter()
        .filter(|x| x.uid == *ability)
        .map(|x| x.text.to_lowercase())
        .any(|t| {
            ["only as an instant", "only as a sorcery", "exert"]
                .iter()
                .any(|w| t.contains(w))
        })
}

/// What there is, for a finding (with `MTG_EXACT_BOARD` set).
fn board(g: &Game, p: PlayerId) -> String {
    let mut out = format!(
        "{p:?} to act, turn of {:?}, {:?}\n",
        g.turn.active, g.turn.step
    );
    let cards = g
        .players
        .iter()
        .flat_map(|q| q.hand.iter().chain(&q.graveyard));
    for id in g.permanents().map(|o| &o.id).chain(&g.stack).chain(cards) {
        let o = g.obj(*id);
        let (zone, tapped, counters) = (o.zone, o.tapped, &o.counters);
        let keywords: Vec<_> = o.chars.keywords().map(|k| k.kind).collect();
        out += &format!(
            "  {} #{} {zone:?} of {:?}, tapped {tapped}, sick {}, {counters:?}, {:?} {keywords:?}\n",
            o.chars.name, id.0, o.controller, o.summoning_sick, o.chars.card_types
        );
    }
    for e in &g.effects {
        out += &format!("  effect: {:?} {:?}\n", e.affected, e.mods);
    }
    for q in &g.players {
        let pool: Vec<_> = q.mana_pool.mana.iter().map(|m| m.ty).collect();
        out += &format!(
            "  {:?}: life {}, {pool:?}, {:?}\n",
            q.id, q.life, q.counters
        );
    }
    out
}

/// Whether `p` can take `a` once they've activated mana abilities by hand, one at a time
/// (CR 605.3a), in several random orders; what was activated.
fn take_with_mana_by_hand(g: &Game, p: PlayerId, a: &Action) -> Option<String> {
    for s in 0..MANA_ORDERS {
        let mut rng = ChaCha8Rng::seed_from_u64(s);
        let mut c = sandbox(g, |q| {
            Box::new(RandomAgent::new(500 + s * 17 + u64::from(q.0)))
        });
        let mut used = Vec::new();
        for _ in 0..25 {
            let mut m = mana_ability_actions(&c, p);
            m.shuffle(&mut rng);
            let before = c.player(p).mana_pool.total();
            let Some(next) = m.into_iter().find(|m| {
                let mut t = c.clone();
                t.perform_action(p, m.clone()).is_ok()
                    // (Lion's Eye Diamond, "Activate only as an instant", can't be activated
                    // while something is paid for: that its mana isn't counted is right.)
                    && !only_with_priority(&c, m)
                    && t.player(p).mana_pool.total() > before
                    && t.result.is_none()
                    && t.stack.len() == c.stack.len()
            }) else {
                break;
            };
            if c.perform_action(p, next.clone()).is_err() {
                break;
            }
            if let Action::Activate { source, .. } = next {
                used.push(
                    g.try_obj(source)
                        .map_or("?".into(), |o| o.chars.name.to_string()),
                );
            }
            if take(&c, p, a, 1).1 {
                return Some(used.join(", "));
            }
        }
    }
    None
}

/// The Oracle texts, lowercased, of everything public that could affect what a player may
/// do: permanents, emblems and other objects in the command zone, spells and abilities.
fn public_texts(g: &Game) -> Vec<String> {
    let mut v = Vec::new();
    for id in g.battlefield.iter().chain(&g.command).chain(&g.stack) {
        let o = g.obj(*id);
        v.push(o.chars.rules_text.to_lowercase());
        v.extend(o.chars.abilities.iter().map(|a| a.text.to_lowercase()));
    }
    v
}

/// What's known about the game as a whole, for the reasons.
struct Board {
    texts: Vec<String>,
    /// The player could cast a sorcery now (CR 307.1): a main phase of their turn, the
    /// stack empty.
    sorcery: bool,
    /// The effects that aren't of an object there now, of spells and abilities that have
    /// resolved, as the engine describes them (their Oracle texts are gone).
    effects: String,
    split_second: bool,
}

impl Board {
    fn new(g: &Game, p: PlayerId) -> Board {
        Board {
            texts: public_texts(g),
            sorcery: g.turn.active == p && g.turn.step.is_main() && g.stack.is_empty(),
            effects: format!("{:?} {:?}", g.rule_effects, g.player_effects).to_lowercase(),
            // CR 702.61a-b.
            split_second: g.stack.iter().any(|s| {
                let o = g.obj(*s);
                o.is_spell() && o.has_keyword(KeywordKind::SplitSecond)
            }),
        }
    }

    fn says(&self, words: &[&str]) -> bool {
        self.texts
            .iter()
            .any(|t| words.iter().any(|w| t.contains(w)))
    }

    /// Whether an effect of something gone is about one of these.
    fn effect(&self, words: &[&str]) -> bool {
        words.iter().any(|w| self.effects.contains(w))
    }

    /// Whether something there, or an effect, gives or may give flash.
    fn flash(&self) -> bool {
        self.texts.iter().any(|t| says_flash(t))
            || self.says(&["any time you could cast an instant"])
            || self.effect(&["flash", "timing", "asthough", "custom"])
    }

    /// Whether an effect of something gone may forbid something.
    fn effect_forbids(&self) -> bool {
        self.effect(&[
            "cant", "can't", "only", "restrict", "prohibit", "forbid", "custom",
        ])
    }
}

/// Whether a text has the word "flash" (not "flashback").
fn says_flash(text: &str) -> bool {
    text.match_indices("flash")
        .any(|(i, _)| !text[i + 5..].starts_with(|c: char| c.is_alphabetic()))
}

/// The reasons against casting `card` with the characteristics `ch` (CR 601.3).
fn cast_reasons(
    g: &Game,
    p: PlayerId,
    b: &Board,
    card: ObjectId,
    ch: &Characteristics,
    method: &CastMethod,
) -> Reasons {
    let mut r = Reasons::default();
    let text = ch.rules_text.to_lowercase();
    if ch.is_land() {
        r.hard.push("a land can't be cast (305.9)");
    }
    if ch.mana_cost.is_none() && matches!(method, CastMethod::Normal | CastMethod::Half(_)) {
        r.hard.push("no mana cost (118.6)");
    }
    if b.split_second {
        r.hard.push("split second (702.61a)");
    }
    let instant = ch.is(CardType::Instant) || ch.has_keyword(KeywordKind::Flash);
    if !instant && !b.sorcery {
        // Effects of spells that have resolved ("the next creature spell you cast this turn
        // can be cast as though it had flash") are in the game's lists.
        let sneak = matches!(method, CastMethod::Keyword(KeywordKind::Sneak));
        let flash = sneak
            || says_flash(&text)
            || text.contains("any time you could cast an instant")
            || b.flash()
            || !g.next_spell_effects.is_empty();
        if flash {
            r.soft.push("timing, unless something gives it flash");
        } else {
            r.hard
                .push("not when a sorcery could be cast (117.1a, 307.1)");
        }
    }
    if ch.is_legendary() && (ch.is(CardType::Instant) || ch.is(CardType::Sorcery)) {
        let legend = g.permanents().any(|o| {
            o.controller == p
                && o.chars.is_legendary()
                && (o.chars.is_creature() || o.chars.is(CardType::Planeswalker))
        });
        if !legend {
            r.hard
                .push("a legendary spell without a legendary creature (205.4e)");
        }
    }
    let own = [
        "cast this spell only",
        "can't be cast",
        "can't cast",
        "cast ~ only",
        "but not from anywhere else",
    ];
    if own.iter().any(|w| text.contains(w)) {
        r.soft.push("its own text restricts casting it");
    }
    if text.contains("spend only mana") || text.contains("can't spend mana to cast this spell") {
        r.soft.push("only some mana may be spent on it");
    }
    let others = [
        "can't cast",
        "can't be cast",
        "can cast spells only",
        "can cast spells and activate abilities only",
        "cast spells only",
        "can't play",
        "can't enter",
        "can cast no more",
    ];
    if b.says(&others) || b.effect_forbids() {
        r.soft.push("another object or effect may forbid it");
    }
    if g.obj(card).zone != Zone::Hand(p) {
        r.soft.push("not in the player's hand");
    }
    r
}

/// The cost of an activated ability as its text has it: what's before the colon.
fn cost_text(a: &str) -> Option<&str> {
    let mut quoted = false;
    for (i, c) in a.char_indices() {
        match c {
            '"' | '“' | '”' => quoted = !quoted,
            ':' if !quoted => return Some(&a[..i]),
            _ => {}
        }
    }
    None
}

/// Whether a cost's text has something other than mana symbols and {T} to pay.
fn has_other_cost(cost: &str) -> bool {
    // An ability word or flavor word ("Metalcraft — {2}, {T}").
    let cost = cost.rsplit('—').next().unwrap_or(cost);
    let mut depth = 0;
    cost.to_lowercase()
        .replace("{q}", "untap")
        .chars()
        .any(|c| {
            match c {
                '{' => depth += 1,
                '}' => depth -= 1,
                _ => {}
            }
            depth == 0 && c.is_alphanumeric()
        })
}

/// The reasons against activating `a`, an activated ability of `src` (CR 602.2, 602.5).
fn activation_reasons(g: &Game, p: PlayerId, b: &Board, src: ObjectId, a: &Ability) -> Reasons {
    let mut r = Reasons::default();
    let o = g.obj(src);
    let text = a.text.to_lowercase();
    let cost = cost_text(&text);
    let AbilityKind::Activated(act) = &a.kind else {
        return r;
    };
    // Whose ability it is (CR 602.2).
    let who = if o.zone == Zone::Battlefield {
        o.controller
    } else {
        o.owner
    };
    let named = [
        "any player may activate",
        "any opponent may activate",
        "only your opponents may activate",
        "only any opponent may activate",
        "may activate this ability",
        "can activate this ability",
    ];
    let anyone = named.iter().any(|w| text.contains(w));
    if anyone {
        r.soft.push("who may activate it");
    } else if who != p {
        // (Piracy: "you may tap lands you don't control for mana".)
        if b.says(&["may activate", "can activate", "may tap"])
            || b.effect(&["activat", "tapformana"])
        {
            r.soft
                .push("another player's ability, unless something allows it");
        } else {
            r.hard.push("another player's ability (602.2)");
        }
    }
    // Where it functions (CR 113.6, 113.6m): the battlefield, unless its text says it
    // works from somewhere else.
    // A keyword ability works where the keyword's rules say.
    let keyword = text.split([' ', '—', '{']).next().unwrap_or_default();
    let home = match keyword {
        _ if cost.is_some() => None,
        "equip" | "crew" | "fortify" | "level" | "reconfigure" | "saddle" | "station"
        | "outlast" | "adapt" | "monstrosity" => Some(ZoneKind::Battlefield),
        "cycling" | "transmute" | "reinforce" | "bloodrush" | "forecast" | "ninjutsu"
        | "transfigure" => (keyword != "transfigure").then_some(ZoneKind::Hand),
        "scavenge" | "unearth" | "embalm" | "eternalize" | "encore" => Some(ZoneKind::Graveyard),
        k if k.ends_with("cycling") => Some(ZoneKind::Hand),
        _ => None,
    };
    let from = |w: &str| {
        let its = [
            "this card from your ",
            "~ from your ",
            "return this card from a ",
            "~ from a ",
        ];
        its.iter().any(|i| text.contains(&format!("{i}{w}")))
    };
    let works_in = |z: Option<ZoneKind>| match z {
        Some(ZoneKind::Graveyard) => {
            // ("Return this card and target land card from your graveyard to the battlefield.")
            let with = ["return this card and ", "return ~ and "];
            from("graveyard")
                || with.iter().any(|w| text.contains(w)) && text.contains("from your graveyard")
                || text.contains("~ is in your graveyard")
                || text.contains("this card is in your graveyard")
        }
        Some(ZoneKind::Hand) => {
            from("hand") || text.contains("discard this card") || text.contains("discard ~")
        }
        // "Exile this card from your graveyard" and "if it's exiled" aside, suspended cards
        // and cards exiled with counters have such abilities.
        Some(ZoneKind::Exile) => text.contains("exile"),
        _ => true,
    };
    let here = o.zone.kind();
    match home {
        Some(z) if here == Some(z) => {}
        Some(_) => r
            .hard
            .push("the keyword's ability functions in another zone"),
        None if cost.is_none() => r.soft.push("where a keyword's ability functions"),
        None if o.zone == Zone::Battlefield => {
            if works_in(Some(ZoneKind::Graveyard)) || works_in(Some(ZoneKind::Hand)) {
                r.soft
                    .push("it may function only in a hand or graveyard (113.6m)");
            }
        }
        None if o.zone == Zone::Command || works_in(here) => {
            r.soft.push("where it functions");
        }
        None => r.hard.push("it functions on the battlefield (113.6)"),
    }
    if o.phased_out {
        r.hard.push("phased out (702.26b)");
    }
    if b.split_second && !act.is_mana_ability {
        r.hard.push("split second (702.61b)");
    }
    match cost {
        Some(c) => {
            let sick =
                o.summoning_sick && o.chars.is_creature() && !o.has_keyword(KeywordKind::Haste);
            if c.contains("{t}") && o.tapped {
                r.hard.push("tapped (107.5)");
            }
            if c.contains("{q}") && !o.tapped {
                r.hard.push("untapped (107.6)");
            }
            if (c.contains("{t}") || c.contains("{q}")) && sick && o.zone == Zone::Battlefield {
                if b.says(&["haste", "summoning sick"]) || b.effect(&["haste", "sick", "custom"]) {
                    r.soft.push("came under control this turn");
                } else {
                    r.hard.push("came under control this turn (302.6)");
                }
            }
        }
        None if home.is_none() => r.soft.push("a keyword's ability"),
        None => {}
    }
    // A Class's level ability: "[Cost]: Level N" (CR 717.2a).
    let class_level = text
        .split_once(": level ")
        .and_then(|(_, n)| n.trim().trim_end_matches('.').parse::<u32>().ok());
    if class_level.is_some_and(|n| o.class_level.max(1) + 1 != n) {
        r.hard.push("the Class isn't at the level before (717.2a)");
    }
    if keyword == "reconfigure" && o.attached_to.is_none() {
        r.soft
            .push("reconfigure: one ability works only while it's attached (702.151a)");
    }
    let sorcery_only = text.contains("activate only as a sorcery")
        || text.contains("activate this ability only any time you could cast a sorcery")
        // CR 702.6a, 702.53a, 702.67a, 702.87a, 702.151a, 702.97a, 702.84a, 702.128a, 702.129a,
        // 702.141a, 702.171a, 702.184a, 702.107a.
        || home.is_some()
            && [
                "equip", "transmute", "fortify", "level", "reconfigure", "scavenge", "unearth",
                "embalm", "eternalize", "encore", "saddle", "station", "outlast",
            ]
            .contains(&keyword)
        || class_level.is_some()
        || loyalty(&text);
    if sorcery_only && !b.sorcery {
        if b.says(&["instant", "any player's turn", "any time"])
            || b.flash()
            || b.effect(&["activat", "instant"])
        {
            r.soft.push("sorcery timing, unless something changes it");
        } else {
            r.hard
                .push("not when a sorcery could be cast (602.5d, 606.3)");
        }
    }
    if loyalty(&text) && o.loyalty_activations_this_turn.values().sum::<u32>() > 0 {
        if b.says(&["loyalty abilit", "twice"]) || b.effect(&["loyalty", "activat"]) {
            r.soft.push("a second loyalty ability this turn");
        } else {
            r.hard.push("a second loyalty ability this turn (606.3)");
        }
    }
    let once = text.contains("activate only once each turn");
    // What its uses are counted under: with its text changed, those it had before.
    let used = mtg_engine::ability_origin::counted_as(a.uid);
    // A keyword ability's text is only the keyword, its card's says more (Leather Armor).
    if home.is_some()
        && o.activations_this_turn.contains_key(&used)
        && o.chars
            .rules_text
            .to_lowercase()
            .contains("activate only once each turn")
    {
        r.soft
            .push("activated this turn, and something is only once each turn");
    }
    if once && o.activations_this_turn.get(&used).copied().unwrap_or(0) > 0 {
        r.hard.push("activated once this turn (602.5b)");
    }
    let yours = text.contains("activate only during your turn");
    if yours && g.turn.active != p {
        r.hard.push("only during your turn (602.5b)");
    }
    // Before the turn's first declare attackers step begins, or if there's none, before what comes
    // after the precombat main phase.
    let before_attackers = text.contains("activate only before attackers are declared")
        || text.contains("activate only during your turn, before attackers are declared");
    let later = |s: &Step| *s > Step::BeginningOfCombat;
    if before_attackers && (later(&g.turn.step) || g.turn.step_log.iter().any(later)) {
        r.hard
            .push("attackers were declared (506.8a, 506.8d, 506.8g)");
    }
    // Rules the word before the ability adds to it. Something may allow activating exhaust
    // abilities again (CR 702.177b), or change what has attacked.
    let begins = |w: &str| text.starts_with(w);
    let so_far = |m: &BTreeMap<u64, u32>| m.get(&used).copied().unwrap_or(0);
    if begins("max speed") && g.player(p).speed != Some(4) {
        r.hard.push("without max speed (702.178a)");
    }
    if begins("solved") && !o.solved {
        r.hard.push("the Case isn't solved (702.169d)");
    }
    if (begins("exhaust") || begins("power-up")) && so_far(&o.activations) > 0 {
        r.soft.push("activated once already (702.177a, 702.193a)");
    }
    if begins("boast") {
        if so_far(&o.activations_this_turn) > 0 {
            r.hard.push("activated once this turn (602.5b)");
        }
        r.soft
            .push("boast: only if it attacked this turn (702.142a)");
    }
    if begins("forecast") {
        if g.turn.active != p || g.turn.step != Step::Upkeep {
            r.hard.push("forecast: only during your upkeep (702.57b)");
        } else if so_far(&o.activations_this_turn) > 0 {
            r.hard.push("activated once this turn (602.5b)");
        }
    }
    let limits = [
        "activate only",
        "activate no more",
        "activate this ability only",
    ];
    if limits.iter().any(|w| text.contains(w))
        && !(once && text.matches("activate only").count() == 1)
        && !(yours && text.matches("activate only").count() == 1)
        && !text.contains("activate only as a sorcery.")
        || text.contains(" and only ")
        || text.contains("activate only as a sorcery and")
        || text.contains("activate only as a sorcery.") && text.matches("activate").count() > 1
    {
        r.soft.push("its own \"activate only\"");
    }
    // "X is the mana value of that card": with no card exiled, X is undefined and can't be paid
    // (Prototype Portal's ruling of its {X}).
    if text.contains("{x}") && (text.contains("that card.") || text.contains("exiled card")) {
        r.soft.push("its X is a number there may not be (107.3c)");
    }
    let others = [
        "can't be activated",
        "can't activate",
        "or activate abilities",
        "activate abilities only",
        "can't cycle",
        "can't equip",
        "can't be equipped",
        "activated abilities",
        "abilities can't",
        "can't use",
    ];
    if b.says(&others) || b.effect(&["activat", "custom"]) {
        r.soft.push("another object or effect may forbid it");
    }
    r
}

/// Whether an ability's text is a loyalty ability's (CR 606.1): it starts with a loyalty
/// symbol.
fn loyalty(text: &str) -> bool {
    let t = text.trim_start_matches('[');
    let n = t.trim_start_matches(['+', '−', '-']);
    let Some(first) = n.chars().next() else {
        return false;
    };
    (first.is_ascii_digit() || first == 'x')
        && n.find(':')
            .is_some_and(|i| n[..i].trim_end_matches(']').len() <= 2)
}

/// The words for a target whose legality anyone can see: what follows "target" and whether an
/// object or player is one.
fn simple_target_exists(g: &Game, p: PlayerId, what: &str) -> Option<bool> {
    // An object nothing protects from being the target: it says nothing about targets, no
    // Aura, Equipment or effect could have given it hexproof, shroud or protection.
    let open = |id: ObjectId| {
        let o = g.obj(id);
        !o.phased_out
            && ![
                KeywordKind::Hexproof,
                KeywordKind::Shroud,
                KeywordKind::Protection,
            ]
            .iter()
            .any(|k| o.has_keyword(*k))
            && !o.chars.rules_text.to_lowercase().contains("target")
    };
    let any = |f: &dyn Fn(&mtg_engine::object::GameObject) -> bool| {
        g.battlefield.iter().any(|id| open(*id) && f(g.obj(*id)))
    };
    let foe = |q: PlayerId| q != p;
    Some(match what {
        "creature" => any(&|o| o.chars.is_creature()),
        "creature you control" => any(&|o| o.chars.is_creature() && o.controller == p),
        "creature an opponent controls" | "creature you don't control" => {
            any(&|o| o.chars.is_creature() && foe(o.controller))
        }
        "nonland permanent" => any(&|o| !o.chars.is_land()),
        "permanent" => any(&|_| true),
        "artifact" => any(&|o| o.chars.is(CardType::Artifact)),
        "enchantment" => any(&|o| o.chars.is(CardType::Enchantment)),
        "land" => any(&|o| o.chars.is_land()),
        "land you control" => any(&|o| o.chars.is_land() && o.controller == p),
        "artifact or enchantment" => {
            any(&|o| o.chars.is(CardType::Artifact) || o.chars.is(CardType::Enchantment))
        }
        "creature or planeswalker" => {
            any(&|o| o.chars.is_creature() || o.chars.is(CardType::Planeswalker))
        }
        _ => return None,
    })
}

/// What `text` says apart from the triggered abilities the spell or ability has or creates, whose
/// targets are chosen as those are put on the stack (CR 115.1a, 115.1d, 603.12), and apart from
/// what it does only if a cost was paid (601.2c): the targets chosen as the spell is cast or the
/// ability is activated. One such ability may be about a target of the spell's own ("When target
/// creature dies this turn, ...", Graceful Reprieve).
fn targeting_now(text: &str) -> String {
    const TRIGGERS: [&str; 3] = ["when ", "whenever ", "at the beginning "];
    const ABOUT_A_TARGET: [&str; 2] = ["when target ", "whenever target "];
    const PAID: [&str; 3] = [" was kicked", " was promised", " was paid"];
    let mut out = String::new();
    for s in text.split_inclusive(['.', '\n']) {
        if s.trim_start().starts_with("if ") && PAID.iter().any(|w| s.contains(w)) {
            continue;
        }
        // It begins a sentence, or follows a cost, a duration, a keyword or a quotation mark.
        let begins = |i: &usize| {
            let before = s[..*i].trim_end();
            before.is_empty() || before.ends_with([',', ':', '"', '—', '•'])
        };
        let all = TRIGGERS.iter().flat_map(|w| s.match_indices(w));
        let Some(at) = all.map(|(i, _)| i).filter(begins).min() else {
            out.push_str(s);
            continue;
        };
        let (now, ability) = s.split_at(at);
        out.push_str(now);
        if ABOUT_A_TARGET.iter().any(|w| ability.starts_with(w)) {
            out.extend(ability.split_inclusive(',').next());
        }
    }
    out
}

/// The text that says what the action targets, if it needs targets.
fn target_text(c: &Candidate) -> Option<String> {
    let text = &c.text;
    match c.action {
        // An Aura spell with enchant creature (CR 702.103a); a creature spell with a target
        // (CR 702.140a).
        Action::Cast {
            method: CastMethod::Keyword(KeywordKind::Bestow),
            ..
        } => Some("target creature.".into()),
        Action::Cast {
            method: CastMethod::Keyword(KeywordKind::Mutate),
            ..
        } => Some("target non-human creature".into()),
        _ => {
            // An Aura spell targets what it enchants (CR 303.4a), not what its abilities do.
            let enchant = text.lines().find_map(|l| l.strip_prefix("enchant "));
            match enchant {
                Some(what) => {
                    let what = what.split(" (").next().unwrap_or(what);
                    // "You can't choose an untapped permanent as this spell's target as you cast
                    // it." (Dream Leash; CR 601.2c)
                    let tapped = text.contains("you can't choose an untapped ");
                    let how = if tapped { "tapped " } else { "" };
                    Some(format!("target {how}{what}."))
                }
                // Its abilities' targets are chosen as those are put on the stack.
                None if c.permanent => None,
                None => {
                    let text = targeting_now(text);
                    if text.contains("target") {
                        return Some(text);
                    }
                    // "Earthbend N": "Target land you control becomes ..." (CR 701.66a), the
                    // keyword action that says so only in its rule.
                    text.contains("earthbend ")
                        .then(|| "target land you control.".into())
                }
            }
        }
    }
}

/// Why the engine says the action fails with its default choices.
fn engines_reason(g: &Game, p: PlayerId, a: &Action) -> String {
    let mut c = sandbox(g, |_| Box::new(PassiveAgent));
    let e = match a {
        Action::Activate { source, ability } => {
            c.activate_ability_unchecked(p, *source, *ability).err()
        }
        _ => c.perform_action(p, a.clone()).err(),
    };
    e.map_or(String::new(), |e| format!("{e:?}"))
}

/// Whether a "target" after `before` may be none at all: "up to one target creature", "any number
/// of target creatures" (CR 115.6).
fn target_optional(before: &str) -> bool {
    const HOW_MANY: [&str; 12] = [
        "one",
        "two",
        "three",
        "four",
        "five",
        "six",
        "x",
        "that",
        "many",
        "other",
        "another",
        "additional",
    ];
    let words = before.trim_end().rsplit_once("up to ").map(|(_, w)| w);
    before.ends_with("any number of ")
        || words.is_some_and(|w| w.split(' ').all(|w| HOW_MANY.contains(&w)))
}

/// Whether the text's one target exists, if it's one [`simple_target_exists`] can judge, or it
/// needs none.
fn simple_targets_exist(g: &Game, p: PlayerId, text: &str) -> Option<bool> {
    const PHRASES: [&str; 12] = [
        "creature you control",
        "creature an opponent controls",
        "creature you don't control",
        "creature or planeswalker",
        "artifact or enchantment",
        "nonland permanent",
        "creature",
        "permanent",
        "artifact",
        "enchantment",
        "land you control",
        "land",
    ];
    // The words that may follow without narrowing the choice.
    const NEXT: [&str; 17] = [
        ".", ",", ":", "'s", " gets", " gains", " loses", " until", " to its", " deals", " for",
        " can't", " doesn't", " becomes", " dies", " attacks", " is put",
    ];
    // The first of a list of kinds ("target artifact, enchantment, or legendary card from your
    // graveyard").
    const KINDS: [&str; 10] = [
        "artifact",
        "battle",
        "creature",
        "enchantment",
        "instant",
        "land",
        "or ",
        "nonland",
        "planeswalker",
        "sorcery",
    ];
    let list = |after: &str| {
        let next = after.strip_prefix(", ");
        next.is_some_and(|n| KINDS.iter().any(|k| n.starts_with(k)))
    };
    // "Creatures can't be the targets of spells." (Dense Foliage), of something there or of a spell
    // that has resolved: whether that's all of them isn't worked out. (The reminder text of
    // hexproof and shroud, "It can't be the target of spells or abilities.", isn't meant:
    // `simple_target_exists` knows those keywords.)
    let forbids = |t: &String| {
        let t = mtg_engine::oracle::strip_reminder(t);
        t.contains("can't be the target") || t.contains("can't be targeted")
    };
    if public_texts(g).iter().any(forbids)
        || format!("{:?}", g.rule_effects).contains("CantBeTargeted")
    {
        return None;
    }
    // Another mode can be chosen than one without a legal target (CR 700.2a).
    let modes = || text.lines().filter(|l| l.starts_with('•'));
    if modes().next().is_some() {
        let free = modes().any(|l| !l.contains("target") && !l.contains("earthbend "));
        return (free && text.contains("choose one")).then_some(true);
    }
    let mut seen = 0;
    let mut exists = Some(true);
    let mut rest = text;
    while let Some(i) = rest.find("target") {
        let before = &rest[..i];
        rest = &rest[i + "target".len()..];
        if target_optional(before) {
            continue;
        }
        seen += 1;
        // Several targets, or an earlier one's ("another target creature").
        if seen > 1
            || ["another ", "two ", "three ", "each ", "x "]
                .iter()
                .any(|w| before.ends_with(w))
        {
            return None;
        }
        let after = rest.strip_prefix(' ')?;
        let what = PHRASES.iter().find(|w| {
            after
                .strip_prefix(**w)
                .is_some_and(|n| NEXT.iter().any(|x| n.starts_with(x)) && !list(n))
        })?;
        exists = simple_target_exists(g, p, what);
        exists?;
    }
    exists
}

/// The ways of casting a card its own keywords give it, without anything else to pay than
/// mana, from the player's hand or their graveyard.
const FROM_HAND: [KeywordKind; 7] = [
    KeywordKind::Evoke,
    KeywordKind::Dash,
    KeywordKind::Blitz,
    KeywordKind::Overload,
    KeywordKind::Bestow,
    KeywordKind::Cleave,
    KeywordKind::Warp,
];
const FROM_GRAVEYARD: [KeywordKind; 6] = [
    KeywordKind::Flashback,
    KeywordKind::Disturb,
    KeywordKind::Escape,
    KeywordKind::JumpStart,
    KeywordKind::Retrace,
    KeywordKind::Harmonize,
];

/// Everything `p` could try to do, with the reasons against it.
fn candidates(g: &Game, p: PlayerId) -> Vec<Candidate> {
    let b = Board::new(g, p);
    let mut out: Vec<Candidate> = Vec::new();
    let me = g.player(p);
    let own_cards = me
        .hand
        .iter()
        .chain(&me.graveyard)
        .chain(
            g.exile
                .iter()
                .chain(&g.command)
                .filter(|c| g.obj(**c).owner == p),
        )
        .copied();
    for card in own_cards {
        let o = g.obj(card);
        if o.card.is_none() || o.face_down {
            continue;
        }
        let in_hand = o.zone == Zone::Hand(p);
        let mut ways: Vec<(CastMethod, FaceState, bool)> = Vec::new();
        for f in castable_faces(g, card) {
            ways.push((face_method(f), f, in_hand));
        }
        for k in o.chars.keywords() {
            let known = (in_hand && FROM_HAND.contains(&k.kind))
                || (o.zone == Zone::Graveyard(p) && FROM_GRAVEYARD.contains(&k.kind));
            let m = CastMethod::Keyword(k.kind);
            // Cast "transformed" (CR 702.146a): with the back face's targets.
            let face = match k.kind {
                KeywordKind::Disturb => FaceState::Back,
                _ => FaceState::Front,
            };
            if !ways.iter().any(|w| w.0 == m) {
                ways.push((m, face, known));
            }
        }
        for (m, f, judged) in ways {
            let mut ch = g.face_characteristics(card, f);
            if f == FaceState::Front {
                ch = o.chars.clone();
            }
            let text = ch.rules_text.to_lowercase();
            let mut reasons = cast_reasons(g, p, &b, card, &ch, &m);
            let mut other_cost =
                text.contains("additional cost") || text.contains("rather than pay");
            if let CastMethod::Keyword(k) = &m {
                if judged {
                    reasons.soft.retain(|r| *r != "not in the player's hand");
                }
                other_cost |= matches!(
                    k,
                    KeywordKind::Escape | KeywordKind::JumpStart | KeywordKind::Retrace
                ) || text.contains(&format!("{}—", k.name().to_lowercase()));
            }
            out.push(Candidate {
                subject: format!("cast {} ({m:?}, {:?})", ch.name, o.zone.kind()),
                action: Action::Cast { card, method: m },
                text,
                permanent: !ch.is(CardType::Instant) && !ch.is(CardType::Sorcery),
                reasons,
                other_cost,
                judged,
            });
        }
        if in_hand && o.chars.is_land() {
            let mut r = Reasons::default();
            let text = o.chars.rules_text.to_lowercase();
            if !b.sorcery {
                if text.contains("flash") || !g.next_spell_effects.is_empty() {
                    r.soft.push("a land with flash");
                } else {
                    r.hard
                        .push("not a main phase of their turn with an empty stack (305.1)");
                }
            }
            if me.lands_played_this_turn > 0 {
                let more = [
                    "additional land",
                    "any number of lands",
                    "play two",
                    "play three",
                ];
                if b.says(&more) || b.effect(&["land"]) || me.land_plays > 1 {
                    r.soft.push("a second land this turn");
                } else {
                    r.hard.push("a second land this turn (305.2)");
                }
            }
            if b.says(&["can't play", "can't enter"]) || b.effect_forbids() {
                r.soft.push("another object or effect may forbid it");
            }
            out.push(Candidate {
                action: Action::PlayLand { card },
                subject: format!("play {}", o.chars.name),
                text,
                permanent: false,
                reasons: r,
                other_cost: false,
                judged: true,
            });
        }
        if in_hand {
            for k in o.chars.keywords() {
                let mut r = cast_reasons(g, p, &b, card, &o.chars, &CastMethod::Free);
                let sa = match k.kind {
                    // CR 702.62a: any time they could begin to cast it.
                    KeywordKind::Suspend => SpecialAction::Suspend { card },
                    // CR 702.143a: any time they have priority during their turn.
                    KeywordKind::Foretell => {
                        r = Reasons::default();
                        if g.turn.active != p {
                            if b.says(&["foretell"]) {
                                r.soft.push("foretelling on another player's turn");
                            } else {
                                r.hard
                                    .push("foretelling on another player's turn (702.143a)");
                            }
                        }
                        SpecialAction::Foretell { card }
                    }
                    // CR 702.170a: a main phase of their turn, the stack empty.
                    KeywordKind::Plot => {
                        r = Reasons::default();
                        if !b.sorcery {
                            r.hard
                                .push("plotting when no sorcery could be cast (702.170a)");
                        }
                        SpecialAction::Plot { card }
                    }
                    _ => continue,
                };
                out.push(Candidate {
                    action: Action::Special(sa),
                    subject: format!("{} {}", k.kind.name(), o.chars.name),
                    text: String::new(),
                    permanent: false,
                    reasons: r,
                    other_cost: false,
                    judged: true,
                });
            }
        }
    }
    // Permanents that were cast or turned face down with a cost to turn them face up (CR
    // 702.37e, 702.168d).
    for id in &g.battlefield {
        let o = g.obj(*id);
        if !o.face_down || o.phased_out {
            continue;
        }
        // The card's own, or those the token was created with (CR 111.3).
        let printed = mtg_engine::facedown::revealed_characteristics(g, *id);
        let has_cost = printed
            .keywords()
            .into_iter()
            .any(|k| matches!(k.kind, KeywordKind::Morph | KeywordKind::Disguise));
        let text = printed.rules_text.to_lowercase();
        let mut r = Reasons::default();
        if o.controller != p {
            r.hard.push("another player's face-down permanent (116.2b)");
        }
        if b.says(&["can't be turned face up", "face up"]) || b.effect_forbids() {
            r.soft.push("another object or effect may forbid it");
        }
        // Without its abilities once it's face up, it has no such cost (CR 702.37e, 702.168d).
        if b.says(&["lose all abilities", "loses all abilities"])
            || format!("{:?}", g.effects).contains("RemoveAllAbilities")
        {
            r.soft.push("it may lose its abilities");
        }
        let nonmana = ["morph—", "disguise—"].iter().any(|w| text.contains(w));
        out.push(Candidate {
            action: Action::Special(SpecialAction::TurnFaceUp { obj: *id }),
            subject: format!("turn face up {}", printed.name),
            text: String::new(),
            permanent: false,
            reasons: r,
            other_cost: nonmana,
            judged: has_cost,
        });
    }
    let objects = g
        .battlefield
        .iter()
        .chain(&me.hand)
        .chain(&me.graveyard)
        .chain(&g.exile)
        .chain(&g.command)
        .copied();
    for id in objects {
        let o = g.obj(id);
        for a in &o.chars.abilities {
            if !matches!(a.kind, AbilityKind::Activated(_)) {
                continue;
            }
            let text = a.text.to_lowercase();
            out.push(Candidate {
                action: Action::Activate {
                    source: id,
                    ability: a.uid,
                },
                subject: format!(
                    "activate {}: \"{}\" ({:?})",
                    o.chars.name,
                    a.text,
                    o.zone.kind()
                ),
                reasons: activation_reasons(g, p, &b, id, a),
                other_cost: cost_text(&text).is_none_or(has_other_cost),
                text,
                permanent: false,
                judged: true,
            });
        }
    }
    out
}

/// What [`candidates`] leaves out: the other ways of casting the player's cards, and whatever
/// else is `listed`. Nothing is read about why one of these isn't possible.
fn others<'a>(
    g: &Game,
    p: PlayerId,
    known: &[Candidate],
    listed: impl Iterator<Item = &'a Action>,
) -> Vec<Candidate> {
    let me = g.player(p);
    let cards = me.hand.iter().chain(&me.graveyard).chain(&g.exile);
    let ways = cards.chain(&g.command).flat_map(|c| {
        let options = g.cast_options(p, *c).into_iter();
        options.map(|o| Action::Cast {
            card: *c,
            method: o.method,
        })
    });
    let mut out: Vec<Candidate> = Vec::new();
    for action in ways.chain(listed.cloned()) {
        if matches!(action, Action::Pass | Action::Concede)
            || known.iter().chain(&out).any(|c| c.action == action)
        {
            continue;
        }
        let (what, id) = match &action {
            Action::Cast { card, method } => {
                let how = match method {
                    CastMethod::Alternative(_) => "an alternative cost".into(),
                    m => format!("{m:?}"),
                };
                (format!("cast, {how}"), Some(*card))
            }
            Action::PlayLand { card } => ("play".into(), Some(*card)),
            Action::Activate { source, .. } => ("activate".into(), Some(*source)),
            Action::Special(s) => match s {
                SpecialAction::Other { name, .. } => (name.clone(), s.object()),
                _ => ("take a special action".into(), s.object()),
            },
            _ => (format!("{action:?}"), None),
        };
        let mut text = String::new();
        let mut of = String::new();
        if let Some(o) = id.and_then(|id| g.try_obj(id)) {
            text = o.chars.rules_text.to_lowercase();
            of = format!(": {} ({:?})", o.chars.name, o.zone.kind());
        }
        out.push(Candidate {
            action,
            subject: format!("{what}{of}"),
            text,
            permanent: false,
            reasons: Reasons::default(),
            other_cost: true,
            judged: false,
        });
    }
    out
}

/// What makes the list count on mana or objects a payment can't use twice or can't use for
/// this spell (register `castability-is-optimistic`), if anything there does.
fn optimism(g: &Game, p: PlayerId, c: &Candidate) -> Option<&'static str> {
    let own: Vec<String> = g
        .battlefield
        .iter()
        .filter(|id| g.obj(**id).controller == p)
        .flat_map(|id| {
            let ch = &g.obj(*id).chars;
            std::iter::once(ch.rules_text.to_lowercase())
                .chain(ch.abilities.iter().map(|a| a.text.to_lowercase()))
        })
        .collect();
    let on_board = |w: &str| own.iter().any(|t| t.contains(w));
    // ("Spells you cast that target ~ cost {2} less to cast.")
    let on_a_choice = |w: &str| {
        let choice = |t: &str| t.contains("target") || t.contains(" if ");
        let mut lines = own.iter().flat_map(|t| t.lines());
        lines.any(|t| t.contains(w) && choice(t))
    };
    let in_pool = &g.player(p).mana_pool.mana;
    let restricted = in_pool.iter().any(|m| m.restriction.is_some());
    if restricted || on_board("spend this mana only") || on_board("can't be spent") {
        return Some("mana only some spells may be paid with");
    }
    let tapped_for = ["convoke", "improvise", "delve", "waterbend"];
    if tapped_for.iter().any(|w| c.text.contains(w) || on_board(w)) {
        return Some("objects counted for mana and for convoke, improvise or delve");
    }
    let depends = [
        "less to cast if",
        "less to cast for each target",
        "more to cast if",
    ];
    if depends.iter().any(|w| c.text.contains(w)) {
        return Some("a reduction that depends on a choice");
    }
    let changes = ["more to cast", "less to cast", "less to activate"];
    if changes.iter().any(|w| on_a_choice(w)) {
        return Some("a change of costs that depends on a choice");
    }
    None
}

/// Checks the priority decision of `p` in `g`.
pub fn check(g: &Game, p: PlayerId, sum: &mut Summary) -> Vec<Finding> {
    let mut found = Vec::new();
    sum.decisions += 1;
    let mut real = sandbox(g, |_| Box::new(PassiveAgent));
    // (What's tried isn't part of the game watched.)
    real.observer = None;
    let mut rich = real.clone();
    enrich(&mut rich, p);
    let listed_in = |g: &Game| {
        let mut c = g.clone();
        let mut v = c.legal_actions(p);
        v.extend(mana_ability_actions(&c, p));
        v
    };
    let (in_real, in_rich) = (listed_in(&real), listed_in(&rich));
    let mut tried = candidates(&real, p);
    tried.extend(others(&real, p, &tried, in_real.iter().chain(&in_rich)));
    let show_board = std::env::var_os("MTG_EXACT_BOARD").is_some();
    for c in tried {
        let mut say = |kind, detail: String| {
            if show_board {
                eprintln!("{kind:?} {}:\n{}", c.subject, board(&real, p));
            }
            found.push(Finding {
                kind,
                subject: c.subject.clone(),
                detail,
            })
        };
        let hard = !c.reasons.hard.is_empty();
        let free_of_reasons = !hard && c.reasons.soft.is_empty();
        let activation = matches!(c.action, Action::Activate { .. });
        let (mut taken_real, mut taken_rich) = (false, false);
        for (game, listed, taken, rich) in [
            (&real, &in_real, &mut taken_real, false),
            (&rich, &in_rich, &mut taken_rich, true),
        ] {
            sum.tried += 1;
            let listed = listed.contains(&c.action);
            sum.listed += u64::from(listed);
            let what = if rich {
                "with plenty of mana"
            } else {
                "as it is"
            };
            // (With a reason against it, one try is enough to see that it's refused.)
            let tries = if listed { 12 } else { TRIES };
            let (by_default, any) = if hard && !listed && !activation {
                let t = perform(&mut game.clone(), p, &c.action);
                (t, t)
            } else {
                take(game, p, &c.action, tries)
            };
            // (It may need a certain target, which none of those tries chose: "as though it had
            // flash if it targets a permanent you control".)
            let any = any || listed && can_take(game, p, &c.action);
            *taken = any;
            if listed {
                sum.by_default += u64::from(by_default);
                if hard {
                    say(
                        Kind::OfferedAgainstARule,
                        format!("{what}: {}", c.reasons.hard.join("; ")),
                    );
                } else if any && !by_default && !rich && !can_take(game, p, &c.action) {
                    say(Kind::DroppedByTheApi, what.to_string());
                } else if !any && rich {
                    say(
                        Kind::OfferedButImpossible,
                        format!("{what}; the engine: {}", engines_reason(game, p, &c.action)),
                    );
                }
            } else if any && !activation && hard {
                say(
                    Kind::TakenAgainstARule,
                    format!("{what}: {}", c.reasons.hard.join("; ")),
                );
            } else if any && free_of_reasons {
                say(Kind::NotOffered, what.to_string());
            } else if any && !activation {
                // The engine's own way of casting has accepted it, whatever a text says.
                say(
                    Kind::NotOffered,
                    format!("{what}; though: {}", c.reasons.soft.join("; ")),
                );
            }
        }
        let (listed, listed_rich) = (in_real.contains(&c.action), in_rich.contains(&c.action));
        if listed && !taken_real && taken_rich && !hard {
            match optimism(&real, p, &c) {
                Some(why) => sum.because(&format!("listed, optimistic: {why}"), &c.subject, true),
                None => say(Kind::OfferedButUnpayable, String::new()),
            }
        }
        if listed && !listed_rich {
            say(
                Kind::Unexplained,
                "listed, but not once there's more mana".into(),
            );
        }
        if listed || taken_real {
            if !listed && !free_of_reasons {
                let r = c.reasons.hard.iter().chain(&c.reasons.soft);
                for r in r {
                    sum.because(r, &c.subject, !hard);
                }
            }
            continue;
        }
        // Not listed and not possible. Why?
        if hard {
            sum.because(c.reasons.hard[0], &c.subject, false);
        } else if taken_rich {
            // Only the mana is missing.
            match take_with_mana_by_hand(&real, p, &c.action) {
                Some(with) if listed_rich => {
                    say(Kind::NotOfferedForItsCost, format!("with mana of {with}"))
                }
                _ => sum.because("not enough mana", &c.subject, false),
            }
        } else if !c.judged {
            sum.because("a way of casting it doesn't have now", &c.subject, false);
        } else if !c.reasons.soft.is_empty() {
            sum.because(c.reasons.soft[0], &c.subject, true);
        } else if c.other_cost {
            sum.because("a cost other than mana", &c.subject, true);
        } else if let Some(text) = target_text(&c) {
            match simple_targets_exist(&real, p, &text) {
                Some(true) => say(
                    Kind::Unexplained,
                    format!(
                        "it has a legal target, or needs none; the engine: {}",
                        engines_reason(&real, p, &c.action)
                    ),
                ),
                Some(false) => sum.because("no legal target there", &c.subject, false),
                None => sum.because("no legal target, by the engine", &c.subject, true),
            }
        } else {
            let why = engines_reason(&real, p, &c.action);
            say(Kind::Unexplained, format!("the engine: {why}"));
        }
    }
    found
}

/// What the agents of one game found.
#[derive(Default)]
pub struct Record {
    pub summary: Summary,
    /// Findings, with the turn of each.
    pub findings: Vec<(u32, Finding)>,
}

/// Wraps an agent, checking every `every`th of its priority decisions: the actions
/// ([`check`]) and the layers' independence from order.
pub struct ExactAgent<A: Agent> {
    pub inner: A,
    every: u32,
    seen: u32,
    record: Arc<Mutex<Record>>,
}

impl<A: Agent> ExactAgent<A> {
    pub fn new(inner: A, every: u32, record: Arc<Mutex<Record>>) -> Self {
        ExactAgent {
            inner,
            every: every.max(1),
            seen: 0,
            record,
        }
    }
}

impl<A: Agent> Agent for ExactAgent<A> {
    fn name(&self) -> &str {
        self.inner.name()
    }

    fn decide(&mut self, g: &Game, p: PlayerId, d: &Decision) -> Answer {
        if matches!(d, Decision::Priority { .. }) && g.result.is_none() {
            self.seen += 1;
            if self.seen % self.every == 0 {
                let mut sum = Summary::default();
                let mut found = check(g, p, &mut sum);
                match layer_order::check(g, u64::from(self.seen), 2) {
                    Ok(c) => sum.reordered += c.objects,
                    Err(detail) => found.push(Finding {
                        kind: Kind::OrderDependent,
                        subject: String::new(),
                        detail,
                    }),
                }
                let mut r = self.record.lock().unwrap_or_else(|e| e.into_inner());
                r.summary.merge(&sum);
                for f in found {
                    if !r.findings.iter().any(|(_, x)| *x == f) {
                        r.findings.push((g.turn.number, f));
                    }
                }
            }
        }
        self.inner.decide(g, p, d)
    }
}

/// Plays the game of `config` and `decks` with random agents, checking every `every`th
/// priority decision of each.
pub fn check_game(
    config: GameConfig,
    decks: Vec<Vec<Arc<CardDef>>>,
    seed: u64,
    every: u32,
) -> Record {
    let record: Arc<Mutex<Record>> = Arc::default();
    let agents: Vec<Box<dyn Agent>> = (0..decks.len() as u64)
        .map(|i| {
            let inner = RandomAgent::new(seed.wrapping_mul(31).wrapping_add(i));
            Box::new(ExactAgent::new(inner, every, record.clone())) as Box<dyn Agent>
        })
        .collect();
    let mut g = Game::new(config, decks, agents);
    crate::prepare_game(&mut g);
    g.run();
    let mut r = record.lock().unwrap_or_else(|e| e.into_inner());
    std::mem::take(&mut *r)
}

#[cfg(test)]
mod tests {
    use super::*;
    use mtg_engine::testing::*;
    use mtg_engine::{cr, ruling};

    /// Whether what the spell `name` must target is there, as the check reads its text: `None` if
    /// it says of no target, `Some(None)` if that isn't worked out.
    fn target_there(t: &mut TestGame, name: &str) -> Option<Option<bool>> {
        let card = t.hand(P0, name);
        t.g.recompute();
        let of_it = |c: &Candidate| matches!(c.action, Action::Cast { card: c, .. } if c == card);
        let found = candidates(&t.g, P0).into_iter().find(of_it).unwrap();
        target_text(&found).map(|text| simple_targets_exist(&t.g, P0, &text))
    }

    /// The targets a spell must have to be cast are its own: not those of a permanent spell's
    /// abilities, nor ones that may be none, nor the kicked spell's; and a keyword action's rule
    /// may name one.
    #[test]
    fn the_targets_a_spell_needs_are_read_from_its_text() {
        cr!("115.1a", "115.1b", "115.1d", "115.6", "601.2c", "701.66a");
        let no_target = Some(Some(false));
        let fine = Some(Some(true));
        let mut t = TestGame::new(2);
        for (name, expected) in [
            // "Return target creature to its owner's hand."
            ("Unsummon", no_target),
            // "When this creature enters, return target creature to its owner's hand."
            ("Man-o'-War", None),
            // "Enchant creature"
            ("Pacifism", no_target),
            // "Tap up to one target creature. Scry 1, then draw a card."
            ("Plunge into Winter", fine),
            // "Exile target artifact or enchantment. If this spell was kicked, exile target nonland
            // permanent instead."
            ("Tear Asunder", no_target),
            // "Earthbend 3. Then each creature you control ...": "Target land you control becomes ..."
            ("Earthshape", no_target),
            // "When target creature dies this turn, return that card to the battlefield ..."
            ("Graceful Reprieve", no_target),
            // "Until end of turn, whenever target creature deals damage, you gain that much life."
            ("Spiritualize", no_target),
            // "Until end of turn, target creature gets +4/+4 and gains trample, wither, and "When
            // this creature attacks, target creature blocks it this turn if able.""
            ("Tower Above", no_target),
            // "Until end of turn, creatures you control gain "When this creature dies, it deals 2
            // damage to target creature an opponent controls.""
            ("Showstopper", None),
            // "Target player draws two cards. ...": not worked out.
            ("Combat Tutorial", Some(None)),
            // "Draw two cards."
            ("Divination", None),
        ] {
            assert_eq!(target_there(&mut t, name), expected, "{name}");
        }
        for c in ["Forest", "Grizzly Bears"] {
            t.battlefield(P0, c);
        }
        for name in [
            "Unsummon",
            "Pacifism",
            "Earthshape",
            "Graceful Reprieve",
            "Spiritualize",
            "Tower Above",
        ] {
            assert_eq!(target_there(&mut t, name), fine, "{name}");
        }
        assert_eq!(target_there(&mut t, "Tear Asunder"), no_target);
    }

    /// "Enchant permanent" and "You can't choose an untapped permanent as this spell's target as
    /// you cast it.": a permanent there isn't enough.
    #[test]
    fn an_aura_spell_that_needs_a_tapped_permanent_isnt_missed_without_one() {
        cr!("601.2c", "303.4a");
        for tapped in [false, true] {
            let mut t = TestGame::new(2);
            t.lands(P0, "Island", 5);
            let giant = t.battlefield(P1, "Hill Giant");
            t.g.obj_mut(giant).tapped = tapped;
            let card = t.hand(P0, "Dream Leash");
            t.set_step(P0, mtg_engine::turn::Step::PrecombatMain);
            t.g.turn.priority = Some(P0);
            let method = CastMethod::Normal;
            let cast = Action::Cast { card, method };
            assert_eq!(t.g.legal_actions(P0).contains(&cast), tapped);
            let found = check(&t.g, P0, &mut Summary::default());
            assert!(found.is_empty(), "{tapped}");
        }
    }

    /// Katilda, Dawnhart Martyr is cast with disturb as Katilda's Rising Dawn, a white Aura with
    /// "Enchant creature": Black Knight has protection from white.
    #[test]
    fn an_aura_spell_cast_with_disturb_isnt_missed_without_a_creature_to_enchant() {
        cr!("702.146a", "303.4a", "601.2c", "702.16b");
        for (creature, castable) in [
            (None, false),
            (Some("Black Knight"), false),
            (Some("Grizzly Bears"), true),
        ] {
            let mut t = TestGame::new(2);
            t.lands(P0, "Plains", 5);
            if let Some(c) = creature {
                t.battlefield(P1, c);
            }
            let card = t.graveyard(P0, "Katilda, Dawnhart Martyr");
            t.set_step(P0, mtg_engine::turn::Step::PrecombatMain);
            t.g.turn.priority = Some(P0);
            let method = CastMethod::Keyword(KeywordKind::Disturb);
            let cast = Action::Cast { card, method };
            assert_eq!(
                t.g.legal_actions(P0).contains(&cast),
                castable,
                "{creature:?}"
            );
            let found = check(&t.g, P0, &mut Summary::default());
            assert!(found.is_empty(), "{creature:?}");
        }
    }

    /// Flash Photography: "You may cast this spell as though it had flash if it targets a permanent
    /// you control." Of the many permanents it could target only one lets it be cast now.
    #[test]
    fn a_spell_that_only_one_of_many_targets_lets_be_cast_isnt_reported_as_impossible() {
        cr!("601.2c", "601.3b");
        let mut t = TestGame::new(2);
        for _ in 0..35 {
            t.battlefield(P1, "Grizzly Bears");
        }
        let own = t.battlefield(P0, "Hill Giant");
        let card = t.hand(P0, "Flash Photography");
        t.set_step(P1, Step::Upkeep);
        t.g.turn.priority = Some(P0);
        let found = check(&t.g, P0, &mut Summary::default());
        let found: Vec<_> = found.iter().map(|f| (f.kind, &f.subject)).collect();
        assert!(found.is_empty(), "{found:?}");
        enrich(&mut t.g, P0);
        t.cast(P0, card).target(own).go();
    }

    /// Humility: "All creatures lose all abilities and have base power and toughness 1/1." Face up,
    /// Exit Specialist would have no disguise cost to pay.
    #[test]
    fn a_creature_that_loses_its_disguise_isnt_missed_as_one_to_turn_face_up() {
        cr!("702.168d", "116.2b");
        ruling!(
            "Exit Specialist",
            "If a face-down creature loses its abilities, it can't be turned face up with a disguise ability because it will no longer have a disguise ability (or a disguise cost) once face up."
        );
        for humility in [false, true] {
            let mut t = TestGame::new(2);
            t.lands(P0, "Island", 5);
            let card = t.hand(P0, "Exit Specialist");
            let disguise = CastMethod::FaceDown(KeywordKind::Disguise);
            let spell = t.cast(P0, card).method(disguise).go();
            t.resolve_all();
            if humility {
                t.battlefield(P1, "Humility");
            }
            t.g.recompute();
            t.g.turn.priority = Some(P0);
            let obj = t.g.current(spell);
            let turn = Action::Special(SpecialAction::TurnFaceUp { obj });
            assert_eq!(t.g.legal_actions(P0).contains(&turn), !humility);
            let found = check(&t.g, P0, &mut Summary::default());
            assert!(found.is_empty(), "{humility}");
        }
    }

    /// Cackling Counterpart's copy of Battering Craghorn has its morph cost, {1}{R}{R}, and
    /// Backslide turns it face down.
    #[test]
    fn a_face_down_tokens_morph_cost_is_judged_as_a_cards_is() {
        cr!("702.37e", "111.3", "116.2b");
        for (mountains, possible) in [(3, true), (2, false)] {
            let mut t = TestGame::new(2);
            t.lands(P0, "Island", 5);
            let craghorn = t.battlefield(P0, "Battering Craghorn");
            let copy = t.hand(P0, "Cackling Counterpart");
            t.cast(P0, copy).target(craghorn).go();
            t.resolve_all();
            let token = t.g.permanents().find(|o| o.is_token()).unwrap().id;
            let backslide = t.hand(P0, "Backslide");
            t.cast(P0, backslide).target(token).go();
            t.resolve_all();
            t.lands(P0, "Mountain", mountains);
            t.g.recompute();
            t.g.turn.priority = Some(P0);
            let turn = Action::Special(SpecialAction::TurnFaceUp { obj: token });
            assert_eq!(t.g.legal_actions(P0).contains(&turn), possible);
            let known = candidates(&t.g, P0);
            assert!(known.iter().any(|c| c.action == turn && c.judged));
            let found = check(&t.g, P0, &mut Summary::default());
            assert!(found.is_empty(), "{mountains} Mountains");
        }
    }

    /// Wu Longbowman: "{T}: This creature deals 1 damage to any target. Activate only during your
    /// turn, before attackers are declared.", which is in the turn's first combat phase.
    #[test]
    fn an_ability_for_before_attackers_are_declared_isnt_missed_after_that() {
        cr!("506.8a", "506.8d", "506.8g", "602.5b");
        ruling!(
            "Wu Longbowman",
            "before the beginning of the declare attackers step of the first"
        );
        let attacked = vec![Step::BeginningOfCombat, Step::DeclareAttackers];
        for (before, step, active, allowed) in [
            (vec![], Step::PrecombatMain, P0, true),
            (vec![], Step::BeginningOfCombat, P0, true),
            (vec![], Step::PrecombatMain, P1, false),
            (vec![], Step::DeclareAttackers, P0, false),
            (vec![], Step::PostcombatMain, P0, false),
            (attacked, Step::BeginningOfCombat, P0, false),
        ] {
            let mut t = TestGame::new(2);
            let wu = t.battlefield(P0, "Wu Longbowman");
            t.g.turn.step_log = before;
            t.set_step(active, step);
            t.g.turn.priority = Some(P0);
            let ability = t.obj(wu).chars.abilities[0].uid;
            let shoot = Action::Activate {
                source: wu,
                ability,
            };
            let on = format!("{step:?} of {active:?}");
            assert_eq!(t.g.legal_actions(P0).contains(&shoot), allowed, "{on}");
            assert!(check(&t.g, P0, &mut Summary::default()).is_empty(), "{on}");
        }
    }

    /// "Assist (Another player can pay up to {3} of this spell's cost.)": Fan Favorite ({3}{B})
    /// can be cast with one Swamp if an opponent pays the rest, which no one does by default.
    #[test]
    fn a_spell_with_assist_is_tried_with_another_players_help() {
        cr!("702.132a", "601.2g", "601.2h");
        for (theirs, castable) in [(3, true), (2, false)] {
            let mut t = TestGame::new(2);
            t.lands(P0, "Swamp", 1);
            t.lands(P1, "Swamp", theirs);
            let card = t.hand(P0, "Fan Favorite");
            t.set_step(P0, mtg_engine::turn::Step::PrecombatMain);
            t.g.turn.priority = Some(P0);
            let method = CastMethod::Normal;
            let cast = Action::Cast { card, method };
            assert_eq!(t.g.legal_actions(P0).contains(&cast), castable);
            assert_eq!(take(&t.g, P0, &cast, 0), (false, castable));
            assert!(check(&t.g, P0, &mut Summary::default()).is_empty());
        }
    }

    /// Yume, Chronicler of Valor gives the first spell of its controller's turn assist: Hill
    /// Giant ({3}{R}) can be cast with one Mountain if an opponent pays the rest, and an external
    /// agent is offered it.
    #[test]
    fn a_spell_given_assist_is_tried_with_another_players_help() {
        cr!("702.132a", "601.2g", "601.2h");
        for (yume, theirs, castable) in [(true, 3, true), (true, 2, false), (false, 3, false)] {
            let mut t = TestGame::new(2);
            if yume {
                t.battlefield(P0, "Yume, Chronicler of Valor");
            }
            t.lands(P0, "Mountain", 1);
            t.lands(P1, "Swamp", theirs);
            let card = t.hand(P0, "Hill Giant");
            t.set_step(P0, mtg_engine::turn::Step::PrecombatMain);
            t.g.turn.priority = Some(P0);
            let method = CastMethod::Normal;
            let cast = Action::Cast { card, method };
            assert_eq!(t.g.legal_actions(P0).contains(&cast), castable);
            assert_eq!(take(&t.g, P0, &cast, 0), (false, castable));
            assert_eq!(can_take(&t.g, P0, &cast), castable);
            assert_eq!(check(&t.g, P0, &mut Summary::default()), []);
        }
    }
}
