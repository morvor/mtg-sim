//! "Put that card onto the battlefield and the rest into your graveyard" (CR 608.2c, 608.2f):
//! one verb is one action, so all the cards move at the same time, as one event
//! ([`Effect::OneMove`]); a repeated verb ("put that card onto the battlefield and put all
//! other cards revealed this way into your graveyard": Gamekeeper, Avenging Druid), "then",
//! or a separate sentence is a second action, done after the first (register
//! `dig-chosen-then-rest-separate-moves`: Mark Gottlieb, rules manager, on Oath of Druids: "the
//! last sentence has one instance of the word "puts," meaning all the putting is a single
//! simultaneous action"). So a Dragon Breath revealed with Oath of Druids is in the graveyard
//! as the creature enters and triggers; one revealed with Gamekeeper isn't.
//!
//! The many Oracle patterns that read these texts compile the halves as separate instructions,
//! or as one [`Effect::Dig`] or [`Effect::RevealUntil`], whatever the wording. [`join`] looks
//! at the wording once the ability is read ([`places_by_verb`]) and wraps what one verb puts
//! somewhere in an [`Effect::OneMove`]. (Patterns that build an instruction said to be done
//! "instead" of the one before do so themselves.) While one is performed ([`run`]), the moves
//! are only recorded ([`recorded`]), then done in one [`Game::move_objects_arranging`]; so are
//! those of all the players who perform it together ("each player who ... puts that card onto
//! the battlefield and the rest on the bottom of their library", CR 608.2e; `simultaneous.rs`).
//!
//! A card put in a position of the library it's in ("and the rest on the bottom of your
//! library") doesn't change zones (CR 400.7), but putting it there is part of the action too:
//! it's done once the others have moved ([`arrange`]). None of the cards is on top of the
//! library in between, and a library shuffled because of one of the others (Darksteel
//! Colossus put into a graveyard) has the cards put on top of it there at the end (CR
//! 701.24g).

use crate::ability::*;
use crate::eval::Ctx;
use crate::game::Game;
use crate::library::Arrangement;
use crate::object::Zone;
use crate::replacement::MoveEv;
use crate::types::*;
use serde_json::Value as J;
use std::collections::{BTreeMap, HashMap};

/// The moves of an [`Effect::OneMove`] being performed.
#[derive(Clone, Debug, Default)]
pub struct OneMove {
    moves: Vec<MoveEv>,
    /// Cards put in positions of the library they're in, which they don't leave.
    arranged: Vec<Arrangement>,
    /// The objects last asked about, and the zone they were to get to ([`got_there`]).
    asked: Option<(Vec<ObjectId>, ZoneKind)>,
    /// The objects counted in a number, and the zone they were to get to ([`count_there`]).
    counted: Vec<(Var, Vec<ObjectId>, ZoneKind)>,
    /// Cards a player looked at that may be exiled face down (`zones::looked_then_exiled`).
    looked: Vec<(PlayerId, Vec<ObjectId>)>,
    /// Objects put onto the battlefield by an [`Effect::Move`]: "it" is what entered.
    entering: Vec<ObjectId>,
}

/// Records moves of the instruction being performed ([`Effect::OneMove`]); each object is
/// answered as still itself. `None` if no such instruction is.
///
/// One that can't go there is answered as not moved, as [`Game::move_objects`] would: a card
/// chosen that can't enter the battlefield (an Aura with nothing to enchant, CR 303.4g) is
/// one of "the rest" ("If the Aura can't legally be attached to anything, you can't choose to
/// put it onto the battlefield; in this case, it would be put into your hand along with any
/// other cards that weren't put onto the battlefield this way", Genesis Ultimatum's ruling).
pub(crate) fn recorded(g: &mut Game, moves: &[MoveEv]) -> Option<Vec<Option<ObjectId>>> {
    g.zones.one_move.as_ref()?;
    let mut out = Vec::with_capacity(moves.len());
    for m in moves {
        let new = can_go(g, m) && !already_put(g, m.obj);
        if let Some(rec) = g.zones.one_move.as_mut().filter(|_| new) {
            rec.moves.push(m.clone());
        }
        out.push(new.then_some(m.obj));
    }
    Some(out)
}

