//! A copy of an ability or of a spell does what the original does (CR 707.10, 707.10b,
//! 707.10f; `docs/PROPERTIES.md`, property 11).
//!
//! [`check_card`] puts each ability of a card on the stack that it can in a small fixture:
//! its activated abilities (activated from the battlefield, the hand and the graveyard,
//! with plenty of mana), and the triggered abilities that trigger as it enters, as spells
//! are cast, as it attacks, as turns begin and as it dies. A card that isn't a land is cast in
//! each way it can be from the hand and the graveyard (normally, as another of its faces, for
//! an alternative cost), several times with other choices. Whenever such an ability or the
//! spell is on top of the stack, the game goes on twice from there: once the original
//! resolves, once a copy of it (`copy::copy_spell`, what Strionic Resonator, Lithoform Engine,
//! Rings of Brighthearth and Twincast do, with its targets unchanged) resolves in its place,
//! the original having been taken off the stack. The agents choose alike in both, and both
//! boards must come out the same: once it has resolved, and for a permanent spell again as
//! the next turn begins.
//!
//! What the rules make different is left out: the card of the original spell (a copy has
//! none, CR 707.10), spells and abilities whose text asks how they were cast or activated or
//! what mana was spent (a copy isn't cast or activated, CR 707.10; see [`about_the_casting`]),
//! and what comes out differently for a permanent whose text tells the token that a copy
//! becomes from the card ([`tells_a_token_apart`]).

use super::copies::{board, enter, fill_pool, is_instant_or_sorcery, is_permanent_card};
use super::copies::{spell_fixture, vanilla};
use crate::ability::{vars, without_ability_uids, Ability, AbilityKind};
use crate::agents::RandomAgent;
use crate::card::CardDef;
use crate::decision::{Action, Agent, Answer, PassiveAgent};
use crate::events::MoveCause;
use crate::game::{DelayedTrigger, Game};
use crate::object::*;
use crate::testing::{P0, P1};
use crate::turn::{Stage, Step};
use crate::types::*;
use std::sync::Arc;

/// What checking a card did.
#[derive(Clone, Debug, Default)]
pub struct Checked {
    /// Copies of the card's abilities and spells whose outcome was compared.
    pub abilities: u64,
    pub spells: u64,
    /// Not compared, or come out differently, for the reason the text gives
    /// ([`about_the_casting`], [`tells_a_token_apart`]).
    pub exempt: u64,
    pub differences: Vec<String>,
}

/// The agents that make the choices as a spell is cast and once the copy is made: the engine's
/// defaults, then random ones, every other one of which pays each additional cost there is.
fn agents(seed: u64) -> Vec<Box<dyn Agent>> {
    (0..2)
        .map(|p| -> Box<dyn Agent> {
            if seed == 0 {
                Box::new(PassiveAgent)
            } else {
                Box::new(Chooser {
                    others: RandomAgent::new(seed * 2 + p),
                    pays: seed % 2 == 0,
                })
            }
        })
        .collect()
}

/// A random agent that never acts at priority. ([`RandomAgent`] pays no optional costs.)
struct Chooser {
    others: RandomAgent,
    pays: bool,
}

impl Agent for Chooser {
    fn decide(&mut self, g: &Game, p: PlayerId, d: &crate::decision::Decision) -> Answer {
        use crate::decision::Decision as D;
        match d {
            D::Priority { .. } | D::DeclareAttackers { .. } | D::DeclareBlockers { .. } => {
                PassiveAgent.decide(g, p, d)
            }
            D::OptionalCost {
                repeatable, max, ..
            } if self.pays => {
                if *repeatable {
                    Answer::Number(max.unwrap_or(2).min(2).into())
                } else {
                    Answer::Bool(true)
                }
            }
            // "If this spell is represented by a card, you may exile this card encoded on a
            // creature you control" (CR 702.99a): a copy that asked would show.
            D::ChooseEntities {
                source: Some(s),
                prompt,
                candidates,
                ..
            } if prompt.ends_with("(cipher)") => {
                let copy = usize::from(g.obj(*s).kind == ObjKind::SpellCopy);
                Answer::Entities(candidates.iter().take(copy).copied().collect())
            }
            _ => self.others.decide(g, p, d),
        }
    }
}

