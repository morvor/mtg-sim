//! "Exile target noncreature, nonland card from your graveyard. Until the end of your next
//! turn, you may cast that card." (Practiced Scrollsmith), "... You may cast it this
//! turn.": a permission to cast the exiled card (a new object, CR 400.7) for a while,
//! paying its costs and following the normal timing rules (CR 601.2, 307.1). A land can't be
//! cast (CR 305.9), but a land card with an Adventure (one that was a creature, Hurl Through
//! Hell) can be cast as that (CR 716.3). "... you may cast that card and you may spend mana as
//! though it were mana of any color to cast that spell" (Hurl Through Hell): the permission
//! comes with that (CR 609.4b).

use super::FollowupPattern;
use crate::ability::*;
use crate::oracle::effects::Builder;
use crate::oracle::phrases::end;

/// Whether the effect ends by exiling the targeted cards face up.
fn ends_with_exiling_targets(e: &Effect) -> bool {
    match e {
        Effect::Exile {
            what: Sel::Target(_),
            face_down: false,
            ..
        } => true,
        Effect::Seq(v) => v.last().is_some_and(ends_with_exiling_targets),
        _ => false,
    }
}

/// The duration of "[until ...,] you may cast that card [this turn | until ...]".
fn cast_duration(l: &str) -> Option<Duration> {
    let (lead, r) = if let Some(r) = l.strip_prefix("until the end of your next turn, ") {
        (Some(Duration::UntilEndOfYourNextTurn), r)
    } else if let Some(r) = l.strip_prefix("until end of turn, ") {
        (Some(Duration::EndOfTurn), r)
    } else {
        (None, l)
    };
    let r = r.strip_prefix("you may cast ")?;
    let r = ["that card", "it", "the exiled card"]
        .iter()
        .find_map(|p| {
            r.strip_prefix(p)
                .filter(|x| x.is_empty() || x.starts_with(' '))
        })?;
    match (lead, r.trim()) {
        (Some(d), "") => Some(d),
        (None, "this turn") => Some(Duration::EndOfTurn),
        (None, "until the end of your next turn") => Some(Duration::UntilEndOfYourNextTurn),
        _ => None,
    }
}

/// "... and you may spend mana as though it were mana of any color to cast that spell"
/// (Hurl Through Hell): for the spell cast with that permission (CR 609.4b, 118.14).
const ANY_COLOR: &str =
    " and you may spend mana as though it were mana of any color to cast that spell";

fn may_cast_exiled_target(l: &str, prev: &mut Effect, _b: &mut Builder) -> bool {
    let l = end(l);
    let (l, any_color) = match l.strip_suffix(ANY_COLOR) {
        Some(r) => (r, true),
        None => (l, false),
    };
    let Some(duration) = cast_duration(l) else {
        return false;
    };
    if !ends_with_exiling_targets(prev) {
        return false;
    }
    let each = Effect::ForEach {
        sel: Sel::Var(vars::IT),
        var: CARD,
        // A permission to cast it, not to play a land (CR 305.9).
        effect: Box::new(Effect::WithPlayTerms {
            terms: PlayTerms {
                spells_only: true,
                spend_as_any_color: any_color,
                ..Default::default()
            },
            effect: Box::new(Effect::GrantPlayPermission {
                who: PlayerRef::You,
                what: Sel::Var(CARD),
                duration,
                free: false,
            }),
        }),
    };
    *prev = Effect::seq(vec![std::mem::take(prev), each]);
    true
}

/// The variable iterating over the exiled cards.
const CARD: Var = vars::USER + 3131;

inventory::submit! { FollowupPattern { name: "card_flow: exile target card; you may cast that card for a while", priority: 80, apply: may_cast_exiled_target } }