/// CR 614.15: a self-replacement effect replaces its own spell's or ability's effect, so one
/// about what enters the battlefield ("If a Hero enters this way, it enters with two additional
/// +1/+1 counters on it") applies to the objects its instruction puts there, the first ones
/// moved there while it's carried out (`moves`): not to a token created as one of them enters
/// (the Zombie of an opponent's Kalitas, Traitor of Ghet for a creature devoured).
pub(crate) fn own_entries(g: &mut Game, moves: &[MoveEv]) {
    fn about_entering(e: &ReplacementEvent) -> bool {
        match e {
            ReplacementEvent::EntersBattlefield(_) => true,
            ReplacementEvent::Where { event, .. } => about_entering(event),
            _ => false,
        }
    }
    let entering: Vec<ObjectId> = (moves.iter())
        .filter(|m| m.to == Zone::Battlefield)
        .map(|m| m.obj)
        .collect();
    if entering.is_empty() {
        return;
    }
    for r in g.replacements.iter_mut() {
        if r.def.self_replacement && r.objects.is_none() && about_entering(&r.def.event) {
            r.objects = Some(entering.clone());
        }
    }
}

/// Puts the cards of `a` in their position of the library they're in; during an
/// [`Effect::OneMove`], as its other cards move.
pub(crate) fn arrange(g: &mut Game, a: Arrangement) {
    match g.zones.one_move.as_mut() {
        Some(rec) => rec.arranged.push(a),
        None => crate::library::arrange(g, &a),
    }
}

/// Whether `m` can happen, as far as that's known before replacement effects apply to it.
fn can_go(g: &mut Game, m: &MoveEv) -> bool {
    g.is_live(m.obj)
        && !g.move_forbidden(m)
        && !(m.to == Zone::Battlefield && (g.cant_enter(m) || crate::attach::aura_cant_enter(g, m)))
}

/// Whether the moves made now are recorded ([`recorded`]).
pub(crate) fn recording(g: &Game) -> bool {
    g.zones.one_move.is_some()
}

/// Those of `objs` that are in a `zone` zone, or are to be put there while the moves are only
/// recorded.
fn there(g: &Game, objs: &[ObjectId], zone: ZoneKind) -> usize {
    let recorded = |o: ObjectId| {
        g.zones.one_move.as_ref().is_some_and(|r| {
            let mut moves = r.moves.iter();
            moves.any(|m| m.obj == o && m.to.kind() == Some(zone))
        })
    };
    objs.iter()
        .filter(|o| g.obj(**o).zone.kind() == Some(zone) || recorded(**o))
        .count()
}

/// Whether any of `objs`, which an instruction puts into a `zone` zone, got there
/// (`Condition::PutThisWay`). If the moves are only recorded, [`note`] asks again once the
/// cards have moved.
pub(crate) fn got_there(g: &mut Game, objs: &[ObjectId], zone: ZoneKind) -> bool {
    if let Some(rec) = g.zones.one_move.as_mut() {
        rec.asked = Some((objs.to_vec(), zone));
    }
    there(g, objs, zone) > 0
}

/// Counts in `var` those of `objs`, which an instruction puts into a `zone` zone, that got there
/// ("for each card put into your graveyard this way": none with Rest in Peace, CR 614.6;
/// register `put-a-card-this-way-asks-where-it-went`). If the moves are only recorded, [`note`]
/// counts again once the cards have moved.
pub(crate) fn count_there(
    g: &mut Game,
    objs: &[ObjectId],
    zone: ZoneKind,
    var: Var,
    ctx: &mut Ctx,
) {
    if let Some(rec) = g.zones.one_move.as_mut() {
        rec.counted.push((var, objs.to_vec(), zone));
    }
    ctx.nums.insert(var, there(g, objs, zone) as i64);
}

/// Whether the instruction being performed has already put `obj` somewhere, though it hasn't
/// moved yet.
pub(crate) fn already_put(g: &Game, obj: ObjectId) -> bool {
    g.zones.one_move.as_ref().is_some_and(|r| {
        r.moves.iter().any(|m| m.obj == obj) || r.arranged.iter().any(|a| a.cards.contains(&obj))
    })
}

/// `zones::looked_then_exiled`, once the cards have moved.
pub(crate) fn looked_then_exiled(g: &mut Game, p: PlayerId, objs: &[ObjectId]) {
    match g.zones.one_move.as_mut() {
        Some(rec) => rec.looked.push((p, objs.to_vec())),
        None => crate::zones::looked_then_exiled(g, p, objs),
    }
}

