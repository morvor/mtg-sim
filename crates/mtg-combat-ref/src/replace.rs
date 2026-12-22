//! Prevention and replacement effects that change the combat damage dealt (510.2, 120.4b,
//! 614, 615, 616, 702.16e): protection's prevention, "prevent all combat damage", "prevent N
//! of that damage", prevention shields, "deals double (triple) that damage instead" and
//! "deals that much damage plus N instead".
//!
//! Combat damage is assigned first and modified as it's dealt (Furnace of Rath, Fiery
//! Emancipation and Torbran rulings). For each recipient, the player dealt damage or the
//! controller of the permanent dealt damage chooses the order in which the effects apply
//! (616.1, 616.1e-f) and, for a prevention shield, which of the simultaneous damage it
//! prevents (615.7). This module lists every distinct result of those choices; a
//! [`crate::Policy`] picks one.

use std::collections::{BTreeMap, BTreeSet};

use serde::{Deserialize, Serialize};

use crate::damage::SourceAssignment;
use crate::error::CombatError;
use crate::model::{Effect, ObjectId, PlayerId, State, Target};

/// One effect that may modify a piece of combat damage.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DamageEffectRef {
    /// 702.16e: the recipient permanent's protection ability at this index among its
    /// abilities.
    Protection(usize),
    /// The recipient player's protection at this index in their `protection` list.
    PlayerProtection(usize),
    /// `state.effects[i]`.
    Effect(usize),
}

/// What an effect does to an amount of damage.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Kind {
    PreventAll,
    PreventSome(u32),
    /// A shield: index into the recipient's shields.
    Shield(usize),
    Times(u32),
    Plus(u32),
}

/// The damage one source would deal to the recipient: its assigned combat damage, and the
/// effects that apply to it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct DamagePiece {
    pub source: ObjectId,
    pub assigned: u32,
    pub effects: Vec<DamageEffectRef>,
}

/// A prevention shield on the recipient and how much it has left before this damage.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ShieldState {
    /// Index of the `prevention_shield` effect in `state.effects`.
    pub effect: usize,
    pub remaining: u32,
}

/// One distinct legal result: the damage each piece deals (in `pieces` order) and what each
/// shield has left (in `shields` order).
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub struct DamageOutcome {
    pub dealt: Vec<u32>,
    pub shields_left: Vec<u32>,
}

/// The choice of how the replacement and prevention effects apply to the combat damage one
/// recipient would be dealt in a step (616.1, 615.7): every distinct result.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct DamageEffectsRequest {
    pub recipient: Target,
    /// The affected player, or the affected permanent's controller (616.1).
    pub chooser: PlayerId,
    pub pieces: Vec<DamagePiece>,
    pub shields: Vec<ShieldState>,
    /// Every distinct legal outcome, sorted; at least one.
    pub outcomes: Vec<DamageOutcome>,
}

/// The cap on the number of orderings and shield splits enumerated for one recipient.
pub const OUTCOME_CAP: u64 = 1 << 20;

fn applies_to(state: &State, to: &crate::model::Targets, recipient: Target) -> bool {
    to.contains(state, recipient)
}

/// The effects that apply to the damage `source` would deal to `recipient`, with what each
/// does, and whether that damage can't be prevented (615.12: prevention effects then do
/// nothing, so they're left out).
fn effects_for(
    state: &State,
    source: ObjectId,
    recipient: Target,
    shields: &[(usize, u32)],
) -> Vec<(DamageEffectRef, Kind)> {
    let Some(src) = state.permanent(source) else {
        return vec![];
    };
    let unpreventable = state.effects.iter().any(|e| match e {
        Effect::DamageCantBePrevented { sources } => sources.matches(src),
        _ => false,
    });
    let mut out = vec![];
    if !unpreventable {
        match recipient {
            Target::Permanent(id) => {
                if let Some(r) = state.permanent(id) {
                    for (i, a) in r.abilities.iter().enumerate() {
                        if let crate::model::Ability::Protection(f) = a {
                            if f.matches(src) {
                                out.push((DamageEffectRef::Protection(i), Kind::PreventAll));
                            }
                        }
                    }
                }
            }
            Target::Player(p) => {
                if let Some(pl) = state.player(p) {
                    for (i, f) in pl.protection.iter().enumerate() {
                        if f.matches(src) {
                            out.push((DamageEffectRef::PlayerProtection(i), Kind::PreventAll));
                        }
                    }
                }
            }
        }
    }
    for (i, e) in state.effects.iter().enumerate() {
        let r = DamageEffectRef::Effect(i);
        match e {
            Effect::PreventDamage { sources, to }
                if !unpreventable && sources.matches(src) && applies_to(state, to, recipient) =>
            {
                out.push((r, Kind::PreventAll))
            }
            Effect::PreventSomeDamage {
                sources,
                to,
                amount,
            } if !unpreventable && sources.matches(src) && applies_to(state, to, recipient) => {
                out.push((r, Kind::PreventSome(*amount)))
            }
            Effect::PreventionShield { to, .. } if !unpreventable && *to == recipient => {
                if let Some(k) = shields.iter().position(|(j, _)| *j == i) {
                    out.push((r, Kind::Shield(k)));
                }
            }
            Effect::MultiplyDamage {
                sources,
                to,
                factor,
            } if sources.matches(src) && applies_to(state, to, recipient) => {
                out.push((r, Kind::Times(*factor)))
            }
            Effect::AddDamage {
                sources,
                to,
                amount,
            } if sources.matches(src) && applies_to(state, to, recipient) => {
                out.push((r, Kind::Plus(*amount)))
            }
            _ => {}
        }
    }
    out
}

