//! Check (a): the mana paid for a spell against what our engine can charge for it.
//!
//! A half-turn tells what a player spent, and which spells they cast. Where they cast one and
//! did nothing else that could take mana ([`sample`]), that is what the spell cost. Our side
//! is the engine's own: the card is put in a game, every way of casting it the engine offers
//! is taken with every announcement ([`super::explore`]), and the mana the engine took is
//! what it cost. That is done on a few boards with a bit of everything ([`SETUPS`]), and,
//! for an amount those don't give, on the boards it was seen on.

use super::board::{self, place, Card, World, FACE_DOWN};
use super::explore::explore;
use super::{combat, names, Seen, Spot};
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

/// The amounts of mana a card can cost, each with a way of casting it.
pub type Amounts = BTreeMap<u32, String>;

/// How many ways of announcing a spell are tried on a standard board, and on one seen.
const WAYS: usize = 150;
const WAYS_THERE: usize = 60;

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

/// What a standard board is like, besides the permanents all but the last have.
#[derive(Clone, Copy)]
struct Setup {
    /// The card is in the graveyard, not the hand.
    graveyard: bool,
    /// Spells and abilities of the opponent's are on the stack.
    stack: bool,
    /// Life was gained and lost, cards were drawn, creatures were sacrificed and destroyed.
    eventful: bool,
    /// Blockers are declared: some creatures of the active player's attack, and one is
    /// blocked.
    combat: bool,
    /// It's the opponent's turn.
    theirs: bool,
    /// Nothing but the card.
    bare: bool,
}

const PLAIN: Setup = Setup {
    graveyard: false,
    stack: false,
    eventful: false,
    combat: false,
    theirs: false,
    bare: false,
};

/// The standard boards.
const SETUPS: [Setup; 8] = [
    PLAIN,
    Setup {
        bare: true,
        ..PLAIN
    },
    Setup {
        combat: true,
        ..PLAIN
    },
    Setup {
        combat: true,
        theirs: true,
        ..PLAIN
    },
    Setup {
        stack: true,
        theirs: true,
        ..PLAIN
    },
    Setup {
        eventful: true,
        ..PLAIN
    },
    Setup {
        eventful: true,
        combat: true,
        ..PLAIN
    },
    Setup {
        graveyard: true,
        ..PLAIN
    },
];

/// A board with something of everything a cost or a target may ask for or count, with the
/// card to cast in the caster's hand or graveyard, and the card's object there.
fn board_of(def: &Arc<CardDef>, s: &Setup) -> (Game, ObjectId) {
    let (me, you) = (PlayerId(0), PlayerId(1));
    let (active, other) = if s.theirs { (you, me) } else { (me, you) };
    let mut b = super::board::empty();
    let zone = match s.graveyard {
        true => Zone::Graveyard(me),
        false => Zone::Hand(me),
    };
    if !s.bare {
        [me, you].into_iter().for_each(|p| furnish(&mut b.t.g, p));
        // (A changeling is of each creature type.)
        for name in ["Grizzly Bears", "Shock", "Forest", "Woodland Changeling"] {
            place(&mut b.t.g, me, card(name), Zone::Hand(me));
        }
    }
    let g = &mut b.t.g;
    let x = place(g, me, def.clone(), zone);
    g.recompute();
    let creatures = |g: &Game, p: PlayerId| -> Vec<ObjectId> {
        let of = g.battlefield.iter().copied();
        of.filter(|x| g.obj(*x).controller == p && g.obj(*x).is_creature())
            .collect()
    };
    if s.eventful {
        g.gain_life(me, 3);
        g.lose_life(you, 3);
        g.lose_life(me, 3);
        g.draw_cards(me, 2);
        let (mine, theirs) = (creatures(g, me), creatures(g, you));
        g.sacrifice(mine[0], me);
        g.destroy(theirs[0], None);
        g.settle();
    }
    if s.stack {
        for name in ["Grizzly Bears", "Shock", "Divination", "Serra Angel"] {
            let c = place(g, you, card(name), Zone::Hand(you));
            fill_pool(g, you);
            g.turn.priority = Some(you);
            g.turn.active = you;
            let _ = g.cast_spell(you, c, mtg_engine::object::CastMethod::Normal);
        }
        g.players[you.idx()].mana_pool.empty();
    }
    let step = match s.combat {
        true => Step::DeclareBlockers,
        false => Step::PrecombatMain,
    };
    b.to_step(active.idx(), step);
    let g = &mut b.t.g;
    if !s.bare {
        for p in [me, you] {
            let of = creatures(g, p);
            g.objects[of[1].0 as usize].tapped = true;
            g.objects[of[2].0 as usize].damage = 1;
            let o = &mut g.objects[of[3].0 as usize];
            o.counters.insert(counters::PLUS1.into(), 1);
        }
        g.dirty = true;
    }
    if s.combat {
        let (attackers, blockers) = (creatures(g, active), creatures(g, other));
        super::combat::set_attack(g, &attackers[4..8]);
        super::combat::set_blocks(g, &[(blockers[4], attackers[4])]);
    }
    g.turn.priority = Some(me);
    fill_pool(g, me);
    g.recompute();
    (std::mem::replace(&mut b.t.g, super::board::empty_game()), x)
}

