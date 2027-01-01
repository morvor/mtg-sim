//! Check (a): the mana paid for a spell against what our engine can charge for it.
//!
//! A half-turn tells what a player spent, and which spells they cast. Where they cast one and
//! did nothing else that could take mana ([`sample`]), that is what the spell cost. Our side
//! is the engine's own: the card is put in a game, every way of casting it the engine offers
//! is taken with every announcement ([`super::explore`]), and the mana the engine took is
//! what it cost. That is done on a few boards with a bit of everything ([`standard`]), and,
//! for an amount those don't give, on the boards it was seen on.

use super::board::{self, place, Card, World, FACE_DOWN};
use super::explore::explore;
use super::{names, Seen, Spot};
use mtg_engine::card::{card, CardDef};
use mtg_engine::casting::Illegal;
use mtg_engine::decision::{Action, SpecialAction};
use mtg_engine::game::Game;
use mtg_engine::mana::ManaType;
use mtg_engine::object::{Characteristics, Zone};
use mtg_engine::turn::Step;
use mtg_engine::types::*;
use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;

/// How often a card was cast for each amount of mana, with the first places each was seen.
pub type Paid = BTreeMap<u32, BTreeMap<u32, Seen>>;

/// The mana one spell cost, if the half-turn tells: the player cast one spell, and nothing
/// else they did or had could have taken mana.
pub fn sample(world: &World, s: &Spot, p: usize) -> Option<(u32, u32)> {
    let t = s.now;
    let cast = t.cast(p);
    let [id] = cast[..] else { return None };
    let mana = t.mana[p];
    if mana < 0.0 || mana.fract() != 0.0 {
        return None;
    }
    if t.abilities[p].iter().any(|a| world.takes_mana(*a)) {
        return None;
    }
    // A door to unlock or a card to turn face up takes mana without an ability or a spell.
    let hidden = |x: &u32| {
        let c = world.card(*x);
        *x == FACE_DOWN || c.chars().is_some_and(|c| c.has_subtype("Room"))
    };
    if s.before.board(p).any(|x| hidden(&x)) {
        return None;
    }
    // A card the columns don't say was cast: a creature with flash, or one put there.
    let had = board::counts(s.before.board(p));
    for (x, n) in board::counts(t.creatures[p].iter().chain(&t.noncreatures[p]).copied()) {
        let known = had.get(&x).copied().unwrap_or(0) + usize::from(x == id);
        if n > known && !world.card(x).token && x != FACE_DOWN {
            let whole = world.card(x);
            // The card the spell is a half or face of.
            if whole.full_name() != world.card(id).full_name() {
                return None;
            }
        }
    }
    Some((id, mana as u32))
}

fn bear(name: &str, types: &[CardType], pt: Option<(i32, i32)>, colors: &[Color]) -> Arc<CardDef> {
    let mut ch = Characteristics {
        name: name.into(),
        rules_text: Arc::from(""),
        power: pt.map(|x| x.0),
        toughness: pt.map(|x| x.1),
        ..Default::default()
    };
    types.iter().for_each(|t| ch.card_types.insert(*t));
    colors.iter().for_each(|c| ch.colors.insert(*c));
    Arc::new(CardDef::custom(ch))
}

/// The mana the caster has: enough for what was seen paid, whatever the colors.
fn fill_pool(g: &mut Game, p: PlayerId) {
    let pool = &mut g.players[p.idx()].mana_pool;
    for t in ManaType::ALL {
        pool.add_type(t, if t == ManaType::C { 10 } else { 5 });
    }
}

