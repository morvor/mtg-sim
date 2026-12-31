//! Plays a [`Timeline`] and compares everything it says is true. `exact_ask.rs` answers the
//! questions; here are the board, the players' actions, and the facts.

use super::ask::brief;
use super::exact_ask::{key, lock, takes_priority, Doing, ExactPlayer, Key, State, KEPT};
use super::run::{self, find_card, same, Checked, Loose};
use super::timeline::{Outcome as End, *};
use super::{text, Step};
use crate::game_guard::Progress;
use mtg_engine::ability::{Ability, AbilityKind};
use mtg_engine::card::{CardDb, CardDef, Layout};
use mtg_engine::decision::{Action, Agent, SpecialAction};
use mtg_engine::events::Event;
use mtg_engine::game::{AttackSide, Game, GameConfig, GameResult, Variant};
use mtg_engine::keywords::{Keyword, KeywordKind};
use mtg_engine::mana::ManaType;
use mtg_engine::object::{CastMethod, FaceState, ObjKind, StackInfo, StackKind, Zone};
use mtg_engine::turn::{Stage, TurnState};
use mtg_engine::types::*;
use std::collections::BTreeMap;
use std::sync::{Arc, Mutex, MutexGuard};

/// Units of a turn (a step's beginning or end, a player's priority) after which a scenario is
/// stuck.
const MAX_STEPS: u32 = 5_000;

/// The letters and digits of a name, in lower case: names are written differently ("Urza's",
/// "Urzas"; "TimeLord", "Time Lord").
pub fn slug(s: &str) -> String {
    s.chars()
        .filter(|c| c.is_alphanumeric())
        .flat_map(char::to_lowercase)
        .collect()
}

pub fn same_word(a: &str, b: &str) -> bool {
    a.eq_ignore_ascii_case(b) || slug(a) == slug(b)
}

/// The labels of a timeline and what its references mean.
#[derive(Clone, Default)]
pub struct Names {
    pub players: Vec<String>,
    pub labels: BTreeMap<String, ObjectId>,
    /// Cards that count as newer than their number says: the number after which they were
    /// renewed, and their place among those renewed with them.
    renewed: BTreeMap<ObjectId, (u32, usize)>,
}

impl Names {
    /// These cards, reordered in a library where they were seen, count as new from now on.
    pub fn renewed(&mut self, g: &Game, cards: &[ObjectId]) {
        let after = g.objects.last().map_or(0, |o| o.id.0);
        let cards = cards.iter().enumerate();
        self.renewed
            .extend(cards.map(|(i, o)| (*o, (after, i + 1))));
    }

    /// Since there were `had` objects a spell may have become a permanent, which counts as older
    /// than the cards moved as it entered.
    fn entered(&mut self, g: &Game, had: usize) {
        let new = g.objects.iter().skip(had);
        let new = new.filter(|o| o.zone == Zone::Battlefield);
        let new = new.filter(|o| o.prev.is_some_and(|p| was_spell(g, p)));
        let after = (had as u32).saturating_sub(1);
        self.renewed.extend(new.map(|o| (o.id, (after, 0))));
    }

    /// A reference to the very object.
    pub fn id(e: &Entity) -> Ref {
        match e {
            Entity::Object(o) => Ref::Id(o.0),
            Entity::Player(p) => Ref::Seat(p.idx()),
        }
    }

    pub fn show(&self, g: &Game, e: Entity) -> String {
        match e {
            Entity::Player(p) => self.players[p.idx()].clone(),
            Entity::Object(o) => {
                let label = self.labels.iter().find(|(_, x)| **x == o);
                let name = &g.obj(o).chars.name;
                match label {
                    Some((l, _)) => format!("${l} ({name})"),
                    None => format!("{name} [{}]", o.0),
                }
            }
        }
    }

    /// What a reference names now; nothing if it doesn't exist (any more).
    pub fn find(&self, g: &Game, r: &Ref) -> Option<Entity> {
        let e = self.find_ever(g, r)?;
        match e {
            Entity::Object(o) if !matches!(r, Ref::Gone(..)) && !exists(g, o) => None,
            e => Some(e),
        }
    }

    /// Which of `of`, objects about to enter, a number after those that exist means: with two
    /// Humans, "Human#3" is the first Human token entering.
    pub fn entering(&self, g: &Game, of: &[ObjectId], r: &Ref) -> Option<usize> {
        let Ref::Named(n, i) = r else {
            return None;
        };
        let want = slug(n);
        let there = g.objects.iter().map(|o| o.id);
        let there = there.filter(|o| exists(g, *o) && is_card(g, *o, &want));
        let nth = (*i as usize).checked_sub(1 + there.count())?;
        let new = |i: &usize| !exists(g, of[*i]) && is_card(g, of[*i], &want);
        (0..of.len()).filter(new).nth(nth)
    }

    /// What a reference names, though it may have left.
    pub fn find_ever(&self, g: &Game, r: &Ref) -> Option<Entity> {
        let on_stack = |of: &Ref, triggered: bool| {
            let src = self.find_ever(g, of)?.object()?;
            g.stack.iter().rev().copied().find(|id| {
                match g.obj(*id).stack.as_ref().map(|s| &s.kind) {
                    Some(StackKind::Triggered { source, .. }) => triggered && *source == src,
                    Some(StackKind::Activated { source, .. }) => !triggered && *source == src,
                    _ => false,
                }
            })
        };
        let object = match r {
            Ref::Id(n) => ObjectId(*n),
            Ref::Seat(i) => return Some(Entity::Player(PlayerId(*i as u8))),
            Ref::Label(l) => match self.labels.get(l) {
                Some(id) => *id,
                None => {
                    let i = self.players.iter().position(|p| p == l)?;
                    return Some(Entity::Player(PlayerId(i as u8)));
                }
            },
            Ref::Named(n, i) => {
                let want = slug(n);
                let nth = (*i as usize).checked_sub(1)?;
                let of = g.objects.iter().map(|o| o.id);
                let mut of: Vec<ObjectId> = of
                    .filter(|o| exists(g, *o) && is_card(g, *o, &want))
                    .collect();
                of.sort_by_key(|o| self.renewed.get(o).copied().unwrap_or((o.0, 0)));
                *of.get(nth)?
            }
            Ref::Gone(n, i) => {
                let want = slug(n);
                let nth = (*i as usize).checked_sub(1)?;
                g.objects
                    .iter()
                    .filter(|o| !exists(g, o.id) && is_card(g, o.id, &want))
                    .map(|o| o.id)
                    .nth(nth)?
            }
            Ref::TriggerOf(of) => on_stack(of, true)?,
            Ref::AbilityOf(of) => on_stack(of, false)?,
            Ref::SpellOf(of) => {
                let mut id = self.find_ever(g, of)?.object()?;
                // (The card, before it was cast or since.)
                loop {
                    if g.obj(id).zone == Zone::Stack || g.obj(id).ceased_in.is_some() {
                        break id;
                    }
                    let was = g.obj(id).prev.filter(|p| was_spell(g, *p));
                    match was.or(g.obj(id).next) {
                        Some(n) => id = n,
                        None => return None,
                    }
                    if was_spell(g, id) {
                        break id;
                    }
                }
            }
            Ref::NoSource => return None,
            Ref::Stack(n) => {
                let i = g.stack.len().checked_sub(*n as usize)?;
                *g.stack.get(i)?
            }
        };
        Some(Entity::Object(object))
    }

    /// Whether a reference means this object. (Where only a name is said, any with the name
    /// will do: which of several alike it is isn't what is checked.)
    fn means(&self, g: &Game, r: &Ref, id: ObjectId) -> bool {
        match r {
            Ref::TriggerOf(of) | Ref::AbilityOf(of) => {
                let (src, triggered) = match g.obj(id).stack.as_ref().map(|s| &s.kind) {
                    Some(StackKind::Triggered { source, .. }) => (*source, true),
                    Some(StackKind::Activated { source, .. }) => (*source, false),
                    _ => return false,
                };
                triggered == matches!(r, Ref::TriggerOf(_)) && self.means(g, of, src)
            }
            Ref::Named(n, _) | Ref::Gone(n, _) => is_card(g, id, &slug(n)),
            Ref::SpellOf(of) => {
                let o = g.obj(id);
                o.zone == Zone::Stack
                    && o.kind != ObjKind::StackAbility
                    && match self.find_ever(g, of).and_then(|e| e.object()) {
                        Some(x) => o.chars.name == g.obj(x).chars.name,
                        None => false,
                    }
            }
            r => self.find_ever(g, r) == Some(Entity::Object(id)),
        }
    }
}

fn was_spell(g: &Game, id: ObjectId) -> bool {
    g.obj(id).stack.is_some() && g.obj(id).kind != ObjKind::StackAbility
}

/// Whether the object is still the one it was (CR 400.7).
fn exists(g: &Game, id: ObjectId) -> bool {
    g.is_live(id) && !matches!(g.obj(id).zone, Zone::Nowhere)
}

/// The name of an object's card, or the one a token or copy was made with.
pub fn printed_name(g: &Game, id: ObjectId) -> &str {
    let o = g.obj(id);
    o.card
        .as_ref()
        .map_or(o.base.name.as_str(), |c| c.name.as_str())
}

/// Whether the object's card (or what a token is printed with) has a face of that name.
fn is_card(g: &Game, id: ObjectId, want: &str) -> bool {
    let o = g.obj(id);
    if o.kind == ObjKind::StackAbility {
        return false;
    }
    // (An emblem has no name; it's told by what it comes from.)
    if let (ObjKind::Emblem, Some((by, _))) = (o.kind, o.created_by) {
        return format!("{}emblem", slug(&g.obj(by).chars.name)) == want;
    }
    let is = |n: &str| {
        let s = slug(n);
        s == want || o.kind == ObjKind::Token && format!("{s}token") == want
    };
    match &o.card {
        Some(c) => is(&c.name) || c.faces.iter().any(|f| is(&f.chars.name)),
        None => is(&o.base.name),
    }
}

