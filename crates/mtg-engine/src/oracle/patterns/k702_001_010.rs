//! Oracle patterns for the keyword abilities of CR 702.1–702.10 and the effects that
//! grant, modify, or refer to them:
//!
//! * "[This] has double strike as long as you have no cards in hand" — a static ability
//!   with a trailing condition, the same as "As long as [condition], [this] has ...".
//! * "Equip costs you pay cost {1} less" / "Equip abilities you activate cost {1} less to
//!   activate" (CR 702.1a: a "[keyword] cost" is the keyword's own cost).
//! * Self-state conditions: "it's attacking", "~ is equipped", ...
//! * "[Creatures] can attack as though they didn't have defender" (CR 702.3b), as a static
//!   ability or for a turn.

use super::{AbilityPattern, ConditionPattern, EffectPattern, StaticPattern};
use crate::ability::*;
use crate::keywords::KeywordKind;
use crate::oracle::effects::Builder;
use crate::oracle::phrases::*;
use crate::oracle::CompileContext;
use crate::types::CardType;

fn with_text(v: Vec<Ability>, text: &str) -> Vec<Ability> {
    v.into_iter()
        .map(|a| AbilityDef::with_link(a.kind.clone(), text, a.link))
        .collect()
}

/// "[subject] has [keywords] as long as [condition]" → "As long as [condition],
/// [subject] has [keywords]". (An ability pattern, since the static parser commits to
/// "~ has ..." lines before trying pluggable static patterns.)
fn trailing_as_long_as(block: &str, ctx: &CompileContext) -> Option<Vec<Ability>> {
    if block.contains('\n') || block.contains(':') || block.contains('"') {
        return None;
    }
    let lower = block.to_lowercase();
    let l = end(&lower);
    if l.starts_with("as long as ")
        || l.starts_with("when")
        || l.starts_with("at ")
        || l.contains(". ")
    {
        return None;
    }
    let (head, cond) = l.split_once(" as long as ")?;
    // "... for as long as ..." is a duration, not a condition.
    if head.ends_with(" for")
        || cond.contains(" as long as ")
        || !(head.contains(" has ")
            || head.contains(" have ")
            || head.contains(" gets ")
            || head.contains(" get ")
            || head.contains(" can "))
    {
        return None;
    }
    // "~ has flying as long as it's attacking": "it" is the object itself.
    let cond = match cond
        .strip_prefix("it's ")
        .or_else(|| cond.strip_prefix("it is "))
    {
        Some(state) if head.starts_with("~ ") => format!("~ is {state}"),
        _ => cond.to_string(),
    };
    let reordered = format!("as long as {cond}, {head}");
    let v = crate::oracle::statics::parse_static(&reordered, ctx)?;
    // Only accept it if the condition was attached to every ability.
    if v.is_empty()
        || !v
            .iter()
            .all(|a| matches!(&a.kind, AbilityKind::Static(s) if s.condition.is_some()))
    {
        return None;
    }
    let v: Vec<Ability> = v
        .iter()
        .map(self_granted_keyword_zone)
        .collect::<Option<_>>()?;
    // On instants and sorceries, only "this spell has flash as long as ..." is a static.
    if ctx.is_spell()
        && !v.iter().all(|a| {
            matches!(&a.kind, AbilityKind::Static(s)
                if matches!(s.zone, FunctionZone::Stack | FunctionZone::Anywhere))
        })
    {
        return None;
    }
    Some(with_text(v, block))
}

