//! Delayed triggered abilities created by effects (CR 603.7): "draw a card at the
//! beginning of the next turn's upkeep", "at the beginning of the next end step, sacrifice
//! ~", "... at end of combat".
//!
//! The delayed ability resolves long after the effect that created it, so everything its
//! effect refers to from the creating ability — targets, the triggering event's objects and
//! players, "that much", and the source itself — is captured into variables when the
//! delayed trigger is created (CR 603.7c: it still affects those objects, and only while
//! they remain in the zone they're expected to be in).

use crate::ability::*;
use crate::oracle::effects::{parse_sentence, Builder};
use crate::oracle::patterns::{AbilityPattern, EffectPattern};
use crate::oracle::phrases::end;
use crate::oracle::CompileContext;

inventory::submit! {
    EffectPattern { name: "delayed trigger (next upkeep / end step / end of combat)", priority: 100, parse: delayed_trigger }
}

inventory::submit! {
    AbilityPattern { name: "delayed trigger line of an instant or sorcery", priority: 100, parse: spell_delayed_line }
}

inventory::submit! {
    EffectPattern { name: "you lose/win the game", priority: 100, parse: lose_or_win_game }
}

/// "you lose the game", "you win the game" (CR 104.3, 104.2).
fn lose_or_win_game(l: &str, _b: &mut Builder) -> Option<Effect> {
    match end(l) {
        "you lose the game" => Some(Effect::LoseGame {
            who: PlayerRef::You,
        }),
        "you win the game" => Some(Effect::WinGame {
            who: PlayerRef::You,
        }),
        _ => None,
    }
}

/// A line of an instant or sorcery that creates a delayed triggered ability when the spell
/// resolves: "At the beginning of your next upkeep, pay {2}{U}{U}. If you don't, you lose
/// the game." (the Pacts). The delayed ability chooses its own targets when it triggers
/// (CR 603.7, 603.3d).
fn spell_delayed_line(block: &str, ctx: &CompileContext) -> Option<Vec<Ability>> {
    if !ctx.is_spell() || block.contains('\n') {
        return None;
    }
    let lower = block.trim().to_lowercase();
    let (trigger, inner) = split_delay(end(&lower))?;
    if !lower.starts_with("at ") || has_object_pronoun(inner) {
        return None;
    }
    // "pay {cost}. if you don't, [effect]": an "unless"-style payment (CR 118.12).
    let body = if let Some(r) = inner.strip_prefix("pay ") {
        let (cost_s, rest) = r.split_once(". if you don't, ")?;
        let cost = crate::oracle::keywords::parse_keyword_cost(cost_s)?;
        let otherwise = crate::oracle::effects::parse_body(rest, ctx)?;
        if otherwise.modal.is_some() {
            return None;
        }
        Body {
            targets: otherwise.targets,
            effect: Effect::PayOptional {
                who: PlayerRef::You,
                cost,
                then: Box::new(Effect::Noop),
                otherwise: Box::new(otherwise.effect),
            },
            modal: None,
        }
    } else {
        crate::oracle::effects::parse_body(inner, ctx)?
    };
    // Nothing in the delayed ability may depend on the spell's own targets or objects.
    let json = serde_json::to_string(&body.effect).ok()?;
    if ["\"This\"", "Trigger", "EventAmount"]
        .iter()
        .any(|p| json.contains(p))
    {
        return None;
    }
    let effect = Effect::DelayedTrigger {
        trigger,
        body: Box::new(body),
        once: true,
    };
    Some(vec![AbilityDef::new(
        AbilityKind::Spell(SpellAbility {
            body: Body::effect(effect),
        }),
        block,
    )])
}

/// First variable used to capture values for a delayed trigger.
const CAPTURE_BASE: Var = 200;

