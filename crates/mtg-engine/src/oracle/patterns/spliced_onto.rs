//! "[That spell's controller reveals their hand, then] discards each card with the same
//! name as a card spliced onto that spell." (Minamo's Meddling): the cards spliced onto the
//! spell as it was cast (CR 702.47a; [`Sel::SplicedOnto`]), "that spell" being the spell
//! the sentence before named (the countered target).

use super::EffectPattern;
use crate::ability::*;
use crate::oracle::effects::{parse_sentence, Builder};
use crate::oracle::phrases::end;

/// Limits the "discards each card" instructions in `e` to the cards matching `f`.
fn set_discard_filter(e: &mut Effect, f: &Filter) -> bool {
    match e {
        // "discards each card": their hand, here only the cards matching.
        Effect::DiscardHand { who } => {
            *e = Effect::Discard {
                n: Value::HandSize(who.clone()),
                who: who.clone(),
                random: false,
                filter: Filter::and(vec![f.clone(), Filter::Card]),
            };
            true
        }
        Effect::Seq(v) => v
            .iter_mut()
            .fold(false, |a, x| set_discard_filter(x, f) || a),
        Effect::AsPlayer { effect, .. } => set_discard_filter(effect, f),
        _ => false,
    }
}

fn discard_spliced_names(l: &str, b: &mut Builder) -> Option<Effect> {
    let head = end(l)
        .strip_suffix(" discards each card with the same name as a card spliced onto that spell")?;
    let spell = b.it.clone();
    if !matches!(spell, Sel::Target(_)) {
        return None;
    }
    let saved = (b.targets.len(), b.it.clone(), b.it_player.clone());
    let Some(mut e) = parse_sentence(&format!("{head} discards each card"), b) else {
        b.targets.truncate(saved.0);
        (b.it, b.it_player) = (saved.1, saved.2);
        return None;
    };
    let f = Filter::SameNameAs(Box::new(Sel::SplicedOnto(Box::new(spell))));
    if !set_discard_filter(&mut e, &f) {
        b.targets.truncate(saved.0);
        (b.it, b.it_player) = (saved.1, saved.2);
        return None;
    }
    Some(e)
}

inventory::submit! { EffectPattern { name: "[player] discards each card with the same name as a card spliced onto that spell", priority: 100, parse: discard_spliced_names } }
