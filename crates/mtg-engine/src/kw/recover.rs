//! CR 702.59 Recover. "Recover [cost]" means "When a creature is put into your graveyard
//! from the battlefield, you may pay [cost]. If you do, return this card from your
//! graveyard to your hand. Otherwise, exile this card." (CR 702.59a). The triggered
//! ability functions only while the card is in a graveyard; as a leaves-the-battlefield
//! ability it looks back in time (CR 603.10a), so a creature card with recover doesn't
//! trigger its own recover ability when it dies, nor does a card put into the graveyard
//! at the same time as the creature.

use super::{KeywordRegistration, KeywordRules};
use crate::ability::*;
use crate::keywords::{Keyword, KeywordKind};

pub struct Recover;

impl KeywordRules for Recover {
    fn kinds(&self) -> &'static [KeywordKind] {
        &[KeywordKind::Recover]
    }

    fn derived(&self, kw: &Keyword) -> Option<Vec<Ability>> {
        let cost = kw.cost.clone().unwrap_or_default();
        // A creature card goes to its owner's graveyard: "your graveyard" is the
        // graveyard of this card's owner (who controls it there).
        let pay = Effect::PayOptional {
            who: PlayerRef::You,
            cost,
            then: Box::new(Effect::Move {
                what: Sel::This,
                to: Destination::zone(ZoneKind::Hand),
            }),
            otherwise: Box::new(Effect::Exile {
                what: Sel::This,
                face_down: false,
                link: false,
            }),
        };
        let mut t = TriggeredAbility::new(
            TriggerCond::Dies(Filter::And(vec![
                Filter::creature(),
                Filter::OwnedBy(PlayerRel::You),
            ])),
            // A card that has left the graveyard is a new object the ability can't find
            // (CR 400.7): there's nothing to return or exile. Its controller may pay all the
            // same (CR 118.12 asks only whether they chose to).
            Body::effect(pay),
        );
        t.zone = FunctionZone::Graveyard;
        Some(vec![AbilityDef::new(
            AbilityKind::Triggered(t),
            KeywordKind::Recover.name(),
        )])
    }
}

inventory::submit! { KeywordRegistration(&Recover) }
