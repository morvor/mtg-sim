//! "[~ deals X damage to any target.] You gain life equal to the damage dealt, but not
//! more life than the player's life total before the damage was dealt, the planeswalker's
//! loyalty before the damage was dealt, or the creature's toughness." (Drain Life), and
//! "... but not more than the amount of {B} spent on X, the player's life total ..."
//! (Soul Burn): life equal to the damage the previous instruction actually dealt (after
//! prevention, CR 120.4b), capped by what the target had to lose — a player's life total or
//! a planeswalker's loyalty read before the damage; the creature's toughness, which the text
//! doesn't say that of, read as the life is gained (CR 608.2c, 608.2h: the damage may have
//! changed it, as a source with wither's does) and whatever damage it already had (Drain
//! Life ruling) — and by the black mana spent on an X only black and/or red mana could pay
//! (see `payment_rules.rs`). A target of another kind (a battle) has no cap.

use super::FollowupPattern;
use crate::ability::*;
use crate::mana::ManaType;
use crate::oracle::effects::Builder;
use crate::oracle::phrases::end;
use crate::types::CardType;

/// The cap read before the damage: a player's life total or a planeswalker's loyalty.
pub(crate) const CAP: Var = vars::USER + 5113;

const TAIL: &str = "the player's life total before the damage was dealt, the planeswalker's loyalty before the damage was dealt, or the creature's toughness";

/// A number no life total, loyalty or toughness reaches: no cap.
fn unbounded() -> Value {
    Value::c(i32::MAX / 2)
}

fn target_is(t: CardType) -> Box<Condition> {
    Box::new(Condition::SelMatches(Sel::Target(0), Filter::Type(t)))
}

/// What the first target had to lose before the damage; a creature's toughness is read after it.
pub(crate) fn cap() -> Value {
    Value::If(
        Box::new(Condition::PlayerMatches(
            PlayerRef::Target(0),
            PlayerFilter::Any,
        )),
        Box::new(Value::LifeTotal(PlayerRef::Target(0))),
        Box::new(Value::If(
            target_is(CardType::Planeswalker),
            Box::new(Value::LoyaltyOf(Box::new(Sel::Target(0)))),
            Box::new(unbounded()),
        )),
    )
}

/// The damage dealt, but not more than the cap read before it or the creature's toughness.
pub(crate) fn capped_damage() -> Value {
    let toughness = Value::If(
        target_is(CardType::Creature),
        Box::new(Value::ToughnessOf(Box::new(Sel::Target(0)))),
        Box::new(unbounded()),
    );
    let dealt = Value::Min(Box::new(Value::Prev), Box::new(Value::Var(CAP)));
    Value::Min(Box::new(dealt), Box::new(toughness))
}

fn gain_life_capped(l: &str, prev: &mut Effect, _b: &mut Builder) -> bool {
    let Some(rest) = end(l).strip_prefix("you gain life equal to the damage dealt, but not more ")
    else {
        return false;
    };
    let black_on_x = match rest.strip_prefix("life than ") {
        Some(r) if r == TAIL => false,
        _ => match rest.strip_prefix("than the amount of {b} spent on x, ") {
            Some(r) if r == TAIL => true,
            _ => return false,
        },
    };
    // The previous instruction deals damage to the spell's one target.
    let Effect::DealDamage {
        to: Sel::Target(0), ..
    } = prev
    else {
        return false;
    };
    let mut gained = capped_damage();
    if black_on_x {
        gained = Value::Min(
            Box::new(gained),
            Box::new(crate::payment_rules::mana_spent_on_x_value(ManaType::B)),
        );
    }
    *prev = Effect::seq(vec![
        Effect::StoreValue {
            var: CAP,
            value: cap(),
        },
        std::mem::take(prev),
        Effect::GainLife {
            who: PlayerRef::You,
            n: gained,
        },
    ]);
    true
}

inventory::submit! { FollowupPattern { name: "you gain life equal to the damage dealt, but not more than [the target's life, loyalty, toughness]", priority: 60, apply: gain_life_capped } }

/// The words of the life gain this pattern compiles (`n`: its amount), for the Oracle round
/// trip: "gain life equal to the damage dealt, but not more ...".
pub(crate) fn capped_text(n: &Value) -> Option<String> {
    let Value::Min(a, b) = n else {
        return None;
    };
    let same = |v: &Value, w: Value| format!("{v:?}") == format!("{w:?}");
    if same(n, capped_damage()) {
        return Some(format!(
            "gain life equal to the damage dealt, but not more life than {TAIL}"
        ));
    }
    let black_on_x = crate::payment_rules::mana_spent_on_x_value(ManaType::B);
    (same(a, capped_damage()) && same(b, black_on_x)).then(|| {
        format!(
            "gain life equal to the damage dealt, but not more than the amount of {{B}} spent on X, {TAIL}"
        )
    })
}
