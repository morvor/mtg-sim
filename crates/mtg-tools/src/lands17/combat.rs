//! Check (c): attacks and blocks that were made and our engine would refuse.
//!
//! The board is the one the turn began with, the lands played and the permanents cast since,
//! which can't attack yet. Which creature blocked which isn't told, so blocks are refused only
//! when no way of blocking those attackers with those creatures is legal.

use super::board::{self, Board, World};
use super::rows::HalfTurn;
use super::{Spot, Tally};
use mtg_engine::combat::{
    attack_declaration_legal, attack_options, attack_requirements, block_declaration_legal,
    block_options, AttackerInfo, BlockerInfo,
};
use mtg_engine::game::Game;
use mtg_engine::keywords::KeywordKind;
use mtg_engine::turn::Step;
use mtg_engine::types::*;
use std::collections::{BTreeMap, BTreeSet};

/// The most ways of blocking tried.
const WAYS: usize = 400;

/// Why an attacker isn't judged: it may have been face down.
pub const HIDDEN: &str = "maybe face down";

/// Why a creature isn't judged: our data has no such card, or several such tokens.
pub const UNKNOWN: &str = "unknown here";

/// The active player's board before combat: what they had, and what they cast.
pub fn before_combat(world: &World, s: &Spot, step: Step) -> Board {
    let a = s.now.active;
    let boards = [0, 1].map(|p| s.before.board(p).collect::<Vec<u32>>());
    let mut b = board::build(world, [&boards[0], &boards[1]], s.before.life, a, step);
    for x in &s.now.lands_played {
        b.put(a, &world.card(*x));
    }
    for x in s.now.creatures_cast.iter().chain(&s.now.noncreatures_cast) {
        if let Some(o) = b.put(a, &world.card(*x)) {
            let g = &mut b.t.g;
            let turn = g.turn.number;
            let o = &mut g.objects[o.0 as usize];
            o.summoning_sick = true;
            o.entered_turn = turn;
        }
    }
    b.t.g.dirty = true;
    b.t.g.recompute();
    b
}

/// The permanents of a player the ids are of: each once, those that can attack first.
/// `None` for one that isn't there.
pub fn find(b: &Board, p: usize, ids: &[u32]) -> Vec<Option<ObjectId>> {
    let mut used = Vec::new();
    ids.iter()
        .map(|id| {
            let mut those: Vec<ObjectId> = (b.placed.iter())
                .filter(|(q, x, o)| *q == p && x == id && !used.contains(o))
                .map(|(.., o)| *o)
                .collect();
            those.sort_by_key(|o| b.t.g.obj(*o).summoning_sick);
            let o = those.first().copied()?;
            used.push(o);
            Some(o)
        })
        .collect()
}

/// What a half-turn's attack and blocks add to.
#[derive(Clone, Debug, Default)]
pub struct Tallies {
    pub attacks: Tally,
    pub blocks: Tally,
    /// The permanents with a requirement or restriction on attacks: how often each was there
    /// for an attack, and how often the attack wasn't one it allows.
    pub rules: Tally,
    /// Creatures that blocked or were blocked in blocks this check can't judge, by why.
    pub not_judged: BTreeMap<&'static str, usize>,
}

impl Tallies {
    pub fn merge(&mut self, o: Tallies) {
        self.attacks.merge(o.attacks);
        self.blocks.merge(o.blocks);
        self.rules.merge(o.rules);
        for (why, n) in o.not_judged {
            *self.not_judged.entry(why).or_default() += n;
        }
    }
}

/// Marks what something else there may have made possible.
pub const PERHAPS: &str = "perhaps by another card";

/// Why an attacker isn't judged: no creature by itself, so an effect made it one.
pub const ANIMATED: &str = "made a creature";