/// Whether an object counts as one with that name: by the names it has now, on the battlefield
/// and off it.
fn has_name(g: &Game, id: ObjectId, name: &str) -> bool {
    let o = g.obj(id);
    let want = slug(name);
    let c = &o.chars;
    if o.kind == ObjKind::Emblem {
        return is_card(g, id, &want);
    }
    slug(&c.name) == want
        || c.names().any(|n| {
            let n = slug(n);
            n == want || o.kind == ObjKind::Token && format!("{n}token") == want
        })
        || o.zone != Zone::Battlefield
            && o.zone != Zone::Stack
            && o.card.as_ref().is_some_and(|x| slug(&x.name) == want)
}

struct Runner {
    g: Game,
    state: Arc<Mutex<State>>,
    progress: Arc<Progress>,
    /// How many events of the turn had happened at the last priority.
    seen: (u32, usize),
    /// How many objects there were when a player last had priority.
    had: usize,
    last_turn: u32,
}

/// How often a scenario is played with other answers to what only this engine asks.
const MOST_WAYS: usize = 64;

/// Whether these are targets a copy or a changed spell kept ([`KEPT`]).
fn kept(targets: &[(String, Vec<Ref>)]) -> bool {
    targets.iter().all(|(n, _)| n.starts_with(KEPT))
}

/// Plays `t`. Where the engine asks something the scenario says nothing about, as its source
/// has no such question, it's played with each answer until one fits all it says; the
/// question is noted. `Err`: it can't be set up, or asks for something the format has no words for.
pub fn play(t: &Timeline, progress: Arc<Progress>) -> Result<run::Outcome, String> {
    let (mut best, ways, unread) = play_once(t, &progress, vec![])?;
    let mut notes: Vec<String> = Vec::new();
    let mut next: Vec<Vec<usize>> = Vec::new();
    let add = |next: &mut Vec<Vec<usize>>, picks: &[usize], ways: &[usize]| {
        for i in picks.len()..ways.len() {
            for a in 1..ways[i] {
                let mut p = picks.to_vec();
                p.resize(i, 0);
                p.push(a);
                next.push(p);
            }
        }
    };
    if !best.failures.is_empty() {
        add(&mut next, &[], &ways);
    }
    // (What is told of a failure is of the way that has the fewest.)
    let mut how: Vec<usize> = Vec::new();
    let brief = |f: &[String]| brief(f.first().map_or("", String::as_str), 300);
    let mut i = 0;
    while i < next.len().min(MOST_WAYS) {
        let picks = next[i].clone();
        i += 1;
        let (out, ways, _) = match play_once(t, &progress, picks.clone()) {
            Ok(x) => x,
            Err(e) => {
                notes.push(format!("played otherwise {picks:?}: can't be: {e}"));
                continue;
            }
        };
        if out.failures.is_empty() {
            return Ok(out);
        }
        add(&mut next, &picks, &ways);
        let (picks, out) = match out.failures.len() < best.failures.len() {
            true => (
                std::mem::replace(&mut how, picks),
                std::mem::replace(&mut best, out),
            ),
            false => (picks, out),
        };
        let why = brief(&out.failures);
        notes.push(format!("played otherwise {picks:?}: {why}"));
    }
    // (What went wrong may be for want of an answer the format has no words for.)
    match unread.filter(|_| !best.failures.is_empty()) {
        Some(e) => Err(e),
        None => {
            best.notes.extend(notes);
            Ok(best)
        }
    }
}

/// Plays it with these answers to what only this engine asks; also how many answers each such
/// question has, and the first of its answers that the format has no words for.
fn play_once(
    t: &Timeline,
    progress: &Arc<Progress>,
    picks: Vec<usize>,
) -> Result<(run::Outcome, Vec<usize>, Option<String>), String> {
    let b = &t.board;
    let mut state = State {
        picks,
        ..State::default()
    };
    state.names.players = b.players.iter().map(|p| p.name.clone()).collect();
    state.dungeons = b.players.iter().map(|p| p.dungeons.clone()).collect();
    for e in &t.entries {
        let k = (e.turn, e.step, e.player);
        state.queues.entry(k).or_default().push(e.clone());
    }
    let state = Arc::new(Mutex::new(state));
    let agents: Vec<Box<dyn Agent>> = (0..b.players.len())
        .map(|seat| {
            Box::new(ExactPlayer {
                seat,
                state: state.clone(),
                progress: progress.clone(),
            }) as Box<dyn Agent>
        })
        .collect();
    let g = Game::new(config(b), vec![vec![]; b.players.len()], agents);
    let mut r = Runner {
        g,
        state,
        progress: progress.clone(),
        seen: (0, 0),
        had: 0,
        last_turn: t.entries.iter().map(|e| e.turn).max().unwrap_or(b.turn),
    };
    r.g.logging = true;
    r.set_up(b)?;
    r.run();
    let mut s = lock(&r.state).clone();
    if s.unread.is_none() && s.failures.is_empty() {
        for f in &t.end {
            if let Err(e) = r.check(f, &s.names) {
                match e.strip_prefix(UNREADABLE) {
                    Some(e) => s.unread = Some(e.to_string()),
                    None => s.failures.push(format!("at the end: {e}")),
                }
            }
        }
    }
    if let Some(u) = s.unread {
        return Err(u);
    }
    if t.end.is_empty() && t.entries.is_empty() {
        s.failures.push("nothing is checked".into());
    }
    let log = r.g.log.iter().map(|l| format!("T{} {}", l.turn, l.text));
    let out = run::Outcome {
        failures: s.failures,
        notes: vec![],
        loose: s.loose,
        trace: s.trace,
        log: log.collect(),
    };
    Ok((out, s.ways, s.unread_left))
}

/// What a fact's error begins with if the runner can't compare it.
const UNREADABLE: &str = "unreadable: ";

fn config(b: &Board) -> GameConfig {
    let commander = b.rules.brawl
        || b.players
            .iter()
            .any(|p| pieces(p).any(|(_, x)| x.commander));
    let is = |t: CardType| {
        let of = |x: &Piece| find_card(&x.card).is_ok_and(|(d, _)| d.front().chars.is(t));
        b.players
            .iter()
            .any(|p| pieces(p).any(|(z, x)| matches!(z, Place::Command | Place::Deck) && of(x)))
    };
    let schemes = is(CardType::Scheme);
    let emperor = b.players.iter().any(|p| p.emperor);
    let teams = b.players.iter().any(|p| p.team.is_some()).then(|| {
        let of = |(i, p): (usize, &Player)| p.team.unwrap_or(100 + i as u32) as u8;
        b.players.iter().enumerate().map(of).collect()
    });
    GameConfig {
        starting_hand_size: 0,
        starting_player: Some(PlayerId(0)),
        skip_mulligans: true,
        max_turns: 1000,
        max_actions: 1_000_000,
        seed: 1,
        variant: match () {
            _ if b.rules.two_headed_giant => Variant::TwoHeadedGiant,
            _ if emperor => Variant::Emperor,
            _ if commander => Variant::Commander,
            _ if schemes => Variant::Archenemy,
            _ => Variant::Standard,
        },
        archenemy: schemes && commander,
        planechase: is(CardType::Plane) || is(CardType::Phenomenon),
        brawl: b.rules.brawl,
        ante: b.rules.ante,
        teams,
        player_ranges: b
            .players
            .iter()
            .enumerate()
            .filter_map(|(i, p)| Some((PlayerId(i as u8), p.range?)))
            .collect(),
        attack_multiple_players: b.rules.attack_multiple,
        attack_side: b.rules.attack_side.map(|s| match s {
            Side::Left => AttackSide::Left,
            Side::Right => AttackSide::Right,
        }),
        deploy_creatures: b.rules.deploy_creatures,
        shared_team_turns: b.rules.shared_team_turns,
        ..GameConfig::default()
    }
}

/// A player's cards in the order they come to be.
fn pieces(p: &Player) -> impl Iterator<Item = (Place, &Piece)> {
    fn zone(z: Place, v: &[Piece]) -> Vec<(Place, &Piece)> {
        v.iter().map(|x| (z, x)).collect()
    }
    [
        zone(Place::Battlefield, &p.battlefield),
        zone(Place::Hand, &p.hand),
        zone(Place::Graveyard, &p.graveyard),
        zone(Place::Library, &p.library),
        zone(Place::Exile, &p.exile),
        zone(Place::Command, &p.command),
        zone(Place::Ante, &p.ante),
        zone(Place::Deck, &p.decks),
        zone(Place::Outside, &p.outside),
    ]
    .into_iter()
    .flatten()
}

