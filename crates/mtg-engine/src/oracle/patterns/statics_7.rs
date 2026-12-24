//! Static, trigger and effect forms of the seventh round of card texts:
//!
//! - "Whenever a creature blocks ~, that creature gets ..." (Extraction Integrant): once for
//!   each creature that blocks it, but not one put onto the battlefield blocking it, which
//!   never "blocked" (CR 509.3b, 509.4);
//! - "For every seven Foods you control, Squirrels you control get +3/+3." (Meatsqueak): the
//!   "... for every seven ..." static with the count written first;
//! - "Creature spells you control and creature cards you own in any zone other than the
//!   battlefield or the stack get +3/+3." (The Muckslinger Gang): power and toughness of
//!   objects that aren't on the battlefield (CR 611.3a, 613.4c);
//! - "You can't sacrifice Treasure tokens." (Quark, CR 101.2, 701.21a);
//! - "Creatures they control can't attack Jaces you control this turn." (Jace): a
//!   restriction on what may be attacked (CR 508.1c);
//! - "For as long as ~ remains tapped, if a triggered ability of that creature triggers,
//!   that ability triggers an additional time." (Lwaxana Troi, CR 603.2d, 611.2b);
//! - "If [a creature] would be destroyed, instead remove all +1/+1 counters from it and all
//!   damage already dealt to it is healed." (Dr. McCoy, CR 614.1a, 701.69a);
//! - "If a creature you control would enter while [condition], instead it enters tapped and
//!   attacking." (Kira Nerys, CR 508.4, 614.1c);
//! - "Each nontoken creature you control that wasn't cast from your hand enters with two
//!   additional +1/+1 counters on it." (Venser, CR 614.1c);
//! - "You may have ~ enter as a copy of [object]. If you do, it enters with additional
//!   counters on it equal to the same number and kinds of counters the copied permanent has
//!   on it." (Dominion Saboteur, CR 707.9e).

use super::{AbilityPattern, EffectPattern, StaticPattern, TriggerPattern};
use crate::ability::*;
use crate::oracle::effects::{object_ref, parse_body_with_it, Builder};
use crate::oracle::patterns::statics::whole_object_phrase;
use crate::oracle::phrases::{end, parse_object_phrase};
use crate::oracle::CompileContext;

fn static_ability(s: StaticAbility, text: &str) -> Vec<Ability> {
    vec![AbilityDef::new(AbilityKind::Static(s), text)]
}

fn replacement(
    event: ReplacementEvent,
    action: ReplacementAction,
    optional: bool,
) -> StaticAbility {
    StaticAbility::new(StaticEffect::Replacement(ReplacementDef {
        event,
        action,
        self_replacement: false,
        optional,
    }))
}

// ---------------------------------------------------------------------------------------
// Triggers
// ---------------------------------------------------------------------------------------

/// "[a creature] blocks ~" (CR 509.3b): about the creature that blocks, so it isn't "~
/// becomes blocked by [a creature]" (CR 509.3d), which a creature put onto the battlefield
/// blocking ~ triggers too. "That creature" is the blocker, the event's other object.
fn blocks_this(r: &str) -> Option<(TriggerCond, Sel, PlayerRef)> {
    let subj = super::triggers::parse_subject(end(r).strip_suffix(" blocks ~")?)?;
    if subj.one_or_more || subj.self_only {
        return None;
    }
    Some((
        TriggerCond::BlocksCreature {
            blocker: subj.filter,
            attacker: Filter::Source,
        },
        Sel::TriggerOtherObject,
        PlayerRef::ControllerOf(Box::new(Sel::TriggerOtherObject)),
    ))
}

inventory::submit! { TriggerPattern { name: "statics 7: [a creature] blocks ~", priority: 100, parse: blocks_this } }

// ---------------------------------------------------------------------------------------
// Continuous effects
// ---------------------------------------------------------------------------------------

/// "For every seven Foods you control, [objects] get +3/+3": the same static with the count
/// at its end.
fn for_every_first(l: &str, text: &str, ctx: &CompileContext) -> Option<Vec<Ability>> {
    let (count, rest) = end(l).strip_prefix("for every ")?.split_once(", ")?;
    if rest.contains(" for every ") || rest.contains(" for each ") {
        return None;
    }
    crate::oracle_ext::parse_static_ext(&format!("{rest} for every {count}"), text, ctx)
}

