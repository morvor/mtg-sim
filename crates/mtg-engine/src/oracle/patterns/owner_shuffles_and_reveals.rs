//! "{1}{U}: ~'s owner shuffles it into their library. If that player does, they reveal
//! cards from the top of that library until a card named ~ is revealed. The player puts
//! that card onto the battlefield and all other cards revealed this way into their
//! graveyard." (Mirror-Mad Phantasm)
//!
//! Instructions another player carries out (the owner: CR 608.2c, the player the text
//! names does what it says) are the instructions as "you" would carry them out, performed
//! by that player ([`Effect::AsPlayer`]): "they reveal cards from the top of that library
//! until a card named ~ is revealed" is "reveal cards from the top of your library until
//! you reveal a card named ~"; the card it looks for is named by its printed name, also
//! when another object has the ability (Mirror-Mad Phantasm's rulings).

use super::AbilityPattern;
use crate::ability::*;
use crate::oracle::CompileContext;

/// The owner's instructions in the second person.
fn second_person(s: &str) -> Option<String> {
    let s = s.strip_prefix("they ")?;
    let mut s = s
        .replace("that library", "your library")
        .replace("their library", "your library")
        .replace("their graveyard", "your graveyard")
        .replace(". The player puts ", ". Put ")
        .replace(". That player puts ", ". Put ");
    // "until a card named ~ is revealed" → "until you reveal a card named ~".
    if let Some(i) = s.find(" until a ") {
        let rest = &s[i + " until a ".len()..];
        let (what, after) = rest.split_once(" is revealed")?;
        s = format!("{} until you reveal a {what}{after}", &s[..i]);
    }
    let mut c = s.chars();
    let first = c.next()?.to_uppercase().collect::<String>();
    Some(first + c.as_str())
}

fn owner_shuffles_and_reveals(block: &str, ctx: &CompileContext) -> Option<Vec<Ability>> {
    let (cost, effect) = crate::oracle::split_cost(block)?;
    let rest =
        effect.strip_prefix("~'s owner shuffles it into their library. If that player does, ")?;
    let activated = |text: &str| -> Option<ActivatedAbility> {
        let parsed = crate::oracle::parse_ability(&format!("{cost}: {text}"), ctx)?;
        let [a] = parsed.as_slice() else { return None };
        match &a.kind {
            AbilityKind::Activated(act)
                if act.body.targets.is_empty() && act.body.modal.is_none() =>
            {
                Some(act.clone())
            }
            _ => None,
        }
    };
    // "[Player] shuffles it into their library" (CR 701.24), as that player.
    let shuffle = Effect::ShuffleIntoLibrary {
        what: Sel::This,
        library: PlayerRef::You,
    };
    // "If that player does": the owner shuffled it in (CR 608.2c).
    let then = activated(&second_person(rest)?)?;
    let mut act = then.clone();
    act.body.effect = Effect::AsPlayer {
        who: PlayerRef::OwnerOf(Box::new(Sel::This)),
        effect: Box::new(Effect::Seq(vec![
            shuffle,
            Effect::If {
                cond: Condition::PrevHappened,
                then: Box::new(then.body.effect),
                otherwise: Box::new(Effect::Noop),
            },
        ])),
    };
    Some(vec![AbilityDef::new(AbilityKind::Activated(act), block)])
}

inventory::submit! { AbilityPattern { name: "[cost]: ~'s owner shuffles it into their library. If that player does, they ...", priority: 50, parse: owner_shuffles_and_reveals } }