impl Runner {
    fn state(&self) -> MutexGuard<'_, State> {
        lock(&self.state)
    }

    fn fail(&self, what: String) {
        self.state().fail(&self.g, what);
    }

    fn over(&self) -> bool {
        self.g.result.is_some()
    }

    fn set_up(&mut self, b: &Board) -> Result<(), String> {
        if b.rules.shared_team_life && !b.rules.two_headed_giant {
            return Err("a shared life total without Two-Headed Giant".into());
        }
        if b.rules.alternating_teams {
            return Err("the alternating teams option".into());
        }
        let mana = self.state().mana.clone();
        self.g.special.mana_from = Some(mana);
        let mut attached = Vec::new();
        for (i, p) in b.players.iter().enumerate() {
            for (zone, x) in pieces(p) {
                let id = self.place(PlayerId(i as u8), zone, x)?;
                if let Some(l) = &x.label {
                    self.state().names.labels.insert(l.clone(), id);
                }
                if let Some(a) = &x.attached {
                    attached.push((id, a.clone()));
                }
            }
        }
        let g = &mut self.g;
        for (i, p) in b.players.iter().enumerate() {
            // (Placed from the top down; the top card of a library is the last of ours.)
            g.players[i].library.reverse();
            g.players[i].name = p.name.clone();
            g.players[i].life = p.life;
            g.players[i].speed = p.speed;
            for (k, n) in &p.counters {
                g.players[i].counters.insert(k.as_str().into(), *n);
            }
            for c in p.mana.chars() {
                let t = ManaType::from_letter(c).ok_or_else(|| format!("mana {c}"))?;
                g.players[i].mana_pool.add_type(t, 1);
            }
        }
        for (id, to) in attached {
            let to = to.strip_prefix('$').unwrap_or(&to).to_string();
            let e = lock(&self.state).names.find(&self.g, &Ref::Label(to));
            let o = &mut self.g.objects[id.0 as usize];
            o.attached_to = Some(e.ok_or("attached to nothing there")?);
            o.attached_since = o.timestamp;
        }
        let g = &mut self.g;
        g.monarch = b.monarch.map(|i| PlayerId(i as u8));
        g.initiative = b.initiative.map(|i| PlayerId(i as u8));
        g.dirty = true;
        self.take_up_turn(b);
        for (owner, x) in &b.stack {
            self.place_spell(PlayerId(*owner as u8), x)?;
        }
        let g = &mut self.g;
        g.recompute();
        // None of this happened in the game.
        g.pending_triggers.clear();
        g.events.clear();
        g.turn_events.clear();
        g.history = Default::default();
        g.log.clear();
        Ok(())
    }

    /// A spell that was on the stack before anything happened: it hasn't been cast, and
    /// nothing was chosen for it.
    fn place_spell(&mut self, owner: PlayerId, x: &Piece) -> Result<(), String> {
        let id = self.place(owner, Place::Stack, x)?;
        if let Some(l) = &x.label {
            self.state().names.labels.insert(l.clone(), id);
        }
        let g = &mut self.g;
        g.objects[id.0 as usize].stack = Some(Box::new(StackInfo {
            kind: StackKind::Spell,
            chosen: vec![],
            x: None,
            cast: Default::default(),
            event: None,
            source_lki: None,
            chosen_values: Default::default(),
            source_attached_to: None,
            window: Default::default(),
        }));
        if !g.stack.contains(&id) {
            g.stack.push(id);
        }
        g.dirty = true;
        g.recompute();
        let body = g.spell_body(id);
        if body.modal.is_some() || !body.targets.is_empty() || g.obj(id).chars.has_subtype("Aura") {
            return Err("a spell with choices placed on the stack".into());
        }
        if let Some(s) = g.objects[id.0 as usize].stack.as_mut() {
            s.chosen = vec![Default::default()];
        }
        Ok(())
    }

    fn place(&mut self, owner: PlayerId, zone: Place, x: &Piece) -> Result<ObjectId, String> {
        let (def, _) = find_card(&x.card)?;
        let z = match zone {
            Place::Battlefield => Zone::Battlefield,
            Place::Hand => Zone::Hand(owner),
            Place::Graveyard => Zone::Graveyard(owner),
            Place::Library => Zone::Library(owner),
            Place::Exile => Zone::Exile,
            Place::Command | Place::Deck => Zone::Command,
            Place::Outside => Zone::Outside(owner),
            Place::Ante => Zone::Ante,
            Place::Stack => Zone::Stack,
        };
        let face = match &x.face {
            None => FaceState::Front,
            Some(f) => face_state(&def, f)?,
        };
        let id = self.g.create_card_object(def.clone(), owner, z);
        let g = &mut self.g;
        let o = &mut g.objects[id.0 as usize];
        if x.token {
            o.kind = ObjKind::Token;
        }
        if face != FaceState::Front {
            o.face = face;
            o.base = def.characteristics(face);
            o.chars = o.base.clone();
            o.copiable = o.base.clone();
        }
        o.tapped = x.tapped;
        o.damage = x.damage;
        o.summoning_sick = !x.ready;
        o.suspected = x.suspected;
        let at = o.timestamp;
        for (k, n) in &x.counters {
            o.counters.insert(k.as_str().into(), *n);
            o.counter_timestamps.insert(k.as_str().into(), at);
        }
        if let Some(c) = x.controller {
            o.controller = PlayerId(c as u8);
            o.base_controller = PlayerId(c as u8);
        }
        if let Some(p) = x.protector {
            o.choices.player = Some(PlayerId(p as u8));
        }
        if let Some(f) = x.face_down {
            o.face_down = true;
            let way = match f {
                FaceDown::Morph => "Morph",
                FaceDown::Disguise => "Disguise",
                FaceDown::Manifest => "Manifest",
                FaceDown::Cloak => "Cloak",
            };
            o.choices.text = Some(way.into());
        }
        if zone == Place::Deck {
            o.face_down = true;
        }
        if x.commander {
            o.is_commander = true;
            let name = def.name.clone();
            g.players[owner.idx()].commander_names.push(name);
        }
        match z {
            Zone::Library(q) => g.players[q.idx()].library.push(id),
            Zone::Hand(q) => g.players[q.idx()].hand.push(id),
            Zone::Graveyard(q) => g.players[q.idx()].graveyard.push(id),
            Zone::Battlefield => g.battlefield.push(id),
            Zone::Exile => g.exile.push(id),
            Zone::Command => g.command.push(id),
            Zone::Outside(q) => g.players[q.idx()].sideboard.push(id),
            _ => g.ante.push(id),
        }
        g.dirty = true;
        Ok(id)
    }

    /// The turn as it stands: its number, and all of the step ahead.
    fn take_up_turn(&mut self, b: &Board) {
        let step = b.step.unwrap_or(Step::PrecombatMain);
        let n = b.players.len();
        let g = &mut self.g;
        let ago = (b.turn as usize).saturating_sub(1) % n;
        // (The first seat's, whoever's turn is played.)
        g.turn.starting_player = PlayerId(0);
        let active = PlayerId(b.active as u8);
        g.turn.number = b.turn;
        g.last_turn_history.played = b.turn > 1;
        g.turn.active = active;
        g.turn.normal_active = Some(active);
        g.turn.step = step;
        g.turn.stage = Stage::Begin;
        let all = TurnState::default_schedule();
        // (It's what comes after the untap step.)
        let (before, after) = match all.iter().position(|s| *s == step) {
            None => (vec![], all),
            Some(i) => {
                let past = std::iter::once(Step::Untap).chain(all[..i].iter().copied());
                (past.collect(), all[i + 1..].to_vec())
            }
        };
        g.turn.step_log = before;
        g.turn.schedule = after;
        g.turn.upkeeps = u32::from(step > Step::Upkeep);
        g.turn.main_phases = u32::from(step > Step::PrecombatMain);
        g.turn.combat_phases = u32::from(step > Step::BeginningOfCombat);
        let first = (b.active + n - ago) % n;
        for t in 0..b.turn as usize {
            g.players[(first + t) % n].turns_taken += 1;
        }
        // (What is there as the turn begins has been there since it began, CR 302.6.)
        if step == Step::Untap {
            g.recompute();
            let actives = g.active_players();
            for id in g.battlefield.clone() {
                if actives.contains(&g.obj(id).controller) {
                    g.obj_mut(id).summoning_sick = false;
                }
            }
        }
        if step.is_combat() && step > Step::BeginningOfCombat {
            g.recompute();
            mtg_engine::combat::begin_combat(g);
        }
    }

    fn run(&mut self) {
        let mut begun = false;
        for _ in 0..MAX_STEPS {
            {
                let s = self.state();
                if s.unread.is_some() || s.failures.len() > 5 {
                    return;
                }
            }
            let new = self.g.turn.stage == Stage::Begin;
            if new && begun && self.spent() || self.g.turn.number > self.last_turn || self.over() {
                self.left();
                return;
            }
            begun = true;
            if self.g.turn.stage == Stage::Priority {
                self.g.settle();
                if self.over() {
                    continue;
                }
                if let Some(mut p) = self.g.turn.priority {
                    // (CR 800.4j: without an active player, the next one has it.)
                    if !self.g.player(p).in_game() {
                        p = self.g.next_player(p);
                        self.g.turn.priority = Some(p);
                    }
                    self.priority(p);
                    continue;
                }
            }
            self.g.advance();
        }
        self.fail("the game is stuck".into());
    }

    /// Whether nothing is left of the timeline but answers for steps that are past.
    fn spent(&self) -> bool {
        let now = key(&self.g, 0);
        let past = |k: &Key| (k.0, k.1) < (now.0, now.1);
        let answer = |e: &Entry| match &e.what {
            What::Do(Move::Attack(v)) => v.is_empty(),
            What::Do(Move::Block(v)) => v.is_empty(),
            w => matches!(w, What::Do(Move::Say(..))),
        };
        let s = self.state();
        s.queues
            .iter()
            .all(|(k, q)| q.is_empty() || past(k) && q.iter().all(answer))
    }

    /// What the timeline says that the game never came to.
    fn left(&mut self) {
        let queues = std::mem::take(&mut self.state().queues);
        for ((t, step, p), q) in queues {
            for e in q {
                self.never_asked(&(t, step, p), &e.what);
            }
        }
    }

    /// The sources said for payments that made no mana.
    fn unused_sources(&mut self) {
        let said = std::mem::take(&mut self.state().sources);
        lock(&self.state().mana).clear();
        let (turn, n) = self.seen;
        let from = if turn == self.g.turn.number { n } else { 0 };
        let g = &self.g;
        let used: Vec<ObjectId> = g.turn_events[from.min(g.turn_events.len())..]
            .iter()
            .chain(&g.events)
            .filter_map(|e| match e {
                Event::ManaAbilityAdded { obj, .. } | Event::TappedForMana { obj, .. } => {
                    Some(*obj)
                }
                Event::ManaAdded { source, .. } => *source,
                _ => None,
            })
            .collect();
        for (p, id) in said {
            if used.contains(&id) || self.g.obj(id).tapped || !exists(&self.g, id) {
                continue;
            }
            // (More than the cost took: the mana stays in the pool.)
            let can = self.g.activatable_abilities(p);
            let mut own = can.iter().filter(|(s, a)| *s == id && a.is_mana_ability());
            let made = match (own.next(), own.next()) {
                (Some((source, a)), None) => {
                    let a = Action::Activate {
                        source: *source,
                        ability: a.uid,
                    };
                    self.g.perform_action(p, a).is_ok()
                }
                _ => false,
            };
            if !made {
                let who = self.state().names.show(&self.g, Entity::Object(id));
                self.fail(format!("{who} isn't used for mana"));
            }
        }
        self.seen = (self.g.turn.number, self.g.turn_events.len());
    }

    /// `p` has priority: the checks that are next, then what they do next.
    fn priority(&mut self, p: PlayerId) {
        let had = std::mem::replace(&mut self.had, self.g.objects.len());
        self.state().names.entered(&self.g, had);
        self.unused_sources();
        let not_aimed = self.state().not_aimed(&self.g);
        if let Some(e) = not_aimed {
            self.fail(e);
        }
        let done = self.state().doing.take();
        if let Some(d) = done {
            if let Some(m) = d.not_made(&self.g) {
                // (The engine makes mana of any type for a cost that any pays.)
                let what = format!("{}: no {m} is made for it", d.what);
                self.state().loose.push((Loose::Answer, what));
            }
            self.unused(&d.what, d.left);
        }
        let decider = mtg_engine::player_control::decider(&self.g, p);
        // A player who concedes does it themselves (CR 724.6).
        let own = key(&self.g, p.idx());
        let first = |s: &State, k: &Key| {
            let q = s.queues.get(k)?;
            let i = q.iter().position(|e| !matches!(e.what, What::Check(_)))?;
            Some((i, q[i].what.clone()))
        };
        let next = first(&self.state(), &own);
        if let Some((i, What::Do(Move::Concede))) = next {
            if i > 0 {
                self.checks(&own);
            }
            if let Some(q) = self.state().queues.get_mut(&own) {
                q.remove(0);
            }
            self.g.take_action(p, Action::Concede);
            return;
        }
        let k = key(&self.g, decider.idx());
        loop {
            self.checks(&k);
            if self.skip_asked(&k) {
                continue;
            }
            let entry = {
                let mut s = self.state();
                if s.unread.is_some() {
                    return;
                }
                s.queues.get_mut(&k).and_then(|q| {
                    let i = q.iter().position(|e| takes_priority(&e.what))?;
                    let e = q.remove(i);
                    Some((e, i))
                })
            };
            if entry.is_none() && self.skip_answers(&k) {
                continue;
            }
            let before = entry.as_ref().map_or(0, |(_, i)| *i);
            match entry.map(|(e, _)| e.what) {
                None | Some(What::Do(Move::Pass) | What::Check(_)) => {
                    self.g.take_action(p, Action::Pass);
                    return;
                }
                Some(What::Do(m)) => {
                    let n = self.state().queues.get(&k).map_or(0, Vec::len);
                    self.take(p, &k, &m);
                    self.declined(&k, before, n);
                    return;
                }
                Some(What::Refuse(m)) => self.refuse(p, &k, &m),
            }
        }
    }

    /// A check that comes after answers is of the time when they have been given. Those that
    /// haven't been asked for may still be, or weren't to be asked for by this game: each is
    /// tried.
    fn skip_asked(&mut self, k: &Key) -> bool {
        let mut s = self.state();
        let Some(q) = s.queues.get(k) else {
            return false;
        };
        let answer = |e: &Entry| matches!(e.what, What::Do(Move::Say(..)));
        let n = q.iter().take_while(|e| answer(e)).count();
        let checked = q.get(n).is_some_and(|e| matches!(e.what, What::Check(_)));
        // (What becomes of the mana of an action taken back is asked at once.)
        let past = |e: &Entry| matches!(e.what, What::Do(Move::Say(Topic::ReverseMana, _)));
        let past = q.iter().take(n).all(past);
        if n == 0 || !checked || (!past && s.another_way(2) == 0) {
            return false;
        }
        let left: Vec<Entry> = s
            .queues
            .get_mut(k)
            .map_or(vec![], |q| q.drain(..n).collect());
        drop(s);
        for e in left {
            self.never_asked(k, &e.what);
        }
        true
    }

    /// With nothing on the stack and nothing more to be done in the step, the answers next in
    /// the player's queue are to questions the game didn't ask. (What is checked after them
    /// is still to be compared.)
    fn skip_answers(&mut self, k: &Key) -> bool {
        if !self.g.stack.is_empty() {
            return false;
        }
        let mut s = self.state();
        let step = s.queues.range((k.0, k.1, 0)..=(k.0, k.1, usize::MAX));
        if step.flat_map(|(_, q)| q).any(|e| takes_priority(&e.what)) {
            return false;
        }
        let Some(q) = s.queues.get_mut(k) else {
            return false;
        };
        // (Another attack or block is of another combat phase.)
        let combat = |e: &Entry| match &e.what {
            What::Do(Move::Attack(v)) => !v.is_empty(),
            What::Do(Move::Block(v)) => !v.is_empty(),
            _ => false,
        };
        if q.iter().any(combat) {
            return false;
        }
        let n = q.iter().position(|e| matches!(e.what, What::Check(_)));
        let left: Vec<Entry> = match n {
            Some(n) if n > 0 => q.drain(..n).collect(),
            _ => return false,
        };
        drop(s);
        for e in left {
            self.never_asked(k, &e.what);
        }
        true
    }

    fn never_asked(&mut self, k: &Key, w: &What) {
        let (t, step, p) = k;
        let what = brief(&format!("T{t} {step:?} P{p} {w:?}"), 200);
        match w {
            // (Nobody can attack or block, or must anyway.)
            What::Do(Move::Attack(v)) if v.is_empty() => {
                self.state().loose.push((Loose::Answer, what))
            }
            What::Do(Move::Block(v)) if v.is_empty() => {
                self.state().loose.push((Loose::Answer, what))
            }
            What::Do(Move::Targets(v)) if kept(v) => {}
            // (Not asked here, or in other words: it isn't compared, so nothing is said of it.)
            What::Check(Fact::Question(_)) => {
                let mut s = self.state();
                if s.failures.is_empty() {
                    s.unread = Some("view Prompt of a question that isn't asked here".into());
                }
            }
            // (Nothing there to choose from.)
            What::Do(Move::Targets(v)) if v.iter().all(|(_, v)| v.is_empty()) => {
                self.state().loose.push((Loose::Answer, what))
            }
            // (An answer nobody asks for: what was done and what is true is compared.)
            What::Do(Move::Say(_, said)) => {
                let mut s = self.state();
                if let Said::Unread(p) = said {
                    s.unread_left = Some(format!("answer {p}"));
                }
                s.loose.push((Loose::Answer, what))
            }
            _ => self.fail(format!("never came to {what}")),
        }
    }

    fn checks(&mut self, k: &Key) {
        loop {
            let c = {
                let mut s = self.state();
                match s.queues.get_mut(k) {
                    // (Targets that stayed, which no question was about.)
                    Some(q)
                        if matches!(q.first(), Some(e)
                            if matches!(&e.what, What::Do(Move::Targets(v)) if kept(v))) =>
                    {
                        q.remove(0);
                        continue;
                    }
                    // (What a question allows is seen when it's asked.)
                    Some(q)
                        if matches!(q.first(), Some(e) if matches!(&e.what, What::Check(f)
                            if !matches!(f, Fact::Question(_)))) =>
                    {
                        q.remove(0).what
                    }
                    _ => return,
                }
            };
            let What::Check(f) = c else { return };
            let names = self.state().names.clone();
            if let Err(e) = self.check(&f, &names) {
                match e.strip_prefix(UNREADABLE) {
                    Some(e) => self.state().unread = Some(e.to_string()),
                    None => self.fail(e),
                }
            }
        }
    }

    /// The actions a move means, of those the game offers.
    fn actions(&mut self, p: PlayerId, m: &Move) -> Result<Vec<Action>, String> {
        let names = self.state().names.clone();
        let find = |g: &Game, r: &Ref| {
            let e = names.find(g, r).and_then(|e| e.object());
            e.ok_or_else(|| format!("{r:?} isn't there"))
        };
        Ok(match m {
            Move::PlayLand(r, _) => {
                let id = find(&self.g, r)?;
                let all = self.g.legal_actions(p);
                all.into_iter()
                    .filter(|a| matches!(a, Action::PlayLand { card } if *card == id))
                    .collect()
            }
            Move::Cast(r, c) => {
                let id = find(&self.g, r)?;
                self.casts(p, id, c)
            }
            Move::Activate(r, n, _) => {
                let id = find(&self.g, r)?;
                self.abilities(p, id, *n, false)?
            }
            Move::ManaAbility(r, n, _) => {
                let id = find(&self.g, r)?;
                self.abilities(p, id, *n, true)?
            }
            Move::Special(s, r, _) => {
                let id = match (s, r) {
                    // (What made the effect may be gone.)
                    (Special::EndEffect, Some(r)) => {
                        let e = self.state().names.find_ever(&self.g, r);
                        Some(match e.and_then(|e| e.object()) {
                            Some(o) => self.g.current(o),
                            None => find(&self.g, r)?,
                        })
                    }
                    _ => r.as_ref().map(|r| find(&self.g, r)).transpose()?,
                };
                let all = self.g.legal_actions(p);
                all.into_iter()
                    .filter(|a| match a {
                        Action::Special(x) => self.is_special(x, s, id),
                        _ => false,
                    })
                    .collect()
            }
            _ => vec![],
        })
    }

    fn is_special(&self, a: &SpecialAction, s: &Special, id: Option<ObjectId>) -> bool {
        let kind = match (a, s) {
            (SpecialAction::TurnFaceUp { .. }, Special::TurnFaceUp)
            | (SpecialAction::Suspend { .. }, Special::Suspend)
            | (SpecialAction::Foretell { .. }, Special::Foretell)
            | (SpecialAction::Plot { .. }, Special::Plot)
            | (SpecialAction::CompanionToHand { .. }, Special::Companion)
            | (SpecialAction::RollPlanarDie, Special::RollPlanarDie) => true,
            (SpecialAction::Other { name, .. }, Special::RollPlanarDie) => {
                name == mtg_engine::planechase::PLANAR_DIE_ACTION
            }
            (SpecialAction::Other { name, obj }, Special::Unlock(half)) => {
                match name.strip_prefix(mtg_engine::rooms::UNLOCK_ACTION) {
                    None => false,
                    Some(i) => half.as_ref().is_none_or(|h| {
                        let room = obj.and_then(|o| mtg_engine::rooms::room_card(&self.g, o));
                        let face = i.parse::<usize>().ok();
                        room.zip(face).is_some_and(|(c, i)| {
                            c.faces.get(i).is_some_and(|f| same_word(&f.chars.name, h))
                        })
                    }),
                }
            }
            _ => {
                let (of, object) = self.allowed(a);
                return of.as_ref() == Some(s) && object == id;
            }
        };
        kind && a.object() == id
    }

    /// What a special action does that an ability or an effect allows, and the object that is
    /// named for it.
    fn allowed(&self, a: &SpecialAction) -> (Option<Special>, Option<ObjectId>) {
        let g = &self.g;
        match a {
            SpecialAction::Static { source, .. } => {
                let of = match g.obj(*source).zone {
                    Zone::Hand(_) => Special::Discard,
                    _ => Special::Ignore,
                };
                (Some(of), Some(*source))
            }
            SpecialAction::Offer { id } => {
                let offer = g.special.offers.iter().find(|o| o.id == *id);
                match offer {
                    Some(o) if o.def.mana_timing => (Some(Special::PayLifeForMana), None),
                    Some(o) => {
                        let of = o.ctx.source.map(|s| super::exact_ask::behind(g, s));
                        (Some(Special::EndEffect), of.map(|s| g.current(s)))
                    }
                    None => (None, None),
                }
            }
            _ => (None, None),
        }
    }

    /// The ways to cast a card that a move may mean.
    fn casts(&mut self, p: PlayerId, id: ObjectId, c: &Choices) -> Vec<Action> {
        let all = self.g.legal_actions(p);
        let g = &self.g;
        let card = g.obj(id).card.clone();
        let mut v: Vec<(CastMethod, Action)> = all
            .into_iter()
            .filter_map(|a| match &a {
                Action::Cast { card, method } if *card == id => Some((method.clone(), a)),
                _ => None,
            })
            .collect();
        let down = |m: &CastMethod| matches!(m, CastMethod::FaceDown(_));
        v.retain(|(m, _)| down(m) == c.face_down.unwrap_or(false));
        if let (Some(f), Some(card)) = (&c.face, &card) {
            let i = card.faces.iter().position(|x| same_word(&x.chars.name, f));
            let options = self.g.cast_options(p, id);
            v.retain(|(m, _)| {
                let mut of = options.iter().filter(|o| o.method == *m);
                of.any(|o| face_index(&o.face) == i.unwrap_or(0))
            });
        }
        if let Some(w) = &c.way {
            v.retain(|(m, _)| match m {
                CastMethod::Keyword(k) => same_word(k.name(), w),
                CastMethod::FaceDown(_) => true,
                _ => w.is_empty(),
            });
        }
        if v.len() > 1 && c.way.is_none() {
            // (Nothing says how it's cast: as cards are.)
            if v.iter().any(|(m, _)| matches!(m, CastMethod::Normal)) && c.cost.is_none() {
                v.retain(|(m, _)| matches!(m, CastMethod::Normal));
            }
        }
        v.into_iter().map(|(_, a)| a).collect()
    }

    /// The abilities of an object that may be activated, the one at that place or all.
    fn abilities(
        &mut self,
        p: PlayerId,
        id: ObjectId,
        n: Option<usize>,
        mana: bool,
    ) -> Result<Vec<Action>, String> {
        let own: Vec<Ability> = activated(&self.g, id);
        let one = match n {
            None => None,
            Some(n) => Some(own.get(n).cloned().ok_or_else(|| {
                let name = &self.g.obj(id).chars.name;
                format!(
                    "{name} has {} activated abilities, not {}",
                    own.len(),
                    n + 1
                )
            })?),
        };
        let can = self.g.activatable_abilities(p);
        Ok(can
            .into_iter()
            .filter(|(s, a)| {
                *s == id
                    && a.is_mana_ability() == mana
                    && one.as_ref().is_none_or(|o| o.uid == a.uid)
            })
            .map(|(source, a)| Action::Activate {
                source,
                ability: a.uid,
            })
            .collect())
    }

    /// Optional costs that the scenario says aren't paid and the game didn't offer (they can't
    /// be paid): what was said ahead of the action, `before` entries of `n`.
    fn declined(&mut self, k: &Key, before: usize, n: usize) {
        let mut s = self.state();
        let Some(q) = s.queues.get_mut(k) else {
            return;
        };
        let used = n.saturating_sub(q.len());
        let left = before.saturating_sub(used).min(q.len());
        let no = |w: &What| {
            matches!(
                w,
                What::Do(Move::Say(
                    Topic::OptionalCost,
                    Said::No | Said::Nothing | Said::Number(0)
                ))
            )
        };
        for i in (0..left).rev() {
            if no(&q[i].what) {
                q.remove(i);
            }
        }
    }

    /// Begins an action: what its player says for it, and the sources they pay from.
    fn begin(&mut self, k: &Key, m: &Move, refused: bool) -> Choices {
        let c = match m {
            Move::Cast(_, c)
            | Move::PlayLand(_, c)
            | Move::Activate(_, _, c)
            | Move::ManaAbility(_, _, c)
            | Move::Special(_, _, c) => c.clone(),
            _ => Choices::default(),
        };
        let mut s = self.state();
        if !refused || c.mana.is_some() {
            s.pay_from(&self.g, k, c.mana.as_deref().unwrap_or(&[]));
        }
        c
    }

    fn doing(&mut self, k: &Key, m: &Move, mut c: Choices, refused: bool) {
        c.mana = None;
        let aimed = c.targets.is_some() || !c.slots.is_empty();
        let what = brief(&format!("{m:?}"), 200);
        let since = (self.g.turn.number, self.g.turn_events.len());
        self.state().doing = Some(Doing {
            made: c.yields.concat(),
            since,
            player: k.2,
            what,
            left: c,
            aimed,
            refused,
        });
    }

    fn take(&mut self, p: PlayerId, k: &Key, m: &Move) {
        let c = self.begin(k, m, false);
        let what = brief(&format!("{m:?}"), 200);
        let who = self.state().names.players[p.idx()].clone();
        let found = self.actions(p, m);
        let action = match found {
            Err(e) => return self.give_up(p, format!("{who} can't {what}: {e}")),
            Ok(v) => match v.len() {
                0 => {
                    let could = self.could(p);
                    return self.give_up(p, format!("{who} can't {what}; could: {could}"));
                }
                1 => v[0].clone(),
                n => {
                    let t = brief(&format!("{what} could be {v:?}"), 400);
                    let i = self.state().way(n, t);
                    v[i].clone()
                }
            },
        };
        let at = format!(
            "T{} {:?} {who}: {what}",
            self.g.turn.number, self.g.turn.step
        );
        self.state().trace.push(at);
        self.doing(k, m, c, false);
        let done = self.g.perform_action(p, action);
        match done {
            // (What is said for it is also for the abilities it triggers.)
            Ok(()) => {
                self.g.turn.passes = 0;
                self.g.turn.priority = Some(p);
            }
            Err(e) => {
                self.state().doing = None;
                self.give_up(p, format!("{who} can't {what}: {}", e.0))
            }
        }
    }

    /// An action that should be possible isn't. (The player passes, for the game to go on.)
    fn give_up(&mut self, p: PlayerId, why: String) {
        self.state().sources.clear();
        self.fail(why);
        self.g.take_action(p, Action::Pass);
    }

    fn could(&mut self, p: PlayerId) -> String {
        let mut v: Vec<String> = self
            .g
            .activatable_abilities(p)
            .iter()
            .map(|(s, a)| format!("{}: {}", self.g.obj(*s).chars.name, text::ability(a)))
            .collect();
        v.extend(self.g.legal_actions(p).iter().filter_map(|a| match a {
            Action::Cast { card, method } => {
                Some(format!("cast {} {method:?}", self.g.obj(*card).chars.name))
            }
            Action::PlayLand { card } => Some(format!("play {}", self.g.obj(*card).chars.name)),
            Action::Special(s) => Some(format!("{s:?}")),
            _ => None,
        }));
        v.dedup();
        brief(&format!("{v:?}"), 500)
    }

    /// What was said for an action and never asked for.
    fn unused(&mut self, what: &str, c: Choices) {
        let open = |x: &str| {
            let t = format!("{what}: {x}");
            self.state().loose.push((Loose::Answer, t));
        };
        if c.cost_order.is_some() {
            open("the order of the costs");
        }
        let left = Choices {
            targets: c.targets.filter(|t| !t.is_empty()),
            slots: c.slots.into_iter().filter(|(_, v)| !v.is_empty()).collect(),
            modes: c.modes,
            x: c.x,
            ..Choices::default()
        };
        if left != Choices::default() {
            self.fail(format!("{what}: never asked for {left:?}"));
        }
    }

    /// The game must not let `p` do this: it isn't offered, or can't be completed as said.
    fn refuse(&mut self, p: PlayerId, k: &Key, m: &Move) {
        let c = self.begin(k, m, true);
        let what = brief(&format!("{m:?}"), 200);
        let found = self.actions(p, m).unwrap_or_default();
        let mut how = "it isn't offered".to_string();
        for a in found {
            let before = self.state().clone();
            self.doing(k, m, c.clone(), true);
            let state = self.state.clone();
            let progress = self.progress.clone();
            let mut copy = mtg_api::legal::sandbox(&self.g, |q| {
                Box::new(ExactPlayer {
                    seat: q.idx(),
                    state: state.clone(),
                    progress: progress.clone(),
                })
            });
            let done = copy.perform_action(p, a);
            {
                let mut s = self.state();
                if let Some(e) = s.not_aimed(&copy) {
                    s.impossible.get_or_insert(e);
                }
            }
            let after = std::mem::replace(&mut *self.state(), before);
            let mut s = self.state();
            if after.unread.is_some() {
                s.unread = after.unread;
                return;
            }
            // (The answers it used up are of this attempt.)
            s.queues = after.queues;
            // (Said for it and not asked for: it isn't done as said.)
            let made = after.doing.as_ref().and_then(|d| d.not_made(&copy));
            let left = after.doing.map(|d| d.left).filter(|c| {
                let t = c.targets.as_ref().is_some_and(|t| !t.is_empty());
                t || c.slots.iter().any(|(_, v)| !v.is_empty())
                    || c.modes.is_some()
                    || c.x.is_some()
            });
            let why = after
                .impossible
                .or(left.map(|c| format!("never asked for {c:?}")));
            // (Nothing asks for the mana to make, so whether it could be that isn't known.)
            let made = made.filter(|_| why.is_none() && done.is_ok());
            let why = why.or(made.map(|m| {
                let e = format!("no {m} is made for it");
                s.loose.push((Loose::Answer, format!("{what}: {e}")));
                e
            }));
            match (done, why) {
                (_, Some(e)) => how = e,
                (Err(e), None) => how = e.0,
                (Ok(()), None) => {
                    drop(s);
                    self.fail(format!("isn't refused: {what}"));
                    return;
                }
            }
        }
        let mut s = self.state();
        s.trace.push(format!("refused, as said: {what} ({how})"));
        s.sources.clear();
        lock(&s.mana).clear();
        // (The mana abilities of an action that is reversed are reversed with it, CR 734.1:
        // keeping them is something the attempt here can't do.)
        if let Some(q) = s.queues.get_mut(k) {
            let next = q.iter().position(|e| !matches!(e.what, What::Check(_)));
            let keeps = next.and_then(|i| match &q[i].what {
                What::Do(Move::Say(Topic::ReverseMana, s)) => {
                    let keep = *s == Said::No;
                    q.remove(i);
                    Some(keep)
                }
                _ => None,
            });
            if keeps == Some(true) {
                s.unread = Some("mana abilities kept after a reversal".into());
            }
        }
    }

    fn check(&mut self, f: &Fact, names: &Names) -> Checked {
        if self.g.dirty {
            self.g.recompute();
        }
        if let Fact::Offered(p, want) = f {
            // (What the player could do with priority, who has it or not.)
            let outer = self.g.turn.priority.replace(PlayerId(*p as u8));
            let found = self.offered(*p, want, names);
            self.g.turn.priority = outer;
            return found;
        }
        fact(&self.g, names, f)
    }

    /// What a player may do with priority, by what it is and its object.
    fn offered(&mut self, seat: usize, want: &[Offer], names: &Names) -> Checked {
        let p = PlayerId(seat as u8);
        let mut got: BTreeMap<(String, String), Vec<usize>> = BTreeMap::new();
        let none = String::new;
        let mut add = |what: &str, of: Option<String>, n: Option<usize>| {
            let v = got.entry((what.to_string(), of.unwrap_or_else(none)));
            v.or_default().extend(n);
        };
        // (Our actions, but for the pass that is always there.)
        add("Pass", None, None);
        let actions = self.g.legal_actions(p);
        let show = |g: &Game, id: ObjectId| Some(names.show(g, Entity::Object(id)));
        // The faces they're for, and what the engine lists: whether it can be done is found
        // out only for what isn't expected.
        let mut faces: BTreeMap<(String, String), Vec<(String, Action)>> = BTreeMap::new();
        let mut listed: BTreeMap<(String, String), Vec<Action>> = BTreeMap::new();
        for a in &actions {
            let (what, card, face) = match a {
                Action::PlayLand { card } => ("PlayLand", *card, None),
                Action::Cast { card, method } => {
                    let options = self.g.cast_options(p, *card);
                    let of = options.iter().find(|o| o.method == *method);
                    ("Cast", *card, of.map(|o| face_index(&o.face)))
                }
                Action::Special(SpecialAction::Other { name, obj: Some(o) }) => {
                    let door = name.strip_prefix(mtg_engine::rooms::UNLOCK_ACTION);
                    ("Unlock", *o, door.and_then(|d| d.parse().ok()))
                }
                _ => continue,
            };
            let k = (what.to_string(), names.show(&self.g, Entity::Object(card)));
            let def = self.g.obj(card).card.as_ref();
            if let Some(f) = face.and_then(|i| def?.faces.get(i)) {
                let v = faces.entry(k.clone()).or_default();
                v.push((slug(&f.chars.name), a.clone()));
            }
            listed.entry(k).or_default().push(a.clone());
        }
        for a in &actions {
            match a {
                Action::PlayLand { card } => add("PlayLand", show(&self.g, *card), None),
                Action::Cast { card, .. } => add("Cast", show(&self.g, *card), None),
                Action::Special(s) => {
                    let what = match s {
                        SpecialAction::TurnFaceUp { .. } => "TurnFaceUp",
                        SpecialAction::Suspend { .. } => "Suspend",
                        SpecialAction::Foretell { .. } => "Foretell",
                        SpecialAction::Plot { .. } => "Plot",
                        SpecialAction::RollPlanarDie => "RollPlanarDie",
                        SpecialAction::Other { name, .. }
                            if name == mtg_engine::planechase::PLANAR_DIE_ACTION =>
                        {
                            "RollPlanarDie"
                        }
                        SpecialAction::CompanionToHand { .. } => "PutCompanionIntoHand",
                        SpecialAction::Other { name, .. }
                            if name.starts_with(mtg_engine::rooms::UNLOCK_ACTION) =>
                        {
                            "Unlock"
                        }
                        _ => match self.allowed(s).0 {
                            Some(Special::EndEffect) => "EndEffect",
                            Some(Special::Ignore) => "Ignore",
                            Some(Special::Discard) => "DiscardFromHand",
                            Some(Special::PayLifeForMana) => "PayLifeForMana",
                            _ => "another special action",
                        },
                    };
                    let of = self.allowed(s).1.or_else(|| s.object());
                    let of = of.filter(|_| what != "PutCompanionIntoHand");
                    add(what, of.and_then(|o| show(&self.g, o)), None)
                }
                _ => {}
            }
        }
        for (id, a) in self.g.activatable_abilities(p) {
            if a.is_mana_ability() {
                add("ActivateManaAbility", show(&self.g, id), None);
                let k = (
                    "ActivateManaAbility".to_string(),
                    names.show(&self.g, Entity::Object(id)),
                );
                let a = Action::Activate {
                    source: id,
                    ability: a.uid,
                };
                listed.entry(k).or_default().push(a);
            } else {
                let k = (
                    "Activate".to_string(),
                    names.show(&self.g, Entity::Object(id)),
                );
                let act = Action::Activate {
                    source: id,
                    ability: a.uid,
                };
                listed.entry(k).or_default().push(act);
                let i = activated(&self.g, id).iter().position(|x| x.uid == a.uid);
                add("Activate", show(&self.g, id), i);
            }
        }
        let mut wanted: BTreeMap<(String, String), Vec<Option<usize>>> = BTreeMap::new();
        for o in want {
            let of = match &o.object {
                None => none(),
                Some(r) => match names.find(&self.g, r) {
                    Some(e) => names.show(&self.g, e),
                    None => return Err(format!("{r:?} isn't there")),
                },
            };
            let v = wanted.entry((o.what.clone(), of)).or_default();
            v.push(o.index);
        }
        let mut wrong = Vec::new();
        for o in want {
            let (Some(f), Some(r)) = (&o.face, &o.object) else {
                continue;
            };
            if o.what == "TurnFaceUp" {
                return Err(format!(
                    "{UNREADABLE}an offer to turn up in one of several ways"
                ));
            }
            if let Some(e) = names.find(&self.g, r) {
                let k = (o.what.clone(), names.show(&self.g, e));
                let of = faces.get(&k).map(Vec::as_slice).unwrap_or(&[]);
                if !of.iter().any(|(x, _)| *x == slug(f)) {
                    wrong.push(format!("not offered: {} {} ({f})", k.0, k.1));
                }
                let said = |x: &str| {
                    let mut of = want
                        .iter()
                        .filter(|w| w.what == o.what && w.object == o.object);
                    of.any(|w| w.face.as_ref().is_some_and(|f| slug(f) == *x))
                };
                for (x, a) in of.iter().filter(|(x, _)| !said(x)) {
                    if mtg_api::legal::can_take(&self.g, p, a) {
                        wrong.push(format!("offered: {} {} ({x})", k.0, k.1));
                    }
                }
            }
        }
        for (k, v) in &wanted {
            match got.get(k) {
                None => wrong.push(format!("not offered: {} {}", k.0, k.1)),
                Some(n) if k.0 == "Activate" => {
                    let named: Vec<usize> = v.iter().flatten().copied().collect();
                    let same = sorted(named.clone()) == sorted(n.clone());
                    if n.len() != v.len() || !named.is_empty() && !same {
                        wrong.push(format!("abilities of {}: expected {v:?}, got {n:?}", k.1));
                    }
                }
                Some(_) => {}
            }
        }
        let can = |k: &&(String, String)| match listed.get(k) {
            Some(v) => v.iter().any(|a| mtg_api::legal::can_take(&self.g, p, a)),
            None => true,
        };
        for k in got.keys().filter(|k| !wanted.contains_key(k)).filter(can) {
            wrong.push(format!("offered: {} {}", k.0, k.1));
        }
        match wrong.is_empty() {
            true => Ok(()),
            false => Err(format!(
                "offers of {}: {}",
                names.players[seat],
                wrong.join("; ")
            )),
        }
    }
}