/// Records the objects an [`Effect::Move`] puts onto the battlefield; false if moves aren't
/// recorded now.
pub(crate) fn note_entering(g: &mut Game, objs: &[ObjectId]) -> bool {
    match g.zones.one_move.as_mut() {
        Some(rec) => {
            rec.entering.extend_from_slice(objs);
            true
        }
        None => false,
    }
}

/// Between two moves that are two actions, one after the other (CR 608.2c), of a single
/// effect: what the first caused is checked for triggers before the second.
pub(crate) fn next_action(g: &mut Game) {
    if !recording(g) {
        g.sequential_step();
    }
}

/// What the instructions of an [`Effect::OneMove`] recorded, for the player who performs it: one
/// of several players if they perform it at the same time (`simultaneous.rs`).
#[derive(Debug)]
pub(crate) struct Part {
    rec: OneMove,
    /// The variables before the instructions.
    before: BTreeMap<Var, Vec<Entity>>,
}

impl Part {
    /// Whether nothing is to be put anywhere.
    pub(crate) fn is_empty(&self) -> bool {
        self.rec.moves.is_empty() && self.rec.arranged.is_empty()
    }
}

/// What became of the objects of a [`Part`].
#[derive(Debug, Default)]
pub(crate) struct Moved {
    /// The objects that were to change zones, and whether each started to.
    olds: Vec<ObjectId>,
    started: Vec<bool>,
    /// The new object of each, if it moved, and of each card put in a position of its library.
    became: HashMap<ObjectId, Option<ObjectId>>,
}

/// Performs [`Effect::OneMove`]: the instructions in it choose the cards and where each
/// goes, then all of them move at the same time.
pub(crate) fn run(g: &mut Game, inner: &Effect, ctx: &mut Ctx) {
    let mut part = record(g, inner, ctx);
    for moved in perform(g, &mut [&mut part]) {
        note(g, inner, &mut part, moved, ctx);
    }
}

/// The instructions in `inner` choose the objects and where each goes.
pub(crate) fn record(g: &mut Game, inner: &Effect, ctx: &mut Ctx) -> Part {
    let before = ctx.vars.clone();
    let outer = g.zones.one_move.replace(OneMove::default());
    g.exec(inner, ctx);
    let rec = std::mem::replace(&mut g.zones.one_move, outer).unwrap_or_default();
    Part { rec, before }
}

/// Moves the objects of all the `parts` at the same time. Returns what became of each part's.
pub(crate) fn perform(g: &mut Game, parts: &mut [&mut Part]) -> Vec<Moved> {
    let (mut moves, mut arranged): (Vec<MoveEv>, Vec<Arrangement>) = (Vec::new(), Vec::new());
    // Each part's objects, and which of `moves` each is (one that two players put somewhere is
    // moved once, by the first of them).
    let mut slots: Vec<Vec<(ObjectId, Option<usize>)>> = Vec::new();
    for part in parts.iter_mut() {
        let mut mine = Vec::new();
        for m in std::mem::take(&mut part.rec.moves) {
            let first = !moves.iter().any(|x| x.obj == m.obj);
            mine.push((m.obj, first.then_some(moves.len())));
            if first {
                moves.push(m);
            }
        }
        slots.push(mine);
        arranged.extend(part.rec.arranged.iter().cloned());
    }
    let (news, started) = if moves.is_empty() && arranged.is_empty() {
        Default::default()
    } else {
        g.move_objects_arranging(moves, arranged)
    };
    let moved = parts.iter().zip(slots).map(|(part, mine)| {
        let mut became: HashMap<ObjectId, Option<ObjectId>> = mine
            .iter()
            .map(|(o, i)| (*o, i.and_then(|i| news[i])))
            .collect();
        // (Revealed cards reordered in their library are new objects, CR 701.20d.)
        let kept = part.rec.arranged.iter().flat_map(|a| &a.cards);
        became.extend(kept.map(|o| (*o, Some(g.current(*o)))));
        Moved {
            olds: mine.iter().map(|(o, _)| *o).collect(),
            started: mine
                .iter()
                .map(|(_, i)| i.is_some_and(|i| started[i]))
                .collect(),
            became,
        }
    });
    moved.collect()
}

