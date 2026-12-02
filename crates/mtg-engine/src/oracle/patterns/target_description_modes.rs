//! "Choose up to two. Return those cards from your graveyard to your hand. • Target
//! artifact card. • Target creature card. • Target enchantment card. • Target land card."
//! (Call Damage Control; CR 700.2): modes that are only target descriptions, for one
//! instruction stated once before them. Each chosen mode is that instruction about its own
//! target ("those cards" are the chosen modes' targets), so it is the modal ability
//! "Choose up to two — • Return target artifact card from your graveyard to your hand. •
//! ...".

use super::AbilityPattern;
use crate::ability::*;
use crate::oracle::CompileContext;

/// The plural pronouns the shared instruction may use for the modes' targets.
const PRONOUNS: [&str; 4] = ["those cards", "those creatures", "those permanents", "them"];

fn target_description_modes(block: &str, ctx: &CompileContext) -> Option<Vec<Ability>> {
    let mut lines = block.lines();
    let head = lines.next()?;
    let bullets: Vec<&str> = lines.collect();
    if bullets.len() < 2 {
        return None;
    }
    // "Choose up to two. [instruction]."
    let (header, instruction) = head.split_once(". ")?;
    if !header.to_lowercase().starts_with("choose ") || instruction.contains(". ") {
        return None;
    }
    let lower = instruction.to_lowercase();
    let word_at = |i: usize, len: usize| {
        let before = lower[..i].chars().next_back();
        let after = lower[i + len..].chars().next();
        !before.is_some_and(char::is_alphanumeric) && !after.is_some_and(char::is_alphanumeric)
    };
    let (at, pronoun) = PRONOUNS.iter().find_map(|p| {
        lower
            .match_indices(p)
            .find(|(i, _)| word_at(*i, p.len()))
            .map(|(i, _)| (i, *p))
    })?;
    let mut modes = Vec::new();
    for b in &bullets {
        let t = b.strip_prefix("• ")?.trim().strip_suffix('.')?;
        // Only a target description: "Target artifact card".
        let rest = t.strip_prefix("Target ")?;
        if rest.contains(['.', ',']) || rest.contains(" and ") {
            return None;
        }
        let target = format!("target {rest}");
        modes.push(format!(
            "• {}{}{}",
            &instruction[..at],
            target,
            &instruction[at + pronoun.len()..]
        ));
    }
    let rewritten = format!("{header} —\n{}", modes.join("\n"));
    let parsed = crate::oracle::parse_ability(&rewritten, ctx)?;
    let [a] = parsed.as_slice() else { return None };
    let body = match &a.kind {
        AbilityKind::Spell(s) => &s.body,
        AbilityKind::Activated(x) => &x.body,
        AbilityKind::Triggered(t) => &t.body,
        _ => return None,
    };
    let m = body.modal.as_ref()?;
    if m.modes.len() != bullets.len() || m.modes.iter().any(|x| x.targets.len() != 1) {
        return None;
    }
    Some(vec![AbilityDef::new(a.kind.clone(), block)])
}

inventory::submit! { AbilityPattern { name: "choose N. [instruction about those cards]. • Target [object]. ...", priority: 50, parse: target_description_modes } }
