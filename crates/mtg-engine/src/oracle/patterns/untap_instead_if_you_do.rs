//! "If ~ would untap during your untap step, remove a +1/+1 counter from it instead. If
//! you do, untap it." (Bewitching Leechcraft's granted ability): a replacement of the
//! permanent untapping during its controller's untap step (CR 502.3, 614.1a;
//! `kw/untap_replacement.rs`), whose instructions untap it only if the first was done
//! (CR 608.2c: "if you do").

use super::StaticPattern;
use crate::ability::*;
use crate::oracle::phrases::end;
use crate::oracle::CompileContext;

fn untap_instead_if_you_do(l: &str, text: &str, ctx: &CompileContext) -> Option<Vec<Ability>> {
    let r = end(l).strip_prefix("if ~ would untap during your untap step, ")?;
    let (first, then) = r.split_once(" instead. if you do, ")?;
    // "it" is the permanent itself.
    let it = Sel::This;
    let first = super::replacement_grammar::instructions(first, ctx, it.clone())?;
    let then = super::replacement_grammar::instructions(then, ctx, it)?;
    Some(vec![AbilityDef::new(
        AbilityKind::Static(StaticAbility::new(StaticEffect::Replacement(
            ReplacementDef {
                event: ReplacementEvent::UntapDuringUntapStep(Filter::Source),
                action: ReplacementAction::Instead(Box::new(Effect::Seq(vec![
                    first,
                    Effect::If {
                        cond: Condition::PrevHappened,
                        then: Box::new(then),
                        otherwise: Box::new(Effect::Noop),
                    },
                ]))),
                self_replacement: false,
                optional: false,
            },
        ))),
        text,
    )])
}

inventory::submit! { StaticPattern { name: "if ~ would untap during your untap step, [instructions] instead. if you do, [instructions]", priority: 100, parse: untap_instead_if_you_do } }
