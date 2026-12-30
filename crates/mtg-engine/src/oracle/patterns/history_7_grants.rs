//! What an effect gives a player or a spell for a while
//! (`docs/agents/items/cards7-history.md`; the rules behind it: `kw/history_7.rs`,
//! `next_spell.rs`):
//!
//! * "The first spell you cast during each of your turns has assist. When you cast that spell,
//!   if another player spent mana to cast it, you and that player each draw a card." (Yume,
//!   Chronicler of Valor);
//! * "the next artifact creature spell and the next Spacecraft spell you cast this turn have
//!   undaunted" (Võx, Child of the Collective);
//! * "whenever ~ deals combat damage to a player who doesn't have a contract counter, ... For as
//!   long as they have a contract counter, when they lose the game, for each artifact and
//!   creature they controlled, create a token that's a copy of it." (Miss Highwater);
//! * "you may have the value of X become 5" (Glava, Five-Advents Mage).

use super::next_spell_options::next_spell;
use super::{AbilityPattern, EffectPattern, TriggerPattern};
use crate::ability::*;
use crate::keywords::{Keyword, KeywordKind};
use crate::kw::history_7 as h7;
use crate::oracle::effects::{parse_trigger_body, Builder};
use crate::oracle::phrases::{end, parse_number, parse_object_phrase};
use crate::oracle::triggers::parse_trigger_condition;
use crate::oracle::CompileContext;

/// "[a permanent] deals combat damage to a player who doesn't have a [kind] counter", "... who
/// has a [kind] counter".
fn damage_to_a_player_who(t: &str) -> Option<(TriggerCond, Sel, PlayerRef)> {
    let (head, who) = end(t).split_once(" to a player who ")?;
    if !head.ends_with(" damage") {
        return None;
    }
    let (some, r) = match who.strip_prefix("doesn't have ") {
        Some(r) => (false, r),
        None => (true, who.strip_prefix("has ")?),
    };
    let kind = counter_kind(r)?;
    let (c, it, p) = parse_trigger_condition(&format!("whenever {head} to a player"))?;
    if !matches!(c, TriggerCond::DealsDamage { .. }) {
        return None;
    }
    let cmp = if some { Cmp::Ge } else { Cmp::Lt };
    let has = PlayerFilter::Counters(kind.into(), cmp, Box::new(Value::c(1)));
    let c = TriggerCond::Where {
        trigger: Box::new(c),
        cond: Condition::PlayerMatches(PlayerRef::TriggerPlayer, has),
    };
    Some((c, it, p))
}

inventory::submit! { TriggerPattern { name: "history 7: deals damage to a player who has / doesn't have a [kind] counter", priority: 110, parse: damage_to_a_player_who } }

/// "a contract counter": the kind, a word.
fn counter_kind(s: &str) -> Option<&str> {
    s.strip_prefix("a ")
        .or_else(|| s.strip_prefix("an "))?
        .strip_suffix(" counter")
        .filter(|k| !k.is_empty() && !k.contains(' '))
}

/// The player of "for as long as they have a contract counter, when they lose the game".
pub(crate) const WHO_LOSES: Var = vars::USER + 63_110;

/// "For as long as they have a [kind] counter, when they lose the game, for each [permanent]
/// they controlled, create a token that's a copy of it.": a delayed triggered ability (CR
/// 603.7) that lasts as long as they have such a counter from now on (CR 611.2b), controlled
/// by the controller of the ability creating it (CR 603.7d).
fn when_they_lose(l: &str, b: &mut Builder) -> Option<Effect> {
    let r = end(l).strip_prefix("for as long as they have ")?;
    let (kind, r) = r.split_once(", when they lose the game, for each ")?;
    let kind = counter_kind(kind)?;
    let what = r.strip_suffix(" they controlled, create a token that's a copy of it")?;
    if !b.in_trigger || !matches!(b.it_player, PlayerRef::TriggerPlayer) {
        return None;
    }
    // "each artifact and creature": an artifact or a creature.
    let mut any = Vec::new();
    for w in what.split(" and ") {
        let (f, false, tail) = parse_object_phrase(w)? else {
            return None;
        };
        if !end(tail).is_empty() || f.zone().is_some_and(|z| z != ZoneKind::Battlefield) {
            return None;
        }
        any.push(f);
    }
    let f = if any.len() == 1 {
        any.pop()?
    } else {
        Filter::Or(any)
    };
    let they = || PlayerRef::Var(WHO_LOSES);
    let theirs = TriggerCond::Where {
        trigger: Box::new(h7::loses_controlling(&f)?),
        cond: Condition::PlayerMatches(
            PlayerRef::TriggerPlayer,
            PlayerFilter::Ref(Box::new(they())),
        ),
    };
    let has = PlayerFilter::Counters(kind.into(), Cmp::Ge, Box::new(Value::c(1)));
    let lasting = Condition::PlayerMatches(they(), has);
    Some(Effect::seq(vec![
        Effect::Store {
            var: WHO_LOSES,
            sel: Sel::Players(PlayerRef::TriggerPlayer),
        },
        Effect::DelayedTrigger {
            trigger: TriggerCond::ForAsLongAs(Box::new(theirs), lasting),
            body: Box::new(Body::effect(Effect::CreateTokenCopy {
                of: Sel::TriggerObjects,
                count: Value::c(1),
                controller: PlayerRef::You,
                tapped: false,
                attacking: false,
                mods: vec![],
            })),
            once: true,
        },
    ]))
}