inventory::submit! { StaticPattern { name: "statics 7: for every N [things], [objects] get +N/+N", priority: 100, parse: for_every_first } }

const ELSEWHERE: &str = " in any zone other than the battlefield or the stack";

/// "Creature spells you control and creature cards you own in any zone other than the
/// battlefield or the stack get +N/+N". Outside the game isn't a zone (CR 400.11).
fn power_and_toughness_elsewhere(
    l: &str,
    text: &str,
    ctx: &CompileContext,
) -> Option<Vec<Ability>> {
    if !ctx.is_permanent() {
        return None;
    }
    let (subj, pt) = end(l).split_once(" get ")?;
    let (spells, cards) = subj.strip_suffix(ELSEWHERE)?.split_once(" and ")?;
    let (spells, true) = whole_object_phrase(spells)? else {
        return None;
    };
    if spells.zone() != Some(ZoneKind::Stack) {
        return None;
    }
    let (cards, true) = whole_object_phrase(cards)? else {
        return None;
    };
    // Cards have owners, not controllers, outside the battlefield and the stack (CR 109.4).
    let has = |x: fn(&Filter) -> bool| matches!(&cards, Filter::And(v) if v.iter().any(x));
    if cards.zone().is_some()
        || !has(|x| matches!(x, Filter::Card))
        || !has(|x| matches!(x, Filter::OwnedBy(_)))
    {
        return None;
    }
    let mut alts = vec![spells];
    for z in super::statics_other_zones::NOT_ON_BATTLEFIELD {
        if z != ZoneKind::Stack {
            alts.push(Filter::and(vec![cards.clone(), Filter::InZone(z)]));
        }
    }
    // The amount as for a permanent.
    let sample = crate::oracle::statics::parse_static(&format!("~ gets {pt}"), ctx)?;
    let [a] = sample.as_slice() else {
        return None;
    };
    let AbilityKind::Static(StaticAbility {
        effect: StaticEffect::Continuous { mods, .. },
        condition: None,
        ..
    }) = &a.kind
    else {
        return None;
    };
    if !matches!(
        mods.as_slice(),
        [Modification::ModifyPT(Value::Const(_), Value::Const(_))]
    ) {
        return None;
    }
    Some(static_ability(
        StaticAbility::new(StaticEffect::Continuous {
            affected: Filter::Or(alts),
            mods: mods.clone(),
        }),
        text,
    ))
}

inventory::submit! { StaticPattern { name: "statics 7: [spells] and [cards] in any zone other than the battlefield or the stack get +N/+N", priority: 45, parse: power_and_toughness_elsewhere } }

// ---------------------------------------------------------------------------------------
// Restrictions
// ---------------------------------------------------------------------------------------

/// "You can't sacrifice Treasure tokens.": a player sacrifices only permanents they control
/// (CR 701.21a), so it's about yours.
fn you_cant_sacrifice(l: &str, text: &str, ctx: &CompileContext) -> Option<Vec<Ability>> {
    if !ctx.is_permanent() {
        return None;
    }
    let (f, true) = whole_object_phrase(end(l).strip_prefix("you can't sacrifice ")?)? else {
        return None;
    };
    if f.zone().is_some_and(|z| z != ZoneKind::Battlefield) {
        return None;
    }
    Some(static_ability(
        StaticAbility::new(StaticEffect::Restriction(Restriction::CantBeSacrificed(
            Filter::and(vec![f, Filter::ControlledBy(PlayerRel::You)]),
        ))),
        text,
    ))
}

inventory::submit! { StaticPattern { name: "statics 7: you can't sacrifice [objects]", priority: 100, parse: you_cant_sacrifice } }

/// "Creatures they control can't attack Jaces you control this turn.": the planeswalkers or
/// battles named can't be attacked by those creatures, whenever they came under that
/// player's control (CR 611.2c: the effect doesn't change their characteristics).
fn cant_attack_your(l: &str, b: &mut Builder) -> Option<Effect> {
    let r = end(l.trim())
        .strip_prefix("creatures they control can't attack ")?
        .strip_suffix(" this turn")?;
    let (what, true) = whole_object_phrase(r)? else {
        return None;
    };
    // Not "players" or "you": only permanents, and only yours.
    let yours = |f: &Filter| match f {
        Filter::And(v) => v
            .iter()
            .any(|x| matches!(x, Filter::ControlledBy(PlayerRel::You))),
        _ => false,
    };
    if !yours(&what) || what.zone().is_some_and(|z| z != ZoneKind::Battlefield) {
        return None;
    }
    let who = b.it_player.clone();
    if super::oracle_hardening_referents::is_no_player_referent(&who)
        || matches!(who, PlayerRef::You)
    {
        return None;
    }
    Some(Effect::AddRestriction {
        restriction: Restriction::CantAttackPermanents {
            attackers: Filter::and(vec![
                Filter::creature(),
                Filter::ControlledByPlayer(Box::new(who)),
            ]),
            what,
        },
        duration: Duration::EndOfTurn,
    })
}

