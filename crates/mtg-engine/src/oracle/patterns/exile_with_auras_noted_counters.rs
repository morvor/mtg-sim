//! "Exile target creature and all Auras attached to it. Note the number and kind of
//! counters that were on that creature. When ~ leaves the battlefield or becomes untapped,
//! return that exiled card to the battlefield under its owner's control tapped with the
//! noted number and kind of counters on it. If you do, return the other exiled cards to
//! the battlefield under their owner's control attached to that permanent." (Tawnos's
//! Coffin).
//!
//! The ability without the note, the counters and the last sentence is compiled as usual
//! (the exile of the creature and its Auras, "that exiled card" stored, the delayed
//! triggered ability returning it, CR 603.7); this adds:
//! * the note: the counters that were on that creature as it last existed on the
//!   battlefield (CR 607.2e, 608.2h; `kw/noted_counters.rs`);
//! * the card enters with the noted counters (CR 122.6: as part of the move, not put on it
//!   afterwards);
//! * "If you do" (the card returned; a token that was exiled has ceased to exist,
//!   CR 111.8, 704.5d), the other cards that instruction exiled return under their owners'
//!   control attached to the permanent it became (CR 400.7); one that can't legally
//!   enchant it stays exiled (CR 303.4f, 303.4i).

use super::AbilityPattern;
use crate::ability::*;
use crate::oracle::CompileContext;
use std::sync::Arc;

/// The cards the exile moved other than "that card" (the creature).
pub const OTHER_EXILED: Var = vars::USER + 52_160;
/// "That card", when the compiled return names everything the exile moved.
const THAT_CARD: Var = vars::USER + 52_161;

const NOTE: &str = " Note the number and kind of counters that were on that creature.";
const WITH_NOTED: &str = " with the noted number and kind of counters on it.";

/// "If you do, return the other exiled cards to the battlefield under their owner's
/// control attached to that permanent." and its wordings.
fn others_attached(s: &str) -> bool {
    let Some(rest) = s.strip_prefix(" If you do, return the other ") else {
        return false;
    };
    let Some(rest) = ["exiled cards", "cards exiled this way"]
        .iter()
        .find_map(|w| rest.strip_prefix(w))
    else {
        return false;
    };
    let Some(rest) = [
        " to the battlefield under their owner's control",
        " to the battlefield under their owners' control",
    ]
    .iter()
    .find_map(|w| rest.strip_prefix(w)) else {
        return false;
    };
    matches!(
        rest,
        " attached to that permanent." | " attached to that creature."
    )
}

fn exile_with_auras_return_attached(block: &str, ctx: &CompileContext) -> Option<Vec<Ability>> {
    if block.contains('\n') || !block.contains(" and all Auras attached to it.") {
        return None;
    }
    let (head, last) = block.rsplit_once('.').map(|(h, _)| h)?.rsplit_once('.')?;
    let last = format!("{last}.");
    if !others_attached(&last) {
        return None;
    }
    let head = format!("{head}.");
    // "Note ...": only with a return "with the noted ... counters" (and the reverse).
    let noted = head.contains(NOTE);
    if noted != head.ends_with(WITH_NOTED) {
        return None;
    }
    let plain = head.replacen(NOTE, "", 1);
    let plain = match plain.strip_suffix(WITH_NOTED) {
        Some(p) => format!("{p}."),
        None => plain,
    };
    let v = crate::oracle::parse_ability(&plain, ctx)?;
    let [a] = v.as_slice() else {
        return None;
    };
    let mut a = (**a).clone();
    let body = match &mut a.kind {
        AbilityKind::Activated(x) => &mut x.body,
        AbilityKind::Triggered(x) => &mut x.body,
        AbilityKind::Spell(x) => &mut x.body,
        _ => return None,
    };
    let Effect::Seq(steps) = &mut body.effect else {
        return None;
    };
    // [exile the creature and its Auras, store "that card", the delayed trigger]; "that
    // card" is the creature's card, not the Auras' (stored here when the delayed trigger
    // returns everything the exile moved).
    if let [Effect::Exile {
        what: Sel::Union(exiled),
        ..
    }, Effect::DelayedTrigger { body, .. }] = steps.as_mut_slice()
    {
        let first = exiled.first()?.clone();
        let Effect::Move { what, to } = &mut body.effect else {
            return None;
        };
        if !matches!(what, Sel::Var(vars::IT)) {
            return None;
        }
        *what = Sel::Var(THAT_CARD);
        to.controller = Some(PlayerRef::OwnerOf(Box::new(Sel::Var(THAT_CARD))));
        steps.insert(
            1,
            Effect::Store {
                var: THAT_CARD,
                sel: first,
            },
        );
    }
    let [Effect::Exile {
        what: Sel::Union(exiled),
        ..
    }, Effect::Store { var, sel }, Effect::DelayedTrigger { body: delayed, .. }] =
        steps.as_mut_slice()
    else {
        return None;
    };
    if exiled.len() != 2 || format!("{:?}", exiled[0]) != format!("{sel:?}") {
        return None;
    }
    let card = *var;
    let Effect::Move {
        what: Sel::Var(v),
        to,
    } = &mut delayed.effect
    else {
        return None;
    };
    if *v != card
        || to.zone != ZoneKind::Battlefield
        || !matches!(&to.controller, Some(PlayerRef::OwnerOf(o)) if matches!(o.as_ref(), Sel::Var(x) if *x == card))
    {
        return None;
    }
    to.noted_counters = noted;
    let mut attached = Destination::battlefield();
    attached.controller = Some(PlayerRef::OwnerOf(Box::new(Sel::Var(OTHER_EXILED))));
    attached.attached_to = Some(Sel::Var(vars::IT));
    let ret = delayed.effect.clone();
    delayed.effect = Effect::seq(vec![
        ret,
        Effect::If {
            cond: Condition::PrevHappened,
            then: Box::new(Effect::Move {
                what: Sel::All(Filter::and(vec![
                    Filter::In(Box::new(Sel::Var(OTHER_EXILED))),
                    Filter::InZone(ZoneKind::Exile),
                ])),
                to: attached,
            }),
            otherwise: Box::new(Effect::Noop),
        },
    ]);
    // The other cards the exile moved: those whose previous object isn't "that card".
    let others = Effect::Store {
        var: OTHER_EXILED,
        sel: Sel::Matching(
            Box::new(Sel::Var(vars::IT)),
            Filter::not(crate::kw::attached_before::was_in_var(card)),
        ),
    };
    steps.insert(2, others);
    if noted {
        steps.insert(2, crate::kw::noted_counters::note(card));
    }
    a.text = block.to_string();
    Some(vec![Arc::new(a)])
}

inventory::submit! { AbilityPattern { name: "attach moves: exile a creature and its Auras, return it with its noted counters and them attached", priority: 41, parse: exile_with_auras_return_attached } }