fn permutations<T: Clone>(items: &[T]) -> Vec<Vec<T>> {
    if items.is_empty() {
        return vec![vec![]];
    }
    let mut out = vec![];
    for i in 0..items.len() {
        let mut rest = items.to_vec();
        let x = rest.remove(i);
        for mut p in permutations(&rest) {
            p.insert(0, x.clone());
            out.push(p);
        }
    }
    out
}

/// The requests of a step: for each recipient that some effect applies to, every distinct
/// outcome. `assigned` is the step's whole combat damage assignment. Requests are in the
/// order the choices are made (616.1: APNAP order of the choosers), recipients in order
/// within a chooser.
pub fn damage_choices(
    state: &State,
    assigned: &[SourceAssignment],
) -> Result<Vec<DamageEffectsRequest>, CombatError> {
    let mut by_recipient: BTreeMap<Target, Vec<(ObjectId, u32)>> = BTreeMap::new();
    for a in assigned {
        for d in &a.damage {
            if d.amount > 0 {
                by_recipient
                    .entry(d.to)
                    .or_default()
                    .push((a.source, d.amount));
            }
        }
    }
    let mut out = vec![];
    for (recipient, pieces) in by_recipient {
        let shields: Vec<(usize, u32)> = state
            .effects
            .iter()
            .enumerate()
            .filter_map(|(i, e)| match e {
                // A shield reduced to 0 no longer applies (615.7).
                Effect::PreventionShield { to, amount } if *to == recipient && *amount > 0 => {
                    Some((i, *amount))
                }
                _ => None,
            })
            .collect();
        let per_piece: Vec<Vec<(DamageEffectRef, Kind)>> = pieces
            .iter()
            .map(|(s, _)| effects_for(state, *s, recipient, &shields))
            .collect();
        if per_piece.iter().all(|e| e.is_empty()) {
            continue;
        }
        let chooser = match recipient {
            Target::Player(p) => p,
            Target::Permanent(id) => state.permanent(id).map_or(0, |p| p.controller),
        };
        let outcomes = enumerate(&pieces, &per_piece, &shields)?;
        out.push(DamageEffectsRequest {
            recipient,
            chooser,
            pieces: pieces
                .iter()
                .zip(per_piece.iter())
                .map(|((s, a), e)| DamagePiece {
                    source: *s,
                    assigned: *a,
                    effects: e.iter().map(|(r, _)| *r).collect(),
                })
                .collect(),
            shields: shields
                .iter()
                .map(|(i, n)| ShieldState {
                    effect: *i,
                    remaining: *n,
                })
                .collect(),
            outcomes,
        });
    }
    let order = state.apnap_order();
    out.sort_by_key(|r| {
        (
            order
                .iter()
                .position(|p| *p == r.chooser)
                .unwrap_or(usize::MAX),
            r.recipient,
        )
    });
    Ok(out)
}

/// Every distinct outcome for one recipient. Each piece's effects apply in an order of the
/// chooser's (616.1e-f), each once (614.5); once a piece's damage is 0 nothing more applies
/// to it (614.7a; there's no damage left to prevent). A shield prevents, from each piece it's
/// applied to, any amount up to what that piece would deal at that point and what the shield
/// has left (615.7: the chooser picks which of the simultaneous damage it prevents), but a
/// shield with some left at the end must have prevented all the damage it was applied to.
fn enumerate(
    pieces: &[(ObjectId, u32)],
    per_piece: &[Vec<(DamageEffectRef, Kind)>],
    shields: &[(usize, u32)],
) -> Result<Vec<DamageOutcome>, CombatError> {
    let orders: Vec<Vec<Vec<Kind>>> = per_piece
        .iter()
        .map(|e| {
            let kinds: Vec<Kind> = e.iter().map(|(_, k)| *k).collect();
            permutations(&kinds)
        })
        .collect();
    let mut found = BTreeSet::new();
    let mut steps: u64 = 0;
    let mut dealt = vec![0u32; pieces.len()];
    let mut left: Vec<u32> = shields.iter().map(|(_, n)| *n).collect();
    let mut short = vec![false; shields.len()];
    walk(
        0, pieces, &orders, &mut dealt, &mut left, &mut short, &mut found, &mut steps,
    )?;
    Ok(found.into_iter().collect())
}

