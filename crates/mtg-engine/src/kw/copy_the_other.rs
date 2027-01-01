//! "Whenever a player casts a card, if it has the same name as one of the cards exiled
//! with ~, you may copy the other." (Spellweaver Helix, CR 707.12): of the cards exiled
//! with the source (CR 607.2a), one that has the same name as the spell is set aside and
//! the other is copied (one copy even when both have that name; nothing with only one
//! card exiled, its rulings). The copy is "the copy" later instructions cast.

use super::{KeywordRegistration, KeywordRules};
use crate::ability::*;
use crate::eval::Ctx;
use crate::game::Game;
use crate::keywords::KeywordKind;
use crate::object::Zone;
use crate::types::ObjectId;

/// [`Effect::Custom`]: "copy the other".
pub const COPY_THE_OTHER: &str = "copy the other exiled card";

/// The cards exiled with the source by its linked ability, still in exile.
pub fn exiled_with_source() -> Filter {
    Filter::and(vec![
        Filter::In(Box::new(Sel::Linked)),
        Filter::InZone(ZoneKind::Exile),
    ])
}

pub struct CopyTheOther;

impl KeywordRules for CopyTheOther {
    fn kinds(&self) -> &'static [KeywordKind] {
        &[]
    }

    fn custom_effect(&self, g: &mut Game, name: &str, ctx: &mut Ctx) -> bool {
        if name != COPY_THE_OTHER {
            return false;
        }
        ctx.prev_happened = false;
        let Some(other) = the_other(g, ctx) else {
            return true;
        };
        let copy = Effect::CopyCard {
            what: Sel::All(Filter::Objects(vec![other])),
            named: None,
        };
        g.exec(&copy, ctx);
        ctx.prev_happened = ctx.vars.get(&vars::CREATED).is_some_and(|v| !v.is_empty());
        true
    }

    // (Without another card "you may copy the other" isn't offered, CR 608.2d.)
    fn custom_effect_possible(&self, g: &Game, name: &str, ctx: &Ctx) -> Option<bool> {
        (name == COPY_THE_OTHER).then(|| the_other(g, ctx).is_some())
    }
}

/// The card to copy: of those exiled with the source, one beside a card that has the same name as
/// the spell.
fn the_other(g: &Game, ctx: &Ctx) -> Option<ObjectId> {
    let exiled = g.objects_matching(&exiled_with_source(), ctx);
    let exiled: Vec<ObjectId> = (exiled.into_iter())
        .filter(|o| g.obj(*o).zone == Zone::Exile)
        .collect();
    let mut spells = g.eval_sel(&Sel::TriggerSpell, ctx).into_iter();
    let spell = spells.find_map(|e| e.object())?;
    let named = |o: &ObjectId| g.obj(*o).chars.shares_name_with(&g.obj(spell).chars);
    let same = exiled.iter().position(named)?;
    let mut others = exiled.into_iter().enumerate().filter(|(i, _)| *i != same);
    others.next().map(|(_, o)| o)
}

inventory::submit! { KeywordRegistration(&CopyTheOther) }