/// What the instructions in `inner` noted about their objects ("it", "the cards put into your
/// graveyard this way") is about what they became.
pub(crate) fn note(g: &mut Game, inner: &Effect, part: &mut Part, moved: Moved, ctx: &mut Ctx) {
    let Moved {
        olds,
        started,
        mut became,
    } = moved;
    if became.is_empty() {
        return;
    }
    let rec = std::mem::take(&mut part.rec);
    let before = &part.before;
    let now = |objs: &[ObjectId]| -> Vec<ObjectId> {
        objs.iter()
            .filter_map(|o| became.get(o).copied().unwrap_or(Some(*o)))
            .collect()
    };
    // "If you put a card onto the battlefield this way" asks whether one got there; "if you
    // do", whether one started to move (CR 118.12).
    if let Some((objs, zone)) = rec.asked {
        if ctx.prev_happened && !ctx.only_started {
            let event = got_there(g, &now(&objs), zone);
            let began = objs
                .iter()
                .any(|o| olds.iter().position(|x| x == o).is_none_or(|i| started[i]));
            ctx.set_done(event, began);
        }
    }
    for (var, objs, zone) in rec.counted {
        count_there(g, &now(&objs), zone, var, ctx);
    }
    if !recording(g) {
        let mut entered = Vec::new();
        for o in &rec.entering {
            // A card put somewhere else instead didn't enter (CR 614.6).
            let new = became
                .get(o)
                .copied()
                .flatten()
                .filter(|n| g.obj(*n).zone == Zone::Battlefield);
            became.insert(*o, new);
            entered.extend(new);
        }
        g.link_to_creator(ctx, &entered);
    }
    // What each became (each card of a melded or merged permanent, CR 713.8c, 731.3c), without
    // those that didn't move: "it" is a card put somewhere.
    let moved = olds.iter().filter_map(|o| became.get(o).copied().flatten());
    crate::merge::found_moved(g, moved.collect(), ctx);
    let follow = |v: &[Entity]| -> Vec<Entity> {
        v.iter()
            .flat_map(|e| match e.object().and_then(|o| became.get(&o)) {
                Some(new) => crate::merge::found_all(g, new.iter().copied().collect())
                    .into_iter()
                    .map(Entity::Object)
                    .collect(),
                None => vec![*e],
            })
            .collect()
    };
    let steps: &[Effect] = match inner {
        Effect::Seq(v) => v,
        e => std::slice::from_ref(e),
    };
    let piled = steps.iter().any(|e| matches!(e, Effect::Piles(_)));
    for (var, v) in ctx.vars.iter_mut() {
        // A dig keeps the cards it looked at as they were: those still there are "among them"
        // (`dig_steps.rs`), and "the number of cards revealed this way" counts all of them.
        if [vars::DUG, vars::DUG_CHOSEN, vars::REVEALED].contains(var) {
            continue;
        }
        // (What's noted can look the same as before, the cards still being themselves when
        // it was: all the cards looked at, all of them lands put onto the battlefield.)
        let noted = *var == vars::IT || (piled && crate::piles::EXILED_PILES.contains(var));
        if noted || before.get(var) != Some(v) {
            *v = follow(v);
        }
    }
    ctx.prev_affected = follow(&ctx.prev_affected);
    for (p, objs) in rec.looked {
        let new: Vec<ObjectId> = objs
            .iter()
            .filter_map(|o| became.get(o).copied().flatten())
            .collect();
        looked_then_exiled(g, p, &new);
    }
}