#[allow(clippy::too_many_arguments)]
fn walk(
    i: usize,
    pieces: &[(ObjectId, u32)],
    orders: &[Vec<Vec<Kind>>],
    dealt: &mut Vec<u32>,
    left: &mut Vec<u32>,
    short: &mut Vec<bool>,
    found: &mut BTreeSet<DamageOutcome>,
    steps: &mut u64,
) -> Result<(), CombatError> {
    *steps += 1;
    if *steps > OUTCOME_CAP {
        return Err(CombatError::SearchTooLarge {
            size: *steps as u128,
            cap: OUTCOME_CAP as u128,
        });
    }
    if i == pieces.len() {
        // 615.7: a shield with some left prevented all the damage it was applied to.
        if left.iter().zip(short.iter()).all(|(l, s)| *l == 0 || !*s) {
            found.insert(DamageOutcome {
                dealt: dealt.clone(),
                shields_left: left.clone(),
            });
        }
        return Ok(());
    }
    for order in &orders[i] {
        apply(
            i,
            pieces[i].1,
            order,
            0,
            pieces,
            orders,
            dealt,
            left,
            short,
            found,
            steps,
        )?;
    }
    Ok(())
}

/// Applies `order[k..]` to piece `i` whose damage is now `amount`, then moves on to the next
/// piece.
#[allow(clippy::too_many_arguments)]
fn apply(
    i: usize,
    amount: u32,
    order: &[Kind],
    k: usize,
    pieces: &[(ObjectId, u32)],
    orders: &[Vec<Vec<Kind>>],
    dealt: &mut Vec<u32>,
    left: &mut Vec<u32>,
    short: &mut Vec<bool>,
    found: &mut BTreeSet<DamageOutcome>,
    steps: &mut u64,
) -> Result<(), CombatError> {
    if k == order.len() || amount == 0 {
        dealt[i] = amount;
        return walk(i + 1, pieces, orders, dealt, left, short, found, steps);
    }
    match order[k] {
        Kind::PreventAll => apply(
            i,
            0,
            order,
            k + 1,
            pieces,
            orders,
            dealt,
            left,
            short,
            found,
            steps,
        ),
        Kind::PreventSome(n) => apply(
            i,
            amount.saturating_sub(n),
            order,
            k + 1,
            pieces,
            orders,
            dealt,
            left,
            short,
            found,
            steps,
        ),
        Kind::Times(f) => apply(
            i,
            amount.saturating_mul(f),
            order,
            k + 1,
            pieces,
            orders,
            dealt,
            left,
            short,
            found,
            steps,
        ),
        Kind::Plus(n) => apply(
            i,
            amount.saturating_add(n),
            order,
            k + 1,
            pieces,
            orders,
            dealt,
            left,
            short,
            found,
            steps,
        ),
        Kind::Shield(s) => {
            let most = amount.min(left[s]);
            for x in (0..=most).rev() {
                let (l0, s0) = (left[s], short[s]);
                left[s] -= x;
                if x < amount {
                    short[s] = true;
                }
                apply(
                    i,
                    amount - x,
                    order,
                    k + 1,
                    pieces,
                    orders,
                    dealt,
                    left,
                    short,
                    found,
                    steps,
                )?;
                left[s] = l0;
                short[s] = s0;
            }
            Ok(())
        }
    }
}

/// The damage dealt and the shields left after the chosen outcomes: `(source, recipient)` to
/// the amount dealt (absent: dealt as assigned), and each shield's effect index to what it has
/// left.
pub type Dealt = BTreeMap<(ObjectId, Target), u32>;

/// Records a chosen outcome.
pub(crate) fn record(
    req: &DamageEffectsRequest,
    o: &DamageOutcome,
    dealt: &mut Dealt,
    shields: &mut BTreeMap<usize, u32>,
) {
    for (p, d) in req.pieces.iter().zip(o.dealt.iter()) {
        dealt.insert((p.source, req.recipient), *d);
    }
    for (sh, l) in req.shields.iter().zip(o.shields_left.iter()) {
        shields.insert(sh.effect, *l);
    }
}
