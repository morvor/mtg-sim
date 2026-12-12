//! "Enchanted creature gets -X/-Y. If that creature is attacking, X is the number of snow
//! lands defending player controls. Otherwise, X is the number of snow lands its
//! controller controls. Y is equal to X or to enchanted creature's toughness minus 1,
//! whichever is smaller." (Snowblind)
//!
//! A P/T change whose X is defined by a condition on the affected creature, and whose Y
//! is the lesser of X and another value. Both are measured continuously for the creature
//! the effect is applied to (`vars::AFFECTED`); "defending player" is the player that
//! creature is attacking (`Game::defending_player_for`). A negative "toughness minus 1"
//! (a creature with toughness 0 or less before this effect) makes Y 0: "If a calculation
//! that would determine the result of an effect yields a negative number, zero is used
//! instead" (CR 107.1b), so the effect never raises toughness.

use super::StaticPattern;
use crate::ability::*;
use crate::oracle::effects::Builder;
use crate::oracle::phrases::*;
use crate::oracle::CompileContext;

fn value(s: &str, b: &mut Builder) -> Option<Value> {
    let (v, rest) = crate::oracle::statics::parse_value_phrase(s, b)?;
    end(&rest).trim().is_empty().then_some(v)
}

fn neg(v: Value) -> Value {
    Value::Mul(Box::new(Value::Const(-1)), Box::new(v))
}

fn minus_x_minus_y(l: &str, text: &str, ctx: &CompileContext) -> Option<Vec<Ability>> {
    let parts: Vec<&str> = end(l).split(". ").collect();
    let [head, if_x, otherwise_x, y] = parts.as_slice() else {
        return None;
    };
    let subject = head.strip_suffix(" gets -x/-y")?;
    let base = crate::oracle::statics::parse_static(&format!("{subject} gets -1/-1."), ctx)?;
    let [base] = base.as_slice() else { return None };
    let AbilityKind::Static(s) = &base.kind else {
        return None;
    };
    let StaticEffect::Continuous { affected, mods } = &s.effect else {
        return None;
    };
    if !matches!(
        mods.as_slice(),
        [Modification::ModifyPT(Value::Const(-1), Value::Const(-1))]
    ) {
        return None;
    }
    let mut b = Builder::new(ctx);
    b.it = Sel::Var(vars::AFFECTED);
    // "if that creature is attacking, x is [value]"
    let (state, x1) = if_x
        .strip_prefix("if that creature is ")?
        .split_once(", x is ")?;
    let state = adjective(state)?;
    let x1 = value(x1, &mut b)?;
    let x2 = value(otherwise_x.strip_prefix("otherwise, x is ")?, &mut b)?;
    // "y is equal to x or to [value], whichever is smaller"
    let other = y
        .strip_prefix("y is equal to x or to ")?
        .strip_suffix(", whichever is smaller")?;
    let other = other.replace(&format!("{subject}'s "), "its ");
    let other = value(&other, &mut b)?;
    if !b.targets.is_empty() {
        return None;
    }
    let x = Value::If(
        Box::new(Condition::SelMatches(Sel::Var(vars::AFFECTED), state)),
        Box::new(x1),
        Box::new(x2),
    );
    let y = Value::Max(
        Box::new(Value::Min(Box::new(x.clone()), Box::new(other))),
        Box::new(Value::Const(0)),
    );
    let mut s = s.clone();
    s.effect = StaticEffect::Continuous {
        affected: affected.clone(),
        mods: vec![Modification::ModifyPT(neg(x), neg(y))],
    };
    Some(vec![AbilityDef::new(AbilityKind::Static(s), text)])
}

inventory::submit! { StaticPattern { name: "[object] gets -X/-Y. If that creature is [state], X is ... Otherwise, X is ... Y is equal to X or to ..., whichever is smaller", priority: 70, parse: minus_x_minus_y } }