/// Whether a card on the board, a spell or an ability of the half-turn, other than the
/// creature itself, says something of what creatures have, lose, or can do in combat.
fn another_may(world: &World, s: &Spot, creature: u32) -> bool {
    use std::sync::OnceLock;
    static WORDS: OnceLock<regex::Regex> = OnceLock::new();
    let words = WORDS.get_or_init(|| {
        let r = r"(?i)\b(gains?|ha[sd]|have|loses?|becomes?|with|without|can('t)?|copy)\b[^.]*\b(flying|reach|defender|haste|menace|shadow|abilities|attack|block(ed)?|creatures?|counters?)\b";
        regex::Regex::new(r).unwrap()
    });
    let t = s.now;
    let mut cards = (0..2)
        .flat_map(|p| s.before.board(p).chain(t.board(p)))
        .chain((0..2).flat_map(|p| t.instants_cast[p].iter().copied()))
        .chain((0..2).flat_map(|p| t.killed_other[p].iter().copied()))
        .filter(|x| *x != creature);
    let by_card = cards.any(|x| match &world.card(x).def {
        // Every kind of counter and keyword may be on a token we don't know.
        None => false,
        Some(d) => (d.faces.iter()).any(|f| words.is_match(&f.chars.rules_text)),
    });
    by_card
        || (t.abilities.iter().flatten()).any(|a| match world.map.abilities.get(a) {
            Some(text) => words.is_match(text),
            None => false,
        })
}

/// Checks the attack and the blocks of a half-turn, adding to the tallies.
pub fn check(world: &World, s: &Spot, out: &mut Tallies) {
    let Tallies {
        attacks,
        blocks,
        rules,
        not_judged,
    } = out;
    let t = s.now;
    if t.attacked.is_empty() {
        return;
    }
    let (a, d) = (t.active, 1 - t.active);
    let mut b = before_combat(world, s, Step::DeclareAttackers);
    let found = find(&b, a, &t.attacked);
    let defender = Entity::Player(PlayerId(d as u8));
    let face_down = super::face_down(s, a);
    let mut all = true;
    let mut decl = Vec::new();
    for (id, o) in t.attacked.iter().zip(&found) {
        let card = world.card(*id);
        let why = match o {
            None if card.def.is_none() => UNKNOWN,
            None if face_down => HIDDEN,
            None => "wasn't there before combat",
            Some(o) => {
                let ob = b.t.g.obj(*o);
                // Crewed, or with the counters it needs.
                let ship = ["Vehicle", "Spacecraft"].map(|t| ob.chars.has_subtype(t));
                if !ob.is_creature() && ship.contains(&true) {
                    attacks.add(&card, "", s);
                    all = false;
                    continue;
                }
                match b.t.g.can_attack(*o) {
                    true => "",
                    false if !ob.is_creature() && face_down => HIDDEN,
                    false if !ob.is_creature() && !card.may_be_creature() => ANIMATED,
                    false if !ob.is_creature() => "not a creature",
                    false if ob.has_keyword(KeywordKind::Defender) => "defender",
                    false if ob.summoning_sick && !ob.has_keyword(KeywordKind::Haste) => {
                        "came this turn, no haste"
                    }
                    false => "can't attack",
                }
            }
        };
        let marked = mark(world, s, *id, why);
        attacks.add(&card, &marked, s);
        match o {
            Some(o) if why.is_empty() => decl.push((*o, defender)),
            _ => all = false,
        }
    }
    if all {
        let g = &b.t.g;
        let options = attack_options(g);
        let legal = attack_declaration_legal(g, &options, &decl);
        let why = match (legal, attack_requirements(g).is_empty()) {
            (true, _) => "",
            (false, true) => "an attack it doesn't allow",
            (false, false) => "an attack it doesn't allow (a requirement)",
        };
        let sources: BTreeSet<ObjectId> =
            (g.all_restrictions().iter().filter_map(|r| r.0)).collect();
        for (_, id, _) in b.placed.iter().filter(|(.., o)| sources.contains(o)) {
            rules.add(&world.card(*id), &mark(world, s, *id, why), s);
        }
    }
    let (why, n) = match check_blocks(world, s, &mut b, blocks) {
        Ok(n) => ("with one unknown here", n),
        Err(why) => (why, t.blocked.len() + t.blocking.len()),
    };
    if n > 0 {
        *not_judged.entry(why).or_default() += n;
    }
}