/// The zones where `text` puts objects, for each verb that puts some somewhere: "Put that
/// card onto the battlefield and the rest into your graveyard." is one verb with two places,
/// "Put that card onto the battlefield and put the rest into your graveyard." two verbs with
/// one each. (Of "into your hand or onto the battlefield", the first.)
pub fn places_by_verb(text: &str) -> Vec<Vec<ZoneKind>> {
    let words = words(text);
    let word = |i: usize| words.get(i).map_or(".", |w| w.as_str());
    let mut out: Vec<Vec<ZoneKind>> = Vec::new();
    // The verb being read, if any: whether it's "exile", which says where by itself, and its
    // places so far.
    let mut verb: Option<(bool, Vec<ZoneKind>)> = None;
    let mut done = |verb: &mut Option<(bool, Vec<ZoneKind>)>| match verb.take() {
        Some((true, places)) if places.is_empty() => out.push(vec![ZoneKind::Exile]),
        Some((_, places)) if !places.is_empty() => out.push(places),
        _ => {}
    };
    // "Each creature card put into a graveyard this way": what follows isn't a destination.
    let mut participle = false;
    for i in 0..words.len() {
        let before = if i == 0 { "." } else { word(i - 1) };
        match word(i) {
            "." | "then" | "instead" => done(&mut verb),
            "put" if place(&words, i + 1).is_some() && !starts_clause(before) => participle = true,
            "put" | "puts" | "return" | "returns" | "shuffle" | "shuffles" => {
                done(&mut verb);
                participle = false;
                verb = Some((false, Vec::new()));
            }
            "exile" | "exiles" if !["from", "in", "into", "leaves"].contains(&before) => {
                done(&mut verb);
                participle = false;
                verb = Some((true, Vec::new()));
            }
            _ => {
                let Some(zone) = place(&words, i) else {
                    continue;
                };
                // ("Both on top of your library or both on the bottom".)
                let or = before == "or" || (before == "both" && i > 1 && word(i - 2) == "or");
                if std::mem::take(&mut participle) || or {
                    continue;
                }
                if let Some((_, places)) = &mut verb {
                    places.push(zone);
                }
            }
        }
    }
    done(&mut verb);
    out
}

/// The words of `text` in lower case, without reminder text; "." for whatever ends a clause.
fn words(text: &str) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    let mut word = String::new();
    let mut reminder = 0;
    for c in text.chars().chain(['.']) {
        if c.is_alphanumeric() || matches!(c, '~' | '\'' | '’' | '-' | '+' | '/') {
            word.extend(c.to_lowercase());
            continue;
        }
        if !word.is_empty() && reminder == 0 {
            out.push(word.replace('’', "'"));
        }
        word.clear();
        match c {
            '(' => reminder += 1,
            ')' => reminder -= 1,
            '.' | '\n' | ';' | ':' | '"' | '“' | '”' | '•' | '—' if reminder == 0 => {
                out.push(".".into())
            }
            ',' if reminder == 0 => out.push(",".into()),
            _ => {}
        }
    }
    out
}

/// Whether "put" after `w` is what a player does ("... and put onto the battlefield ..."), not
/// what was done to the objects just named ("a card put into a graveyard").
fn starts_clause(w: &str) -> bool {
    [".", ",", "and", "or", "then", "may"].contains(&w)
}

/// The zone of the place named from the `i`th word on: "into your graveyard", "onto the
/// battlefield", "to its owner's hand", "on the bottom of your library", "back".
fn place(words: &[String], i: usize) -> Option<ZoneKind> {
    let word = |i: usize| words.get(i).map_or(".", |w| w.as_str());
    let prep = word(i);
    if prep == "back" {
        // ("Back on top of your library" is named by what follows.)
        return [".", ",", "and", "in"]
            .contains(&word(i + 1))
            .then_some(ZoneKind::Library);
    }
    if !["into", "onto", "on", "to", "in"].contains(&prep) {
        return None;
    }
    let mut j = i + 1;
    while j < i + 5
        && ([
            "the", "a", "an", "your", "their", "its", "his", "her", "or", "that", "target", "each",
        ]
        .contains(&word(j))
            || word(j).ends_with("'s")
            || word(j).ends_with("s'"))
    {
        j += 1;
    }
    let zone = match word(j) {
        "face-down" | "face-up" if prep == "in" && word(j + 1) == "pile" => ZoneKind::Exile,
        _ if prep == "in" => return None,
        "top" | "bottom" => ZoneKind::Library,
        _ if prep == "on" => return None,
        "battlefield" => ZoneKind::Battlefield,
        "hand" | "hands" => ZoneKind::Hand,
        "graveyard" | "graveyards" => ZoneKind::Graveyard,
        "library" | "libraries" => ZoneKind::Library,
        "command" => ZoneKind::Command,
        _ => return None,
    };
    Some(zone)
}

/// How many times `text` puts objects in several places with one verb.
pub fn one_verb_splits(text: &str) -> usize {
    places_by_verb(text).iter().filter(|p| p.len() > 1).count()
}