/// "[This] has flash as long as ..." grants the object an ability that modifies how it can
/// be cast, so it functions only on the stack (CR 113.6e: "An object’s ability that grants
/// it another ability that restricts or modifies how that particular object can be played
/// or cast functions only on the stack."): Crashing Tide in a hand or library, or Colossal
/// Rattlewurm on the battlefield, doesn't have flash. Its condition still lets the card be
/// begun as though it had flash, judged with the card where it is (CR 601.3d; see
/// `Game::would_have_flash_as_it_begins`). "This spell has cascade as long as ..."
/// (Bloodbraid Marauder) functions only on the stack too: it speaks of the card as a spell,
/// which exists only on the stack (CR 112.1), and cascade functions only there (CR
/// 702.85a); in a hand, a library, a graveyard or on the battlefield the card doesn't have
/// cascade (register `self-granted-cascade-functions-on-the-stack`). The other keywords
/// cards give themselves "as long as ..." keep the zone of a permanent's static ability,
/// the battlefield (CR 113.6), where they function. A card's own grant of any other keyword
/// that doesn't function on the battlefield (storm, split second, cycling, ...), or of
/// flash or cascade together with anything else, isn't accepted (`None`): no card has one,
/// and with the battlefield as its zone it would do nothing.
fn self_granted_keyword_zone(a: &Ability) -> Option<Ability> {
    if let AbilityKind::Static(s) = &a.kind {
        if let StaticEffect::Continuous {
            affected: Filter::Source,
            mods,
        } = &s.effect
        {
            let keywords: Vec<KeywordKind> = mods
                .iter()
                .filter_map(|m| match m {
                    Modification::AddKeyword(k) => Some(k.kind),
                    _ => None,
                })
                .collect();
            if !mods.is_empty()
                && keywords.len() == mods.len()
                && keywords
                    .iter()
                    .all(|k| matches!(k, KeywordKind::Flash | KeywordKind::Cascade))
            {
                let mut s = s.clone();
                s.zone = FunctionZone::Stack;
                return Some(AbilityDef::with_link(
                    AbilityKind::Static(s),
                    a.text.clone(),
                    a.link,
                ));
            }
            if keywords
                .iter()
                .any(|k| !super::statics::functions_on_battlefield(*k))
            {
                return None;
            }
        }
    }
    Some(a.clone())
}

inventory::submit! {
    AbilityPattern { name: "k702: trailing as long as", priority: 50, parse: trailing_as_long_as }
}

/// Parses a list of keywords ("deathtouch", "flying and first strike") into keyword
/// modifications.
pub fn keyword_mods(s: &str) -> Option<Vec<Modification>> {
    let s = end(s);
    let tl = crate::types::TypeLine::default();
    let ctx = CompileContext {
        card_name: "",
        full_name: "",
        type_line: &tl,
        layout: crate::card::Layout::Normal,
        face_index: 0,
        keywords: &[],
        power: None,
        toughness: None,
    };
    let mut out = Vec::new();
    for p in s
        .split(", and ")
        .flat_map(|p| p.split(" and "))
        .flat_map(|p| p.split(", "))
        .map(str::trim)
        .filter(|p| !p.is_empty())
    {
        for a in crate::oracle::keywords::parse_keyword_line(p, &ctx)? {
            if let AbilityKind::Keyword(k) = &a.kind {
                out.push(Modification::AddKeyword(k.clone()));
            }
        }
    }
    (!out.is_empty()).then_some(out)
}

/// "Equip costs you pay cost {1} less." / "Equip abilities you activate cost {1} less to
/// activate." (CR 702.1a).
fn keyword_cost_modifier(l: &str, text: &str, _ctx: &CompileContext) -> Option<Vec<Ability>> {
    let (kw, rest) = if let Some(r) = l.strip_prefix("equip costs you pay cost ") {
        (KeywordKind::Equip, r)
    } else if let Some(r) = l.strip_prefix("equip abilities you activate cost ") {
        (
            KeywordKind::Equip,
            r.strip_suffix(" to activate").unwrap_or(r),
        )
    } else {
        return None;
    };
    let (amount, tail) = rest.split_once('}')?;
    let n: i32 = amount.strip_prefix('{')?.parse().ok()?;
    let change = match end(tail).trim() {
        "less" => CostChange::ReduceGeneric(Value::c(n)),
        "more" => CostChange::IncreaseGeneric(Value::c(n)),
        _ => return None,
    };
    Some(vec![AbilityDef::new(
        AbilityKind::Static(StaticAbility::new(StaticEffect::CostModifier(
            CostModifier {
                applies_to: CostTarget::Keyword(kw),
                who: PlayerRel::You,
                change,
            },
        ))),
        text,
    )])
}

inventory::submit! {
    StaticPattern { name: "k702: keyword cost modifiers", priority: 50, parse: keyword_cost_modifier }
}

