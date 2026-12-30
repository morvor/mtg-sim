//! Where a [`super::PropertyAgent`]'s choices come from ([`ChoiceSource`]: a seeded random
//! generator, or a fuzzer's bytes), and the deliberately malformed answers it gives at
//! [`super::AgentState::invalid_rate`] ([`malformed`]), which the engine must answer with
//! its defaults (every caller of `Game::ask` validates the answer).

use crate::decision::*;
use crate::game::Game;
use crate::object::CastMethod;
use crate::types::*;
use rand::{Rng, RngCore};
use rand_chacha::ChaCha8Rng;
use std::sync::Arc;

/// The source of an agent's random choices.
#[derive(Clone, Debug)]
pub enum ChoiceSource {
    Rng(ChaCha8Rng),
    Bytes(ByteChoices),
}

/// Choices read from a byte string (a fuzzer's input): every `stride`th byte from `pos`,
/// so that the agents of a game each read their own share of one input. Each byte gives
/// one 64-bit draw (`b` spread over the whole range: 0 is the smallest draw, 255 the
/// largest), so the choice a byte makes doesn't depend on the bytes after it.
#[derive(Clone, Debug)]
pub struct ByteChoices {
    data: Arc<[u8]>,
    pos: usize,
    stride: usize,
    /// What follows the bytes: a seeded generator, or (None) nothing: the agent then
    /// answers every decision with [`Answer::Default`].
    then: Option<ChaCha8Rng>,
}

impl ByteChoices {
    pub fn new(data: Arc<[u8]>, pos: usize, stride: usize, then: Option<ChaCha8Rng>) -> Self {
        ByteChoices {
            data,
            pos,
            stride: stride.max(1),
            then,
        }
    }

    /// Bytes read so far.
    pub fn position(&self) -> usize {
        self.pos
    }
}

impl ChoiceSource {
    /// Whether the choices ran out: the agent answers with the engine's defaults.
    pub fn exhausted(&self) -> bool {
        match self {
            ChoiceSource::Rng(_) => false,
            ChoiceSource::Bytes(b) => b.pos >= b.data.len() && b.then.is_none(),
        }
    }
}

/// A seeded generator's draws are its own (`next_u32`, `fill_bytes` included), so that an
/// agent with a seed plays the game it played before its choices could come from bytes.
impl RngCore for ChoiceSource {
    fn next_u32(&mut self) -> u32 {
        if let ChoiceSource::Rng(r) = self {
            return r.next_u32();
        }
        (self.next_u64() >> 32) as u32
    }

    fn next_u64(&mut self) -> u64 {
        match self {
            ChoiceSource::Rng(r) => r.next_u64(),
            ChoiceSource::Bytes(b) => {
                if let Some(&x) = b.data.get(b.pos) {
                    b.pos += b.stride;
                    (x as u64).wrapping_mul(0x0101_0101_0101_0101)
                } else if let Some(r) = b.then.as_mut() {
                    r.next_u64()
                } else {
                    0
                }
            }
        }
    }

    fn fill_bytes(&mut self, dest: &mut [u8]) {
        if let ChoiceSource::Rng(r) = self {
            return r.fill_bytes(dest);
        }
        for d in dest {
            *d = (self.next_u64() >> 56) as u8;
        }
    }

    fn try_fill_bytes(&mut self, dest: &mut [u8]) -> Result<(), rand::Error> {
        if let ChoiceSource::Rng(r) = self {
            return r.try_fill_bytes(dest);
        }
        self.fill_bytes(dest);
        Ok(())
    }
}

/// A number near the edges of `0..len`: in range, just past it, or far out.
fn index(rng: &mut dyn RngCore, len: usize) -> usize {
    match rng.gen_range(0..6) {
        0 => len,
        1 => len + 1,
        2 => usize::MAX,
        3 => 0,
        _ => rng.gen_range(0..len + 3),
    }
}

/// A number near the edges of `min..=max`, or one that cut to 32 bits would be in it.
fn number(rng: &mut dyn RngCore, min: i64, max: i64) -> i64 {
    match rng.gen_range(0..8) {
        0 => min.saturating_sub(1),
        1 => max.saturating_add(1),
        2 => i64::MIN,
        3 => i64::MAX,
        4 => -1,
        5 => min,
        6 => (1 << 32) + max.clamp(0, 3),
        _ => rng.gen_range(-3..=max.clamp(-3, 1000).saturating_add(3)),
    }
}

