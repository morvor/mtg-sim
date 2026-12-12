//! [`Sel::Last`]: "the last card you drew this turn", "the last red instant or sorcery
//! spell that dealt damage to you this turn" (`oracle/patterns/history_last.rs`).

use super::*;

impl Renderer<'_> {
    /// The last of the objects of this turn's events, if this module words it.
    pub(crate) fn last_this_turn(&mut self, inner: &Sel) -> Option<String> {
        let Sel::ThisTurn(c) = inner else {
            return None;
        };
        match c.as_ref() {
            TriggerCond::Draws {
                who: PlayerRel::You,
            } => Some("the last card you drew this turn".into()),
            TriggerCond::DealsDamage {
                source,
                to: DamageRecipient::Player(PlayerRel::You),
                combat_only: false,
            } => {
                let n = self.noun(source, Num::One);
                Some(format!("the last {n} that dealt damage to you this turn"))
            }
            _ => None,
        }
    }
}
