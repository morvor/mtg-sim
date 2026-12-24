//! Shared helpers for the tests of RulesGuru's questions (`rulesguru_*.rs`,
//! docs/rulesguru/README.md): characteristics as short strings, and casting real cards
//! without adding lands to the board.

#![allow(dead_code)]

use mtg_engine::ability::AbilityKind;
use mtg_engine::keywords::KeywordKind;
use mtg_engine::mana::ManaType;
use mtg_engine::object::{CastMethod, Zone};
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::types::*;
use mtg_engine::*;

/// A game of `n` players in P0's precombat main phase.
pub fn main_phase(n: usize) -> TestGame {
    let mut t = TestGame::new(n);
    t.set_step(P0, Step::PrecombatMain);
    t
}

/// The object's card types and subtypes now, each group sorted: "Creature Land — Forest
/// Saproling" (legendary and other supertypes are left out).
pub fn types(t: &mut TestGame, id: ObjectId) -> String {
    t.g.recompute();
    let c = &t.obj_now(id).chars;
    let kinds: Vec<&str> = [
        (CardType::Artifact, "Artifact"),
        (CardType::Creature, "Creature"),
        (CardType::Enchantment, "Enchantment"),
        (CardType::Instant, "Instant"),
        (CardType::Land, "Land"),
        (CardType::Planeswalker, "Planeswalker"),
        (CardType::Sorcery, "Sorcery"),
    ]
    .into_iter()
    .filter(|(k, _)| c.is(*k))
    .map(|(_, n)| n)
    .collect();
    let mut subs: Vec<String> = c.subtypes.iter().map(|s| s.to_string()).collect();
    subs.sort();
    match subs.is_empty() {
        true => kinds.join(" "),
        false => format!("{} — {}", kinds.join(" "), subs.join(" ")),
    }
}

/// The object's colors now as mana letters in WUBRG order ("" if colorless).
pub fn colors(t: &mut TestGame, id: ObjectId) -> String {
    t.g.recompute();
    let c = t.obj_now(id).chars.colors;
    Color::ALL
        .iter()
        .zip("WUBRG".chars())
        .filter(|(k, _)| c.contains(**k))
        .map(|(_, l)| l)
        .collect()
}

/// How many abilities the object has now (keyword abilities included).
pub fn ability_count(t: &mut TestGame, id: ObjectId) -> usize {
    t.g.recompute();
    t.obj_now(id).chars.abilities.len()
}

pub fn has(t: &mut TestGame, id: ObjectId, k: KeywordKind) -> bool {
    t.g.recompute();
    t.obj_now(id).has_keyword(k)
}

/// Whether one of the object's abilities has text containing `s`.
pub fn has_text(t: &mut TestGame, id: ObjectId, s: &str) -> bool {
    t.g.recompute();
    let o = t.obj_now(id);
    o.chars.abilities.iter().any(|a| a.text.contains(s))
}

/// Adds `mana` ("WWC": one letter a mana) to `p`'s mana pool.
pub fn add_mana(t: &mut TestGame, p: PlayerId, mana: &str) {
    for m in mana.chars() {
        let ty = match m {
            'W' => ManaType::W,
            'U' => ManaType::U,
            'B' => ManaType::B,
            'R' => ManaType::R,
            'G' => ManaType::G,
            _ => ManaType::C,
        };
        t.g.players[p.idx()].mana_pool.add_type(ty, 1);
    }
}

/// `p` casts the card `card` with `mana` added to their pool; it stays on the stack.
pub fn cast_for(
    t: &mut TestGame,
    p: PlayerId,
    card: ObjectId,
    mana: &str,
    targets: &[Entity],
) -> ObjectId {
    add_mana(t, p, mana);
    t.g.turn.priority = Some(p);
    t.cast_with(p, card, targets)
        .unwrap_or_else(|e| panic!("cast failed: {e:?}"))
}

/// `p` casts the real card `name` from their hand with `mana` and everything resolves.
/// Returns the card's object now.
pub fn cast_out(
    t: &mut TestGame,
    p: PlayerId,
    name: &str,
    mana: &str,
    targets: &[Entity],
) -> ObjectId {
    let card = t.hand(p, name);
    cast_for(t, p, card, mana, targets);
    t.resolve_all();
    t.g.recompute();
    t.g.current(card)
}

/// `p` casts the real creature card `name` from their hand for its mutate cost (`mana`)
/// onto `target`, on top of it or under it, and everything resolves.
pub fn mutate_onto(
    t: &mut TestGame,
    p: PlayerId,
    name: &str,
    mana: &str,
    target: ObjectId,
    on_top: bool,
) {
    let card = t.hand(p, name);
    add_mana(t, p, mana);
    t.g.turn.priority = Some(p);
    t.cast(p, card)
        .method(CastMethod::Keyword(KeywordKind::Mutate))
        .target(target)
        .go();
    t.answer(
        p,
        DecisionKind::Option,
        mtg_engine::decision::Answer::Index(usize::from(!on_top)),
    );
    t.resolve_all();
    t.g.recompute();
}

/// The types of mana the object's activated mana abilities could add now, sorted letters.
pub fn taps_for(t: &mut TestGame, id: ObjectId) -> String {
    t.g.recompute();
    let o = t.obj_now(id).clone();
    let mut out: Vec<char> = Vec::new();
    for a in o.chars.abilities.iter() {
        if let AbilityKind::Activated(_) = a.kind {
            let text = a.text.to_string();
            let after = text.split("Add ").nth(1).unwrap_or("").to_string();
            if after.contains("any color") {
                out.extend("WUBRG".chars());
            }
            out.extend(after.chars().filter(|c| "WUBRGC".contains(*c)));
        }
    }
    out.sort();
    out.dedup();
    out.into_iter().collect()
}

/// A Saproling creature token (1/1 green) under `p`'s control.
pub fn saproling(t: &mut TestGame, p: PlayerId) -> ObjectId {
    let def = mtg_engine::card::CardDb::global()
        .token("Saproling")
        .expect("Saproling token");
    let id = t.place_def(p, def, Zone::Battlefield);
    t.g.objects[id.0 as usize].kind = mtg_engine::object::ObjKind::Token;
    t.g.recompute();
    id
}

/// The names of the tokens `p` controls, sorted.
pub fn token_names(t: &TestGame, p: PlayerId) -> Vec<String> {
    let mut v: Vec<String> =
        t.g.permanents()
            .filter(|o| o.controller == p && o.is_token())
            .map(|o| o.chars.name.to_string())
            .collect();
    v.sort();
    v
}