/// Conditions about the object itself: "~ is attacking", "~ is equipped", "~ is
/// enchanted or equipped". (A trailing "as long as it's attacking" about the object is
/// rewritten to this form by [`trailing_as_long_as`]; elsewhere "it" may mean another
/// object.)
fn self_state_condition(c: &str) -> Option<Condition> {
    let c = end(c);
    let state = c.strip_prefix("~ is ")?;
    let f = match state {
        "attacking" => Filter::Attacking,
        "blocking" => Filter::Blocking,
        "attacking or blocking" => Filter::Or(vec![Filter::Attacking, Filter::Blocking]),
        "enchanted" => Filter::Enchanted,
        "equipped" => Filter::Equipped,
        "enchanted or equipped" | "equipped or enchanted" => {
            Filter::Or(vec![Filter::Enchanted, Filter::Equipped])
        }
        "modified" => Filter::Modified,
        "untapped" => Filter::Untapped,
        "tapped" => Filter::Tapped,
        _ => return None,
    };
    Some(Condition::SelMatches(Sel::This, f))
}

inventory::submit! {
    ConditionPattern { name: "k702: self state", priority: 150, parse: self_state_condition }
}

const DESPITE_DEFENDER: [&str; 2] = [
    " as though it didn't have defender",
    " as though they didn't have defender",
];

/// Strips "as though it/they didn't have defender" from the end of a clause.
fn strip_despite_defender(l: &str) -> Option<&str> {
    DESPITE_DEFENDER.iter().find_map(|s| l.strip_suffix(s))
}

/// The objects a static ability's subject refers to: "~", "it", "enchanted Wall",
/// "creatures you control", "Wall creatures".
pub(crate) fn static_subject(s: &str) -> Option<Filter> {
    let s = s.trim();
    match s {
        "~" | "it" => return Some(Filter::Source),
        "enchanted creature" | "equipped creature" | "enchanted wall" => {
            return Some(Filter::AttachedToSource)
        }
        _ => {}
    }
    let s = s.strip_prefix("each ").unwrap_or(s);
    let (f, _, tail) = parse_object_phrase(s)?;
    end(tail).is_empty().then_some(f)
}

/// "~ can attack as though it didn't have defender", "Creatures you control can attack
/// as though they didn't have defender", "~ gets +2/+2 and can attack as though it didn't
/// have defender".
fn attack_despite_defender_static(
    l: &str,
    text: &str,
    ctx: &CompileContext,
) -> Option<Vec<Ability>> {
    let l = end(l);
    let head = strip_despite_defender(l)?;
    // "As long as [condition], it can attack ...": "it" is the condition's subject, so
    // it means this object only if the condition is about this object ("As long as
    // equipped creature has defender, it can attack ..." is about the equipped creature).
    let subject_filter = |s: &str| -> Option<Filter> {
        if s.trim() == "it" {
            if let Some(cond) = text.to_lowercase().strip_prefix("as long as ") {
                if !cond.starts_with('~') {
                    return None;
                }
            }
        }
        static_subject(s)
    };
    let restriction = |f: Filter| {
        AbilityDef::new(
            AbilityKind::Static(StaticAbility::new(StaticEffect::Restriction(
                Restriction::AttackDespiteDefender(f),
            ))),
            text,
        )
    };
    if let Some(subject) = head.strip_suffix(" can attack") {
        return Some(vec![restriction(subject_filter(subject)?)]);
    }
    // "[subject] gets +2/+2 and can attack ...": the rest of the ability, then this.
    let rest = head.strip_suffix(" and can attack")?;
    let subject = [" gets ", " has ", " get ", " have "]
        .iter()
        .find_map(|v| rest.split_once(v).map(|(s, _)| s))?;
    let f = subject_filter(subject)?;
    let mut v = crate::oracle::statics::parse_static(rest, ctx)?;
    if v.is_empty() || !v.iter().all(|a| matches!(a.kind, AbilityKind::Static(_))) {
        return None;
    }
    v = with_text(v, text);
    v.push(restriction(f));
    Some(v)
}

inventory::submit! {
    StaticPattern { name: "k702: attack despite defender", priority: 50, parse: attack_despite_defender_static }
}

