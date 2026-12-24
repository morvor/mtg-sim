//! What "it" is after an intervening "if" about the source, when the trigger event has an
//! object of its own:
//!
//! * "Whenever a creature dies, if ~ isn't a creature, put a charge counter on it."
//!   (Sarcophagus, Ship of the Dead): the source, the object named last. "That creature" is
//!   still the trigger event's object, even after such an "it" ("put a charge counter on
//!   it. Exile that card.").
//! * "..., if ~ is untapped, that creature gets -1/-0 until end of turn. Tap it.": the
//!   trigger event's object, which "that [noun]" named after the condition did.
//! * "..., if ~ is untapped, its controller loses 1 life.", "~ fights it", "counter it":
//!   the trigger event's object, because it can't be the source. The source's controller is
//!   "you", and it wouldn't fight, copy or damage itself ("itself"), nor be countered or put
//!   onto the battlefield while it's there.

use crate::ability::*;
use crate::oracle::effects::parse_trigger_body;
use crate::oracle::phrases::head_noun;
use crate::oracle::CompileContext;
use serde_json::Value as J;

/// How an effect first refers to an object that was named before it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum First {
    /// "It", "its", "him": the object named last.
    Pronoun,
    /// "That creature", "that spell", "its controller": the trigger event's object.
    EventObject,
    /// Not at all (or only after a target, which later pronouns are about).
    Nothing,
}

/// Whether the trigger event has an object of its own, other than the source.
pub(crate) fn is_event_object(it: &Sel) -> bool {
    matches!(it, Sel::TriggerObject | Sel::TriggerLki | Sel::TriggerSpell)
}

/// Whether an intervening "if" is about the source: "~ is untapped", "~'s power is 4 or
/// greater", "there are three or more charge counters on ~".
pub(crate) fn about_the_source(c: &str) -> bool {
    c.starts_with("~ ") || c.starts_with("~'s ") || {
        (c.starts_with("there are ") || c.starts_with("there is ")) && c.ends_with(" on ~")
    }
}

/// The lowercase words of the effect outside quotation marks, each with where it starts and
/// ends ("it's" is "it" and "s").
fn words(l: &str) -> Vec<(usize, usize, &str)> {
    let mut out = Vec::new();
    let (mut quoted, mut start) = (false, None);
    for (i, c) in l.char_indices().chain([(l.len(), ' ')]) {
        if c.is_alphanumeric() || c == '-' || c == '~' {
            start = start.or(Some(i));
            continue;
        }
        if let Some(s) = start.take().filter(|_| !quoted) {
            out.push((s, i, &l[s..i]));
        }
        quoted ^= c == '"';
    }
    out
}

/// Whether an "it" followed by `after` stands for no object: "it's your turn", "it becomes
/// night".
fn is_impersonal(after: &str) -> bool {
    [
        "'s your turn",
        "'s not your turn",
        " isn't your turn",
        "'s an opponent's turn",
        "'s that player's turn",
        "'s day",
        "'s night",
        "'s neither day",
        " becomes day",
        " becomes night",
    ]
    .iter()
    .any(|p| after.starts_with(p))
}

/// How the effect `eff` (without the condition) first refers to an object named before it.
pub(crate) fn first_reference(eff: &str) -> First {
    let l = eff.to_lowercase();
    let ws = words(&l);
    let mut first = First::Nothing;
    for (k, &(start, stop, w)) in ws.iter().enumerate() {
        let next = ws.get(k + 1).map_or("", |x| x.2);
        match w {
            // From here on, pronouns are about the target.
            "target" => return first,
            "that" if head_noun(next).is_some() || next == "ability" => {
                return match first {
                    First::Nothing => First::EventObject,
                    f => f,
                }
            }
            // The source's controller is "you".
            "its" if next == "controller" => return First::EventObject,
            // "Attach ~ to it": not to itself.
            "it" if l[..start].ends_with("attach ~ to ") => return First::EventObject,
            "it" if is_impersonal(&l[stop..]) => {}
            "it" | "its" | "he" | "she" | "him" | "her" | "his" => first = First::Pronoun,
            _ => {}
        }
    }
    first
}

/// The phrases "that [noun]" of the effect that name the trigger event's object where "it"
/// is the source: those whose noun the effect hasn't used before ("put a charge counter on
/// it. Exile that card." but not "untap it and exile the top card of your library. You may
/// play that card.").
fn that_phrases(eff: &str, object: &Sel) -> Vec<(String, Sel)> {
    let l = eff.to_lowercase();
    let ws = words(&l);
    let mut out: Vec<(String, Sel)> = Vec::new();
    for (k, pair) in ws.windows(2).enumerate() {
        let noun = pair[1].2;
        let used = ws[..k]
            .iter()
            .any(|(_, _, w)| w.strip_suffix('s').unwrap_or(w) == noun);
        let phrase = format!("that {noun}");
        if pair[0].2 == "that"
            && head_noun(noun).is_some()
            && (!used || out.iter().any(|(p, _)| *p == phrase))
        {
            out.push((phrase, object.clone()));
        }
    }
    out
}