/// Whether the text asks something a copy answers otherwise, not having been cast (CR 707.10):
/// what mana was spent to cast it, and whether, when or from where it was cast. For the copy, the
/// original is "another spell" its controller has cast (Burrog Barrage, Lock and Load); and only
/// the original's card is in a graveyard afterwards, for a token that goes on counting the cards
/// there (Sound the Call, Seize the Storm).
fn about_the_casting(text: &str) -> bool {
    let t = text.to_lowercase();
    let asked = ["spent", "was cast from", "wasn't cast from"];
    let when = [
        "cast this spell during",
        "cast another",
        "other spells you've cast",
        "other instant and sorcery spell you've cast",
        "first spell you've cast",
    ];
    asked.iter().chain(&when).any(|w| t.contains(w))
        || (t.contains("\"this token") && t.contains("graveyard"))
}

/// Whether the text of a permanent spell gives a reason for the token that a copy of it becomes to
/// fare otherwise than the permanent the original becomes (asked once it has): that it was cast,
/// when, from where (escaping is being cast from a graveyard, CR 702.138b) and after which other
/// spells (CR 707.10); that it's a token (CR 111.1); that it comes back to the battlefield or is
/// exiled to be cast again, which only a card does (CR 111.8, 702.88a); or, once it has left
/// (`gone`), that it looks at the cards of a graveyard.
fn tells_a_token_apart(text: &str, gone: bool) -> bool {
    let mut t = crate::oracle::strip_reminder(text).to_lowercase();
    let cast = [
        "you cast it",
        "you cast him",
        "you cast her",
        "you cast them",
        "was cast",
        "were cast",
        "wasn't cast",
        "weren't cast",
        "didn't cast",
        "when you cast this spell",
        "cast this card from your graveyard",
        "it escaped",
        "escapes with",
        "other spell cast this turn",
        "rebound",
    ];
    if cast.iter().any(|w| t.contains(w)) || (gone && t.contains("graveyard")) {
        return true;
    }
    let comes_back = |s: &str| s.contains("return") && s.contains("to the battlefield");
    if t.split('.').any(comes_back) {
        return true;
    }
    // The tokens it creates are created by both.
    while let Some(from) = t.find("create") {
        let to = t[from..].find("token").map_or(t.len(), |i| from + i + 5);
        t.replace_range(from..to, "");
    }
    t.contains("token")
}

fn text_of(g: &Game, id: ObjectId) -> String {
    let o = g.obj(id);
    match o.stack.as_deref().map(|s| &s.kind) {
        Some(StackKind::Activated { ability, .. } | StackKind::Triggered { ability, .. }) => {
            ability.text.clone()
        }
        _ => o.chars.rules_text.to_string(),
    }
}

/// The game after the top of the stack resolves, with everything that puts on the stack.
fn play_out(mut g: Game, rest: usize) -> Game {
    g.resolve_top();
    g.settle();
    let mut guard = 0;
    while g.stack.len() > rest && guard < 40 && g.result.is_none() {
        g.resolve_top();
        g.settle();
        guard += 1;
    }
    g.recompute();
    g
}

/// A keyword without the ids of the objects it names ("... This effect doesn't remove #103.").
fn without_ids(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut id = false;
    for c in s.chars() {
        id = c == '#' || (id && c.is_ascii_digit());
        if c == '#' || !id {
            out.push(c);
        }
    }
    out
}