inventory::submit! { EffectPattern { name: "statics 7: creatures they control can't attack [permanents] you control this turn", priority: 100, parse: cant_attack_your } }

// ---------------------------------------------------------------------------------------
// Triggered abilities triggering again
// ---------------------------------------------------------------------------------------

/// "For as long as ~ remains tapped, if a triggered ability of that creature triggers, that
/// ability triggers an additional time." (CR 603.2d): for the object the effect names, as
/// it begins, whoever controls it later.
fn triggers_again_for_a_duration(l: &str, b: &mut Builder) -> Option<Effect> {
    let (duration, r) = [
        (
            "for as long as ~ remains tapped, ",
            crate::untap_choice::remains_tapped(false),
        ),
        ("until end of turn, ", Duration::EndOfTurn),
    ]
    .into_iter()
    .find_map(|(p, d)| end(l.trim()).strip_prefix(p).map(|r| (d, r)))?;
    let who = r
        .strip_prefix("if a triggered ability of ")?
        .strip_suffix(" triggers, that ability triggers an additional time")?;
    let n = b.targets.len();
    let (sel, tail) = object_ref(who, b)?;
    if !end(&tail).is_empty()
        || b.targets.len() != n
        || !matches!(sel, Sel::Target(_) | Sel::Var(_) | Sel::This)
    {
        b.targets.truncate(n);
        return None;
    }
    Some(Effect::AddPlayerEffect {
        who: PlayerRef::You,
        effect: PlayerModification::AdditionalTriggers(Filter::In(Box::new(sel))),
        duration,
    })
}

inventory::submit! { EffectPattern { name: "statics 7: [for a duration], if a triggered ability of [object] triggers, it triggers an additional time", priority: 85, parse: triggers_again_for_a_duration } }

// ---------------------------------------------------------------------------------------
// Replacement effects
// ---------------------------------------------------------------------------------------

/// "All damage already dealt to it is healed" (CR 701.69a).
fn all_damage_is_healed(l: &str, b: &mut Builder) -> Option<Effect> {
    let who = end(l.trim())
        .strip_prefix("all damage already dealt to ")?
        .strip_suffix(" is healed")?;
    let n = b.targets.len();
    let (what, tail) = object_ref(who, b)?;
    if !end(&tail).is_empty() || b.targets.len() != n || matches!(what, Sel::None | Sel::All(_)) {
        b.targets.truncate(n);
        return None;
    }
    Some(Effect::KeywordAction {
        action: KeywordAction::Heal,
        who: PlayerRef::You,
        what,
        n: Value::c(-1),
    })
}

inventory::submit! { EffectPattern { name: "statics 7: all damage already dealt to [object] is healed", priority: 100, parse: all_damage_is_healed } }

/// "If another creature you control with a +1/+1 counter on it would be destroyed, instead
/// remove all +1/+1 counters from it and all damage already dealt to it is healed.": not
/// regeneration, so it isn't tapped or removed from combat.
fn would_be_destroyed_instead(l: &str, text: &str, ctx: &CompileContext) -> Option<Vec<Ability>> {
    if !ctx.is_permanent() {
        return None;
    }
    let (subj, rest) = end(l)
        .strip_prefix("if ")?
        .split_once(" would be destroyed, instead ")?;
    let (other, one) = match subj.strip_prefix("another ") {
        Some(r) => (true, r),
        None => (
            false,
            subj.strip_prefix("a ")
                .or_else(|| subj.strip_prefix("an "))?,
        ),
    };
    let (f, false, tail) = parse_object_phrase(one)? else {
        return None;
    };
    if !end(tail).is_empty() || f.zone().is_some_and(|z| z != ZoneKind::Battlefield) {
        return None;
    }
    // "..., instead you may ...": an effect its controller may leave unapplied, and then the
    // destruction happens (`replacement_grammar_zones.rs`).
    if rest.starts_with("you may ") {
        return None;
    }
    let f = if other {
        Filter::and(vec![Filter::Other, f])
    } else {
        f
    };
    let body = parse_body_with_it(rest, ctx, Sel::TriggerObject)?;
    if !body.targets.is_empty() || body.modal.is_some() {
        return None;
    }
    Some(static_ability(
        replacement(
            ReplacementEvent::Destroy(f),
            ReplacementAction::Instead(Box::new(body.effect)),
            false,
        ),
        text,
    ))
}