/// Gives a player permanents and cards in the graveyard of each kind.
fn furnish(g: &mut Game, p: PlayerId) {
    use CardType::*;
    for c in Color::ALL {
        let d = bear(&format!("{c:?} creature"), &[Creature], Some((2, 2)), &[c]);
        place(g, p, d, Zone::Battlefield);
    }
    let golem = bear("a golem", &[Artifact, Creature], Some((5, 5)), &[]);
    place(g, p, golem.clone(), Zone::Battlefield);
    let token = place(g, p, golem, Zone::Battlefield);
    g.objects[token.0 as usize].kind = mtg_engine::object::ObjKind::Token;
    for d in [
        bear("an artifact", &[Artifact], None, &[]),
        bear("another artifact", &[Artifact], None, &[]),
        bear("an enchantment", &[Enchantment], None, &[]),
    ] {
        place(g, p, d, Zone::Battlefield);
    }
    for name in [
        "Serra Angel",
        "Woodland Changeling",
        "Isamaru, Hound of Konda",
        "Smuggler's Copter",
        "Plains",
        "Island",
        "Swamp",
        "Mountain",
        "Forest",
        "Evolving Wilds",
    ] {
        place(g, p, card(name), Zone::Battlefield);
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

/// Adds what casting the card `x` can cost on a game where `p` has priority: each amount of
/// mana, with the way of casting it that first gave it. Stops once every amount `wanted` is
/// there, or `ways` of announcing it have been tried for each way of casting it.
fn amounts(
    (g, p, x): (&Game, PlayerId, ObjectId),
    c: &Card,
    wanted: &[u32],
    ways: usize,
    out: &mut Amounts,
) {
    let done = |out: &Amounts| !wanted.is_empty() && wanted.iter().all(|n| out.contains_key(n));
    let several = c.def.as_ref().is_some_and(|d| d.faces.len() > 1);
    let mut g = g.clone();
    let before = g.players[p.idx()].mana_spent_this_turn;
    for action in g.legal_actions(p) {
        if done(out) {
            return;
        }
        match &action {
            Action::Cast { card, method } if *card == x => {
                let method = format!("{method:?}");
                let cast = |g: &mut Game| -> Result<ObjectId, Illegal> {
                    let Action::Cast { card, method } = action.clone() else {
                        unreachable!("matched above")
                    };
                    g.cast_spell(p, card, method)
                };
                explore(&g, ways, cast, |g, spell| {
                    if let Ok(spell) = spell {
                        // Another half or face has an id of its own.
                        let o = g.obj(spell);
                        if !several || o.chars.name == c.name || o.face_down {
                            let n = g.players[p.idx()].mana_spent_this_turn - before;
                            out.entry(n).or_insert_with(|| method.clone());
                        }
                    }
                    !done(out)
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
                    amounts((&later, p, moved), c, wanted, ways, out);
                }
            }
            _ => {}
        }
    }
}

/// What the card can cost on the standard boards; all of it, or until every amount `wanted`
/// is there.
pub fn standard_amounts(c: &Card, wanted: &[u32]) -> Amounts {
    let mut out = Amounts::new();
    if c.id == FACE_DOWN {
        // Whatever it is, it costs the same.
        let any = card("Abomination of Gudul");
        let (g, x) = board_of(&any, &PLAIN);
        amounts((&g, PlayerId(0), x), c, &[], WAYS, &mut out);
        out.retain(|_, how| how.starts_with("FaceDown"));
        return out;
    }
    let Some(def) = &c.def else { return out };
    for s in SETUPS {
        let (g, x) = board_of(def, &s);
        amounts((&g, PlayerId(0), x), c, wanted, WAYS, &mut out);
        if !wanted.is_empty() && wanted.iter().all(|n| out.contains_key(n)) {
            break;
        }
    }
    out
}

/// Adds to what a Room's door costs the mana to unlock the other one later in the turn
/// (CR 709.5e), which no column tells.
pub fn with_other_door(c: &Card, ours: &mut Amounts) {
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

/// What the card could cost on the board it was seen cast on, until an amount `wanted` is
/// there: as it was when the turn began,
/// and as it was at its end; from the hand or the graveyard.
pub fn amounts_there(world: &World, s: &Spot, p: usize, c: &Card, wanted: &[u32]) -> Amounts {
    let mut out = Amounts::new();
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
            if step == Step::DeclareBlockers {
                let t = s.now;
                let find = |p: usize, ids: &[u32]| -> Vec<ObjectId> {
                    (combat::find(&b, p, ids).into_iter().flatten()).collect()
                };
                let (free, blocked) = (find(t.active, &t.unblocked), find(t.active, &t.blocked));
                let blocking = find(1 - t.active, &t.blocking);
                let g = &mut b.t.g;
                combat::set_attack(g, &[free, blocked.clone()].concat());
                // Who blocked whom isn't told.
                let with = (0..blocking.len()).filter_map(|i| blocked.get(i).or(blocked.first()));
                let pairs: Vec<_> = blocking.iter().copied().zip(with.copied()).collect();
                combat::set_blocks(g, &pairs);
            }
            let g = &b.t.g;
            for x in [hand, yard] {
                amounts((g, me, x), c, wanted, WAYS_THERE, &mut out);
                if wanted.iter().any(|n| out.contains_key(n)) {
                    return out;
                }
            }
        }
    }
    out
}

/// The sets whose face-down cards have ward {2} (disguise, CR 702.168a, and cloak, 701.58a).
const DISGUISED: [&str; 1] = ["MKM."];

/// The mana wards on the other player's board ask for.
pub fn wards(world: &World, s: &Spot, p: usize) -> BTreeSet<u32> {
    use mtg_engine::keywords::KeywordKind;
    let mut out = BTreeSet::new();
    for turn in [s.before, s.now] {
        for x in turn.board(1 - p) {
            if x == FACE_DOWN && DISGUISED.iter().any(|set| s.at.starts_with(set)) {
                out.insert(2);
            }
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
        "{} {}'s turn {}: before [{}] vs [{}]; cast {:?}; attacks [{}]; killed [{}]; abilities \
         {:?}; mana {:?}; after [{}] vs [{}]",
        s.at,
        ["user", "opponent"][s.now.active],
        s.now.number,
        side(s.before, 0),
        side(s.before, 1),
        [names(world, s.now.cast(0)), names(world, s.now.cast(1))],
        names(world, s.now.attacked.iter().copied()),
        names(
            world,
            (s.now
                .killed_combat
                .iter()
                .chain(&s.now.killed_other)
                .flatten())
            .copied(),
        ),
        s.now.abilities.each_ref().map(|v| {
            let text = |x: &u32| match world.map.abilities.get(x) {
                Some(t) => t.chars().take(60).collect(),
                None => x.to_string(),
            };
            v.iter().map(text).collect::<Vec<String>>()
        }),
        s.now.mana,
        side(s.now, 0),
        side(s.now, 1),
    )
}