/// What [`board`] leaves out: the permanents' colors, types and abilities, the cards in hands
/// and libraries, and how many effects and delayed triggered abilities there are. `skip`: the
/// card of the original spell.
fn lasting(g: &Game, skip: ObjectId) -> String {
    let mut permanents: Vec<String> = Vec::new();
    for id in &g.battlefield {
        let c = &g.obj(*id).chars;
        let ability = |a: &Ability| match &a.kind {
            AbilityKind::Keyword(k) => without_ids(&without_ability_uids(|| format!("{k:?}"))),
            _ => a.text.clone(),
        };
        let mut abilities: Vec<String> = c.abilities.iter().map(ability).collect();
        abilities.sort();
        let (types, colors) = (c.card_types, c.colors);
        permanents.push(format!(
            "{}: {types:?} {:?} {colors:?} {abilities:?}",
            c.name, c.subtypes
        ));
    }
    permanents.sort();
    let mut out = permanents.join("\n");
    for p in &g.players {
        for (what, cards) in [("hand", &p.hand), ("library", &p.library)] {
            let cards = cards.iter().filter(|c| **c != skip);
            let mut names: Vec<&str> = cards.map(|c| g.obj(*c).chars.name.as_str()).collect();
            names.sort();
            out += &format!("\n{what} of P{} {names:?}", p.id.0);
        }
    }
    // (Only the original, cast from the hand, rebounds: CR 702.88a.)
    let rebound = |d: &&DelayedTrigger| {
        g.obj(skip).zone == Zone::Exile
            && d.ctx
                .vars
                .get(&vars::IT)
                .is_some_and(|v| v[..] == [Entity::Object(skip)])
    };
    let delayed = g.delayed_triggers.iter().filter(|d| !rebound(d));
    let mut delayed: Vec<u8> = delayed.map(|d| d.controller.0).collect();
    delayed.sort();
    out += &format!(
        "\neffects {} {} {} {}, delayed triggers of {delayed:?}, extra turns {:?}\n",
        g.effects.len(),
        g.rule_effects.len(),
        g.player_effects.len(),
        g.replacements.len(),
        g.extra_turns
    );
    out
}

/// The spell or ability on top of the stack against a copy of it, resolved in its place.
fn compare(g: &Game, what: &str, out: &mut Checked) {
    let Some(&top) = g.stack.last() else {
        return;
    };
    let ability = g.obj(top).kind == ObjKind::StackAbility;
    if about_the_casting(&text_of(g, top)) {
        out.exempt += 1;
        return;
    }
    let rest = g.stack.len() - 1;
    for seed in 0..2 {
        let mut a = g.clone();
        a.set_agents(agents(seed));
        a.observer = None;
        let mut b = a.clone();
        b.set_agents(agents(seed));
        let events = b.events.len();
        let by = b.obj(top).controller;
        let Some(_) = crate::copy::copy_spell(&mut b, top, by, false) else {
            return;
        };
        if ability {
            b.stack.retain(|id| *id != top);
            b.objects[top.0 as usize].zone = Zone::Nowhere;
        } else {
            // Another object now (CR 400.7), so that it's still known as a spell that was cast,
            // and where no card counts cards ("cards you own in exile and in your graveyard"):
            // from exile too, where a spell cast with flashback goes instead.
            b.move_object(top, Zone::Command, MoveCause::Effect, None);
            let gone = b.current(top);
            if b.obj(gone).zone != Zone::Command {
                b.move_object(gone, Zone::Command, MoveCause::Effect, None);
            }
        }
        // That the copy was made isn't what's compared ("whenever you copy a spell").
        b.events.truncate(events);
        b.dirty = true;
        b.recompute();
        let mut a = play_out(a, rest);
        let mut b = play_out(b, rest);
        if ability {
            out.abilities += 1;
        } else {
            out.spells += 1;
        }
        let outcome = |g: &Game| board(g, Some(g.current(top))) + &lasting(g, g.current(top));
        // What a permanent spell became, once more when the turn has ended: "at the beginning
        // of the next end step", "until end of turn".
        let permanent = !ability && g.obj(top).chars.card_types.has_permanent_type();
        for later in [false, true] {
            if later {
                if !permanent {
                    break;
                }
                a = next_turn(a);
                b = next_turn(b);
            }
            let (x, y) = (outcome(&a), outcome(&b));
            if x == y {
                continue;
            }
            let gone = a.obj(a.current(top)).zone != Zone::Battlefield;
            if permanent && tells_a_token_apart(&text_of(g, top), gone) {
                out.exempt += 1;
                return;
            }
            let diff: Vec<String> = x
                .lines()
                .zip(y.lines())
                .filter(|(l, m)| l != m)
                .take(6)
                .map(|(l, m)| format!("  original: {l}\n  copy:     {m}"))
                .collect();
            let lengths = (x.lines().count(), y.lines().count());
            out.differences.push(format!(
                "{what}, {:?}: the copy's outcome differs (choices {seed}; {lengths:?} lines{}):\n{}",
                text_of(g, top),
                if later { "; the next turn" } else { "" },
                diff.join("\n")
            ));
            return;
        }
    }
}