/// Boards with something of everything a cost may ask for or count, with the card to cast in
/// the caster's hand, graveyard or exile. Each with the card's object.
fn standard(def: &Arc<CardDef>) -> Vec<(Game, ObjectId)> {
    let (me, you) = (PlayerId(0), PlayerId(1));
    let mut out = Vec::new();
    let full = |zone: Zone, step: Step, stack: bool, eventful: bool| {
        let mut b = super::board::empty();
        let g = &mut b.t.g;
        use CardType::*;
        for p in [me, you] {
            for c in Color::ALL {
                let name = format!("{c:?} creature");
                let d = bear(&name, &[Creature], Some((2, 2)), &[c]);
                place(g, p, d, Zone::Battlefield);
            }
            let plain = [
                (
                    bear(
                        "an artifact creature",
                        &[Artifact, Creature],
                        Some((5, 5)),
                        &[],
                    ),
                    2,
                ),
                (bear("an artifact", &[Artifact], None, &[]), 2),
                (bear("an enchantment", &[Enchantment], None, &[]), 1),
            ];
            for (d, n) in plain {
                for _ in 0..n {
                    place(g, p, d.clone(), Zone::Battlefield);
                }
            }
            for land in ["Plains", "Island", "Swamp", "Mountain", "Forest"] {
                place(g, p, card(land), Zone::Battlefield);
            }
            for name in [
                "Grizzly Bears",
                "Shock",
                "Divination",
                "Forest",
                "Ornithopter",
                "Pacifism",
            ] {
                for _ in 0..2 {
                    place(g, p, card(name), Zone::Graveyard(p));
                }
            }
        }
        for name in ["Grizzly Bears", "Shock", "Forest"] {
            place(g, me, card(name), Zone::Hand(me));
        }
        let x = place(g, me, def.clone(), zone);
        g.recompute();
        // One of the opponent's creatures is tapped, and one of the caster's.
        for p in [me, you] {
            let of = g.battlefield.iter().copied();
            let of: Vec<_> = of.filter(|x| g.obj(*x).controller == p).collect();
            g.objects[of[0].0 as usize].tapped = true;
            g.objects[of[1].0 as usize].damage = 1;
        }
        if eventful {
            g.gain_life(me, 3);
            g.lose_life(you, 3);
            g.lose_life(me, 3);
            g.draw_cards(me, 2);
            let of: Vec<_> = (g.battlefield.iter().copied())
                .filter(|x| g.obj(*x).is_creature() && !g.obj(*x).tapped)
                .collect();
            let mine: Vec<_> = of.iter().filter(|x| g.obj(**x).controller == me).collect();
            let theirs: Vec<_> = of.iter().filter(|x| g.obj(**x).controller == you).collect();
            g.sacrifice(*mine[0], me);
            g.destroy(*theirs[0], None);
            g.settle();
        }
        if stack {
            for name in ["Grizzly Bears", "Shock"] {
                let c = place(g, you, card(name), Zone::Hand(you));
                fill_pool(g, you);
                g.turn.priority = Some(you);
                g.turn.active = you;
                let method = mtg_engine::object::CastMethod::Normal;
                let _ = g.cast_spell(you, c, method);
            }
            g.players[you.idx()].mana_pool.empty();
            g.turn.active = me;
        }
        b.to_step(0, step);
        b.t.g.turn.priority = Some(me);
        fill_pool(&mut b.t.g, me);
        out.push((std::mem::replace(&mut b.t.g, super::board::empty_game()), x));
    };
    let mut full = full;
    let main = Step::PrecombatMain;
    full(Zone::Hand(me), main, false, false);
    full(Zone::Hand(me), main, true, false);
    full(Zone::Hand(me), main, false, true);
    full(Zone::Graveyard(me), main, false, false);
    // Nothing but the card.
    let mut b = super::board::empty();
    let x = place(&mut b.t.g, me, def.clone(), Zone::Hand(me));
    b.to_step(0, main);
    fill_pool(&mut b.t.g, me);
    out.push((std::mem::replace(&mut b.t.g, super::board::empty_game()), x));
    out
}

/// What casting the card `x` can cost on a game where `p` has priority: each amount of mana,
/// with the way of casting it that first gave it.
fn amounts(g: &Game, p: PlayerId, x: ObjectId, c: &Card, budget: usize) -> BTreeMap<u32, String> {
    let mut out = BTreeMap::new();
    let several = c.def.as_ref().is_some_and(|d| d.faces.len() > 1);
    let mut g = g.clone();
    let before = g.players[p.idx()].mana_spent_this_turn;
    for action in g.legal_actions(p) {
        match &action {
            Action::Cast { card, method } if *card == x => {
                let method = format!("{method:?}");
                let cast = |g: &mut Game| -> Result<ObjectId, Illegal> {
                    let Action::Cast { card, method } = action.clone() else {
                        unreachable!("matched above")
                    };
                    g.cast_spell(p, card, method)
                };
                explore(&g, budget, cast, |g, spell| {
                    if let Ok(spell) = spell {
                        // Another half or face has an id of its own.
                        let o = g.obj(spell);
                        if !several || o.chars.name == c.name || o.face_down {
                            let n = g.players[p.idx()].mana_spent_this_turn - before;
                            out.entry(n).or_insert_with(|| method.clone());
                        }
                    }
                    true
                });
            }
            // Foretold or plotted now, cast on a later turn.
            Action::Special(
                sa @ (SpecialAction::Foretell { card } | SpecialAction::Plot { card }),
            ) if *card == x => {
                let mut later = g.clone();
                if later.perform_action(p, Action::Special(sa.clone())).is_ok() {
                    later.turn.number += 2;
                    let moved = later.current(x);
                    for (n, how) in amounts(&later, p, moved, c, budget) {
                        out.entry(n).or_insert(how);
                    }
                }
            }
            _ => {}
        }
    }
    out
}