/// "Sacrifice ~" addresses the ability's controller, who can sacrifice it only while they
/// control it (CR 608.2c, 701.21a); the resolver checks that for `Sel::This`. A delayed
/// ability refers to the source through a variable captured as it's created (CR 603.7c),
/// which a group sacrifice ("each player sacrifices the chosen creatures") could be too,
/// so before the source is captured, each "sacrifice ~" becomes "if you control ~,
/// sacrifice it": "you" is whoever performs the delayed instruction — the delayed
/// ability's controller (CR 603.7d–e: "at end of combat, sacrifice it", Time Elemental,
/// Dragon Whelp, Chimeric Coils), or the player the text names when it names one ("its
/// controller sacrifices it at the beginning of the next end step", Goblin Ski Patrol; see
/// `player_subjects::delay_subject_inside`).
pub(crate) fn guard_own_sacrifices(e: &Effect) -> Option<Effect> {
    use serde_json::Value as J;
    fn guarded() -> J {
        serde_json::to_value(Effect::If {
            cond: Condition::SelMatches(Sel::This, Filter::ControlledBy(PlayerRel::You)),
            then: Box::new(Effect::SacrificeObjects { what: Sel::This }),
            otherwise: Box::new(Effect::Noop),
        })
        .expect("serializable")
    }
    fn walk(v: J, bare: &J, guard: &J) -> J {
        match v {
            // Already guarded, or an ability the instruction creates or grants (its own
            // "sacrifice ~" is about its own source, checked as it resolves).
            v if &v == guard => v,
            J::Object(m) if m.contains_key("uid") && m.contains_key("kind") => J::Object(m),
            v if &v == bare => guard.clone(),
            J::Object(m) => J::Object(
                m.into_iter()
                    .map(|(k, v)| (k, walk(v, bare, guard)))
                    .collect(),
            ),
            J::Array(a) => J::Array(a.into_iter().map(|x| walk(x, bare, guard)).collect()),
            other => other,
        }
    }
    let bare = serde_json::to_value(Effect::SacrificeObjects { what: Sel::This }).ok()?;
    let json = serde_json::to_value(e).ok()?;
    serde_json::from_value(walk(json, &bare, &guarded())).ok()
}

/// The delay phrases: (text, trigger).
fn delays() -> Vec<(&'static str, TriggerCond)> {
    let at = |step, whose| TriggerCond::BeginningOf { step, whose };
    vec![
        (
            "at the beginning of the next end step",
            at(TriggerStep::End, PlayerRel::Any),
        ),
        (
            "at the beginning of your next end step",
            at(TriggerStep::End, PlayerRel::You),
        ),
        (
            "at the beginning of the next turn's upkeep",
            crate::turn_structure::next_turns_upkeep(),
        ),
        (
            "at the beginning of the next upkeep",
            at(TriggerStep::Upkeep, PlayerRel::Any),
        ),
        (
            "at the beginning of your next upkeep",
            at(TriggerStep::Upkeep, PlayerRel::You),
        ),
        (
            "at end of combat",
            at(TriggerStep::EndOfCombat, PlayerRel::Any),
        ),
        (
            "at the end of combat",
            at(TriggerStep::EndOfCombat, PlayerRel::Any),
        ),
    ]
}

/// Whether an instruction creates a delayed triggered ability with an event of its own
/// ("when it dies this turn, ...", "until end of turn, whenever a creature attacks, ..."):
/// a time written at its end is when what that ability does happens, not when the ability is
/// created (CR 603.7).
pub(crate) fn has_own_event(instruction: &str) -> bool {
    let event = |s: &str| s.starts_with("when ") || s.starts_with("whenever ");
    event(instruction)
        || ["until ", "this turn, "]
            .iter()
            .any(|d| instruction.starts_with(d))
            && instruction.split_once(", ").is_some_and(|(_, r)| event(r))
}

/// Splits "[effect] [delay]" or "[delay], [effect]".
pub(crate) fn split_delay(l: &str) -> Option<(TriggerCond, &str)> {
    for (p, t) in delays() {
        if let Some(inner) = l.strip_prefix(p).and_then(|r| r.strip_prefix(", ")) {
            return Some((t, inner));
        }
        if let Some(inner) = l.strip_suffix(p).and_then(|r| r.strip_suffix(' ')) {
            return (!has_own_event(inner)).then_some((t, inner));
        }
    }
    None
}

/// Whether the text has a pronoun whose referent could be something created or moved
/// by an earlier instruction of the same ability (which we can't track reliably here).
fn has_object_pronoun(s: &str) -> bool {
    s.split(|c: char| !c.is_alphanumeric() && c != '\'')
        .any(|w| {
            matches!(
                w,
                "it" | "them" | "that" | "those" | "they" | "these" | "this" | "it's"
            )
        })
}