/// Whether all that `text` puts somewhere is put there by one verb, in one place: "return a
/// creature card and a land card from your graveyard to your hand", "they each put the card
/// they revealed into their hand", "reveals cards from the top of their library until they
/// reveal a land card, then puts those cards into their graveyard" (not "..., then do the same
/// for [others]").
fn one_verb_only(places: &[Vec<ZoneKind>], text: &str) -> bool {
    places.len() == 1
        && [" and ", " each put ", " until "]
            .iter()
            .any(|w| text.contains(w))
        && !["the same", "repeat"].iter().any(|w| text.contains(w))
}

/// `abilities`, read from `text`, with what one verb puts somewhere made one move.
pub fn join(abilities: Vec<Ability>, text: &str) -> Vec<Ability> {
    let places = places_by_verb(text);
    let only = one_verb_only(&places, text);
    if !only && places.iter().all(|p| p.len() < 2) {
        return abilities;
    }
    let join = Join { places, only };
    abilities
        .into_iter()
        .map(|a| map_kind(&a, |v, changed| join.json(v, changed)).unwrap_or(a))
        .collect()
}

/// `a` without its [`Effect::OneMove`]s: the instructions as the Oracle patterns read them
/// (for the renderer, which writes both wordings the same way).
pub fn unjoined(a: &Ability) -> Ability {
    if places_by_verb(&a.text).is_empty() {
        return a.clone();
    }
    map_kind(a, unjoin_json).unwrap_or_else(|| a.clone())
}

fn map_kind(a: &Ability, f: impl Fn(J, &mut bool) -> J) -> Option<Ability> {
    let mut changed = false;
    let json = f(serde_json::to_value(&a.kind).ok()?, &mut changed);
    if !changed {
        return None;
    }
    let kind: AbilityKind = serde_json::from_value(json).ok()?;
    Some(AbilityDef::with_link(kind, &a.text, a.link))
}

/// The variant `v` of `Effect` as JSON, and its content.
fn variant<'a>(v: &'a J, name: &str) -> Option<&'a J> {
    v.as_object().filter(|m| m.len() == 1)?.get(name)
}

/// Where `e` puts objects, if that's what it does: one half of a split. `None` also for a
/// choice of cards that leaves them where they are.
fn half(e: &J) -> Option<ZoneKind> {
    let exiled =
        variant(e, "Exile").or_else(|| variant(e, "Piles").and_then(|p| variant(p, "ExileAsPile")));
    if exiled.is_some() {
        return Some(ZoneKind::Exile);
    }
    let to = variant(e, "Move").or_else(|| {
        let step = variant(e, "DigStep")?;
        variant(step, "Take").or_else(|| variant(step, "Rest"))
    })?;
    destination(&to["to"])
}

/// The zone `to` puts cards in, unless they stay where they are.
fn destination(to: &J) -> Option<ZoneKind> {
    let to: Destination = serde_json::from_value(to.clone()).ok()?;
    (!crate::dig_steps::in_place(&to)).then_some(to.zone)
}

/// Whether `e`, between two halves, only chooses or notes what the next one puts somewhere.
fn chooses(e: &J) -> bool {
    variant(e, "Store").is_some()
        || variant(e, "DigStep").is_some_and(|s| half(e).is_none() && variant(s, "Take").is_some())
}

fn one_move(e: J) -> J {
    serde_json::json!({ "OneMove": e })
}

/// How the instructions read from a text are shared out among its verbs.
struct Join {
    places: Vec<Vec<ZoneKind>>,
    /// [`one_verb_only`].
    only: bool,
}

impl Join {
    fn json(&self, v: J, changed: &mut bool) -> J {
        if variant(&v, "OneMove").is_some() {
            return v;
        }
        if self.puts_both(&v) {
            *changed = true;
            return one_move(v);
        }
        match v {
            J::Object(m) => {
                let seq = m.len() == 1 && m.get("Seq").is_some_and(|s| s.is_array());
                J::Object(
                    m.into_iter()
                        .map(|(k, v)| match v {
                            J::Array(items) if seq => (k, J::Array(self.runs(items, changed))),
                            v => (k, self.json(v, changed)),
                        })
                        .collect(),
                )
            }
            J::Array(a) => J::Array(a.into_iter().map(|x| self.json(x, changed)).collect()),
            other => other,
        }
    }