/// The game as the next turn begins, nobody acting on the way.
fn next_turn(mut g: Game) -> Game {
    let turn = g.turn.number;
    g.run_until(3000, |g| {
        g.turn.number > turn && g.turn.stage == Stage::Priority
    });
    g.recompute();
    g
}

/// Resolves everything on the stack above `rest` objects, comparing each ability of
/// `subject`'s card with its copy as it comes to the top.
fn resolve_comparing(g: &mut Game, rest: usize, card: &str, what: &str, out: &mut Checked) {
    g.settle();
    let mut guard = 0;
    while g.stack.len() > rest && guard < 30 && g.result.is_none() {
        let top = g.stack[g.stack.len() - 1];
        if about(g, top, card) {
            compare(g, what, out);
        }
        g.resolve_top();
        g.settle();
        guard += 1;
    }
}

/// Whether the object on the stack is an ability of the card with this name.
fn about(g: &Game, id: ObjectId, card: &str) -> bool {
    match g.obj(id).stack.as_deref().map(|s| &s.kind) {
        Some(StackKind::Activated { source, .. } | StackKind::Triggered { source, .. }) => g
            .obj(*source)
            .card
            .as_ref()
            .is_some_and(|c| c.name.as_str() == card),
        _ => false,
    }
}

/// Goes on until `done`, comparing the card's abilities on the way.
fn advance_comparing(
    g: &mut Game,
    card: &str,
    what: &str,
    out: &mut Checked,
    done: impl Fn(&Game) -> bool,
) {
    let mut last = None;
    for _ in 0..30 {
        let stop = |g: &Game| {
            g.turn.stage == Stage::Priority
                && g.stack
                    .last()
                    .is_some_and(|t| Some(*t) != last && about(g, *t, card))
        };
        if !g.run_until(3000, |g| done(g) || stop(g)) || !stop(g) {
            return;
        }
        compare(g, what, out);
        last = g.stack.last().copied();
    }
}

/// Activates each ability of `subject` its controller could, each in a copy of the game,
/// comparing it with a copy.
fn activate_each(g: &Game, subject: ObjectId, card: &str, what: &str, out: &mut Checked) {
    let mut g = g.clone();
    for ty in crate::mana::ManaType::ALL {
        g.players[0].mana_pool.add_type(ty, 8);
    }
    g.turn.priority = Some(P0);
    let actions: Vec<Action> = g
        .legal_actions(P0)
        .into_iter()
        .filter(|a| matches!(a, Action::Activate { source, .. } if *source == subject))
        .take(8)
        .collect();
    for a in actions {
        for seed in 0..2 {
            let mut c = g.clone();
            c.set_agents(agents(seed));
            let rest = c.stack.len();
            if c.perform_action(P0, a.clone()).is_err() {
                continue;
            }
            crate::mana_abilities::empty_pool(&mut c, P0);
            resolve_comparing(&mut c, rest, card, what, out);
        }
    }
}

