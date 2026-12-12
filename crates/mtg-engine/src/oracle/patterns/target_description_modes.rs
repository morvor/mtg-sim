//! "Choose up to two. Return those cards from your graveyard to your hand. • Target
//! artifact card. • Target creature card. • Target enchantment card. • Target land card."
//! (Call Damage Control; CR 700.2): modes that are only target descriptions, for one
//! instruction stated once before them. "Those cards" are the chosen modes' targets: each
//! chosen mode adds its target to [`MODE_TARGETS`], and the instruction, the body's effect
//! (performed after the chosen modes, `Game::exec_chosen`), is carried out once for all of
//! them, as one action (CR 608.2c, 608.2f): returning two cards is one event, as the text
//! says, not one per mode ("Whenever one or more cards leave your graveyard" triggers once).
//! The modes are parsed from the instruction stated about each one ("Return target artifact
//! card from your graveyard to your hand"), which is also how the renderer words them.

use super::AbilityPattern;
use crate::ability::*;
use crate::oracle::CompileContext;

/// The targets of the chosen modes, gathered as the modes are performed ("those cards").
pub const MODE_TARGETS: Var = vars::USER + 52101;

/// A mode's effect: add its target to [`MODE_TARGETS`].
fn gather_target() -> Effect {
    Effect::Store {
        var: MODE_TARGETS,
        sel: Sel::Union(vec![Sel::Var(MODE_TARGETS), Sel::Target(0)]),
    }
}

/// Whether `e` is a mode's effect made by [`gather_target`].
pub(crate) fn is_gather_target(e: &Effect) -> bool {
    matches!(e, Effect::Store { var, sel: Sel::Union(v) }
        if *var == MODE_TARGETS
            && matches!(v.as_slice(), [Sel::Var(a), Sel::Target(0)] if *a == MODE_TARGETS))
}

/// The modes worded as the instruction about each one's target, as they were parsed: what
/// a body of target-description modes renders as.
pub(crate) fn instruction_modes(b: &Body) -> Option<Modal> {
    let m = b.modal.as_ref()?;
    if m.modes.is_empty() || !m.modes.iter().all(|x| is_gather_target(&x.effect)) {
        return None;
    }
    let one =
        super::delayed_grammar::replace_sel(&b.effect, &Sel::Var(MODE_TARGETS), &Sel::Target(0))?;
    let mut m = m.clone();
    for mode in &mut m.modes {
        mode.effect = one.clone();
    }
    Some(m)
}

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
    if m.modes.len() != bullets.len()
        || m.modes.iter().any(|x| x.targets.len() != 1)
        || !matches!(body.effect, Effect::Noop)
    {
        return None;
    }
    // The instruction about "those cards": the same in every mode once its target is
    // replaced by the gathered targets.
    let gathered = Sel::Var(MODE_TARGETS);
    let shared =
        super::delayed_grammar::replace_sel(&m.modes[0].effect, &Sel::Target(0), &gathered)?;
    let shape = |e: &Effect| serde_json::to_string(e).ok();
    for mode in &m.modes {
        let e = super::delayed_grammar::replace_sel(&mode.effect, &Sel::Target(0), &gathered)?;
        if shape(&e).is_none() || shape(&e) != shape(&shared) {
            return None;
        }
    }
    let mut kind = a.kind.clone();
    let body = match &mut kind {
        AbilityKind::Spell(s) => &mut s.body,
        AbilityKind::Activated(x) => &mut x.body,
        AbilityKind::Triggered(t) => &mut t.body,
        _ => return None,
    };
    let modal = body.modal.as_mut()?;
    for mode in &mut modal.modes {
        mode.effect = gather_target();
    }
    body.effect = shared;
    Some(vec![AbilityDef::new(kind, block)])
}

inventory::submit! { AbilityPattern { name: "choose N. [instruction about those cards]. • Target [object]. ...", priority: 50, parse: target_description_modes } }
