//! Effects waiting for a player's next untap step, performed as that player untaps their
//! permanents (`next_turn::untap_step`, [`crate::ability::NextTurnPart::UntapStep`]):
//! "During your next untap step, as you untap your permanents, return ~ to its owner's
//! hand." (Undiscovered Paradise).

use super::{KeywordRegistration, KeywordRules};
use crate::game::Game;
use crate::keywords::KeywordKind;
use crate::types::{ObjectId, PlayerId};

struct NextUntapStep;

impl KeywordRules for NextUntapStep {
    fn kinds(&self) -> &'static [KeywordKind] {
        &[]
    }
    fn untap_step(&self, g: &mut Game, active: PlayerId, to_untap: &mut Vec<ObjectId>) {
        crate::next_turn::untap_step(g, active);
        // What left the battlefield doesn't untap.
        to_untap.retain(|o| g.is_live(*o) && g.obj(*o).zone == crate::object::Zone::Battlefield);
    }
}

inventory::submit! { KeywordRegistration(&NextUntapStep) }