/// The activated abilities of an object, mana abilities included: its own, those given to it,
/// then those its keywords stand for.
/// What a basic land type gives (CR 305.6) isn't among them unless it's all there is.
fn activated(g: &Game, id: ObjectId) -> Vec<Ability> {
    let c = &g.obj(id).chars;
    let all = c.abilities.iter();
    let all = all.filter(|a| matches!(a.kind, AbilityKind::Activated(_)));
    let intrinsic = |a: &&Ability| {
        let types = [
            ("Plains", "W"),
            ("Island", "U"),
            ("Swamp", "B"),
            ("Mountain", "R"),
            ("Forest", "G"),
        ];
        let of = types.iter().filter(|(t, _)| c.has_subtype(t));
        let mut texts = of.map(|(_, m)| format!("{{T}}: Add {{{m}}}."));
        texts.any(|t| *a.text == *t)
    };
    let (last, mut first): (Vec<&Ability>, Vec<&Ability>) = all.partition(intrinsic);
    first.extend(last);
    first.into_iter().cloned().collect()
}

fn face_index(f: &FaceState) -> usize {
    match f {
        FaceState::Back => 1,
        FaceState::Half(i) => *i as usize,
        _ => 0,
    }
}

fn face_state(def: &Arc<CardDef>, name: &str) -> Result<FaceState, String> {
    let i = def
        .faces
        .iter()
        .position(|f| same_word(&f.chars.name, name));
    match (i, &def.layout) {
        (Some(0), _) => Ok(FaceState::Front),
        (Some(1), Layout::Transform | Layout::ModalDfc) => Ok(FaceState::Back),
        (Some(1), Layout::Flip) => Ok(FaceState::Flipped),
        _ => Err("a face placed of a card without faces to turn".into()),
    }
}