/// "~ can attack this turn as though it didn't have defender", "target creature with
/// defender can attack this turn as though it didn't have defender", "creatures you
/// control with defender can attack this turn as though they didn't have defender",
/// "~ gets +3/-1 until end of turn and can attack this turn as though it didn't have
/// defender".
fn attack_despite_defender_effect(l: &str, b: &mut Builder) -> Option<Effect> {
    let l = end(l);
    let (l, until_eot) = match l.strip_prefix("until end of turn, ") {
        Some(r) => (r, true),
        None => (l, false),
    };
    let head = strip_despite_defender(l)?;
    let permission = |sel: Sel| Effect::AddRestriction {
        restriction: Restriction::AttackDespiteDefender(Filter::In(Box::new(sel))),
        duration: Duration::EndOfTurn,
    };
    // "[subject] gets +3/+0 until end of turn and can attack this turn ...": the
    // permission is for the subject of the first half. (The second half alone has no
    // subject, and "it" there would be the trigger's object, e.g. the spell cast.)
    if let Some(first) = head.strip_suffix(" and can attack this turn") {
        if until_eot {
            return None;
        }
        let saved_targets = b.targets.len();
        let saved_it = b.it.clone();
        let e = crate::oracle::effects::parse_clause(first, b);
        let what = match &e {
            Some(Effect::Modify { what, .. }) => Some(what.clone()),
            _ => None,
        };
        let (Some(e), Some(what)) = (e, what) else {
            b.targets.truncate(saved_targets);
            b.it = saved_it;
            return None;
        };
        return Some(Effect::seq(vec![e, permission(what)]));
    }
    let subject = head
        .strip_suffix(" can attack this turn")
        .or_else(|| head.strip_suffix(" can attack").filter(|_| until_eot))?
        .trim();
    let sel = match subject {
        "it" | "that creature" => b.it.clone(),
        "~" => Sel::This,
        s if s.contains("target ") => {
            let (spec, tail) = parse_target(s)?;
            if !end(tail).is_empty() {
                return None;
            }
            let slot = b.add_target(spec, s);
            Sel::Target(slot)
        }
        s => {
            let s = s.strip_prefix("each ").unwrap_or(s);
            let (f, _, tail) = parse_object_phrase(s)?;
            if !end(tail).is_empty() {
                return None;
            }
            // Not a characteristic change, so the affected set isn't locked in (CR
            // 611.2c): creatures that match later this turn can attack too.
            return Some(Effect::AddRestriction {
                restriction: Restriction::AttackDespiteDefender(f),
                duration: Duration::EndOfTurn,
            });
        }
    };
    Some(permission(sel))
}

inventory::submit! {
    EffectPattern { name: "k702: attack despite defender this turn", priority: 50, parse: attack_despite_defender_effect }
}

/// "Equipped creature gets +1/+1 for each counter on it[, and has trample and lifelink]"
/// (Luxior). An ability pattern: the static parser commits to "equipped creature ..."
/// lines before trying pluggable static patterns.
fn attached_counter_anthem(block: &str, ctx: &CompileContext) -> Option<Vec<Ability>> {
    if ctx.is_spell() || block.contains('\n') {
        return None;
    }
    let lower = block.to_lowercase();
    let l = end(&lower);
    let text = block;
    let r = l
        .strip_prefix("equipped creature gets ")
        .or_else(|| l.strip_prefix("enchanted creature gets "))?;
    let (pt, rest) = r.split_once(" for each counter on it")?;
    let (p, t) = pt.split_once('/')?;
    let per = |s: &str| -> Option<i32> { s.trim_start_matches('+').parse().ok() };
    let counters = || Value::CountersOn(Box::new(Sel::AttachedTo), None);
    let times = |n: i32| Value::Mul(Box::new(Value::c(n)), Box::new(counters()));
    let mut mods = vec![Modification::ModifyPT(times(per(p)?), times(per(t)?))];
    let rest = end(rest).trim();
    if !rest.is_empty() {
        let kws = rest
            .strip_prefix(", and has ")
            .or_else(|| rest.strip_prefix(" and has "))
            .or_else(|| rest.strip_prefix("and has "))?;
        mods.extend(keyword_mods(kws)?);
    }
    Some(vec![AbilityDef::new(
        AbilityKind::Static(StaticAbility::new(StaticEffect::Continuous {
            affected: Filter::AttachedToSource,
            mods,
        })),
        text,
    )])
}

inventory::submit! {
    AbilityPattern { name: "k702: attached gets +1/+1 for each counter", priority: 50, parse: attached_counter_anthem }
}

