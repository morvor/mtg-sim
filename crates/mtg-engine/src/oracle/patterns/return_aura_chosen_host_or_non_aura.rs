//! "When enchanted creature dies, that creature's controller chooses a creature that ~ could
//! enchant. If the player does, return ~ to the battlefield under your control attached to
//! that creature. If they don't, return ~ to the battlefield under your control as a
//! non-Aura enchantment. It loses "enchant creature" and gains "At the beginning of that
//! player's upkeep, ~ deals 1 damage to that player."" (Takklemaggot).
//!
//! * The creature's controller (as it last existed, CR 608.2h) chooses as the ability
//!   resolves; the choice doesn't target (CR 115.10), so it's among the creatures the Aura
//!   could legally enchant (`Filter::CanBeAttachedBy`, CR 303.4f), and they must choose one if
//!   they can (Takklemaggot's rulings).
//! * The Aura returns under its controller's control ("your"), from the graveyard only (the
//!   compiled "return ~", CR 400.7), attached to the chosen creature (CR 303.4f).
//! * Otherwise it returns with a continuous effect of the resolving ability that applies as
//!   it enters (CR 611.2e, `Destination::with_mods`): it isn't an Aura (so it doesn't need
//!   to be attached, CR 303.4i), loses the enchant ability and gains the quoted ability,
//!   whose "that player" is the chooser, fixed as the effect is created (CR 608.2h;
//!   `granted_captures::CAPTURED_PLAYER`).

use super::AbilityPattern;
use crate::ability::*;
use crate::granted_captures::CAPTURED_PLAYER;
use crate::oracle::CompileContext;
use std::sync::Arc;

/// The creature chosen to enchant.
pub const CHOSEN_HOST: Var = vars::USER + 52_170;

const CHOOSES: &str = "that creature's controller chooses a creature that ~ could enchant. ";
const ATTACHED: [&str; 2] = [
    "If the player does, return ~ to the battlefield under your control attached to that creature. ",
    "If they do, return ~ to the battlefield under your control attached to that creature. ",
];
const NON_AURA: [&str; 2] = [
    "If they don't, return ~ to the battlefield under your control as a non-Aura enchantment. ",
    "If the player doesn't, return ~ to the battlefield under your control as a non-Aura enchantment. ",
];

/// "At the beginning of that player's upkeep, ~ deals 1 damage to that player.": the quoted
/// ability with "that player" the captured player. The ability must not mention "you"
/// otherwise (its "you" is read as "that player" while it's compiled).
fn granted(q: &str, ctx: &CompileContext) -> Option<Ability> {
    if !q.contains("that player") || q.contains(" you") || q.contains("You") {
        return None;
    }
    let as_you = q
        .replace("that player's", "your")
        .replace("that player", "you");
    let v = crate::oracle::parse_ability(&as_you, ctx)?;
    let [a] = v.as_slice() else {
        return None;
    };
    if !matches!(a.kind, AbilityKind::Triggered(_)) {
        return None;
    }
    let mut j = serde_json::to_value(&a.kind).ok()?;
    fn sub(v: &mut serde_json::Value) {
        use serde_json::Value as J;
        match v {
            J::String(s) if s == "You" => {
                *v = serde_json::json!({ "Var": CAPTURED_PLAYER });
            }
            J::Object(m) => m.values_mut().for_each(sub),
            J::Array(a) => a.iter_mut().for_each(sub),
            _ => {}
        }
    }
    sub(&mut j);
    let kind: AbilityKind = serde_json::from_value(j).ok()?;
    Some(Arc::new(AbilityDef {
        kind,
        text: q.into(),
        ..(**a).clone()
    }))
}

fn return_aura_chosen_host_or_non_aura(block: &str, ctx: &CompileContext) -> Option<Vec<Ability>> {
    if block.contains('\n') || !block.starts_with("When enchanted creature ") {
        return None;
    }
    let (head, rest) = block.split_once(", ")?;
    let rest = rest.strip_prefix(CHOOSES)?;
    let rest = ATTACHED.iter().find_map(|s| rest.strip_prefix(s))?;
    let rest = NON_AURA.iter().find_map(|s| rest.strip_prefix(s))?;
    let rest = rest.strip_prefix("It loses \"")?;
    let (lost, rest) = rest.split_once("\" and gains \"")?;
    let q = rest.strip_suffix("\"")?;
    // The keyword it loses: its own enchant ability.
    let lost = match crate::oracle::keywords::parse_keyword_line(lost, ctx)?.as_slice() {
        [a] => match &a.kind {
            AbilityKind::Keyword(k) if k.kind == crate::keywords::KeywordKind::Enchant => k.clone(),
            _ => return None,
        },
        _ => return None,
    };
    let gained = granted(q, ctx)?;
    // The trigger condition, with a placeholder effect.
    let v = crate::oracle::parse_ability(
        &format!("{head}, return ~ to the battlefield under your control."),
        ctx,
    )?;
    let [a] = v.as_slice() else {
        return None;
    };
    let mut a = (**a).clone();
    let AbilityKind::Triggered(t) = &mut a.kind else {
        return None;
    };
    let Effect::Move {
        what: Sel::This,
        to,
    } = &t.body.effect
    else {
        return None;
    };
    let mut attached = to.clone();
    attached.attached_to = Some(Sel::Var(CHOSEN_HOST));
    let mut non_aura = to.clone();
    non_aura.with_mods = vec![
        Modification::RemoveSubtypes(vec!["Aura".into()]),
        Modification::LoseKeyword(lost),
        Modification::AddAbility(gained),
    ];
    let host = Filter::and(vec![
        Filter::Type(crate::types::CardType::Creature),
        Filter::InZone(ZoneKind::Battlefield),
        Filter::CanBeAttachedBy(Box::new(Sel::This)),
    ]);
    t.body.effect = Effect::seq(vec![
        // "that creature's controller", as it last existed.
        Effect::Store {
            var: CAPTURED_PLAYER,
            sel: Sel::Players(PlayerRef::ControllerOf(Box::new(Sel::TriggerObject))),
        },
        Effect::Store {
            var: CHOSEN_HOST,
            sel: Sel::Choose {
                chooser: PlayerRef::Var(CAPTURED_PLAYER),
                filter: host,
                count: Value::Const(1),
                up_to: false,
                store: None,
            },
        },
        Effect::If {
            cond: Condition::SelNonEmpty(Sel::Var(CHOSEN_HOST)),
            then: Box::new(Effect::Move {
                what: Sel::This,
                to: attached,
            }),
            otherwise: Box::new(Effect::Move {
                what: Sel::This,
                to: non_aura,
            }),
        },
    ]);
    a.text = block.to_string();
    Some(vec![Arc::new(a)])
}

inventory::submit! { AbilityPattern { name: "attach moves: return an Aura attached to a creature a player chooses, or as a non-Aura enchantment", priority: 41, parse: return_aura_chosen_host_or_non_aura } }