fn sorted<T: Ord>(mut v: Vec<T>) -> Vec<T> {
    v.sort();
    v
}

fn slugs<'a>(v: impl Iterator<Item = &'a str>) -> Vec<String> {
    sorted(v.map(slug).collect())
}

/// Compares two sets of words, written as they may be.
fn same_words(what: String, want: &[String], got: Vec<String>) -> Checked {
    match slugs(want.iter().map(String::as_str)) == slugs(got.iter().map(String::as_str)) {
        true => Ok(()),
        false => Err(format!("{what}: expected {want:?}, got {got:?}")),
    }
}

fn pt(x: Option<(i32, i32)>) -> String {
    match x {
        Some((p, t)) => format!("{p}/{t}"),
        None => "none (not a creature)".into(),
    }
}

pub(super) fn fact(g: &Game, names: &Names, f: &Fact) -> Checked {
    let of = |r: &Ref| -> Result<ObjectId, String> {
        let e = names.find(g, r).and_then(|e| e.object());
        e.ok_or_else(|| format!("{r:?} isn't there"))
    };
    let entity = |r: &Ref| names.find(g, r).ok_or_else(|| format!("{r:?} isn't there"));
    let who = |p: PlayerId| names.players[p.idx()].clone();
    let show = |id: ObjectId| names.show(g, Entity::Object(id));
    let seat = |i: usize| PlayerId(i as u8);
    let unreadable = |s: &str| Err(format!("{UNREADABLE}{s}"));
    match f {
        Fact::Life(p, n) => same(format!("{} life", names.players[*p]), *n, {
            g.players[*p].life
        }),
        Fact::Count(p, z, name, n) => {
            let ids = zone(g, seat(*p), *z);
            let got = ids.iter().filter(|id| has_name(g, **id, name)).count() as u32;
            same(format!("{} {name:?} in {z:?}", names.players[*p]), *n, got)
        }
        Fact::Damage(r, n) => {
            let id = of(r)?;
            same(format!("damage on {}", show(id)), *n, g.obj(id).damage)
        }
        Fact::Tapped(r, t) => {
            let id = of(r)?;
            same(format!("{} tapped", show(id)), *t, g.obj(id).tapped)
        }
        Fact::Counters(r, k, n) => {
            let id = of(r)?;
            same(
                format!("{k} counters on {}", show(id)),
                *n,
                counters(g.obj(id).counters.iter(), k),
            )
        }
        Fact::PlayerCounters(p, k, n) => same(
            format!("{} {k} counters", names.players[*p]),
            *n,
            counters(g.players[*p].counters.iter(), k),
        ),
        Fact::PowerToughness(r, want) => {
            let id = of(r)?;
            let o = g.obj(id);
            // (What isn't a creature has them only off the battlefield, if they're printed on
            // it, CR 208.3.)
            let printed = o.zone != Zone::Battlefield && o.chars.power.is_some();
            let got = (o.is_creature() || printed).then(|| (o.power(), o.toughness()));
            match got == *want {
                true => Ok(()),
                false => Err(format!(
                    "{} power/toughness: expected {}, got {}",
                    show(id),
                    pt(*want),
                    pt(got)
                )),
            }
        }
        Fact::ManaValue(r, n) => {
            let id = of(r)?;
            let got = g.mana_value_of(id);
            same(format!("{} mana value", show(id)), *n as i64, got as i64)
        }
        Fact::Types(r, want) => {
            let id = of(r)?;
            let got = CardType::ALL.iter().filter(|t| g.obj(id).chars.is(**t));
            let got = got.map(|t| format!("{t:?}")).collect();
            same_words(format!("{} types", show(id)), want, got)
        }
        Fact::Subtypes(r, want) => {
            let id = of(r)?;
            let c = &g.obj(id).chars;
            let mut got: Vec<String> = c.subtypes.iter().map(|s| s.to_string()).collect();
            if c.all_creature_types {
                // (Listed one by one, if they are.)
                let all = &mtg_engine::types::subtype_lists().creature;
                got.extend(all.iter().cloned());
                got.sort();
                got.dedup();
            }
            same_words(format!("{} subtypes", show(id)), want, got)
        }
        Fact::Supertypes(r, want) => {
            let id = of(r)?;
            let got = g.obj(id).chars.supertypes.iter();
            let got = got.map(|t| format!("{t:?}")).collect();
            same_words(format!("{} supertypes", show(id)), want, got)
        }
        Fact::Names(r, want) => {
            let id = of(r)?;
            let o = g.obj(id);
            let got = o.chars.names().map(str::to_string).collect();
            same_words(format!("{} names", show(id)), want, got)
        }
        Fact::Colors(r, want) => {
            let id = of(r)?;
            let got = Color::ALL
                .iter()
                .filter(|c| g.obj(id).chars.colors.contains(**c))
                .map(|c| c.letter())
                .collect();
            same(
                format!("{} colours", show(id)),
                sorted(want.chars().collect::<Vec<_>>()),
                sorted(got),
            )
        }
        Fact::Keyword(r, k, n) => {
            let id = of(r)?;
            same(format!("{} {k:?}", show(id)), *n, keywords(g, id, k)?)
        }
        Fact::Controller(r, p) => {
            let id = of(r)?;
            let o = g.obj(id);
            // (Only permanents and what is on the stack have one, CR 108.4.)
            let got = matches!(o.zone, Zone::Battlefield | Zone::Stack | Zone::Command)
                .then(|| who(o.controller));
            let want = p.map(|p| names.players[p].clone());
            same(format!("{} controller", show(id)), want, got)
        }
        Fact::Owner(r, p) => {
            let id = of(r)?;
            same(format!("{} owner", show(id)), seat(*p), g.obj(id).owner)
        }
        Fact::Attached(r, to) => {
            let id = of(r)?;
            let want = to.as_ref().map(&entity).transpose()?;
            let got = g.obj(id).attached_to;
            let s = |e: Option<Entity>| e.map(|e| names.show(g, e));
            same(format!("{} attached to", show(id)), s(want), s(got))
        }
        Fact::Attackers(want) => {
            let mut w = Vec::new();
            for (a, t) in want {
                w.push((show(of(a)?), names.show(g, entity(t)?)));
            }
            let mut got = Vec::new();
            for a in g.attackers() {
                let t = g.combat.as_ref().and_then(|c| c.attack_target(a));
                let t = t.map(|t| names.show(g, t)).unwrap_or_default();
                got.push((show(a), t));
            }
            same("attackers".into(), sorted(w), sorted(got))
        }
        Fact::Blockers(a, want) => {
            let id = of(a)?;
            let c = g.combat.as_ref();
            let blocked = c.is_some_and(|c| c.is_blocked(id));
            let got = c.map(|c| c.blockers_of(id)).unwrap_or_default();
            let got = blocked.then(|| sorted(got.into_iter().map(show).collect::<Vec<_>>()));
            let want = match want {
                None => None,
                Some(v) => {
                    let v: Result<Vec<_>, _> = v.iter().map(|r| of(r).map(show)).collect();
                    Some(sorted(v?))
                }
            };
            same(format!("{} blocked by", show(id)), want, got)
        }
        Fact::Defenders(want) => {
            let c = g.combat.as_ref();
            let got = c.map(|c| c.defending_players.clone()).unwrap_or_default();
            let want = want.iter().map(|p| seat(*p)).collect::<Vec<_>>();
            same("defending players".into(), sorted(want), sorted(got))
        }
        Fact::Monarch(p) => same("monarch".into(), p.map(seat), g.monarch),
        Fact::Initiative(p) => same("initiative".into(), p.map(seat), g.initiative),
        Fact::Stack(want) => {
            let got: Vec<ObjectId> = g.stack.iter().rev().copied().collect();
            alike(g, names, "the stack", want, &got, true)
        }
        Fact::Zone(p, z, want) => {
            let ids = match z {
                // (Parun lists what is on the battlefield by owner.)
                Place::Battlefield => {
                    let there = g.battlefield.iter().copied();
                    let own = |id: &ObjectId| g.obj(*id).owner == seat(*p);
                    there
                        .filter(|id| own(id) && !g.obj(*id).phased_out)
                        .collect()
                }
                _ => zone(g, seat(*p), *z),
            };
            let order = matches!(z, Place::Library | Place::Graveyard | Place::Stack);
            let what = format!("{} {z:?}", names.players[*p]);
            alike(g, names, &what, want, &ids, order)
        }
        Fact::ManaPool(p, want) => {
            let mut got = Vec::new();
            for t in ManaType::ALL {
                let n = g.players[*p].mana_pool.count(t);
                got.extend(std::iter::repeat_n(t.color().map_or('C', Color::letter), n));
            }
            same(
                format!("{} mana", names.players[*p]),
                sorted(want.chars().collect::<Vec<_>>()),
                sorted(got),
            )
        }
        Fact::Active(p) => same("active player".into(), seat(*p), g.turn.active),
        Fact::Priority(p) => same("priority".into(), p.map(seat), g.turn.priority),
        Fact::Step(s) => same("step".into(), *s, key(g, 0).1),
        Fact::Speed(p, n) => same(
            format!("{} speed", names.players[*p]),
            n.unwrap_or(0),
            g.players[*p].speed.unwrap_or(0),
        ),
        Fact::Day(d) => same("day".into(), *d, g.day),
        Fact::RingBearer(r, p) => {
            let id = of(r)?;
            let got = g.players.iter().find(|x| x.ring_bearer == Some(id));
            same(
                format!("{} bears the Ring for", show(id)),
                p.map(seat),
                got.map(|x| x.id),
            )
        }
        Fact::Protector(r, p) => {
            let id = of(r)?;
            let got = mtg_engine::battle::protector(g, id);
            same(format!("{} protector", show(id)), p.map(seat), got)
        }
        Fact::PlayerDesignations(p, want) => {
            if want.iter().any(|w| w != "CitysBlessing") {
                return unreadable("a designation of a player");
            }
            let got = g.players[*p].has_citys_blessing;
            match got == !want.is_empty() {
                true => Ok(()),
                false => Err(format!("the city's blessing: expected {want:?}, got {got}")),
            }
        }
        Fact::Designations(r, want) => {
            let id = of(r)?;
            let o = g.obj(id);
            let mut got: Vec<String> = Vec::new();
            for (is, name) in [
                (o.monstrous, "Monstrous"),
                (o.renowned, "Renowned"),
                (o.suspected, "Suspected"),
                (o.saddled, "Saddled"),
                (o.solved, "Solved"),
                (o.prepared.is_some(), "Prepared"),
            ] {
                if is {
                    got.push(name.into());
                }
            }
            if want.iter().any(|w| {
                ![
                    "Monstrous",
                    "Renowned",
                    "Suspected",
                    "Saddled",
                    "Solved",
                    "Prepared",
                ]
                .contains(&w.as_str())
            }) {
                return unreadable("a designation");
            }
            same_words(format!("{} designations", show(id)), want, got)
        }
        Fact::Result(want) => {
            let got = match &g.result {
                None => None,
                Some(GameResult::Draw) => Some(vec![]),
                Some(GameResult::Win(v)) => Some(sorted(v.clone())),
            };
            let want = want.as_ref().map(|w| match w {
                End::Drawn => vec![],
                End::Won(p) => vec![seat(*p)],
                End::TeamWon(t) => {
                    let of = g.players.iter().filter(|p| p.team as u32 == *t);
                    of.map(|p| p.id).collect()
                }
            });
            same("the result".into(), want, got)
        }
        Fact::Offered(..) => unreadable("view Offered"),
        Fact::Question(_) => unreadable("view Prompt"),
    }
}