/// Casts a spell of `p`'s for the "whenever a player casts a spell" abilities.
fn cast_a_spell(g: &mut Game, p: PlayerId, card: &str) -> bool {
    let id = g.create_card_object(crate::card::card(card), p, Zone::Hand(p));
    g.players[p.idx()].hand.push(id);
    g.dirty = true;
    g.recompute();
    for ty in crate::mana::ManaType::ALL {
        g.players[p.idx()].mana_pool.add_type(ty, 2);
    }
    g.turn.priority = Some(p);
    let cast = g.cast_spell(p, id, CastMethod::Normal).is_ok();
    crate::mana_abilities::empty_pool(g, p);
    cast
}

fn check_permanent(def: &Arc<CardDef>, out: &mut Checked) {
    let card = def.name.as_str();
    let mut t = spell_fixture();
    t.resolve_all();
    // A creature that has already lost its summoning sickness, for costs that tap one, and
    // cards in the library to look at and find.
    t.custom(P0, vanilla("Tapper"), Zone::Battlefield);
    for p in [P0, P1] {
        for c in [
            "Forest",
            "Shock",
            "Grizzly Bears",
            "Sol Ring",
            "Island",
            "Pacifism",
        ] {
            t.library_top(p, c);
        }
    }
    // From the hand and the graveyard.
    for zone in [Zone::Hand(P0), Zone::Graveyard(P0)] {
        let mut c = t.g.clone();
        c.set_agents(agents(0));
        let id = c.create_card_object(def.clone(), P0, zone);
        match zone {
            Zone::Hand(_) => c.players[0].hand.push(id),
            _ => c.players[0].graveyard.push(id),
        }
        c.dirty = true;
        c.recompute();
        activate_each(&c, id, card, &format!("activated from {zone:?}"), out);
    }
    // Entering.
    let subject = enter(&mut t, P0, def, FaceState::Front);
    let mut g = t.g.clone();
    g.set_agents(agents(0));
    resolve_comparing(&mut g, 0, card, "as it entered", out);
    let alive = |g: &Game| {
        let cur = g.current(subject);
        g.is_live(cur) && g.obj(cur).zone == Zone::Battlefield
    };
    if !alive(&g) || g.result.is_some() {
        return;
    }
    let cur = g.current(subject);
    g.objects[cur.0 as usize].summoning_sick = false;
    activate_each(&g, cur, card, "activated", out);
    // Spells of both players.
    for p in [P0, P1] {
        for spell in ["Shock", "Ornithopter"] {
            let mut c = g.clone();
            c.set_agents(agents(0));
            c.turn.active = p;
            if cast_a_spell(&mut c, p, spell) {
                resolve_comparing(&mut c, 0, card, "as a spell was cast", out);
            }
        }
    }
    // Dying (or leaving the battlefield).
    {
        let mut c = g.clone();
        c.set_agents(agents(0));
        let cur = c.current(subject);
        c.move_object(
            cur,
            Zone::Graveyard(P0),
            crate::events::MoveCause::Effect,
            None,
        );
        resolve_comparing(&mut c, 0, card, "as it went to the graveyard", out);
    }
    // Attacking, and the turns after that.
    let mut c = g.clone();
    let cur = c.current(subject);
    if c.obj(cur).is_creature() {
        c.set_agents(vec![
            Box::new(Attacks(cur)) as Box<dyn Agent>,
            Box::new(PassiveAgent),
        ]);
        c.objects[cur.0 as usize].tapped = false;
        advance_comparing(&mut c, card, "in combat", out, |g| {
            g.turn.step == Step::EndOfCombat && g.turn.stage == Stage::Priority
        });
    }
    c.set_agents(agents(0));
    let turn = c.turn.number;
    advance_comparing(&mut c, card, "in a turn", out, |g| {
        g.turn.number > turn + 2 && g.turn.step == Step::PrecombatMain
    });
}

/// Attacks player 1 with one creature.
struct Attacks(ObjectId);