/// Whether the body, read with "it" as the source, does something that can't be meant of it.
/// `in_play`: the condition has the source on the battlefield.
fn not_about_the_source(body: &Body, eff: &str, in_play: bool) -> bool {
    let Ok(j) = serde_json::to_value(body) else {
        return true;
    };
    let l = eff.to_lowercase();
    let reflexive = l.contains("itself");
    let its_controller = ["its controller", "his controller", "her controller"]
        .iter()
        .any(|p| l.contains(p));
    let exiled_first = j.to_string().contains("\"Exile\"");
    fn walk(v: &J, by_another: bool, bad: &dyn Fn(&str, &J, bool) -> bool) -> bool {
        match v {
            J::Object(m) => m
                .iter()
                .any(|(k, x)| bad(k, x, by_another) || walk(x, by_another || k == "AsPlayer", bad)),
            J::Array(a) => a.iter().any(|x| walk(x, by_another, bad)),
            _ => false,
        }
    }
    walk(&j, false, &|k, x, by_another| {
        let this = |f: &str| x.get(f).is_some_and(|y| y == "This");
        match k {
            "ControllerOf" => x == "This" && its_controller,
            "CounterSpell" | "CopySpell" | "CastCard" | "PlayCard" => this("what"),
            "Fight" => this("a") && this("b"),
            "Attach" => this("what") && this("to"),
            "BecomeCopy" | "BecomeCopyExcept" => this("what") && this("of"),
            "MoveCounters" => this("from") && this("to"),
            "DealDamage" => this("source") && this("to") && !reflexive,
            "GainControl" => {
                this("what") && x.get("who").is_some_and(|y| y == "You") && !by_another
            }
            "Move" => {
                let to = serde_json::to_value(ZoneKind::Battlefield).ok();
                in_play && !exiled_first && this("what") && x["to"].get("zone") == to.as_ref()
            }
            _ => false,
        }
    })
}

/// Whether the body does something to the trigger event's object that only a permanent on
/// the battlefield allows, when that object is a spell or has left the battlefield
/// ("Whenever a creature dies, ... put a +1/+1 counter on it"): the text means another
/// object, or isn't understood.
fn needs_a_permanent(body: &Body) -> bool {
    fn walk(v: &J) -> bool {
        match v {
            J::Object(m) => m.iter().any(|(k, x)| {
                let gone = |f: &str| {
                    x.get(f)
                        .is_some_and(|y| y == "TriggerLki" || y == "TriggerSpell")
                };
                (matches!(
                    k.as_str(),
                    "AddCounters" | "Tap" | "Untap" | "SacrificeObjects"
                ) && gone("what"))
                    || walk(x)
            }),
            J::Array(a) => a.iter().any(walk),
            _ => false,
        }
    }
    serde_json::to_value(body).is_ok_and(|j| walk(&j))
}

/// The body `eff` of the triggered ability, with what "it" was read as. `event_object`: the
/// trigger event's object, when a condition about the source made `it` the source.
pub(crate) fn parse_body(
    eff: &str,
    ctx: &CompileContext,
    trigger: &TriggerCond,
    it: Sel,
    event_object: Option<Sel>,
    it_player: PlayerRef,
    in_play: bool,
) -> Option<(Body, Sel)> {
    use super::trigger_grammar_combat_cast::{name_also, name_referents};
    let parse = |it: Sel, also: Vec<(String, Sel)>| {
        // Phrases the trigger event names ("the blocking creature", "that Archer").
        let named = name_referents(trigger);
        name_also(also);
        let body = parse_trigger_body(eff, ctx, it.clone(), it_player.clone());
        drop(named);
        body.map(|b| (b, it))
    };
    let read = match event_object {
        None => parse(it, vec![])?,
        Some(object) => {
            let source = parse(it, that_phrases(eff, &object))?;
            if not_about_the_source(&source.0, eff, in_play) {
                parse(object, vec![])?
            } else {
                source
            }
        }
    };
    (!needs_a_permanent(&read.0)).then_some(read)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_an_effect_refers_to_first() {
        for (eff, first) in [
            (
                "put a charge counter on it. Exile that card.",
                First::Pronoun,
            ),
            (
                "exile that card and put a charge counter on it.",
                First::EventObject,
            ),
            ("untap him.", First::Pronoun),
            ("its controller loses 1 life.", First::EventObject),
            (
                "tap it. It doesn't untap during its controller's next untap step.",
                First::EventObject,
            ),
            (
                "tap it and destroy target creature. Its controller loses 1 life.",
                First::Pronoun,
            ),
            ("draw a card. If it's your turn, scry 1.", First::Nothing),
            ("create a token with \"{T}: Untap it.\"", First::Nothing),
            (
                "each creature that player controls gets -1/-1.",
                First::Nothing,
            ),
        ] {
            assert_eq!(first_reference(eff), first, "{eff}");
        }
    }

    #[test]
    fn that_noun_is_the_event_object_unless_the_effect_named_one() {
        let named = |eff| {
            that_phrases(eff, &Sel::TriggerLki)
                .into_iter()
                .map(|(p, _)| p)
                .collect::<Vec<_>>()
        };
        assert_eq!(
            named("Put a charge counter on it. Exile that card."),
            ["that card"]
        );
        assert!(
            named("Untap it and exile the top card of your library. You may play that card.")
                .is_empty()
        );
        assert!(named("Untap it. That player loses 1 life.").is_empty());
    }
}