inventory::submit! {
    EffectPattern { name: "until end of turn, whenever … / whenever … this turn", priority: 100, parse: this_turn_trigger }
}

/// "Until end of turn, whenever a player taps an Island for mana, that player adds an
/// additional {U}", "whenever a creature attacks this turn, put a +1/+1 counter on it": a
/// delayed triggered ability that lasts until end of turn (CR 603.7b). Its effect refers
/// to its own trigger event ("it", "that player") and chooses its own targets.
pub(crate) fn this_turn_trigger(l: &str, b: &mut Builder) -> Option<Effect> {
    let l = end(l);
    // "Until your next turn, whenever ...": it lasts until its controller's next turn.
    let mut until_next_turn = false;
    // "Until the end of your next turn, whenever ..." (Season of the Bold): through the
    // rest of this turn and the controller's next turn (`kw::until_end_of_players_next_turn`).
    let mut until_end_of_next_turn = false;
    // "This turn, whenever an attacking creature deals combat damage to you, ..." (Harsh
    // Justice): the same as "until end of turn, whenever".
    let (cond_s, eff) = if let Some(r) = l
        .strip_prefix("until end of turn, whenever ")
        .or_else(|| l.strip_prefix("this turn, whenever "))
    {
        let (c, e) = split_condition(r)?;
        (c.to_string(), e)
    } else if let Some(r) = l.strip_prefix("until your next turn, whenever ") {
        let (c, e) = split_condition(r)?;
        until_next_turn = true;
        (c.to_string(), e)
    } else if let Some(r) = l.strip_prefix("until the end of your next turn, whenever ") {
        let (c, e) = split_condition(r)?;
        until_end_of_next_turn = true;
        (c.to_string(), e)
    } else {
        let r = l.strip_prefix("whenever ")?;
        let (c, e) = split_at_comma(r)?;
        (c.strip_suffix(" this turn")?.to_string(), e)
    };
    let (trigger, it, it_player) =
        crate::oracle::triggers::parse_trigger_condition(&format!("whenever {cond_s}"))?;
    // "Choose target creature an opponent controls. Whenever you attack this turn, ~ deals
    // damage ... to that creature": when the trigger condition names no creature, "that
    // creature" is the creature chosen earlier, captured as the delayed trigger is created
    // (CR 603.7c).
    let chosen = b
        .chosen_creature
        .as_ref()
        .map(|(slot, _)| *slot)
        .filter(|_| eff.contains("that creature") && !cond_s.contains("creature"));
    let chosen_var = chosen.map(|slot| (slot, CAPTURE_BASE + 10 + slot as Var));
    let it = match chosen_var {
        Some((_, var)) => Sel::Var(var),
        None => it,
    };
    // (A phrase the trigger event names is a referent: "destroy that creature".)
    let names_referent = super::trigger_grammar_combat_cast::named_referents(&trigger)
        .iter()
        .any(|(p, _)| eff.contains(p.as_str()));
    // "that player", "they" are about the player the trigger event names ("whenever a
    // player gains life, that player loses 2 life for each 1 life they gained").
    let objects_only = if !matches!(it_player, PlayerRef::TriggerPlayer) {
        eff.to_string()
    } else {
        eff.replace("that player", "")
            .replace("they ", "")
            .replace("their ", "")
    };
    if matches!(it, Sel::None) && has_object_pronoun(&objects_only) && !names_referent {
        return None;
    }
    // Phrases the trigger event names ("Until your next turn, whenever a creature deals
    // combat damage to Vraska, destroy that creature": the creature dealing damage).
    let named = super::trigger_grammar_combat_cast::name_referents(&trigger);
    let body = crate::oracle::effects::parse_trigger_body(eff, b.ctx, it, it_player);
    drop(named);
    let mut body = body?;
    let mut stores = Vec::new();
    if let Some((slot, var)) = chosen_var {
        if body.modal.is_some() || !body.targets.is_empty() {
            return None;
        }
        let (s, effect) = capture(&body.effect)?;
        stores.push(Effect::Store {
            var,
            sel: Sel::Target(slot),
        });
        stores.extend(s);
        body.effect = effect;
    }
    let trigger = if until_end_of_next_turn {
        use crate::kw::until_end_of_players_next_turn as u;
        stores.push(Effect::StoreValue {
            var: u::YOUR_TURNS_VAR,
            value: Value::Custom(u::TURNS_TAKEN_BY_YOU.into()),
        });
        TriggerCond::ForAsLongAs(
            Box::new(trigger),
            Condition::Custom(
                format!("{}{}", u::UNTIL_END_OF_YOUR_NEXT_TURN, u::YOUR_TURNS_VAR).into(),
            ),
        )
    } else if until_next_turn {
        TriggerCond::UntilYourNextTurn(Box::new(trigger))
    } else {
        TriggerCond::ThisTurn(Box::new(trigger))
    };
    stores.push(Effect::DelayedTrigger {
        trigger,
        body: Box::new(body),
        once: false,
    });
    Some(Effect::seq(stores))
}