/// "Equipped permanent isn't a planeswalker and is a creature in addition to its other
/// types." (Luxior, used with "equip planeswalker", CR 702.6e).
fn attached_type_swap(l: &str, text: &str, _ctx: &CompileContext) -> Option<Vec<Ability>> {
    let r = [
        "equipped permanent ",
        "enchanted permanent ",
        "equipped creature ",
    ]
    .iter()
    .find_map(|p| l.strip_prefix(p))?;
    let r = r.strip_suffix(" in addition to its other types")?;
    let (not, is) = r.strip_prefix("isn't ")?.split_once(" and is ")?;
    let article = |s: &str| {
        s.strip_prefix("a ")
            .or_else(|| s.strip_prefix("an "))
            .map(str::to_string)
    };
    let not = CardType::from_word(&article(not)?)?;
    let is = CardType::from_word(&article(is)?)?;
    Some(vec![AbilityDef::new(
        AbilityKind::Static(StaticAbility::new(StaticEffect::Continuous {
            affected: Filter::AttachedToSource,
            mods: vec![
                Modification::RemoveTypes(vec![not]),
                Modification::AddTypes(vec![is]),
            ],
        })),
        text,
    )])
}

inventory::submit! {
    StaticPattern { name: "k702: attached type swap", priority: 50, parse: attached_type_swap }
}

/// "Enchant artifact, creature, or planeswalker", "Equip Shaman, Warlock, or Wizard {1}":
/// an enchant/equip quality is an object phrase that may contain commas, so the line is
/// one keyword rather than a comma-separated keyword list (CR 702.5a, 702.6c).
fn enchant_or_equip_with_commas(block: &str, _ctx: &CompileContext) -> Option<Vec<Ability>> {
    use crate::keywords::Keyword;
    use crate::oracle::keywords::{compile_keyword, parse_keyword_cost, quality_phrase};
    let t = block.trim().trim_end_matches('.');
    if !t.contains(',') || t.contains('—') || t.contains('\n') || t.contains(':') {
        return None;
    }
    let lower = t.to_lowercase();
    let kw = if let Some(q) = lower.strip_prefix("enchant ") {
        Keyword::with_filter(KeywordKind::Enchant, quality_phrase(q)?)
    } else if let Some(r) = lower.strip_prefix("equip ") {
        let i = r.find('{')?;
        let cost = parse_keyword_cost(&t[t.len() - (r.len() - i)..])?;
        Keyword {
            cost: Some(cost),
            ..Keyword::with_filter(KeywordKind::Equip, quality_phrase(r[..i].trim())?)
        }
    } else {
        return None;
    };
    Some(compile_keyword(kw.text(t), t))
}

inventory::submit! {
    AbilityPattern { name: "k702: enchant/equip quality with commas", priority: 50, parse: enchant_or_equip_with_commas }
}

/// Parses a single keyword ("bushido x", "ward {x}", "flying").
fn one_keyword(s: &str) -> Option<crate::keywords::Keyword> {
    match keyword_mods(s)?.as_slice() {
        [Modification::AddKeyword(k)] => Some(k.clone()),
        _ => None,
    }
}

/// "the number of +1/+1 counters on it", "the number of experience counters you have".
fn counter_count(s: &str) -> Option<Value> {
    let r = end(s).strip_prefix("the number of ")?;
    if let Some(k) = r
        .strip_suffix(" counters on it")
        .or_else(|| r.strip_suffix(" counters on ~"))
    {
        return Some(Value::CountersOn(Box::new(Sel::This), Some(k.into())));
    }
    let k = r.strip_suffix(" counters you have")?;
    Some(Value::PlayerCounters(PlayerRef::You, k.into()))
}

/// "~ has bushido X, where X is the number of attacking creatures." — a keyword whose
/// variable the effect defines, reevaluated constantly (CR 702.1b).
fn keyword_with_variable(block: &str, ctx: &CompileContext) -> Option<Vec<Ability>> {
    if block.contains('\n') || block.contains(':') || block.contains('"') {
        return None;
    }
    let lower = block.to_lowercase();
    let l = end(&lower);
    let (head, value) = l.split_once(", where x is ")?;
    let (subject, kw) = head
        .split_once(" has ")
        .or_else(|| head.split_once(" have "))?;
    if !(kw.ends_with(" x") || kw.ends_with(" {x}")) {
        return None;
    }
    let affected = static_subject(subject)?;
    // X is evaluated once for the static's source; "where X is its mana value" on
    // "each creature card ... has encore {X}" would need a value per affected object.
    if !matches!(affected, Filter::Source) && (value.contains("its ") || value.contains(" it")) {
        return None;
    }
    let kw = one_keyword(kw)?;
    let x = counter_count(value).or_else(|| {
        let mut b = Builder::new(ctx);
        let (x, tail) = crate::oracle::statics::parse_value_phrase(value, &mut b)?;
        end(&tail).is_empty().then_some(x)
    })?;
    Some(vec![AbilityDef::new(
        AbilityKind::Static(StaticAbility::new(StaticEffect::Continuous {
            affected,
            mods: vec![Modification::AddKeywordX(kw, x)],
        })),
        block,
    )])
}

