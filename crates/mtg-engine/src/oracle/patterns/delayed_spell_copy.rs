//! Ertai's Meddling: "Target spell's controller exiles it with X delay counters on it." and
//! "At the beginning of each of that player's upkeeps, if that card is exiled, remove a
//! delay counter from it. If the card has no delay counters on it, the player puts it onto
//! the stack as a copy of the original spell."
//!
//! * The exile: the spell's controller exiles it (the exile and the counters are theirs,
//!   `Effect::AsPlayer`) with the counters on it (a copy of a spell ceases to exist in
//!   exile, CR 707.10a, 704.5e: nothing more happens to it). The instruction remembers,
//!   for the paragraph after it, "that player", "that card" (the card in exile, a new
//!   object, CR 400.7), "the original spell" (as it last existed on the stack, CR 608.2h)
//!   and the cards spliced onto it (CR 702.47).
//! * The delay: a delayed triggered ability lasting for the rest of the game (CR 603.7b)
//!   that triggers at the beginning of each of that player's upkeeps only if that card is
//!   still exiled, checked again as it resolves (an intervening "if", CR 603.4); it removes
//!   a counter, and with none left the player puts the card onto the stack as a copy of the
//!   original spell (`kw/put_onto_stack_as_copy.rs`).

use super::AbilityPattern;
use crate::ability::*;
use crate::oracle::CompileContext;

/// The spell exiled ("the original spell").
pub const ORIGINAL_SPELL: Var = vars::USER + 52_180;
/// Its controller ("that player").
pub const SPELL_PLAYER: Var = vars::USER + 52_181;
/// The cards spliced onto it.
pub const SPLICED_CARDS: Var = vars::USER + 52_182;
/// The card in exile ("that card").
pub const EXILED_SPELL_CARD: Var = vars::USER + 52_183;

/// A spell ability with `targets` and `effect`.
fn spell(targets: Vec<TargetSpec>, effect: Effect, text: &str) -> Ability {
    AbilityDef::new(
        AbilityKind::Spell(SpellAbility {
            body: Body::simple(targets, effect),
        }),
        text,
    )
}

/// "Target spell's controller exiles it with X delay counters on it."
fn controller_exiles_spell(block: &str, ctx: &CompileContext) -> Option<Vec<Ability>> {
    let rest = block.strip_prefix("Target spell's controller exiles it with ")?;
    let counters = rest.strip_suffix(" on it.")?;
    if block.contains('\n') {
        return None;
    }
    // The exile with its counters, as compiled for "Exile target spell with ...".
    let v =
        crate::oracle::parse_ability(&format!("Exile target spell with {counters} on it."), ctx)?;
    let [a] = v.as_slice() else {
        return None;
    };
    let AbilityKind::Spell(s) = &a.kind else {
        return None;
    };
    let [t] = s.body.targets.as_slice() else {
        return None;
    };
    if !matches!(&t.what, TargetKind::Spell(_)) {
        return None;
    }
    let Effect::Seq(steps) = &s.body.effect else {
        return None;
    };
    if !matches!(
        steps.as_slice(),
        [
            Effect::Exile {
                what: Sel::Target(0),
                ..
            },
            Effect::AddCounters {
                what: Sel::Var(vars::IT),
                ..
            }
        ]
    ) {
        return None;
    }
    let effect = Effect::seq(vec![
        Effect::Store {
            var: ORIGINAL_SPELL,
            sel: Sel::Target(0),
        },
        Effect::Store {
            var: SPELL_PLAYER,
            sel: Sel::Players(PlayerRef::ControllerOf(Box::new(Sel::Target(0)))),
        },
        Effect::Store {
            var: SPLICED_CARDS,
            sel: Sel::SplicedOnto(Box::new(Sel::Target(0))),
        },
        Effect::AsPlayer {
            who: PlayerRef::Var(SPELL_PLAYER),
            effect: Box::new(s.body.effect.clone()),
        },
        Effect::Store {
            var: EXILED_SPELL_CARD,
            sel: Sel::Var(vars::IT),
        },
    ]);
    Some(vec![spell(s.body.targets.clone(), effect, block)])
}

inventory::submit! { AbilityPattern { name: "delayed spell copy: target spell's controller exiles it with counters on it", priority: 41, parse: controller_exiles_spell } }

/// "that card is exiled": the card the exile moved, still in exile.
fn still_exiled() -> Condition {
    Condition::SelNonEmpty(Sel::All(Filter::and(vec![
        Filter::In(Box::new(Sel::Var(EXILED_SPELL_CARD))),
        Filter::InZone(ZoneKind::Exile),
    ])))
}

/// "At the beginning of each of that player's upkeeps, if that card is exiled, remove a
/// delay counter from it. If the card has no delay counters on it, the player puts it onto
/// the stack as a copy of the original spell."
fn delayed_copy_of_original(block: &str, _ctx: &CompileContext) -> Option<Vec<Ability>> {
    let rest = block.strip_prefix(
        "At the beginning of each of that player's upkeeps, if that card is exiled, remove a ",
    )?;
    let (kind, rest) = rest.split_once(" counter from it. If the card has no ")?;
    let rest = rest.strip_prefix(kind)?;
    if rest != " counters on it, the player puts it onto the stack as a copy of the original spell."
        || kind.contains(' ')
        || kind.is_empty()
    {
        return None;
    }
    Some(vec![spell(
        vec![],
        copy_once_counters_are_gone(kind),
        block,
    )])
}

/// The delayed triggered ability that removes a counter each upkeep and, once there's none,
/// puts the card onto the stack.
pub(crate) fn copy_once_counters_are_gone(kind: &str) -> Effect {
    let card = Sel::Var(EXILED_SPELL_CARD);
    let body = Effect::If {
        cond: still_exiled(),
        then: Box::new(Effect::seq(vec![
            Effect::RemoveCounters {
                what: card.clone(),
                kind: Some(kind.into()),
                n: Value::Const(1),
            },
            Effect::If {
                cond: Condition::Compare(
                    Value::CountersOn(Box::new(card), Some(kind.into())),
                    Cmp::Eq,
                    Value::Const(0),
                ),
                then: Box::new(Effect::Custom(
                    crate::kw::put_onto_stack_as_copy::name(
                        EXILED_SPELL_CARD,
                        ORIGINAL_SPELL,
                        SPELL_PLAYER,
                        SPLICED_CARDS,
                    )
                    .into(),
                )),
                otherwise: Box::new(Effect::Noop),
            },
        ])),
        otherwise: Box::new(Effect::Noop),
    };
    Effect::DelayedTrigger {
        trigger: TriggerCond::ForRestOfGame(Box::new(TriggerCond::Where {
            trigger: Box::new(TriggerCond::BeginningOf {
                step: TriggerStep::Upkeep,
                whose: PlayerRel::Var(SPELL_PLAYER),
            }),
            cond: still_exiled(),
        })),
        body: Box::new(Body::effect(body)),
        once: false,
    }
}

inventory::submit! { AbilityPattern { name: "delayed spell copy: at that player's upkeeps remove a counter, then put it onto the stack as a copy", priority: 41, parse: delayed_copy_of_original } }