/// What a player has in a zone, in its order.
fn zone(g: &Game, p: PlayerId, z: Place) -> Vec<ObjectId> {
    let x = &g.players[p.idx()];
    let owned = |v: &[ObjectId]| {
        let own = v.iter().filter(|id| g.obj(**id).owner == p);
        own.copied().collect::<Vec<_>>()
    };
    match z {
        Place::Battlefield => {
            let all = g.battlefield.iter().copied();
            all.filter(|id| g.obj(*id).controller == p && !g.obj(*id).phased_out)
                .collect()
        }
        Place::Hand => x.hand.clone(),
        Place::Graveyard => x.graveyard.clone(),
        Place::Library => x.library.iter().rev().copied().collect(),
        Place::Exile => owned(&g.exile),
        Place::Command => {
            let mut v = owned(&g.command);
            v.retain(|id| !g.obj(*id).face_down);
            v
        }
        Place::Deck => {
            let mut v = owned(&g.command);
            v.retain(|id| g.obj(*id).face_down);
            v
        }
        Place::Outside => x.sideboard.clone(),
        Place::Ante => owned(&g.ante),
        Place::Stack => {
            let own = g.stack.iter().rev().copied();
            own.filter(|id| g.obj(*id).controller == p).collect()
        }
    }
}

/// Compares lists of objects, in order or not.
fn alike(
    g: &Game,
    names: &Names,
    what: &str,
    want: &[Ref],
    got: &[ObjectId],
    ordered: bool,
) -> Checked {
    let ok = want.len() == got.len()
        && match ordered {
            true => want.iter().zip(got).all(|(r, id)| names.means(g, r, *id)),
            false => {
                // (Labels first: a name may mean any of several.)
                let mut left = got.to_vec();
                let mut refs: Vec<&Ref> = want.iter().collect();
                refs.sort_by_key(|r| matches!(r, Ref::Named(..)));
                refs.iter().all(|r| {
                    let i = left.iter().position(|id| names.means(g, r, *id));
                    i.map(|i| left.remove(i)).is_some()
                })
            }
        };
    if ok {
        return Ok(());
    }
    let got: Vec<String> = got
        .iter()
        .map(|id| {
            let o = g.obj(*id);
            match o.kind {
                ObjKind::StackAbility => {
                    let (t, s) = text::stack_object(g, *id);
                    brief(&format!("ability of {s}: {t}"), 60)
                }
                _ => names.show(g, Entity::Object(*id)),
            }
        })
        .collect();
    Err(format!("{what}: expected {want:?}, got {got:?}"))
}