inventory::submit! {
    AbilityPattern { name: "k702: keyword with variable x", priority: 50, parse: keyword_with_variable }
}

/// "As long as a creature card with flying is in a graveyard, ~ has flying. The same is
/// true for fear, first strike, ..., landwalk, ..., protection, ..." (Cairn Wanderer):
/// the object has each listed keyword, in all its variants, that such a card has
/// (CR 702.1c).
fn same_is_true_for(block: &str, ctx: &CompileContext) -> Option<Vec<Ability>> {
    if ctx.is_spell() || block.contains('\n') || block.contains(':') {
        return None;
    }
    let lower = block.to_lowercase();
    let l = end(&lower);
    let (first, list) = l.split_once(". the same is true for ")?;
    let (cond, main) = first.strip_prefix("as long as ")?.split_once(", ")?;
    let (subject, kw0) = main.split_once(" has ")?;
    let affected = static_subject(subject)?;
    let mut kinds = vec![KeywordKind::from_name(kw0)?];
    for item in list
        .split(", and ")
        .flat_map(|p| p.split(", "))
        .flat_map(|p| p.split(" and "))
        .map(str::trim)
        .filter(|p| !p.is_empty())
    {
        kinds.push(KeywordKind::from_name(item)?);
    }
    // "a creature card with flying is in a graveyard"
    let phrase = cond.strip_suffix(" is in a graveyard")?;
    let phrase = phrase
        .strip_prefix("a ")
        .or_else(|| phrase.strip_prefix("an "))?;
    let phrase = phrase.replace(&format!(" with {kw0}"), "");
    let (f, _, tail) = parse_object_phrase(&phrase)?;
    if !end(tail).is_empty() {
        return None;
    }
    Some(vec![AbilityDef::new(
        AbilityKind::Static(StaticAbility::new(StaticEffect::Continuous {
            affected,
            mods: vec![Modification::AddKeywordsOf {
                kinds,
                from: Filter::and(vec![f, Filter::InZone(ZoneKind::Graveyard)]),
            }],
        })),
        block,
    )])
}

inventory::submit! {
    AbilityPattern { name: "k702: the same is true for", priority: 50, parse: same_is_true_for }
}

/// The objects "if [objects] has [keyword]" / "if you control [objects] with [keyword]"
/// looks at: "a creature you control has flying", "you control a creature with flying",
/// "a creature card in your graveyard has flying", "a creature you control or a card in
/// your hand has flying".
fn keyword_holders(cond: &str, kw: &str) -> Option<Filter> {
    let article = |s: &str| -> String {
        s.strip_prefix("a ")
            .or_else(|| s.strip_prefix("an "))
            .unwrap_or(s)
            .to_string()
    };
    let phrase = |s: &str| -> Option<Filter> {
        let s = article(s);
        let (f, _, tail) = parse_object_phrase(&s)?;
        end(tail).is_empty().then_some(f)
    };
    if let Some(r) = cond.strip_prefix("you control ") {
        let r = r.strip_suffix(&format!(" with {kw}"))?;
        return Some(phrase(r)?.you_control());
    }
    let r = cond.strip_suffix(&format!(" has {kw}"))?;
    let mut fs = Vec::new();
    for p in r.split(" or ") {
        fs.push(phrase(p)?);
    }
    Some(if fs.len() == 1 {
        fs.pop()?
    } else {
        Filter::Or(fs)
    })
}