inventory::submit! { StaticPattern { name: "statics 7: if [a creature] would be destroyed, instead [effect]", priority: 190, parse: would_be_destroyed_instead } }

/// "If a creature you control would enter while you control an attacking creature, instead it
/// enters tapped and attacking." (CR 508.4: its controller chooses what it attacks unless
/// something else says).
fn enters_attacking_instead(l: &str, text: &str, ctx: &CompileContext) -> Option<Vec<Ability>> {
    if !ctx.is_permanent() {
        return None;
    }
    let (subj, cond) = end(l)
        .strip_prefix("if ")?
        .strip_suffix(", instead it enters tapped and attacking")?
        .split_once(" would enter while ")?;
    let one = subj
        .strip_prefix("a ")
        .or_else(|| subj.strip_prefix("an "))?;
    let (f, false, tail) = parse_object_phrase(one)? else {
        return None;
    };
    if !end(tail).is_empty() || f.zone().is_some_and(|z| z != ZoneKind::Battlefield) {
        return None;
    }
    let mut s = replacement(
        ReplacementEvent::EntersBattlefield(super::etb_choices_others::entering_filter(f)),
        ReplacementAction::EnterAttacking,
        false,
    );
    s.condition = Some(crate::oracle::statics::parse_condition(cond, ctx)?);
    Some(static_ability(s, text))
}

inventory::submit! { StaticPattern { name: "statics 7: if [a creature] would enter while [condition], instead it enters tapped and attacking", priority: 100, parse: enters_attacking_instead } }

const NOT_CAST_FROM_YOUR_HAND: &str = " that wasn't cast from your hand";

/// "Each nontoken creature you control that wasn't cast from your hand enters with two
/// additional +1/+1 counters on it.": also one that wasn't cast at all, or was cast from
/// another player's hand. The cards in your hand are those you own (CR 400.3), whoever casts
/// them from there (Silent-Blade Oni lets another player do so).
fn not_cast_from_hand_enters_with(
    l: &str,
    text: &str,
    ctx: &CompileContext,
) -> Option<Vec<Ability>> {
    if !ctx.is_permanent() {
        return None;
    }
    let (subj, rest) = end(l).strip_prefix("each ")?.split_once(" enters with ")?;
    let (f, false, tail) = parse_object_phrase(subj.strip_suffix(NOT_CAST_FROM_YOUR_HAND)?)? else {
        return None;
    };
    if !end(tail).is_empty() {
        return None;
    }
    let (kind, n) = super::etb_replacement_grammar::counters_on(rest)?;
    let from_your_hand = Condition::And(vec![
        Condition::CastFrom(ZoneKind::Hand),
        Condition::SelMatches(Sel::This, Filter::OwnedBy(PlayerRel::You)),
    ]);
    let action = ReplacementAction::AsEnters(Box::new(Effect::If {
        cond: Condition::Not(Box::new(from_your_hand)),
        then: Box::new(Effect::EnterWithCounters { kind, n }),
        otherwise: Box::new(Effect::Noop),
    }));
    Some(static_ability(
        replacement(
            ReplacementEvent::EntersBattlefield(super::etb_choices_others::entering_filter(f)),
            action,
            false,
        ),
        text,
    ))
}

inventory::submit! { StaticPattern { name: "statics 7: each [creature] that wasn't cast from your hand enters with counters", priority: 100, parse: not_cast_from_hand_enters_with } }

const SAME_COUNTERS: &str = "it enters with additional counters on it equal to the same number and kinds of counters the copied permanent has on it";

