//! An instant's or sorcery's ability-word paragraph that refers back to what its earlier
//! paragraphs did:
//!
//! "Target creature gets +2/+2 until end of turn.
//! Addendum — If you cast this spell during your main phase, that creature gains flying
//! until end of turn."
//!
//! All of a spell's text is its spell ability, followed in order as it resolves (CR 113.3a,
//! 608.2c), and the ability word has no rules meaning (CR 207.2c): "that creature" is the
//! creature targeted in the first paragraph. Parsed as a separate paragraph it would have
//! no antecedent, so such a paragraph is joined to the plain paragraphs before it and the
//! whole text is parsed as one set of instructions.
//!
//! Only a one-sentence "If [condition], [effect]." paragraph that names an earlier object
//! or player ("that creature", "that player", "those creatures", "each other creature", ...)
//! is joined.

use super::BlockGroupPattern;
use crate::oracle::{keywords, statics, strip_ability_word, CompileContext};

/// Phrases that in a spell's text can only refer to an object or player an earlier
/// instruction mentioned.
const BACK_REFERENCES: &[&str] = &[
    "that creature",
    "that creature's",
    "that player",
    "that player's",
    "that permanent",
    "that land",
    "that spell",
    "that spell's",
    "those creatures",
    // "Search your library for a basic land card, ... Morbid — You may put that card onto
    // the battlefield instead of putting it into your hand if ..." (Caravan Vigil).
    "that card",
    // "Regenerate target creature. ... Spell mastery — If ..., also regenerate each other
    // creature you control." (Dark Dabbling): other than the target, since the spell itself
    // is no creature (`effects::other_than_sole_target`).
    "each other creature",
    // "Counter target instant or sorcery spell ... Spell mastery — If ..., you may copy
    // the spell countered this way." (Psychic Rebuttal).
    "the spell countered this way",
];

fn refers_back(effect: &str) -> bool {
    let words: Vec<&str> = effect
        .split(|c: char| c.is_whitespace() || matches!(c, ',' | '.'))
        .filter(|w| !w.is_empty())
        .collect();
    BACK_REFERENCES.iter().any(|p| {
        let p: Vec<&str> = p.split(' ').collect();
        words.windows(p.len()).any(|w| w == p.as_slice())
    })
}

/// "If [condition], [effect]." as one sentence, with an effect that refers back. An effect
/// that replaces an earlier instruction refers back by its "instead": "If [condition],
/// instead [effect].", "If [condition], [effect] instead.", and "[Effect] instead if
/// [condition]."; also "[Effect that refers back] if [condition]."
fn is_followup(text: &str) -> bool {
    let Some(body) = text.strip_suffix('.') else {
        return false;
    };
    // "... instead destroy that creature. It can't be regenerated.": a rider about the
    // instruction before it (CR 701.19c) belongs to the same sentence's instruction.
    let body = ["It", "They", "Creatures destroyed this way", "The creature"]
        .iter()
        .find_map(|s| body.strip_suffix(&format!(". {s} can't be regenerated")))
        .unwrap_or(body);
    // "... you may copy the spell countered this way. You may choose new targets for the
    // copy.": a rider about the copy (CR 707.10c).
    let body = body
        .strip_suffix(". You may choose new targets for the copy")
        .unwrap_or(body);
    if body.contains(". ") || body.contains('"') {
        return false;
    }
    if !body.starts_with("If ") {
        // "That creature also gains trample until end of turn if you control a creature
        // with power 4 or greater." (Temur Battle Rage): a trailing condition.
        return body.split_once(" instead if ").is_some_and(|(e, c)| {
            !e.is_empty() && !c.is_empty() && !e.contains(", ") && !c.contains(", ")
        }) || body.split_once(" if ").is_some_and(|(e, c)| {
            !c.is_empty()
                && !e.contains(", ")
                && !c.contains(", ")
                && refers_back(&e.to_lowercase())
        });
    }
    let Some((_, effect)) = body.split_once(", ") else {
        return false;
    };
    let effect = effect.to_lowercase();
    effect.starts_with("instead ") || effect.ends_with(" instead") || refers_back(&effect)
}

/// A paragraph of plain instructions: no ability word, keyword, cost, trigger, modes, or
/// static ability of the spell itself.
fn is_plain(text: &str, ctx: &CompileContext) -> bool {
    let lower = text.to_lowercase();
    strip_ability_word(text) == text
        && !text.contains('\n')
        && !text.contains(':')
        && !text.contains(" — ")
        && text.ends_with('.')
        && !["when ", "whenever ", "at ", "choose ", "•"]
            .iter()
            .any(|p| lower.starts_with(p))
        && keywords::parse_keyword_line(text, ctx).is_none()
        && statics::parse_spell_static(text, ctx).is_none()
}

fn join_followups(blocks: Vec<String>, ctx: &CompileContext) -> Vec<String> {
    if !ctx.is_spell() {
        return blocks;
    }
    let mut out: Vec<String> = Vec::new();
    // How many of the last paragraphs in `out` are plain instructions.
    let mut plain = 0usize;
    for b in blocks {
        let rest = strip_ability_word(&b);
        if plain > 0 && rest.len() < b.len() && is_followup(rest) {
            let start = out.len() - plain;
            let mut joined: Vec<String> = out.drain(start..).collect();
            joined.push(rest.to_string());
            out.push(joined.join(" "));
            plain = 1;
            continue;
        }
        plain = if is_plain(&b, ctx) { plain + 1 } else { 0 };
        out.push(b);
    }
    out
}

inventory::submit! { BlockGroupPattern { name: "r113 spell ability-word follow-up", priority: 90, group: join_followups } }
