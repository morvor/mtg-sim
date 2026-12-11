//! Casting a spell end to end (CR 601.2a–h): move it to the stack, check the announcement,
//! determine the total cost, pay it.

use crate::cost::{spell_total_cost, Announcement, CostError, SpellCast, TotalCost};
use crate::model::{Game, ObjId, PlayerId};
use crate::pay::{pay, PayError, Payment};
use crate::policy::{Policy, TraceEntry};

/// Why a cast failed (the game returns to before the proposal, CR 601.2, 733).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CastError {
    NoSuchCard,
    Cost(CostError),
    Pay(PayError),
}

impl From<CostError> for CastError {
    fn from(e: CostError) -> Self {
        CastError::Cost(e)
    }
}
impl From<PayError> for CastError {
    fn from(e: PayError) -> Self {
        CastError::Pay(e)
    }
}

/// A completed cast.
#[derive(Clone, Debug)]
pub struct CastOutcome {
    pub total: TotalCost,
    /// The spell's mana value on the stack (CR 202.3e).
    pub mana_value: u64,
    pub payment: Payment,
    /// The game afterwards (the spell itself is on the stack, outside the model's zones).
    pub game: Game,
    pub cost_trace: Vec<TraceEntry>,
}

/// Casts the card `card` that `caster` owns from their hand, graveyard or exile.
pub fn cast(
    game: &Game,
    caster: PlayerId,
    card: ObjId,
    ann: &Announcement,
    policy: &mut Policy<'_>,
) -> Result<CastOutcome, CastError> {
    let (zone, c) = game.find_card(caster, card).ok_or(CastError::NoSuchCard)?;
    let c = c.clone();
    // CR 601.2a: the card moves to the stack first.
    let mut g = game.clone();
    if let Some(p) = g.player_mut(caster) {
        p.hand.retain(|x| x.id != card);
        p.graveyard.retain(|x| x.id != card);
        p.exile.retain(|x| x.id != card);
    }
    let s = SpellCast {
        game: &g,
        caster,
        card: &c,
        zone,
    };
    let out = spell_total_cost(&s, ann, policy)?;
    let payment = pay(&g, &out.total, policy)?;
    let after = payment.game.clone();
    Ok(CastOutcome {
        total: out.total,
        mana_value: out.mana_value,
        payment,
        game: after,
        cost_trace: out.trace,
    })
}