/// "You may have ~ enter as a copy of [object], except [exceptions]. If you do, it enters
/// with additional counters on it equal to the same number and kinds of counters the copied
/// permanent has on it.": counters the copy effect has it enter with (CR 707.9e).
fn copy_with_the_same_counters(block: &str, ctx: &CompileContext) -> Option<Vec<Ability>> {
    if !ctx.is_permanent() || !block.is_ascii() {
        return None;
    }
    let lower = block.to_lowercase();
    let (first, rest) = end(&lower).split_once(". if you do, ")?;
    if !first.starts_with("you may have ~ enter as a copy of ") || rest != SAME_COUNTERS {
        return None;
    }
    // (The parts of one ability have the same text: `replacement::ability_of`.)
    let mut out: Vec<Ability> = crate::oracle::parse_ability(&block[..first.len() + 1], ctx)?
        .iter()
        .map(|a| AbilityDef::new(a.kind.clone(), block))
        .collect();
    // (Counters are on a permanent: not a copy of a card in a graveyard.)
    let copies = |a: &Ability| {
        matches!(&a.kind, AbilityKind::Static(StaticAbility {
            effect: StaticEffect::Replacement(d),
            ..
        }) if matches!(&d.action, ReplacementAction::EnterAsCopy { filter, optional: true, .. }
            if filter.zone().is_none_or(|z| z == ZoneKind::Battlefield)))
    };
    if !out.iter().any(copies) {
        return None;
    }
    let extra = Effect::EnterCopyExtra {
        only_if: None,
        mods: vec![],
        effect: Box::new(Effect::EnterWithCounters {
            kind: EACH_KIND_ON_COPIED.into(),
            n: Value::c(1),
        }),
    };
    out.extend(static_ability(
        replacement(
            ReplacementEvent::EntersBattlefield(Filter::Source),
            ReplacementAction::AsEnters(Box::new(extra)),
            false,
        ),
        block,
    ));
    Some(out)
}

inventory::submit! { AbilityPattern { name: "statics 7: you may have ~ enter as a copy of [object]. If you do, it enters with the same counters", priority: 39, parse: copy_with_the_same_counters } }

/// "If you would create one or more tokens, you may create that many Clue tokens instead."
/// (Flitwing): their characteristics are entirely replaced; how the effect creates them
/// still applies.
fn may_create_that_many_instead(l: &str, text: &str, ctx: &CompileContext) -> Option<Vec<Ability>> {
    if !ctx.is_permanent() {
        return None;
    }
    let r = end(l)
        .strip_prefix("if you would create one or more tokens, you may create ")?
        .strip_suffix(" instead")?;
    if !r.starts_with("that many ") || r.contains(" or ") || r.contains(" and ") {
        return None;
    }
    let spec = super::token_replacements_2::token_desc(r)?;
    Some(static_ability(
        replacement(
            ReplacementEvent::CreateTokens(PlayerFilter::You),
            ReplacementAction::TokensInstead { spec },
            true,
        ),
        text,
    ))
}

inventory::submit! { StaticPattern { name: "statics 7: if you would create one or more tokens, you may create that many [tokens] instead", priority: 69, parse: may_create_that_many_instead } }

#[cfg(test)]
mod tests {
    use super::*;
    use crate::types::TypeLine;

    fn parses(l: &str) -> bool {
        let type_line = TypeLine::parse("Legendary Creature — Human");
        let ctx = CompileContext {
            card_name: "Test Card",
            full_name: "Test Card",
            type_line: &type_line,
            layout: crate::card::Layout::Normal,
            face_index: 0,
            keywords: &[],
            power: None,
            toughness: None,
        };
        crate::oracle_ext::parse_static_ext(l, l, &ctx).is_some()
    }

    #[test]
    fn blockers() {
        for (t, ok) in [
            ("a creature blocks ~", true),
            ("a creature with flying blocks ~", true),
            ("one or more creatures blocks ~", false),
            ("~ blocks ~", false),
        ] {
            assert_eq!(blocks_this(t).is_some(), ok, "{t}");
        }
        // Not "becomes blocked by" (CR 509.3b, 509.3d), and "that creature" is the blocker.
        assert!(matches!(
            blocks_this("a creature blocks ~"),
            Some((
                TriggerCond::BlocksCreature { attacker: Filter::Source, .. },
                Sel::TriggerOtherObject,
                PlayerRef::ControllerOf(who),
            )) if matches!(*who, Sel::TriggerOtherObject)
        ));
    }

    /// Whether the text compiles as an ability of a card of that type.
    fn compiles(type_line: &str, text: &str) -> bool {
        let type_line = TypeLine::parse(type_line);
        let ctx = CompileContext {
            card_name: "Test Card",
            full_name: "Test Card",
            type_line: &type_line,
            layout: crate::card::Layout::Normal,
            face_index: 0,
            keywords: &[],
            power: None,
            toughness: None,
        };
        crate::oracle::compile(text, &ctx).unsupported.is_empty()
    }