    /// Whether `e` is both halves in one instruction.
    fn puts_both(&self, e: &J) -> bool {
        let (parts, first) = if let Some(d) = variant(e, "Dig") {
            if d["take"] == serde_json::json!({ "Const": 0 }) {
                return false;
            }
            (d, "take_to")
        } else if let Some(d) = variant(e, "RevealUntil") {
            (d, "found_to")
        } else {
            return false;
        };
        match (destination(&parts[first]), destination(&parts["rest_to"])) {
            // (Exiled one at a time: "exile cards from the top of your library until ...".)
            (Some(ZoneKind::Exile), Some(ZoneKind::Exile)) => false,
            (Some(a), Some(b)) => {
                (self.only && a == b) || self.places.iter().any(|p| same(p, &[a, b]))
            }
            _ => false,
        }
    }

    /// The instructions of a sequence, those that one verb of the text puts objects somewhere
    /// with made one move.
    fn runs(&self, items: Vec<J>, changed: &mut bool) -> Vec<J> {
        let mut out: Vec<J> = Vec::new();
        let mut run: Vec<J> = Vec::new();
        for i in items {
            if half(&i).is_some() || (!run.is_empty() && chooses(&i)) {
                run.push(i);
            } else {
                self.flush(&mut run, &mut out, changed);
                out.push(self.json(i, changed));
            }
        }
        self.flush(&mut run, &mut out, changed);
        out
    }

    /// Adds the instructions of `run` to `out`: from a half on, the halves next to each other
    /// and the choices between them.
    fn flush(&self, run: &mut Vec<J>, out: &mut Vec<J>, changed: &mut bool) {
        let to: Vec<ZoneKind> = run.iter().filter_map(half).collect();
        let mut run = std::mem::take(run).into_iter();
        for n in self.shared_out(&to) {
            let (mut verb, mut halves) = (Vec::new(), 0);
            while halves < n {
                let Some(i) = run.next() else { break };
                if half(&i).is_some() {
                    halves += 1;
                } else if verb.is_empty() {
                    // (A choice before the verb's first half.)
                    out.push(i);
                    continue;
                }
                verb.push(i);
            }
            if n > 1 {
                *changed = true;
                out.push(one_move(serde_json::json!({ "Seq": verb })));
            } else {
                out.append(&mut verb);
            }
        }
        out.extend(run);
    }

    /// How many of the halves next to each other that go `to` these zones each verb is
    /// responsible for.
    fn shared_out(&self, to: &[ZoneKind]) -> Vec<usize> {
        if self.only {
            return vec![to.len()];
        }
        let mut found: Option<Vec<usize>> = None;
        for start in 0..self.places.len() {
            let mut left = to;
            let mut verbs = Vec::new();
            for p in &self.places[start..] {
                if left.len() < p.len() || !same(p, &left[..p.len()]) {
                    break;
                }
                left = &left[p.len()..];
                verbs.push(p.len());
                if left.is_empty() {
                    break;
                }
            }
            if left.is_empty() && !verbs.is_empty() {
                if found.as_ref().is_some_and(|f| *f != verbs) {
                    found = None;
                    break;
                }
                found = Some(verbs);
            }
        }
        // Two moves if the text can't be told.
        found.unwrap_or_else(|| vec![1; to.len()])
    }
}

/// Whether `a` and `b` are the same zones, in any order.
fn same(a: &[ZoneKind], b: &[ZoneKind]) -> bool {
    let mut b = b.to_vec();
    a.len() == b.len()
        && a.iter()
            .all(|z| b.iter().position(|x| x == z).map(|i| b.remove(i)).is_some())
}

fn unjoin_json(v: J, changed: &mut bool) -> J {
    if let Some(inner) = variant(&v, "OneMove") {
        *changed = true;
        return unjoin_json(inner.clone(), changed);
    }
    match v {
        // The halves go back among the instructions around them.
        J::Array(a) => J::Array(
            a.into_iter()
                .flat_map(
                    |i| match variant(&i, "OneMove").and_then(|o| variant(o, "Seq")) {
                        Some(J::Array(inner)) => {
                            *changed = true;
                            inner.clone()
                        }
                        _ => vec![i],
                    },
                )
                .collect::<Vec<J>>()
                .into_iter()
                .map(|x| unjoin_json(x, changed))
                .collect(),
        ),
        J::Object(m) => J::Object(
            m.into_iter()
                .map(|(k, v)| (k, unjoin_json(v, changed)))
                .collect(),
        ),
        other => other,
    }
}

