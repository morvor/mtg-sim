//! "During your next untap step, as you untap your permanents, [instruction]."
//! (Undiscovered Paradise: "{T}: Add one mana of any color. During your next untap step, as
//! you untap your permanents, return this land to its owner's hand."): the instruction is
//! performed once, during that untap step as the permanents untap (CR 502.3; not a
//! triggered ability, CR 502.4; [`NextTurnPart::UntapStep`]).

use super::EffectPattern;
use crate::ability::*;
use crate::oracle::effects::{parse_sentence, Builder};
use crate::oracle::phrases::end;

fn during_next_untap_step(l: &str, b: &mut Builder) -> Option<Effect> {
    let rest =
        end(l).strip_prefix("during your next untap step, as you untap your permanents, ")?;
    let saved = (b.targets.len(), b.it.clone(), b.it_player.clone());
    let Some(e) = parse_sentence(rest, b) else {
        b.targets.truncate(saved.0);
        (b.it, b.it_player) = (saved.1, saved.2);
        return None;
    };
    // An instruction with targets would need them chosen now; none of the cards has one.
    if b.targets.len() != saved.0 {
        b.targets.truncate(saved.0);
        (b.it, b.it_player) = (saved.1, saved.2);
        return None;
    }
    Some(Effect::DuringNext {
        who: PlayerRef::You,
        part: NextTurnPart::UntapStep,
        effect: Box::new(e),
    })
}

inventory::submit! { EffectPattern { name: "during your next untap step, as you untap your permanents, [instruction]", priority: 100, parse: during_next_untap_step } }
