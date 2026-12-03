//! "You may cast a spell with [keyword] from your hand. If you do, pay its [keyword] cost
//! rather than its mana cost." (The Face of Boe): the second sentence turns the compiled
//! cast from the hand into a cast for the keyword's cost (`kw/cast_for_keyword_cost.rs`).

use super::FollowupPattern;
use crate::ability::*;
use crate::keywords::KeywordKind;
use crate::oracle::effects::Builder;
use crate::oracle::phrases::end;

/// The keyword the cards a cast-from-hand instruction chooses among must have.
fn chosen_keyword(e: &Effect) -> Option<KeywordKind> {
    let Effect::CastCard {
        who: PlayerRef::You,
        what: Sel::Choose { filter: Filter::And(v), up_to: true, .. },
        free: false,
        ..
    } = e
    else {
        return None;
    };
    if !v.iter().any(|f| matches!(f, Filter::InZone(ZoneKind::Hand))) {
        return None;
    }
    // "a spell with [keyword] from your hand" and nothing more: the instruction casts any
    // card in the hand with the keyword ("a creature spell with suspend" isn't compiled).
    let plain = v.iter().all(|f| {
        matches!(
            f,
            Filter::InZone(ZoneKind::Hand)
                | Filter::OwnedBy(PlayerRel::You)
                | Filter::Card
                | Filter::HasKeyword(_)
        ) || matches!(f, Filter::Not(x) if matches!(x.as_ref(), Filter::Type(crate::types::CardType::Land)))
    });
    let mut kws = v.iter().filter_map(|f| match f {
        Filter::HasKeyword(k) => Some(*k),
        _ => None,
    });
    let k = kws.next()?;
    (plain && kws.next().is_none()).then_some(k)
}

fn pay_keyword_cost(l: &str, prev: &mut Effect, _b: &mut Builder) -> bool {
    let Some(k) = chosen_keyword(prev) else {
        return false;
    };
    // Only a keyword whose cost is a cost to cast the card from the hand that doesn't
    // depend on how it was cast: suspend's (CR 702.62a; cast this way it isn't
    // suspended). An alternative cost keyword such as evoke has rules about being cast
    // for it that this instruction doesn't give.
    if k != KeywordKind::Suspend {
        return false;
    }
    let want = format!(
        "if you do, pay its {} cost rather than its mana cost",
        k.name().to_lowercase()
    );
    if end(l).trim() != want {
        return false;
    }
    *prev = Effect::Custom(crate::kw::cast_for_keyword_cost::effect_name(k).into());
    true
}

inventory::submit! { FollowupPattern { name: "if you do, pay its [keyword] cost rather than its mana cost", priority: 120, apply: pay_keyword_cost } }