/// What the card can cost on the standard boards.
pub fn standard_amounts(c: &Card, budget: usize) -> BTreeMap<u32, String> {
    let mut out = BTreeMap::new();
    let Some(def) = &c.def else { return out };
    for (g, x) in standard(def) {
        for (n, how) in amounts(&g, PlayerId(0), x, c, budget) {
            out.entry(n).or_insert(how);
        }
    }
    out
}

/// Adds to what a Room's door costs the mana to unlock the other one later in the turn
/// (CR 709.5e), which no column tells.
pub fn with_other_door(c: &Card, ours: &mut BTreeMap<u32, String>) {
    let Some(def) = c.def.as_ref().filter(|d| d.faces.len() == 2) else {
        return;
    };
    if !def.faces[0].chars.has_subtype("Room") {
        return;
    }
    let other = def.faces[1 - c.face].chars.mana_cost.as_ref();
    let more = other.map_or(0, |m| m.mana_value());
    for n in ours.keys().copied().collect::<Vec<_>>() {
        ours.entry(n + more)
            .or_insert_with(|| "and unlocking the other door".into());
    }
}

/// What the card could cost on the board it was seen cast on: as it was when the turn began,
/// and as it was at its end; from the hand or the graveyard.
pub fn amounts_there(world: &World, s: &Spot, p: usize, c: &Card) -> BTreeSet<u32> {
    let mut out = BTreeSet::new();
    let Some(def) = &c.def else { return out };
    for turn in [s.before, s.now] {
        for step in [Step::PrecombatMain, Step::DeclareBlockers] {
            let (a, b): (Vec<u32>, Vec<u32>) = (turn.board(0).collect(), turn.board(1).collect());
            let mut b = board::build(world, [&a, &b], turn.life, s.now.active, step);
            let (me, g) = (PlayerId(p as u8), &mut b.t.g);
            for q in 0..2 {
                for x in &s.graveyards[q] {
                    if let Some(d) = world.card(*x).def.clone() {
                        place(g, PlayerId(q as u8), d, Zone::Graveyard(PlayerId(q as u8)));
                    }
                }
            }
            if p == 0 {
                for x in &s.before.hand {
                    if let Some(d) = world.card(*x).def.clone() {
                        place(g, me, d, Zone::Hand(me));
                    }
                }
            }
            let hand = place(g, me, def.clone(), Zone::Hand(me));
            let yard = place(g, me, def.clone(), Zone::Graveyard(me));
            fill_pool(g, me);
            g.turn.priority = Some(me);
            g.recompute();
            for x in [hand, yard] {
                out.extend(amounts(g, me, x, c, 60).into_keys());
            }
        }
    }
    out
}

/// The mana wards on the other player's board ask for.
pub fn wards(world: &World, s: &Spot, p: usize) -> BTreeSet<u32> {
    use mtg_engine::keywords::KeywordKind;
    let mut out = BTreeSet::new();
    for turn in [s.before, s.now] {
        for x in turn.board(1 - p) {
            let c = world.card(x);
            let Some(ch) = c.chars() else { continue };
            for k in ch.abilities.iter().filter_map(|a| a.keyword()) {
                let cost = k.cost.as_ref().and_then(|c| c.mana.as_ref());
                if let (KeywordKind::Ward, Some(m)) = (k.kind, cost) {
                    out.insert(m.mana_value() as u32);
                }
            }
        }
    }
    out
}

/// What a place looked like, for a report: the two boards by name.
pub fn describe(world: &World, s: &Spot) -> String {
    let side = |t: &super::rows::HalfTurn, p: usize| names(world, t.board(p));
    format!(
        "{} {}'s turn {}: before [{}] vs [{}]; cast {:?}; mana {:?}; after [{}] vs [{}]",
        s.at,
        ["user", "opponent"][s.now.active],
        s.now.number,
        side(s.before, 0),
        side(s.before, 1),
        [names(world, s.now.cast(0)), names(world, s.now.cast(1))],
        s.now.mana,
        side(s.now, 0),
        side(s.now, 1),
    )
}
