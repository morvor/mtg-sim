//! "If X is 4 or more, do all of the above." (Multiple Choice): the instructions of the
//! spell's earlier paragraphs, each without its own "If X is N," condition, in order
//! (CR 608.2c), when this paragraph's condition holds. Only for paragraphs without targets
//! (Multiple Choice "doesn't have any targets", its ruling), each a spell ability whose
//! instruction is conditional or not.

use super::AbilityPattern;
use crate::ability::*;
use crate::oracle::phrases::*;
use crate::oracle::CompileContext;

/// The instruction of an earlier paragraph: its spell effect without a leading condition.
fn instruction(a: &Ability) -> Option<Effect> {
    let AbilityKind::Spell(s) = &a.kind else {
        return None;
    };
    if !s.body.targets.is_empty() || s.body.modal.is_some() {
        return None;
    }
    Some(without_leading_condition(&s.body.effect))
}

/// An instruction without the condition its paragraph starts with ("If X is 2, you may
/// choose a player. They return ...": the first sentence's condition).
pub(crate) fn without_leading_condition(e: &Effect) -> Effect {
    match e {
        Effect::If {
            then, otherwise, ..
        } if matches!(otherwise.as_ref(), Effect::Noop) => then.as_ref().clone(),
        Effect::Seq(v) if !v.is_empty() => {
            let mut v = v.clone();
            v[0] = without_leading_condition(&v[0]);
            Effect::Seq(v)
        }
        other => other.clone(),
    }
}

fn all_of_the_above(block: &str, ctx: &CompileContext) -> Option<Vec<Ability>> {
    if !ctx.is_spell() {
        return None;
    }
    let lower = block.to_lowercase();
    let c = end(&lower)
        .strip_prefix("if ")?
        .strip_suffix(", do all of the above")?;
    let mut b = crate::oracle::effects::Builder::new(ctx);
    let cond = super::conditions_referents::parse_condition_with(c, &mut b)?;
    if !b.targets.is_empty() {
        return None;
    }
    // The face's paragraphs before this one.
    let norm = crate::oracle::normalize(&crate::oracle::raw_text(), ctx);
    let blocks = crate::oracle::split_abilities(&norm);
    let i = blocks.iter().position(|b| b == block)?;
    if i == 0 {
        return None;
    }
    let mut all = Vec::new();
    for b in &blocks[..i] {
        let parsed = crate::oracle::parse_ability(b, ctx)?;
        let [a] = parsed.as_slice() else { return None };
        all.push(instruction(a)?);
    }
    Some(vec![AbilityDef::new(
        AbilityKind::Spell(SpellAbility {
            body: Body::simple(
                vec![],
                Effect::If {
                    cond,
                    then: Box::new(Effect::Seq(all)),
                    otherwise: Box::new(Effect::Noop),
                },
            ),
        }),
        block,
    )])
}

inventory::submit! { AbilityPattern { name: "if [condition], do all of the above", priority: 50, parse: all_of_the_above } }