impl Agent for Attacks {
    fn decide(&mut self, g: &Game, p: PlayerId, d: &crate::decision::Decision) -> Answer {
        match d {
            crate::decision::Decision::DeclareAttackers { options }
                if options.iter().any(|(a, _)| *a == self.0) =>
            {
                Answer::Attackers(vec![(self.0, Entity::Player(P1))])
            }
            _ => PassiveAgent.decide(g, p, d),
        }
    }
}

/// The ways P0 could cast the card now, each once: normally, as another of its faces, for an
/// alternative cost, from its graveyard, ... Not face down: a copy of a face-down spell is face up
/// (register `a-copy-of-a-face-down-spell-is-face-up`).
fn ways_to_cast(g: &mut Game, card: ObjectId) -> Vec<CastMethod> {
    g.turn.priority = Some(P0);
    let mut ways: Vec<CastMethod> = Vec::new();
    for a in g.legal_actions(P0) {
        match a {
            Action::Cast { card: c, method }
                if c == card
                    && !matches!(method, CastMethod::FaceDown(_))
                    && !ways.contains(&method) =>
            {
                ways.push(method);
            }
            _ => {}
        }
    }
    ways
}

/// Casts the card in each way it can be, from the hand and the graveyard.
fn check_spell(def: &Arc<CardDef>, out: &mut Checked) {
    for zone in [Zone::Hand(P0), Zone::Graveyard(P0)] {
        let mut t = spell_fixture();
        for p in [P0, P1] {
            for c in [
                "Forest",
                "Shock",
                "Grizzly Bears",
                "Sol Ring",
                "Island",
                "Pacifism",
            ] {
                t.library_top(p, c);
            }
        }
        let id = t.custom(P0, (**def).clone(), zone);
        fill_pool(&mut t, P0);
        for instant_speed in [true, false] {
            if !instant_speed {
                t.resolve_all();
            }
            let ways = ways_to_cast(&mut t.g, id);
            for way in &ways {
                for seed in 0..3 {
                    let mut g = t.g.clone();
                    g.set_agents(agents(seed));
                    let Ok(spell) = g.cast_spell(P0, id, way.clone()) else {
                        continue;
                    };
                    g.flush_events();
                    g.settle();
                    let mut guard = 0;
                    while g.stack.last() != Some(&spell) && g.stack.contains(&spell) && guard < 20 {
                        g.resolve_top();
                        g.settle();
                        guard += 1;
                    }
                    if g.stack.last() == Some(&spell) {
                        compare(&g, &format!("cast ({way:?})"), out);
                    }
                }
            }
            if !ways.is_empty() {
                break;
            }
        }
    }
}

/// Checks a card (see the module docs).
pub fn check_card(def: &Arc<CardDef>) -> Checked {
    let mut out = Checked::default();
    if is_instant_or_sorcery(def) {
        check_spell(def, &mut out);
    } else if is_permanent_card(def) && def.characteristics(FaceState::Front).is_permanent_type() {
        check_permanent(def, &mut out);
        if !def.front().chars.is(CardType::Land) {
            check_spell(def, &mut out);
        }
    }
    for d in &mut out.differences {
        *d = format!("{}: {d}", def.name);
    }
    out.differences.sort();
    out.differences.dedup();
    out
}

/// [`check_card`] over `cards`, catching panics (each reported as a difference).
pub fn check_cards(cards: &[Arc<CardDef>]) -> Checked {
    let mut all = Checked::default();
    for def in cards {
        match std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| check_card(def))) {
            Ok(c) => {
                all.abilities += c.abilities;
                all.spells += c.spells;
                all.exempt += c.exempt;
                all.differences.extend(c.differences);
            }
            Err(e) => all.differences.push(format!(
                "{}: panic: {}",
                def.name,
                e.downcast_ref::<String>()
                    .cloned()
                    .or_else(|| e.downcast_ref::<&str>().map(|s| s.to_string()))
                    .unwrap_or_default()
            )),
        }
    }
    all
}