/// "At the beginning of each combat, creatures you control gain first strike until end of
/// turn if a creature you control has first strike. The same is true for flying,
/// deathtouch, ..." (Odric, Lunarch Marshal; Concerted Effort; Majestic Myriarch): each
/// listed keyword, in every variant such an object has as the ability resolves
/// (CR 702.1c).
fn same_is_true_for_triggered(block: &str, ctx: &CompileContext) -> Option<Vec<Ability>> {
    if block.contains('\n') || block.contains(':') {
        return None;
    }
    let lower = block.to_lowercase();
    let l = end(&lower);
    let (first, list) = l.split_once(". the same is true for ")?;
    let (pre, cond) = first.split_once(" until end of turn if ")?;
    let (head, kw0) = pre
        .rsplit_once(" gains ")
        .or_else(|| pre.rsplit_once(" gain "))?;
    let verb = if pre.ends_with(&format!(" gains {kw0}")) {
        "gains"
    } else {
        "gain"
    };
    let mut kinds = vec![KeywordKind::from_name(kw0)?];
    for item in list
        .split(", and ")
        .flat_map(|p| p.split(", "))
        .flat_map(|p| p.split(" and "))
        .map(str::trim)
        .filter(|p| !p.is_empty())
    {
        kinds.push(KeywordKind::from_name(item)?);
    }
    let from = keyword_holders(cond, kw0)?;
    let text = format!("{head} {verb} {kw0} until end of turn.");
    let a = crate::oracle::triggers::parse_triggered(&text, ctx)?;
    let AbilityKind::Triggered(mut t) = a.kind.clone() else {
        return None;
    };
    let Effect::Modify { mods, .. } = &mut t.body.effect else {
        return None;
    };
    if !matches!(mods.as_slice(), [Modification::AddKeyword(k)] if k.kind == kinds[0]) {
        return None;
    }
    *mods = vec![Modification::AddKeywordsOf { kinds, from }];
    Some(vec![AbilityDef::new(AbilityKind::Triggered(t), block)])
}

inventory::submit! {
    AbilityPattern { name: "k702: the same is true for (triggered)", priority: 50, parse: same_is_true_for_triggered }
}

/// The spells of "you may cast [spells] as though they had flash": "spells", "creature
/// spells", "creature and enchantment spells", "Sliver spells".
pub(crate) fn spells_phrase(s: &str) -> Option<Filter> {
    if s == "spells" {
        return Some(Filter::Any);
    }
    // "Aura spells with enchant creature": a qualifier after "spells".
    if let Some((head, q)) = s.rsplit_once(" spells ") {
        let qualified = spells_phrase(&format!("{head} spells")).and_then(|f| {
            let q = super::enchant_qualifier::spells_qualifier(q, &f)?;
            Some(Filter::And(vec![f, q]))
        });
        if qualified.is_some() {
            return qualified;
        }
    }
    let s = s.strip_suffix(" spells")?;
    let mut fs = Vec::new();
    for part in s.split(" and ").flat_map(|p| p.split(" or ")) {
        let (f, _, tail) = parse_object_phrase(part.trim())?;
        if !end(tail).is_empty() {
            return None;
        }
        fs.push(f);
    }
    Some(if fs.len() == 1 {
        fs.pop()?
    } else {
        Filter::Or(fs)
    })
}

/// "You may cast spells as though they had flash." / "Any player may cast creature and
/// enchantment spells as though they had flash." / "You may cast ~ as though it had flash
/// if you pay {2} more to cast it." (CR 601.3b, 601.3c; not the flash keyword itself, but
/// the same timing permission).
fn as_though_flash(l: &str, text: &str, _ctx: &CompileContext) -> Option<Vec<Ability>> {
    let stat = |s: StaticAbility| vec![AbilityDef::new(AbilityKind::Static(s), text)];
    let (who, r) = if let Some(r) = l.strip_prefix("you may cast ") {
        (PlayerRel::You, r)
    } else if let Some(r) = l.strip_prefix("any player may cast ") {
        (PlayerRel::Any, r)
    } else {
        return None;
    };
    let spells = r.strip_suffix(" as though they had flash")?;
    let what = spells_phrase(spells)?;
    Some(stat(StaticAbility::new(StaticEffect::FlashPermission {
        who,
        what,
    })))
}

inventory::submit! {
    StaticPattern { name: "k702: cast as though it had flash", priority: 50, parse: as_though_flash }
}