#[cfg(test)]
mod tests {
    use super::{one_verb_only, one_verb_splits, places_by_verb};
    use crate::ability::ZoneKind::{self, *};

    #[test]
    fn one_verb_or_two() {
        let texts: &[(&str, &[&[ZoneKind]])] = &[
            (
                "Put that card onto the battlefield and the rest into your graveyard.",
                &[&[Battlefield, Graveyard]],
            ),
            (
                "That player puts that card onto the battlefield and all other cards revealed this way into their graveyard.",
                &[&[Battlefield, Graveyard]],
            ),
            (
                "Put one of the chosen cards onto the battlefield, the other chosen cards into your hand, and the rest into your graveyard.",
                &[&[Battlefield, Hand, Graveyard]],
            ),
            (
                "Put that pile into your hand and the other into your graveyard.",
                &[&[Hand, Graveyard]],
            ),
            (
                "Put one of those cards into your hand, one on top of your library, and one on the bottom of your library.",
                &[&[Hand, Library, Library]],
            ),
            (
                "Return this card to its owner's hand and up to one creature card milled this way to the battlefield under your control.",
                &[&[Hand, Battlefield]],
            ),
            (
                "Exile any number of them in a face-down pile and the rest in a face-up pile. Put that pile into your hand.",
                &[&[Exile, Exile], &[Hand]],
            ),
            (
                "Then put one back on top of your library and the other into your graveyard.",
                &[&[Library, Graveyard]],
            ),
            // (One of the two verbs has two places.)
            (
                "You may put up to one land card from among them onto the battlefield tapped and up to one Elf card from among them into your hand. Put the rest on the bottom of your library in a random order.",
                &[&[Battlefield, Hand], &[Library]],
            ),
            (
                "Put that card onto the battlefield and put all other cards revealed this way into your graveyard.",
                &[&[Battlefield], &[Graveyard]],
            ),
            (
                "Put that card into your hand. Put the rest into your graveyard.",
                &[&[Hand], &[Graveyard]],
            ),
            (
                "Put that card into your hand, then put the rest into your graveyard.",
                &[&[Hand], &[Graveyard]],
            ),
            (
                "Puts all permanent cards they revealed this way onto the battlefield, and puts the rest into their graveyard.",
                &[&[Battlefield], &[Graveyard]],
            ),
            ("Target opponent exiles a creature they control and their graveyard.", &[&[Exile]]),
            // Alternatives aren't two places.
            (
                "Put two cards from your hand both on top of your library or both on the bottom of your library.",
                &[&[Library]],
            ),
            (
                "Put the chosen cards onto the battlefield or into your hand and the rest on the bottom of your library in a random order.",
                &[&[Battlefield, Library]],
            ),
            // Nor is what was put somewhere.
            ("You gain 1 life for each card put into your graveyard this way.", &[]),
            ("Tap one of them and the other becomes a creature.", &[]),
            // Reminder text isn't an instruction.
            (
                "Surveil 1. (Look at the top card of your library. You may put it into your graveyard.)",
                &[],
            ),
        ];
        for (text, places) in texts {
            assert_eq!(places_by_verb(text), *places, "{text}");
            let splits = places.iter().filter(|p| p.len() > 1).count();
            assert_eq!(one_verb_splits(text), splits, "{text}");
        }
    }

    #[test]
    fn one_place_for_several_objects() {
        for (text, one) in [
            ("Target opponent exiles a creature they control and their graveyard.", true),
            ("Mill four cards, then return a creature card and a land card from your graveyard to your hand.", true),
            ("Then they each put the card they revealed into their hand.", true),
            ("Target player reveals cards from the top of their library until they reveal a land card, then puts those cards into their graveyard.", true),
            ("Return target creature card from your graveyard to your hand.", false),
            ("Exile target creature, then return it to the battlefield and repeat this process.", false),
        ] {
            assert_eq!(one_verb_only(&places_by_verb(text), text), one, "{text}");
        }
    }
}