/// Why, marked when something else there may be the reason.
fn mark(world: &World, s: &Spot, id: u32, why: &str) -> String {
    let judged = !["", HIDDEN, ANIMATED, UNKNOWN].contains(&why);
    match judged && another_may(world, s, id) {
        true => format!("{PERHAPS}: {why}"),
        false => why.to_string(),
    }
}

/// Makes a permanent that fought the creature it was: a Vehicle that was crewed, a land that
/// was animated, a Spacecraft with the charge counters it needs.
pub fn fights(g: &mut Game, x: ObjectId) {
    let o = &mut g.objects[x.0 as usize];
    if o.chars.is(CardType::Creature) {
        return;
    }
    match o.chars.has_subtype("Spacecraft") {
        true => {
            o.counters.insert("charge".into(), 20);
        }
        false => {
            o.base.card_types.insert(CardType::Creature);
            o.base.power = o.base.power.or(Some(2));
            o.base.toughness = o.base.toughness.or(Some(2));
        }
    }
    g.dirty = true;
}

/// Puts the attackers in combat.
pub fn set_attack(g: &mut Game, attackers: &[ObjectId]) {
    let active = g.turn.active;
    let defender = PlayerId(1 - active.0);
    let c = g.combat.get_or_insert_with(Default::default);
    c.attacking_player = Some(active);
    c.attacking_players = vec![active];
    c.defending_players = vec![defender];
    c.attackers_declared = true;
    c.any_attackers = true;
    for x in attackers {
        let target = Some(Entity::Player(defender));
        c.attackers.push(AttackerInfo {
            id: *x,
            target,
            original_target: target,
            declared: true,
            blocked: false,
            blockers: vec![],
            band: None,
            defending_player: Some(defender),
        });
    }
    g.dirty = true;
    g.recompute();
}

/// Puts the blockers in combat, each blocking the attacker beside it.
pub fn set_blocks(g: &mut Game, blocks: &[(ObjectId, ObjectId)]) {
    let Some(c) = g.combat.as_mut() else { return };
    c.blockers_declared = true;
    for (blocker, attacker) in blocks {
        c.declared_blockers.push(*blocker);
        c.blockers.push(BlockerInfo {
            id: *blocker,
            blocking: vec![*attacker],
            declared: true,
        });
        for a in c.attackers.iter_mut().filter(|a| a.id == *attacker) {
            a.blocked = true;
            a.blockers.push(*blocker);
        }
    }
    g.dirty = true;
    g.recompute();
}

