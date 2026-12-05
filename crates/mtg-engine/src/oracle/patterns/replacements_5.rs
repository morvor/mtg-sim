//! Replacement grammar V (cards4-costs-mana-replacements): draw replacements.
//!
//! - "The next time you would draw a card this turn, instead [effect]." (Ring of Ma'rûf,
//!   Aladdin's Lamp): the "instead" first form of the Words cycle's one-use replacement
//!   (`replacements_next_draw.rs`, CR 614.1a, 614.11). An effect that ends in drawing a
//!   card ("..., then draw a card", Aladdin's Lamp) draws a new card: that draw is a new
//!   event this effect, used up, doesn't replace again (CR 614.5, 121.6).
//! - "If a permanent with a wind counter on it would untap during its controller's untap
//!   step, remove all wind counters from it instead." (Freyalise's Winds): a replacement of
//!   untapping during the untap step (CR 502.3, 614.1a; `kw/untap_replacement.rs`), "it"
//!   being the permanent.
//! - "look at the top X cards of your library, put all but one of them on the bottom of your
//!   library in a random order": the one left stays on top.

use super::{EffectPattern, StaticPattern};
use crate::ability::*;
use crate::oracle::effects::{parse_clause, Builder};
use crate::oracle::phrases::{end, parse_number};
use crate::oracle::CompileContext;

/// "the next time you would draw a card this turn, instead [effect]".
fn next_draw_instead_first(l: &str, b: &mut Builder) -> Option<Effect> {
    let inner = end(l).strip_prefix("the next time you would draw a card this turn, instead ")?;
    let saved = b.targets.len();
    let e = parse_clause(inner, b);
    if b.targets.len() != saved {
        b.targets.truncate(saved);
        return None;
    }
    Some(Effect::AddReplacement {
        def: ReplacementDef {
            event: ReplacementEvent::Draw(PlayerFilter::You),
            action: ReplacementAction::Instead(Box::new(e?)),
            self_replacement: false,
            optional: false,
        },
        duration: Duration::EndOfTurn,
        uses: Some(1),
    })
}

inventory::submit! { EffectPattern { name: "replacements 5: the next time you would draw a card this turn, instead [effect]", priority: 70, parse: next_draw_instead_first } }

/// "look at the top N cards of your library, put all but one of them on the bottom of your
/// library in a random order[, then (instruction)]".
fn all_but_one_on_bottom(l: &str, b: &mut Builder) -> Option<Effect> {
    let r = end(l).strip_prefix("look at the top ")?;
    let (n, r) = parse_number(r)?;
    let r = r
        .trim_start()
        .strip_prefix("cards of your library, put all but one of them on the bottom of your library in a random order")?;
    let dig = Effect::Dig {
        who: PlayerRef::You,
        n,
        reveal: false,
        filter: Filter::Any,
        take: Value::c(1),
        take_up_to: false,
        take_to: Destination::library_top(),
        rest_to: Destination {
            position: LibraryPosition::BottomRandom,
            ..Destination::library_bottom()
        },
    };
    if r.is_empty() {
        return Some(dig);
    }
    let rest = r.strip_prefix(", then ")?;
    let then = parse_clause(rest, b)?;
    Some(Effect::seq(vec![dig, then]))
}

inventory::submit! { EffectPattern { name: "replacements 5: look at the top N cards, put all but one on the bottom in a random order", priority: 100, parse: all_but_one_on_bottom } }

/// "If [a permanent] would untap during its controller's untap step, [instructions]
/// instead." / "..., instead [instructions]."
fn untap_instead(l: &str, text: &str, ctx: &CompileContext) -> Option<Vec<Ability>> {
    let r = end(l).strip_prefix("if ")?;
    let (subj, r) = r.split_once(" would untap during its controller's untap step, ")?;
    let subj = subj
        .strip_prefix("a ")
        .or_else(|| subj.strip_prefix("an "))?;
    let (f, plural, rest) = crate::oracle::phrases::parse_object_phrase(subj)?;
    if plural || !rest.trim().is_empty() {
        return None;
    }
    let inner = r
        .strip_prefix("instead ")
        .or_else(|| r.strip_suffix(" instead"))?;
    let e = super::replacement_grammar::instructions(inner, ctx, Sel::TriggerObject)?;
    Some(vec![AbilityDef::new(
        AbilityKind::Static(StaticAbility::new(StaticEffect::Replacement(
            ReplacementDef {
                event: ReplacementEvent::UntapDuringUntapStep(Filter::and(vec![
                    f,
                    Filter::Permanent,
                ])),
                action: ReplacementAction::Instead(Box::new(e)),
                self_replacement: false,
                optional: false,
            },
        ))),
        text,
    )])
}