inventory::submit! { EffectPattern { name: "history 7: for as long as they have a counter, when they lose the game", priority: 100, parse: when_they_lose } }

/// "have the value of X become 5" in an ability that triggers on a spell being cast or an
/// ability being activated: that spell's or ability's X.
fn x_becomes(l: &str, b: &mut Builder) -> Option<Effect> {
    let r = end(l)
        .strip_prefix("have the value of x become ")
        .or_else(|| end(l).strip_prefix("the value of x becomes "))?;
    let (n, "") = parse_number(r)? else {
        return None;
    };
    let n = u32::try_from(n.as_const()?).ok()?;
    let of_the_stack = b.in_trigger && matches!(b.it, Sel::TriggerObject | Sel::TriggerSpell);
    of_the_stack.then(|| h7::set_x(n))
}

inventory::submit! { EffectPattern { name: "history 7: have the value of X become N", priority: 100, parse: x_becomes } }

/// Refuses "have the value of X become 5" and "double the value of X" in an ability that
/// triggers on anything but a spell being cast or an ability being activated.
pub(crate) fn check_whose_x(e: &Effect, trigger: &TriggerCond) -> Option<()> {
    fn puts_it_on_the_stack(t: &TriggerCond) -> bool {
        match t {
            TriggerCond::CastSpell { .. } | TriggerCond::AbilityActivated { .. } => true,
            TriggerCond::AnyOf(v) => v.iter().all(puts_it_on_the_stack),
            TriggerCond::Where { trigger, .. } | TriggerCond::FirstTimeEachTurn(trigger) => {
                puts_it_on_the_stack(trigger)
            }
            _ => false,
        }
    }
    let json = serde_json::to_string(e).ok()?;
    let changes_x = json.contains(h7::SET_X) || json.contains(crate::kw::double_x::DOUBLE_X);
    (!changes_x || puts_it_on_the_stack(trigger)).then_some(())
}

/// "the next [A] spell you cast this turn has undaunted", "the next [A] spell and the next [B]
/// spell you cast this turn have undaunted": an effect waiting for each (CR 611.2f). With
/// "have", a spell that is both has it once (register `next-a-and-next-b-spell-have-it-once`);
/// "each have" is `next_spell_options`'s.
fn next_spell_has_undaunted(l: &str, _b: &mut Builder) -> Option<Effect> {
    let r = end(l).strip_prefix("the next ")?;
    let waiting = |filter: Filter| Effect::NextSpell {
        filter,
        mods: vec![Modification::AddKeyword(
            Keyword::new(KeywordKind::Undaunted).text("undaunted"),
        )],
        expires: Duration::EndOfTurn,
    };
    // "artifact creature spell": both types; the rest is the next spell grammar's.
    let such = |phrase: &str| {
        let quality = phrase
            .strip_suffix(" spell you cast this turn")
            .and_then(super::k702_038_051::spell_quality);
        match quality {
            Some(mut parts) => {
                parts.push(Filter::Spell);
                Some(Filter::and(parts))
            }
            None => next_spell(phrase, ""),
        }
    };
    if let Some((a, r)) = r.split_once(" and the next ") {
        let first = such(&format!("{a} you cast this turn"))?;
        let second = such(r.strip_suffix(" have undaunted")?)?;
        let with = Filter::Custom(crate::next_spell::SAME_AS_THE_ONE_BEFORE.into());
        return Some(Effect::seq(vec![
            waiting(first),
            waiting(Filter::and(vec![second, with])),
        ]));
    }
    Some(waiting(such(r.strip_suffix(" has undaunted")?)?))
}

inventory::submit! { EffectPattern { name: "history 7: the next [A] spell (and the next [B] spell) you cast this turn have undaunted", priority: 100, parse: next_spell_has_undaunted } }

/// "The first spell you cast during each of your turns has assist. When you cast that spell,
/// if [condition], [effect]": the static ability, and an ability that triggers on that same
/// spell (the first of the turn, whether or not it was cast with help), if the condition is
/// true of it. "That player" is the one who helped.
fn first_spell_and_when_you_cast_it(block: &str, ctx: &CompileContext) -> Option<Vec<Ability>> {
    const WHEN: &str = " When you cast that spell, if ";
    let (head, tail) = block.trim().split_once(WHEN)?;
    let lower = head.to_lowercase();
    if !lower.starts_with("the first spell you cast during each of your turns has ") {
        return None;
    }
    let grant = crate::oracle::parse_ability(head, ctx)?;
    if grant.len() != 1 || !matches!(grant[0].kind, AbilityKind::Static(_)) {
        return None;
    }
    let (cond, eff) = tail.split_once(", ")?;
    if cond != "another player spent mana to cast it" {
        return None;
    }
    let cond = Condition::Custom(h7::WAS_HELPED.into());
    let (trigger, it, _) =
        parse_trigger_condition("whenever you cast your first spell during each of your turns")?;
    let helper = PlayerRef::Each(PlayerFilter::History(Box::new(Condition::Custom(
        h7::HELPED.into(),
    ))));
    let body = parse_trigger_body(eff, ctx, it, helper)?;
    let mut t = TriggeredAbility::new(trigger, body);
    t.intervening_if = Some(cond);
    let mut out = grant;
    out.push(AbilityDef::new(AbilityKind::Triggered(t), block.trim()));
    Some(out)
}

inventory::submit! { AbilityPattern { name: "history 7: the first spell each turn has assist, and when you cast it", priority: 60, parse: first_spell_and_when_you_cast_it } }