/// Checks the blocks of a half-turn. How many of the creatures in them it couldn't judge, for
/// what was with them; or why it could judge none.
fn check_blocks(
    world: &World,
    s: &Spot,
    b: &mut Board,
    blocks: &mut Tally,
) -> Result<usize, &'static str> {
    let t: &HalfTurn = s.now;
    if t.blocking.is_empty() || t.blocked.is_empty() {
        return Ok(0);
    }
    if t.repeated {
        return Err("of several combats or declarations");
    }
    let (a, d) = (t.active, 1 - t.active);
    // Any of them may have been a face-down creature.
    if super::face_down(s, a) || super::face_down(s, d) {
        return Err(HIDDEN);
    }
    // Whether one we don't know can be blocked, or block, isn't known. They are left out.
    let known = |ids: &[u32]| -> Vec<u32> {
        let known = |x: &u32| world.card(*x).def.is_some();
        ids.iter().copied().filter(known).collect()
    };
    let (blocked, blocking) = (known(&t.blocked), known(&t.blocking));
    let attacking = [blocked.clone(), known(&t.unblocked)].concat();
    // A creature that came otherwise (a token made this turn, one with flash) is put there.
    for (p, ids) in [(a, &attacking), (d, &blocking)] {
        let found = find(b, p, ids);
        for (id, _) in ids.iter().zip(found).filter(|(_, o)| o.is_none()) {
            b.put(p, &world.card(*id));
        }
    }
    let there =
        |p: usize, ids: &[u32]| -> Option<Vec<ObjectId>> { find(b, p, ids).into_iter().collect() };
    let (Some(attackers), Some(blockers)) = (there(a, &attacking), there(d, &blocking)) else {
        return Err(UNKNOWN);
    };
    for x in attackers.iter().chain(&blockers) {
        fights(&mut b.t.g, *x);
    }
    b.to_step(a, Step::DeclareBlockers);
    set_attack(&mut b.t.g, &attackers);
    let g = &b.t.g;
    let those = &attackers[..blocked.len()];
    let can: Vec<Vec<ObjectId>> = (blockers.iter())
        .map(|x| (those.iter().copied().filter(|a| g.can_block(*x, *a))).collect())
        .collect();
    let all_blocked = blocked.len() == t.blocked.len();
    let all_blocking = blocking.len() == t.blocking.len();
    let mut fine = true;
    // One that can block none of those we know may have blocked one we don't.
    for (id, can) in blocking.iter().zip(&can).filter(|_| all_blocked) {
        let why = match can.is_empty() {
            true => "blocked what it can't block",
            false => "",
        };
        fine &= why.is_empty();
        blocks.add(&world.card(*id), &mark(world, s, *id, why), s);
    }
    for (id, x) in blocked.iter().zip(those).filter(|_| all_blocking) {
        let why = match can.iter().any(|v| v.contains(x)) {
            true => "",
            false => "was blocked by what can't block it",
        };
        fine &= why.is_empty();
        blocks.add(&world.card(*id), &mark(world, s, *id, why), s);
    }
    if !(all_blocked && all_blocking) {
        let judged = [(all_blocked, &blocking), (all_blocking, &blocked)];
        let judged = judged.iter().filter(|(all, _)| *all).map(|(_, v)| v.len());
        return Ok(t.blocked.len() + t.blocking.len() - judged.sum::<usize>());
    }
    if fine {
        let some = some_way(g, PlayerId(d as u8), &blockers, those, &can);
        if !some.ok_or("more ways than are tried, each creature by itself fine")? {
            let ids = blocked.iter().chain(&blocking).copied();
            blocks.add_all(world, ids, "no way to block so is legal", s);
        }
    }
    Ok(0)
}

/// Whether some declaration in which each blocker blocks one of the attackers it can (or two,
/// or all of them, where there are more attackers than blockers) and each attacker is blocked
/// is legal; `None` when there are too many to try.
fn some_way(
    g: &Game,
    defender: PlayerId,
    blockers: &[ObjectId],
    blocked: &[ObjectId],
    can: &[Vec<ObjectId>],
) -> Option<bool> {
    let options = block_options(g, &[defender]);
    let more = blocked.len() > blockers.len();
    let choices: Vec<Vec<Vec<ObjectId>>> = (can.iter())
        .map(|v| {
            let mut c: Vec<Vec<ObjectId>> = v.iter().map(|a| vec![*a]).collect();
            if more {
                let two = |i: usize| v[i + 1..].iter().map(move |b| vec![v[i], *b]);
                c.extend((0..v.len()).flat_map(two));
                c.extend((v.len() > 2).then(|| v.clone()));
            }
            c
        })
        .collect();
    let ways = (choices.iter()).try_fold(1usize, |n, c| n.checked_mul(c.len()))?;
    if ways > WAYS {
        return None;
    }
    Some((0..ways).any(|mut n| {
        let mut decl = Vec::new();
        let mut got: BTreeMap<ObjectId, usize> = BTreeMap::new();
        for (x, c) in blockers.iter().zip(&choices) {
            for a in &c[n % c.len()] {
                decl.push((*x, *a));
                *got.entry(*a).or_default() += 1;
            }
            n /= c.len();
        }
        blocked.iter().all(|a| got.contains_key(a)) && block_declaration_legal(g, &options, &decl)
    }))
}