/// Splits "[condition], [effect]" at the first comma outside quotes after which the
/// condition reads as one ("a Kraken, Leviathan, Merfolk, Octopus, or Serpent attacks,
/// draw a card").
fn split_condition(s: &str) -> Option<(&str, &str)> {
    let mut in_quote = false;
    let mut first = None;
    for (i, ch) in s.char_indices() {
        match ch {
            '"' => in_quote = !in_quote,
            ',' if !in_quote => {
                let split = (&s[..i], s[i + 1..].trim_start());
                first.get_or_insert(split);
                if crate::oracle::triggers::parse_trigger_condition(&format!(
                    "whenever {}",
                    split.0
                ))
                .is_some()
                {
                    return Some(split);
                }
            }
            _ => {}
        }
    }
    first
}

/// Splits at the first comma outside quotes.
fn split_at_comma(s: &str) -> Option<(&str, &str)> {
    let mut in_quote = false;
    for (i, ch) in s.char_indices() {
        match ch {
            '"' => in_quote = !in_quote,
            ',' if !in_quote => return Some((&s[..i], s[i + 1..].trim_start())),
            _ => {}
        }
    }
    None
}

fn delayed_trigger(l: &str, b: &mut Builder) -> Option<Effect> {
    let l = end(l);
    let (trigger, inner) = split_delay(l)?;
    // "You gain 2 life, and you return ~ from your graveyard to your hand at the beginning
    // of the next end step.": only the last instruction of the list waits (Mangara's
    // Blessing rulings); the others happen now.
    let mut now = None;
    let inner = match inner.rsplit_once(", and ") {
        Some((head, last)) if l.starts_with(inner) => {
            now = Some(parse_sentence(head, b)?);
            last
        }
        _ => inner,
    };
    if inner.is_empty() || has_object_pronoun(inner) {
        return None;
    }
    let parsed = parse_sentence(inner, b)?;
    let (stores, effect) = capture(&parsed)?;
    // "At the beginning of your next upkeep, gain control of target creature. Untap it.":
    // the next sentences about it are part of the delayed ability.
    super::delayed_grammar::name_result(&parsed, b.it.clone(), b);
    let mut seq: Vec<Effect> = now.into_iter().collect();
    seq.extend(stores);
    seq.push(Effect::DelayedTrigger {
        trigger,
        body: Box::new(Body::effect(effect)),
        once: true,
    });
    Some(Effect::seq(seq))
}