inventory::submit! { StaticPattern { name: "replacements 5: if [a permanent] would untap during its controller's untap step, [instructions] instead", priority: 100, parse: untap_instead } }

/// "If a spell or ability would cause its controller to gain life, [instructions]
/// instead." (Rain of Gore): the player-event replacement ("If a player would gain life,
/// ...") limited to life gain a resolving spell or ability causes its own controller
/// (`kw/life_gain_cause.rs`; lifelink combat damage isn't a spell or ability, Rain of
/// Gore's ruling).
fn caused_life_gain(l: &str, text: &str, ctx: &CompileContext) -> Option<Vec<Ability>> {
    let r =
        end(l).strip_prefix("if a spell or ability would cause its controller to gain life, ")?;
    let rewritten = format!("if a player would gain life, {r}");
    let mut out = crate::oracle::statics::parse_static(&rewritten, ctx)?;
    let [a] = out.as_mut_slice() else {
        return None;
    };
    let a = std::sync::Arc::make_mut(a);
    let AbilityKind::Static(s) = &mut a.kind else {
        return None;
    };
    let StaticEffect::Replacement(def) = &mut s.effect else {
        return None;
    };
    if !matches!(def.event, ReplacementEvent::GainLife(PlayerFilter::Any)) {
        return None;
    }
    def.event = ReplacementEvent::Where {
        event: Box::new(def.event.clone()),
        cond: Condition::Custom(crate::kw::life_gain_cause::RESOLVING_CONTROLLER.into()),
    };
    a.text = text.into();
    Some(out)
}

inventory::submit! { StaticPattern { name: "replacements 5: if a spell or ability would cause its controller to gain life, ...", priority: 100, parse: caused_life_gain } }

/// "If you would draw a card during your draw step, instead you may skip that draw. If you
/// do, until your next turn, you can't be attacked except by creatures with flying and/or
/// islandwalk." (Island Sanctuary): an optional replacement of a draw during your draw step
/// (CR 614.1a, 504) whose instruction is the "if you do" one: until your next turn, the
/// player can't be attacked except by creatures with [keywords]
/// ([`GameRule::PlayersCantBeAttacked`], CR 508.1c).
fn skip_draw_in_draw_step(block: &str, ctx: &CompileContext) -> Option<Vec<Ability>> {
    if block.contains('\n') {
        return None;
    }
    let l = block.trim().to_lowercase();
    let r = end(&l).strip_prefix(
        "if you would draw a card during your draw step, instead you may skip that draw. if you do, until your next turn, you can't be attacked except by creatures with ",
    )?;
    let kws: Vec<&str> = r.split(" and/or ").collect();
    if kws.len() < 2 || kws.iter().any(|k| k.contains(' ')) {
        return None;
    }
    let _ = ctx;
    let except = super::player_cant_be_attacked::predicate(&format!(
        "can't be attacked except by creatures with {}",
        kws.join(" and/or ")
    ))??;
    let def = ReplacementDef {
        event: ReplacementEvent::Where {
            event: Box::new(ReplacementEvent::Draw(PlayerFilter::You)),
            cond: Condition::And(vec![
                Condition::YourTurn,
                Condition::Phase(PhaseCond::DrawStep),
            ]),
        },
        action: ReplacementAction::Instead(Box::new(Effect::AddPlayerEffect {
            who: PlayerRef::You,
            effect: PlayerModification::Rule {
                rule: GameRule::PlayersCantBeAttacked {
                    who: PlayerFilter::You,
                    except: Some(except),
                },
                condition: None,
                once: false,
            },
            duration: Duration::UntilYourNextTurn,
        })),
        self_replacement: false,
        optional: true,
    };
    Some(vec![AbilityDef::new(
        AbilityKind::Static(StaticAbility::new(StaticEffect::Replacement(def))),
        block.trim(),
    )])
}

inventory::submit! { super::AbilityPattern { name: "replacements 5: if you would draw a card during your draw step, instead you may skip that draw. If you do, ...", priority: 80, parse: skip_draw_in_draw_step } }