/// "You may cast this spell as though it had flash if you pay {2} more to cast it."
/// (CR 601.3c) — on permanents and on instants/sorceries alike.
fn flash_for_additional_cost(block: &str, _ctx: &CompileContext) -> Option<Vec<Ability>> {
    let lower = block.to_lowercase();
    let r = end(&lower).strip_prefix("you may cast ~ as though it had flash if you pay ")?;
    let cost = crate::oracle::keywords::parse_keyword_cost(r.strip_suffix(" more to cast it")?)?;
    let mut s = StaticAbility::new(StaticEffect::CostModifier(CostModifier {
        applies_to: CostTarget::ThisSpell,
        who: PlayerRel::You,
        change: CostChange::FlashForAdditionalCost(cost),
    }));
    s.zone = FunctionZone::Anywhere;
    Some(vec![AbilityDef::new(AbilityKind::Static(s), block)])
}

inventory::submit! {
    AbilityPattern { name: "k702: flash for an additional cost", priority: 50, parse: flash_for_additional_cost }
}

/// "You may cast creature spells from the top of your library." / "You may play lands and
/// cast spells from the top of your library." — permissions to play cards from another
/// zone; the cards' own timing rules (including flash, CR 702.8a) still apply.
fn play_from_top_of_library(l: &str, text: &str, _ctx: &CompileContext) -> Option<Vec<Ability>> {
    let r = l
        .strip_prefix("you may ")?
        .strip_suffix(" from the top of your library")?;
    let (lands, spells_part) = if let Some(s) = r.strip_prefix("play lands and cast ") {
        (true, Some(s))
    } else if r == "play lands" {
        (true, None)
    } else if r == "play cards" {
        // Lands and spells (CR 305.1, 601.2).
        (true, Some("spells"))
    } else {
        (false, Some(r.strip_prefix("cast ")?))
    };
    let what = match spells_part {
        None => Filter::Type(CardType::Land),
        Some("spells") => Filter::Any,
        Some(s) => {
            let mut fs = Vec::new();
            // "spells with mana value 4 or greater" (Glarb) is one phrase.
            let s = s
                .replace(" or greater", "\u{1}greater")
                .replace(" or less", "\u{1}less");
            for part in s.split(" and ").flat_map(|p| p.split(" or ")) {
                let part = part.replace('\u{1}', " or ");
                let (f, _, tail) = parse_object_phrase(part.trim())?;
                if !end(tail).is_empty() {
                    return None;
                }
                fs.push(f);
            }
            // "play lands and cast creature and enchantment spells" (Case of the Locked
            // Hothouse): the lands as well as the spells.
            if lands {
                fs.insert(0, Filter::Type(CardType::Land));
            }
            if fs.len() == 1 {
                fs.pop()?
            } else {
                Filter::Or(fs)
            }
        }
    };
    Some(vec![AbilityDef::new(
        AbilityKind::Static(StaticAbility::new(StaticEffect::PlayPermission(
            PlayPermission {
                who: PlayerRel::You,
                zone: ZoneKind::Library,
                top_only: true,
                what,
                lands,
                spells: spells_part.is_some(),
                cost: None,
                flash: false,
                terms: Default::default(),
            },
        ))),
        text,
    )])
}

inventory::submit! {
    StaticPattern { name: "k702: play from the top of your library", priority: 50, parse: play_from_top_of_library }
}

/// "As long as [condition], ~ gets +2/+2 and can attack as though it didn't have
/// defender": the two halves as separate conditional statics.
fn conditional_and_attack_despite_defender(
    block: &str,
    ctx: &CompileContext,
) -> Option<Vec<Ability>> {
    if ctx.is_spell() || block.contains('\n') || block.contains(':') {
        return None;
    }
    let lower = block.to_lowercase();
    let l = end(&lower);
    let r = l.strip_prefix("as long as ")?;
    let (cond, rest) = r.split_once(", ")?;
    let head = strip_despite_defender(rest)?;
    let first = head.strip_suffix(" and can attack")?;
    let subject = [" gets ", " has ", " get ", " have "]
        .iter()
        .find_map(|v| first.split_once(v).map(|(s, _)| s))?;
    let mut v = crate::oracle::statics::parse_static(&format!("as long as {cond}, {first}"), ctx)?;
    v.extend(crate::oracle::statics::parse_static(
        &format!("as long as {cond}, {subject} can attack as though it didn't have defender"),
        ctx,
    )?);
    if !v
        .iter()
        .all(|a| matches!(&a.kind, AbilityKind::Static(s) if s.condition.is_some()))
    {
        return None;
    }
    Some(with_text(v, block))
}

inventory::submit! {
    AbilityPattern { name: "k702: conditional and attack despite defender", priority: 50, parse: conditional_and_attack_despite_defender }
}