/// `len` numbers that add up to `total` only by passing the largest 64-bit number and
/// wrapping around (`[2⁶³−1, 2⁶³−1, total + 2, 0, ...]`), or with fewer than three, that
/// would pass it (`[2⁶³−1, total]`).
fn overflowing(len: usize, total: i64) -> Vec<i64> {
    let mut v = vec![0i64; len];
    if len >= 3 {
        v[0] = i64::MAX;
        v[1] = i64::MAX;
        v[2] = total.saturating_add(2);
    } else if len == 2 {
        v[0] = i64::MAX;
        v[1] = total.max(1);
    }
    v
}

/// Some object: one the game has (in any zone, or gone), or one it never had.
fn object(rng: &mut dyn RngCore, g: &Game) -> ObjectId {
    let n = g.objects.len() as u32;
    if rng.gen_ratio(1, 8) {
        ObjectId(n + rng.gen_range(0..3))
    } else {
        ObjectId(rng.gen_range(0..n.max(1)))
    }
}

/// Some player: one in the game, or one past them.
fn player(rng: &mut dyn RngCore, g: &Game) -> PlayerId {
    PlayerId(rng.gen_range(0..=g.players.len() as u8))
}

fn entity(rng: &mut dyn RngCore, g: &Game) -> Entity {
    if rng.gen_ratio(1, 4) {
        Entity::Player(player(rng, g))
    } else {
        Entity::Object(object(rng, g))
    }
}

/// `v` with one change: an element dropped, duplicated or replaced, or one added.
fn mutate<T: Clone>(
    rng: &mut dyn RngCore,
    mut v: Vec<T>,
    fresh: impl FnOnce(&mut dyn RngCore) -> T,
) -> Vec<T> {
    match rng.gen_range(0..4) {
        0 if !v.is_empty() => {
            let i = rng.gen_range(0..v.len());
            v.remove(i);
        }
        1 if !v.is_empty() => {
            let i = rng.gen_range(0..v.len());
            let x = v[i].clone();
            v.push(x);
        }
        2 if !v.is_empty() => {
            let i = rng.gen_range(0..v.len());
            v[i] = fresh(rng);
        }
        _ => v.push(fresh(rng)),
    }
    v
}

/// An answer of any kind, with arbitrary contents.
fn any_answer(rng: &mut dyn RngCore, g: &Game) -> Answer {
    let len = rng.gen_range(0..4);
    match rng.gen_range(0..12) {
        0 => Answer::Default,
        1 => Answer::Bool(rng.gen()),
        2 => Answer::Index(index(rng, 3)),
        3 => Answer::Indices((0..len).map(|_| index(rng, 3)).collect()),
        4 => Answer::Number(number(rng, 0, 3)),
        5 => Answer::Numbers((0..len).map(|_| number(rng, 0, 3)).collect()),
        6 => Answer::Entities((0..len).map(|_| entity(rng, g)).collect()),
        7 => Answer::Text(["", "~", "Lightning Bolt", "\u{0}é"][rng.gen_range(0..4)].into()),
        8 => Answer::Attackers((0..len).map(|_| (object(rng, g), entity(rng, g))).collect()),
        9 => Answer::Blockers((0..len).map(|_| (object(rng, g), object(rng, g))).collect()),
        10 => Answer::Split(
            (0..len).map(|_| object(rng, g)).collect(),
            (0..rng.gen_range(0..3)).map(|_| object(rng, g)).collect(),
        ),
        _ => Answer::Action(any_action(rng, g)),
    }
}

/// An action at priority that may not be legal, or may not even make sense.
fn any_action(rng: &mut dyn RngCore, g: &Game) -> Action {
    let o = object(rng, g);
    let uid = match g.try_obj(o).map(|x| &x.chars.abilities) {
        Some(a) if !a.is_empty() && rng.gen_bool(0.7) => a[rng.gen_range(0..a.len())].uid,
        _ => rng.gen_range(0..u64::MAX),
    };
    match rng.gen_range(0..9) {
        0 => Action::PlayLand { card: o },
        1 => Action::Cast {
            card: o,
            method: CastMethod::Normal,
        },
        2 => Action::Activate {
            source: o,
            ability: uid,
        },
        3 => Action::Special(SpecialAction::TurnFaceUp { obj: o }),
        4 => Action::Special(SpecialAction::Suspend { card: o }),
        5 => Action::Special(SpecialAction::Static {
            source: o,
            ability: uid,
        }),
        6 => Action::Special(SpecialAction::Offer {
            id: rng.gen_range(0..4),
        }),
        7 => Action::Special(SpecialAction::Plot { card: o }),
        _ => Action::Special(SpecialAction::Foretell { card: o }),
    }
}