    #[test]
    fn instead_you_may() {
        // Declined, the event happens: the effect is optional, not what it does instead.
        for (l, may) in [
            (
                "If another creature you control would be destroyed, instead you may exile it.",
                true,
            ),
            (
                "If another creature you control would be destroyed, you may exile it instead.",
                true,
            ),
            (
                "If another creature you control would be destroyed, instead exile it.",
                false,
            ),
            (
                "If another creature you control would be destroyed, instead you may draw a card.",
                true,
            ),
            (
                "If you would draw a card, instead you may create a Treasure token.",
                true,
            ),
            (
                "If a source would deal damage to you, instead you may draw a card.",
                true,
            ),
        ] {
            let type_line = TypeLine::parse("Enchantment");
            let ctx = CompileContext {
                card_name: "Test Card",
                full_name: "Test Card",
                type_line: &type_line,
                layout: crate::card::Layout::Normal,
                face_index: 0,
                keywords: &[],
                power: None,
                toughness: None,
            };
            let c = crate::oracle::compile(l, &ctx);
            assert!(c.unsupported.is_empty(), "{l}");
            let optional = c.abilities.iter().any(|a| {
                matches!(&a.kind, AbilityKind::Static(StaticAbility {
                    effect: StaticEffect::Replacement(d),
                    ..
                }) if d.optional)
            });
            assert_eq!(optional, may, "{l}");
        }
    }

    #[test]
    fn copies_with_the_same_counters() {
        // A card in a graveyard has no counters for the copy to enter with.
        for (what, ok) in [
            ("any creature on the battlefield", true),
            ("any artifact or creature on the battlefield", true),
            ("any creature card in a graveyard", false),
        ] {
            let text = format!(
                "You may have this creature enter as a copy of {what}. If you do, it enters with \
                 additional counters on it equal to the same number and kinds of counters the \
                 copied permanent has on it."
            );
            assert_eq!(compiles("Creature — Shapeshifter", &text), ok, "{text}");
        }
    }

    #[test]
    fn that_artifact_creature() {
        // Only the kind of spell the permission names.
        for (cast, named, ok) in [
            ("an artifact creature spell", "that artifact creature", true),
            ("an artifact creature spell", "it", true),
            (
                "an artifact creature spell",
                "that enchantment creature",
                false,
            ),
            ("an artifact spell", "that artifact creature", false),
            ("a creature spell", "that artifact creature", false),
            (
                "an artifact or creature spell",
                "that artifact creature",
                false,
            ),
        ] {
            let text = format!(
                "Once during each of your turns, you may cast {cast} from your graveyard. If you \
                 cast a spell this way, {named} enters with a finality counter on it."
            );
            assert_eq!(compiles("Artifact", &text), ok, "{text}");
        }
    }

    #[test]
    fn statics() {
        for (l, ok) in [
            ("for every seven foods you control, squirrels you control get +3/+3", true),
            ("for every two artifacts you control, ~ gets +1/+0", true),
            ("for every two artifacts you control, draw a card", false),
            ("creature spells you control and creature cards you own in any zone other than the battlefield or the stack get +3/+3", true),
            ("creature spells you control and creatures you control in any zone other than the battlefield or the stack get +3/+3", false),
            ("you can't sacrifice treasure tokens", true),
            ("you can't sacrifice creatures", true),
            ("you can't sacrifice a creature", false),
            ("if another creature you control with a +1/+1 counter on it would be destroyed, instead remove all +1/+1 counters from it and all damage already dealt to it is healed", true),
            ("if an artifact creature you control would be destroyed, instead all damage already dealt to it is healed", true),
            ("if a creature you control would enter while you control an attacking creature, instead it enters tapped and attacking", true),
            ("if a creature card in your hand would enter while you control an attacking creature, instead it enters tapped and attacking", false),
            ("each nontoken creature you control that wasn't cast from your hand enters with two additional +1/+1 counters on it", true),
            ("each artifact you control that wasn't cast from your hand enters with an additional charge counter on it", true),
            ("if you would create one or more tokens, you may create that many clue tokens instead", true),
            ("if you would create one or more tokens, you may create that many 1/1 white soldier creature tokens instead", true),
        ] {
            assert_eq!(parses(l), ok, "{l}");
        }
    }
}