fn counters<'a>(v: impl Iterator<Item = (&'a CounterKind, &'a u32)>, kind: &str) -> u32 {
    v.filter(|(k, _)| {
        same_word(k.as_str(), kind)
            && k.starts_with(['+', '-']) == kind.starts_with(['+', '-'])
            && (!kind.starts_with(['+', '-']) || k.as_str() == kind)
    })
    .map(|(_, n)| *n)
    .sum()
}

/// How many instances of a keyword an object has ("flying", "protection from red", "ward {2}",
/// "toxic 1").
fn keywords(g: &Game, id: ObjectId, want: &str) -> Result<u32, String> {
    let w = want.to_lowercase();
    let own: Vec<&Keyword> = g
        .obj(id)
        .chars
        .abilities
        .iter()
        .filter_map(|a| match &a.kind {
            AbilityKind::Keyword(k) => Some(k),
            _ => None,
        })
        .collect();
    let count = |f: &dyn Fn(&Keyword) -> bool| own.iter().filter(|k| f(k)).count() as u32;
    if let Some(k) = KeywordKind::ALL.iter().find(|k| same_word(k.name(), &w)) {
        return Ok(count(&|x| {
            x.kind == *k && (x.filter.is_none() || !qualified(*k))
        }));
    }
    if w.ends_with("walk") {
        return Ok(mtg_engine::kw::landwalk::landwalks(g, id, &w) as u32);
    }
    for (head, kind) in [
        ("protection from ", KeywordKind::Protection),
        ("hexproof from ", KeywordKind::Hexproof),
    ] {
        if let Some(q) = w.strip_prefix(head) {
            let f = mtg_engine::oracle::keywords::protection_filter(q)
                .ok_or_else(|| format!("{UNREADABLE}keyword {want}"))?;
            return Ok(count(&|x| {
                x.kind == kind && mtg_engine::keywords::has_quality(x, Some(&f))
            }));
        }
    }
    let kind = KeywordKind::ALL
        .iter()
        .find(|k| w.starts_with(&format!("{} ", k.name().to_lowercase())))
        .ok_or_else(|| format!("{UNREADABLE}keyword {want}"))?;
    let of = w[kind.name().len()..].trim().to_string();
    Ok(count(&|x| {
        x.kind == *kind
            && match of.parse::<i32>() {
                Ok(n) => x.n == Some(n),
                Err(_) => {
                    let c = x.cost.as_ref().and_then(|c| c.mana.as_ref());
                    c.is_some_and(|c| c.to_string().to_lowercase() == of)
                }
            }
    }))
}

/// Keywords that mean something else with a quality: "hexproof from black".
fn qualified(k: KeywordKind) -> bool {
    matches!(
        k,
        KeywordKind::Hexproof | KeywordKind::Protection | KeywordKind::Banding
    )
}

/// Whether the data has the card, to tell a name that is wrong from one that isn't there.
#[allow(dead_code)]
fn known(name: &str) -> bool {
    CardDb::global().get(name).is_some()
}