/// Rewrites references that depend on the creating ability's context (targets, trigger
/// event, source) into variables, returning the effects that fill those variables when
/// the delayed trigger is created.
pub fn capture(e: &Effect) -> Option<(Vec<Effect>, Effect)> {
    use serde_json::Value as J;
    let mut stores: Vec<Effect> = Vec::new();
    let mut used: Vec<Var> = Vec::new();
    fn walk(v: J, used: &mut Vec<Var>, stores: &mut Vec<Effect>) -> J {
        let mut store = |var: Var, eff: Effect, used: &mut Vec<Var>| {
            if !used.contains(&var) {
                used.push(var);
                stores.push(eff);
            }
            let mut m = serde_json::Map::new();
            m.insert("Var".into(), J::Number(var.into()));
            J::Object(m)
        };
        match v {
            J::String(s) => {
                let sel = |sel: Sel| Effect::Store { var: 0, sel };
                let (var, eff) = match s.as_str() {
                    "This" => (CAPTURE_BASE, sel(Sel::This)),
                    "TriggerObject" => (CAPTURE_BASE + 1, sel(Sel::TriggerObject)),
                    "TriggerLki" => (CAPTURE_BASE + 2, sel(Sel::TriggerLki)),
                    "TriggerOtherObject" => (CAPTURE_BASE + 3, sel(Sel::TriggerOtherObject)),
                    "TriggerSpell" => (CAPTURE_BASE + 4, sel(Sel::TriggerSpell)),
                    "TriggerPlayer" => (CAPTURE_BASE + 5, sel(Sel::TriggerPlayer)),
                    "EventAmount" => (
                        CAPTURE_BASE + 6,
                        Effect::StoreValue {
                            var: 0,
                            value: Value::EventAmount,
                        },
                    ),
                    _ => return J::String(s),
                };
                let eff = match eff {
                    Effect::Store { sel, .. } => Effect::Store { var, sel },
                    Effect::StoreValue { value, .. } => Effect::StoreValue { var, value },
                    other => other,
                };
                store(var, eff, used)
            }
            // An ability the instruction creates or grants: its own object and targets
            // (CR 113.7, 111.3).
            J::Object(m) if m.contains_key("uid") && m.contains_key("kind") => J::Object(m),
            J::Object(m) => {
                if m.len() == 1 {
                    if let Some(J::Number(n)) = m.get("Target") {
                        let slot = n.as_u64().unwrap_or(0) as u8;
                        let var = CAPTURE_BASE + 10 + slot as Var;
                        return store(
                            var,
                            Effect::Store {
                                var,
                                sel: Sel::Target(slot),
                            },
                            used,
                        );
                    }
                }
                J::Object(
                    m.into_iter()
                        .map(|(k, v)| (k, walk(v, used, stores)))
                        .collect(),
                )
            }
            J::Array(a) => J::Array(a.into_iter().map(|x| walk(x, used, stores)).collect()),
            other => other,
        }
    }
    let e = &guard_own_sacrifices(e)?;
    let json = serde_json::to_value(e).ok()?;
    let rewritten = walk(json, &mut used, &mut stores);
    // A reference that isn't a selection (e.g. a player relation in a filter) can't be
    // captured: deserialization fails and the text stays unsupported.
    let effect: Effect = serde_json::from_value(rewritten).ok()?;
    Some((stores, effect))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_time_after_an_event_belongs_to_what_the_event_triggers() {
        for l in [
            "draw a card at the beginning of the next end step",
            "return ~ to its owner's hand at end of combat",
            "at the beginning of your next upkeep, draw a card",
        ] {
            assert!(split_delay(l).is_some(), "{l}");
        }
        for l in [
            "when it dies this turn, draw a card at the beginning of the next end step",
            "whenever a creature dies this turn, draw a card at the beginning of the next end step",
            "until end of turn, whenever a creature dies, draw a card at the beginning of the next end step",
            "this turn, whenever a creature attacks, draw a card at end of combat",
        ] {
            assert!(split_delay(l).is_none(), "{l}");
        }
    }

    #[test]
    fn captures_targets_and_event() {
        let e = Effect::Seq(vec![
            Effect::Draw {
                who: PlayerRef::Target(0),
                n: Value::EventAmount,
            },
            Effect::SacrificeObjects { what: Sel::This },
        ]);
        let (stores, out) = capture(&e).unwrap();
        assert_eq!(stores.len(), 3);
        let s = format!("{out:?}");
        assert!(s.contains("Var(210)") && s.contains("Var(206)") && s.contains("Var(200)"));
        // A player relation in a filter is captured as the players stored then.
        let e = Effect::Destroy {
            what: Sel::All(Filter::ControlledBy(PlayerRel::TriggerPlayer)),
            no_regen: false,
        };
        let (stores, out) = capture(&e).unwrap();
        assert_eq!(stores.len(), 1);
        assert!(format!("{out:?}").contains("ControlledBy(Var(205))"));
    }
}
