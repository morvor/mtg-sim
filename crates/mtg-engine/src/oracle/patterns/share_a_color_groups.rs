//! Colors shared by a group of objects (CR 105.2):
//!
//! * "[objects] get +2/+2 as long as they all share a color" (Common Cause): the effect
//!   applies while some color is had by every object it affects (Common Cause rulings:
//!   "It really does mean “all creatures”", "They can have additional colors beyond the
//!   one they share"). A colorless object has no color to share.
//! * "Destroy two target nonblack creatures unless either one is a color the other isn't."
//!   (Dead Ringers): the instruction is carried out only if the targets have exactly the
//!   same colors, checked as the spell resolves (rulings): the colors among them are the
//!   colors they all share. Two colorless creatures qualify. With one target illegal, its
//!   colors can't be determined, so nothing is destroyed (CR 608.2b).
//!
//! Both are [`Value::DistinctAmong`] with [`Among::SharedColors`].

use super::StaticPattern;
use crate::ability::*;
use crate::oracle::effects::Builder;
use crate::oracle::phrases::*;
use crate::oracle::CompileContext;

/// Some color is shared by every object `sel` selects.
pub fn all_share_a_color(sel: Sel) -> Condition {
    Condition::Compare(
        Value::DistinctAmong(Among::SharedColors, Box::new(sel)),
        Cmp::Ge,
        Value::Const(1),
    )
}

/// The objects `sel` selects all have exactly the same colors (colorless included).
pub fn exactly_the_same_colors(sel: Sel) -> Condition {
    Condition::Compare(
        Value::DistinctAmong(Among::Colors, Box::new(sel.clone())),
        Cmp::Eq,
        Value::DistinctAmong(Among::SharedColors, Box::new(sel)),
    )
}

/// "[anthem] as long as they all share a color": the anthem's affected objects.
fn anthem_while_sharing(l: &str, text: &str, ctx: &CompileContext) -> Option<Vec<Ability>> {
    let lower = text.to_lowercase();
    let head_len = end(l)
        .strip_suffix(" as long as they all share a color")?
        .len();
    // (`l` can be the end of `text`, after a condition, or a rewording of it: its offsets
    // needn't fall on characters of `text`.)
    let head = text.get(..head_len)?;
    if lower.get(..head_len) != Some(&end(l)[..head_len]) {
        return None;
    }
    let abilities = crate::oracle::statics::parse_static(&format!("{head}."), ctx)?;
    let [a] = abilities.as_slice() else {
        return None;
    };
    let AbilityKind::Static(s) = &a.kind else {
        return None;
    };
    let StaticEffect::Continuous { affected, .. } = &s.effect else {
        return None;
    };
    if s.condition.is_some() || matches!(affected, Filter::Source) {
        return None;
    }
    let mut s = s.clone();
    s.condition = Some(all_share_a_color(Sel::All(affected.clone())));
    Some(vec![AbilityDef::new(AbilityKind::Static(s), text)])
}

inventory::submit! { StaticPattern { name: "[anthem] as long as they all share a color", priority: 70, parse: anthem_while_sharing } }

/// "Destroy two target nonblack creatures unless either one is a color the other isn't."
/// The instruction ends with the qualifier; the targets are the instruction's targets.
fn unless_differ_in_color(l: &str, b: &mut Builder) -> Option<Effect> {
    let head = end(l).strip_suffix(" unless either one is a color the other isn't")?;
    let before = b.targets.len();
    let e = crate::oracle::effects::parse_clause(head, b);
    // Exactly one instance of "target" naming two objects (CR 115.1d).
    let Some(e) =
        e.filter(|_| b.targets.len() == before + 1 && b.targets[before].max.as_const() == Some(2))
    else {
        b.targets.truncate(before);
        return None;
    };
    // CR 608.2b: with an illegal target, the comparison can't get that target's colors,
    // so the instruction that depends on it doesn't happen (interpretation
    // `comparison-with-an-illegal-target-fails`).
    let slot = Sel::Target(before as u8);
    Some(Effect::If {
        cond: Condition::And(vec![
            Condition::Compare(
                Value::CountSel(Box::new(slot.clone())),
                Cmp::Ge,
                Value::Const(2),
            ),
            exactly_the_same_colors(slot),
        ]),
        then: Box::new(e),
        otherwise: Box::new(Effect::Noop),
    })
}

inventory::submit! { super::EffectPattern { name: "[instruction about two targets] unless either one is a color the other isn't", priority: 70, parse: unless_differ_in_color } }