/// A malformed answer to `d`: half the time a near miss (the right kind of answer, out of
/// range, with too many or too few choices, a duplicate, something that isn't an option,
/// numbers that add up only by overflowing), otherwise an answer of any kind (the engine's
/// default included).
pub fn malformed(rng: &mut dyn RngCore, g: &Game, d: &Decision) -> Answer {
    if rng.gen_bool(0.5) {
        return any_answer(rng, g);
    }
    let ents = |v: &[ObjectId]| -> Vec<Entity> { v.iter().map(|o| Entity::Object(*o)).collect() };
    match d {
        Decision::Priority { actions } => {
            if !actions.is_empty() && rng.gen_bool(0.3) {
                // A legal action with its object swapped for another.
                let mut a = actions[rng.gen_range(0..actions.len())].clone();
                let o = object(rng, g);
                match &mut a {
                    Action::PlayLand { card } | Action::Cast { card, .. } => *card = o,
                    Action::Activate { source, .. } => *source = o,
                    _ => {}
                }
                Answer::Action(a)
            } else {
                Answer::Action(any_action(rng, g))
            }
        }
        Decision::Mulligan { .. } | Decision::YesNo { .. } | Decision::OptionalCost { .. } => {
            Answer::Number(number(rng, 0, 1))
        }
        Decision::PutOnBottom { cards, .. } => {
            Answer::Entities(mutate(rng, ents(cards), |r| Entity::Object(object(r, g))))
        }
        Decision::ChooseModes { modes, .. } => {
            let all: Vec<usize> = (0..modes.len()).collect();
            let n = modes.len();
            Answer::Indices(mutate(rng, all, |r| index(r, n)))
        }
        Decision::ChooseX { min, max, .. } => Answer::Number(number(rng, *min, *max)),
        Decision::ChooseNumber { min, max, .. } => Answer::Number(number(rng, *min, *max)),
        Decision::ChooseCastingMethod { options, .. } | Decision::ChooseOption { options, .. } => {
            Answer::Index(index(rng, options.len()))
        }
        Decision::ChooseReplacement { options } => Answer::Index(index(rng, options.len())),
        Decision::ChoosePayment { options, .. } => Answer::Index(index(rng, options.len())),
        Decision::ChooseTargets { candidates, .. }
        | Decision::ChooseEntities { candidates, .. } => {
            Answer::Entities(mutate(rng, candidates.clone(), |r| entity(r, g)))
        }
        Decision::Divide {
            recipients, total, ..
        } if rng.gen_ratio(1, 4) => Answer::Numbers(overflowing(recipients.len(), *total as i64)),
        Decision::AssignCombatDamage {
            recipients, amount, ..
        } if rng.gen_ratio(1, 4) => Answer::Numbers(overflowing(recipients.len(), *amount as i64)),
        Decision::Divide {
            recipients, total, ..
        } => {
            let mut v = vec![0i64; recipients.len()];
            if let Some(x) = v.first_mut() {
                *x = *total as i64;
            }
            Answer::Numbers(mutate(rng, v, |r| number(r, 0, *total as i64)))
        }
        Decision::AssignCombatDamage {
            recipients, amount, ..
        } => {
            let mut v = vec![0i64; recipients.len()];
            if let Some(x) = v.last_mut() {
                *x = *amount as i64;
            }
            Answer::Numbers(mutate(rng, v, |r| number(r, 0, *amount as i64)))
        }
        Decision::Order { items, .. } => {
            let all: Vec<usize> = (0..items.len()).collect();
            let n = items.len();
            Answer::Indices(mutate(rng, all, |r| index(r, n)))
        }
        Decision::NameCard { .. } => Answer::Text(
            ["", "Plains // Island", "Forest\n", "llanowar elves"][rng.gen_range(0..4)].into(),
        ),
        Decision::DeclareAttackers { options } => {
            let v: Vec<(ObjectId, Entity)> = options
                .iter()
                .filter_map(|(a, ts)| ts.first().map(|t| (*a, *t)))
                .collect();
            Answer::Attackers(mutate(rng, v, |r| {
                let o = ObjectId(r.gen_range(0..g.objects.len().max(1) as u32));
                (
                    o,
                    Entity::Player(PlayerId(r.gen_range(0..=g.players.len() as u8))),
                )
            }))
        }
        Decision::DeclareBlockers { options } => {
            let v: Vec<(ObjectId, ObjectId)> = options
                .iter()
                .filter_map(|(b, ts)| ts.first().map(|t| (*b, *t)))
                .collect();
            Answer::Blockers(mutate(rng, v, |r| {
                let n = g.objects.len().max(1) as u32;
                (ObjectId(r.gen_range(0..n)), ObjectId(r.gen_range(0..n)))
            }))
        }
        Decision::Scry { cards } | Decision::Surveil { cards } => {
            let top = mutate(rng, cards.clone(), |r| {
                ObjectId(r.gen_range(0..g.objects.len().max(1) as u32))
            });
            Answer::Split(top, vec![])
        }
    }
}
