//! Damage, destruction, exile, bounce and other removal effects.
//!
//! Damage clauses are parsed compositionally:
//!
//! ```text
//! [you may have] SOURCE deal(s) PART [and PART]* [, where x is VALUE]
//! PART       := AMOUNT damage to RECIPIENTS
//!             | damage equal to VALUE to RECIPIENTS
//!             | damage to RECIPIENTS equal to VALUE
//!             | AMOUNT damage divided as you choose among COUNTED-TARGETS
//! RECIPIENTS := each of COUNTED-TARGETS | ITEM [and ITEM]*
//! ITEM       := any target | target ... | each OBJECT [they control] | each opponent
//!             | you | that player | that creature's controller | itself | it | ~ ...
//! ```
//!
//! Removal effects: "destroy/exile A and B", "exile X until ~ leaves the battlefield"
//! (CR 610.3), graveyard exile, non-targeted bounce ("return a land you control to its
//! owner's hand"), edicts ("sacrifices a creature of their choice"), damage prevention
//! (CR 615), "if that creature would die this turn, exile it instead" (CR 614), delayed
//! removal ("destroy that creature at end of combat", CR 603.7), and follow-up sentences
//! ("It can't be regenerated.", CR 701.19c).

use super::{EffectPattern, FollowupPattern};
use crate::ability::*;
use crate::oracle::effects::{bind_target_player, object_ref, player_ref, Builder};
use crate::oracle::phrases::*;
use crate::oracle::statics::parse_value_phrase;

/// Variable holding objects for delayed effects created by these patterns ("destroy that
/// creature at end of combat"): delayed triggers keep the creating ability's variables
/// but not its targets or trigger event.
pub(crate) const DELAYED: Var = vars::USER + 40;

// ---------------------------------------------------------------------------
// Small helpers
// ---------------------------------------------------------------------------

/// Strips `p` from the start of `s` if it's followed by a word boundary.
fn word<'a>(s: &'a str, p: &str) -> Option<&'a str> {
    let r = s.strip_prefix(p)?;
    match r.chars().next() {
        None => Some(r),
        Some(c) if c == ' ' || c == ',' || c == '.' => Some(r),
        _ => None,
    }
}

fn damage(source: &Sel, amount: Value, to: Sel) -> Effect {
    Effect::DealDamage {
        source: source.clone(),
        amount,
        to,
    }
}

/// Whether "it"/"that creature" currently names an object other than the source (a
/// target object, the trigger object, a variable), i.e. a tracked antecedent.
fn it_is_object(b: &Builder) -> bool {
    match &b.it {
        Sel::This => false,
        s if super::oracle_hardening_referents::is_no_referent(s) => false,
        Sel::Target(n) => !matches!(
            b.targets.get(*n as usize).map(|t| &t.what),
            Some(TargetKind::Player(_)) | None
        ),
        _ => true,
    }
}

/// The relation a filter uses for "that player controls"/"they control".
fn player_rel_of(p: &PlayerRef) -> Option<PlayerRel> {
    Some(match p {
        PlayerRef::You => PlayerRel::You,
        PlayerRef::Target(n) => PlayerRel::Target(*n),
        PlayerRef::TriggerPlayer => PlayerRel::TriggerPlayer,
        PlayerRef::DefendingPlayer => PlayerRel::Defending,
        PlayerRef::ActivePlayer => PlayerRel::Active,
        PlayerRef::EachOpponent => PlayerRel::Opponent,
        _ => return None,
    })
}

/// "N", "up to N", "one or two", "one, two, or three", "any number of" before a target
/// noun. Returns (min, max, any-number?, rest).
fn target_count(s: &str) -> Option<(u32, Value, bool, &str)> {
    let s = s.trim_start();
    if let Some(r) = s.strip_prefix("any number of ") {
        return Some((0, Value::c(99), true, r));
    }
    if let Some(r) = s.strip_prefix("one or two ") {
        return Some((1, Value::c(2), false, r));
    }
    if let Some(r) = s.strip_prefix("one, two, or three ") {
        return Some((1, Value::c(3), false, r));
    }
    if let Some(r) = s.strip_prefix("up to ") {
        let (n, r) = parse_number(r)?;
        return Some((0, n, false, r));
    }
    let (n, r) = parse_number(s)?;
    let min = n.as_const()?.max(0) as u32;
    Some((min, n, false, r))
}

/// "two target creatures", "up to three targets", "one, two, or three target attacking
/// or blocking creatures", "any number of targets".
fn counted_targets(s: &str) -> Option<(TargetSpec, bool, &str)> {
    let (min, max, any_number, r) = target_count(s)?;
    let r = r.trim_start();
    let (what, rest) = if let Some(r2) = word(r, "targets") {
        (TargetKind::AnyTarget, r2)
    } else {
        let r2 = r.strip_prefix("target ")?;
        if let Some(r3) = word(r2, "players").or_else(|| word(r2, "player")) {
            (TargetKind::Player(PlayerFilter::Any), r3)
        } else if let Some(r3) = word(r2, "opponents").or_else(|| word(r2, "opponent")) {
            (TargetKind::Player(PlayerFilter::Opponent), r3)
        } else {
            let (f, _, r3) = parse_object_phrase(r2)?;
            (TargetKind::Object(f), r3)
        }
    };
    let spec = TargetSpec {
        what,
        min: Value::c(min as i32),
        max,
        distinct_from: vec![],
        divide: None,
        divide_up_to: false,
        chosen_by_opponent: false,
        text: String::new(),
        condition: None,
        together: None,
        related_to: None,
        per_player: None,
        random: false,
        chosen_by: None,
    };
    Some((spec, any_number, rest))
}

/// A characteristic of the object an "unattach" cost unattached
/// (`zones::COST_UNATTACHED`).
fn of_cost_unattached(v: &Value) -> bool {
    matches!(
        v,
        Value::ManaValueOf(s) | Value::PowerOf(s) | Value::ToughnessOf(s)
            if matches!(**s, Sel::Var(x) if x == crate::zones::COST_UNATTACHED)
    )
}

/// Value phrases used in damage amounts, on top of the shared value grammar.
fn value_phrase(s: &str, b: &mut Builder) -> Option<(Value, String)> {
    let s = s.trim_start();
    // ("twice N minus 2" is the shared grammar's: "twice" binds tighter.)
    if let Some(r) = s
        .strip_prefix("twice ")
        .filter(|r| !r.contains(" minus ") && !r.contains(" plus "))
    {
        let (v, rest) = value_phrase(r, b)?;
        return Some((Value::Mul(Box::new(Value::c(2)), Box::new(v)), rest));
    }
    let it = b.it.clone();
    // "the exiled card's mana value" right after an instruction exiled it (Spark of
    // Creativity); X in its mana cost is 0 there (CR 202.3e).
    if let Some(r) = s.strip_prefix("the exiled card's mana value") {
        if matches!(&it, Sel::Var(v) if *v == vars::IT) {
            return Some((Value::ManaValueOf(Box::new(it)), r.to_string()));
        }
        return None;
    }
    // "that card"/"that creature" never names the source itself or a player; if the
    // referent is one of those, the antecedent wasn't tracked (e.g. a discarded card).
    if s.starts_with("that ") && !it_is_object(b) {
        // ... unless the shared value grammar reads it as the object a cost unattached
        // ("{3}, Unattach an Equipment from ~: ... that Equipment's mana value", CR
        // 601.2h), which isn't "it".
        return parse_value_phrase(s, b).filter(|(v, _)| of_cost_unattached(v));
    }
    let pairs: [(&str, Value); 12] = [
        (
            "that creature's power",
            Value::PowerOf(Box::new(it.clone())),
        ),
        (
            "that creature's toughness",
            Value::ToughnessOf(Box::new(it.clone())),
        ),
        (
            "that card's mana value",
            Value::ManaValueOf(Box::new(it.clone())),
        ),
        (
            "that spell's mana value",
            Value::ManaValueOf(Box::new(it.clone())),
        ),
        ("its mana value", Value::ManaValueOf(Box::new(it.clone()))),
        ("~'s power", Value::PowerOf(Box::new(Sel::This))),
        ("~'s toughness", Value::ToughnessOf(Box::new(Sel::This))),
        ("its power", Value::PowerOf(Box::new(it.clone()))),
        ("its toughness", Value::ToughnessOf(Box::new(it.clone()))),
        (
            "the number of cards in your hand",
            Value::HandSize(PlayerRef::You),
        ),
        (
            "the number of cards in that player's hand",
            Value::HandSize(b.it_player.clone()),
        ),
        (
            "the number of cards in their hand",
            Value::HandSize(b.it_player.clone()),
        ),
    ];
    for (p, v) in pairs {
        if let Some(r) = word(s, p) {
            return Some((v, r.to_string()));
        }
    }
    if let Some(r) = s.strip_prefix("the greatest power among ") {
        let (f, _, rest) = parse_object_phrase(r)?;
        return Some((Value::GreatestPower(f), rest.to_string()));
    }
    let (v, rest) = parse_value_phrase(s, b)?;
    // "the number of X" must be fully understood (no leftover qualifier).
    Some((v, rest))
}

/// An amount before the word "damage": "3", "x", "that much", "twice x".
fn amount_phrase<'a>(s: &'a str, where_x: &Option<Value>) -> Option<(Value, &'a str)> {
    let s = s.trim_start();
    if let Some(r) = s.strip_prefix("that much ") {
        return Some((Value::EventAmount, r));
    }
    if let Some(r) = s.strip_prefix("twice x ") {
        let x = where_x.clone().unwrap_or(Value::X);
        return Some((Value::Mul(Box::new(Value::c(2)), Box::new(x)), r));
    }
    // "and an additional 1 damage to each green creature" (Kaervek's Hex), "and 1
    // additional damage to each blue creature" (Tropical Storm): more damage, dealt to
    // those recipients too.
    let s = s.strip_prefix("an additional ").unwrap_or(s);
    let (n, r) = parse_number(s)?;
    let r = r
        .trim_start()
        .strip_prefix("additional ")
        .filter(|r| r.starts_with("damage"))
        .unwrap_or(r);
    // "a" isn't an amount of damage ("deals a damage" doesn't occur).
    if s.starts_with("a ") || s.starts_with("an ") {
        return None;
    }
    // "X plus 3 damage, where X is ..." (Hellfire): the defined X wherever the amount
    // uses it.
    let n = match (n, where_x) {
        (Value::X, Some(v)) => v.clone(),
        (n, Some(v)) => super::a701_action_triggers::substitute_x(&n, v)?,
        (n, None) => n,
    };
    Some((n, r))
}

// ---------------------------------------------------------------------------
// Damage
// ---------------------------------------------------------------------------

/// The controller of the permanent the source is attached to.
fn attached_controller() -> PlayerRef {
    PlayerRef::ControllerOf(Box::new(Sel::AttachedTo))
}

/// Player recipients that aren't targets.
fn player_recipient<'a>(s: &'a str, b: &Builder) -> Option<(Sel, &'a str)> {
    let it = || Box::new(b.it.clone());
    let pairs: Vec<(&str, PlayerRef)> = vec![
        ("each opponent", PlayerRef::EachOpponent),
        ("each other opponent", PlayerRef::EachOpponent),
        ("each player", PlayerRef::EachPlayer),
        ("each other player", PlayerRef::EachOtherPlayer),
        ("you", PlayerRef::You),
        ("that player", b.it_player.clone()),
        // "At the beginning of each player's end step, ... deals damage to the player"
        // (Angel's Trumpet): the trigger's player.
        ("the player", b.it_player.clone()),
        ("defending player", PlayerRef::DefendingPlayer),
        ("its controller", PlayerRef::ControllerOf(it())),
        ("their controller", PlayerRef::ControllerOf(it())),
        ("that creature's controller", PlayerRef::ControllerOf(it())),
        ("that permanent's controller", PlayerRef::ControllerOf(it())),
        ("that land's controller", PlayerRef::ControllerOf(it())),
        ("that artifact's controller", PlayerRef::ControllerOf(it())),
        (
            "that enchantment's controller",
            PlayerRef::ControllerOf(it()),
        ),
        (
            "that planeswalker's controller",
            PlayerRef::ControllerOf(it()),
        ),
        ("that spell's controller", PlayerRef::ControllerOf(it())),
        ("its owner", PlayerRef::OwnerOf(it())),
        // "~ deals 2 damage to enchanted artifact's controller" (Gremlin Infestation).
        ("enchanted creature's controller", attached_controller()),
        ("enchanted artifact's controller", attached_controller()),
        ("enchanted permanent's controller", attached_controller()),
        ("enchanted land's controller", attached_controller()),
        ("equipped creature's controller", attached_controller()),
    ];
    for (p, r) in pairs {
        if let Some(rest) = word(s, p) {
            // "each other opponent" in a two-player game is just "each opponent"; in
            // multiplayer it excludes a player named earlier — not supported.
            if p == "each other opponent" {
                return None;
            }
            // Pronouns whose antecedent wasn't tracked still point at the defaults.
            if p == "that player" && matches!(r, PlayerRef::You) {
                return None;
            }
            if p == "the player" && !matches!(r, PlayerRef::TriggerPlayer) {
                return None;
            }
            if p.starts_with("that ") && p != "that player" && !it_is_object(b) {
                return None;
            }
            return Some((Sel::Players(r), rest));
        }
    }
    None
}

/// The players a preceding recipient names, for "each creature they control" / "each
/// creature that player controls".
fn players_of(prev: Option<&Sel>, b: &Builder) -> Option<PlayerRel> {
    match prev? {
        Sel::Players(PlayerRef::EachOpponent) => Some(PlayerRel::Opponent),
        Sel::Players(PlayerRef::EachPlayer) => Some(PlayerRel::Any),
        Sel::Players(p) => player_rel_of(p),
        Sel::Target(n) => match b.targets.get(*n as usize)?.what {
            TargetKind::Player(_) => Some(PlayerRel::Target(*n)),
            TargetKind::ObjectOrPlayer(..) => Some(PlayerRel::TargetOrController(*n)),
            _ => None,
        },
        _ => None,
    }
}

/// "Any other target" when the source of the damage is the object `src`: a creature,
/// planeswalker, or battle (CR 115.4) other than that object. `None` when `src` isn't an
/// object that could be a target.
pub fn any_other_than(src: &Sel) -> Option<Filter> {
    let other = match src {
        Sel::This => Filter::Other,
        Sel::AttachedTo | Sel::TriggerObject | Sel::Target(_) | Sel::Var(_) => {
            Filter::Not(Box::new(Filter::In(Box::new(src.clone()))))
        }
        _ => return None,
    };
    Some(Filter::and(vec![
        Filter::Or(vec![
            Filter::Type(crate::types::CardType::Creature),
            Filter::Type(crate::types::CardType::Planeswalker),
            Filter::Type(crate::types::CardType::Battle),
        ]),
        other,
    ]))
}

/// "Any other target": other than the object dealing the damage too ("enchanted creature
/// deals damage equal to its power to any other target", "~ deals 3 damage to any other
/// target"). A targeted source is covered by `distinct_from`.
pub(crate) fn other_than_damage_source(spec: &mut TargetSpec, src: &Sel) {
    if !matches!(spec.what, TargetKind::AnyTarget) {
        return;
    }
    let not_source = match src {
        Sel::This => Filter::Other,
        Sel::AttachedTo => Filter::Not(Box::new(Filter::AttachedToSource)),
        // Another object named as the source ("that creature deals damage ... to any
        // other target"), when no earlier target already keeps it apart.
        _ if spec.distinct_from.is_empty() => {
            if let Some(f) = any_other_than(src) {
                spec.what = TargetKind::ObjectOrPlayer(f, PlayerFilter::Any);
            }
            return;
        }
        _ => return,
    };
    spec.what = TargetKind::ObjectOrPlayer(
        Filter::and(vec![
            Filter::Or(vec![
                Filter::creature(),
                Filter::Type(crate::types::CardType::Planeswalker),
                Filter::Type(crate::types::CardType::Battle),
            ]),
            not_source,
        ]),
        PlayerFilter::Any,
    );
}

/// One recipient item. `prev` is the preceding item in an "and" list.
fn recipient_item(
    s: &str,
    src: &Sel,
    prev: Option<&Sel>,
    b: &mut Builder,
) -> Option<(Sel, String)> {
    let s = s.trim_start();
    if let Some(r) = word(s, "itself") {
        return Some((src.clone(), r.to_string()));
    }
    // "that player or planeswalker" (Searing Blaze): the earlier "target player or
    // planeswalker".
    if let Some(r) = word(s, "that player or planeswalker") {
        let slot = b.targets.iter().rposition(|t| {
            matches!(t.what, TargetKind::ObjectOrPlayer(..))
                && t.text.ends_with("player or planeswalker")
        })?;
        return Some((Sel::Target(slot as u8), r.to_string()));
    }
    if let Some((sel, r)) = player_recipient(s, b) {
        return Some((sel, r.to_string()));
    }
    if let Some(r) = word(s, "any other target") {
        let mut spec = TargetSpec::any_target();
        spec.distinct_from = (0..b.targets.len() as u8).collect();
        other_than_damage_source(&mut spec, src);
        let slot = b.add_target(spec, "any other target");
        return Some((Sel::Target(slot), r.to_string()));
    }
    if let Some(r) = s.strip_prefix("each ") {
        let (f, _, rest) = parse_object_phrase(r)?;
        // "each other creature with the same name as that creature".
        let f = super::filters_relational::resolve_referent(f, b)?;
        let (f, rest) = bind_target_player(f, rest, b);
        let t = rest.trim_start();
        // "each opponent and each creature they control", "target player and each
        // creature that player controls".
        let (f, rest) = if let Some(r2) = word(t, "they control")
            .or_else(|| word(t, "that player controls"))
            .or_else(|| word(t, "that player or that planeswalker's controller controls"))
        {
            // In a later damage part ("3 damage to target player and 1 damage to each
            // creature that player controls"): the player the text named.
            let rel = players_of(prev, b).or_else(|| it_player_rel(b))?;
            (
                Filter::and(vec![f, Filter::ControlledBy(rel)]),
                r2.to_string(),
            )
        } else {
            (f, rest)
        };
        return Some((Sel::All(f), rest));
    }
    // "any target of an opponent's choice" (CR 601.2c: an opponent chooses it).
    if let Some(r) = word(s, "any target of an opponent's choice") {
        let mut spec = TargetSpec::any_target();
        spec.chosen_by_opponent = true;
        let slot = b.add_target(spec, "any target of an opponent's choice");
        return Some((Sel::Target(slot), r.to_string()));
    }
    // "target creature that player controls", "up to one target creature that player or
    // that planeswalker's controller controls": the player (or the controller of the
    // planeswalker) an earlier target is (CR 115.1: chosen in order, so the earlier
    // target is known as this one is chosen).
    for sfx in [
        " that player or that planeswalker's controller controls",
        " that player controls",
    ] {
        let Some(i) = s.find(sfx) else { continue };
        let (head, r) = (&s[..i], &s[i + sfx.len()..]);
        if !(head.starts_with("target ") || head.starts_with("up to ")) {
            continue;
        }
        let (Some(rel), Some((mut spec, tail))) = (it_player_rel(b), parse_target(head)) else {
            continue;
        };
        let TargetKind::Object(f) = &spec.what else {
            continue;
        };
        if !end(tail).is_empty() {
            continue;
        }
        spec.what = TargetKind::Object(Filter::and(vec![f.clone(), Filter::ControlledBy(rel)]));
        let player = b.it_player.clone();
        let slot = b.add_target(spec, &s[..i + sfx.len()]);
        b.it_player = player;
        return Some((Sel::Target(slot), r.to_string()));
    }
    let before = b.targets.len();
    let (sel, rest) = object_ref(s, b)?;
    distinct_from_earlier(b, before, s, &rest);
    // A targeted player becomes "that player".
    if let Sel::Target(n) = sel {
        match b.targets[n as usize].what {
            TargetKind::Player(_) => b.it_player = PlayerRef::Target(n),
            TargetKind::ObjectOrPlayer(..) => {
                b.it_player = PlayerRef::ControllerOf(Box::new(Sel::Target(n)))
            }
            _ => {}
        }
    }
    Some((sel, rest))
}

/// The player "that player" names, as a relation an object's controller can have: a
/// target player, or the controller of a target planeswalker ("that player or that
/// planeswalker's controller").
fn it_player_rel(b: &Builder) -> Option<PlayerRel> {
    match &b.it_player {
        PlayerRef::ControllerOf(sel) => match **sel {
            Sel::Target(n) => match b.targets.get(n as usize)?.what {
                TargetKind::ObjectOrPlayer(..) => Some(PlayerRel::TargetOrController(n)),
                _ => None,
            },
            _ => None,
        },
        p => player_rel_of(p),
    }
}

/// Whether `s` begins another recipient (after "and"), as opposed to another damage part.
fn starts_recipient(s: &str) -> bool {
    let s = s.trim_start();
    if s.starts_with("that much") {
        return false;
    }
    [
        "each ",
        "you",
        "target ",
        "that ",
        "its ",
        "~",
        "defending player",
        "any other target",
    ]
    .iter()
    .any(|p| s.starts_with(p))
}

/// Damage recipients: "each of up to two target creatures", or a list of items joined
/// by "and" ("each creature and each player").
fn recipients(s: &str, src: &Sel, b: &mut Builder) -> Option<(Sel, String)> {
    let s = s.trim_start();
    if let Some(r) = s.strip_prefix("each of ") {
        // "each of up to two other targets", "each of two other target creatures": other
        // than the earlier targets (the count comes first).
        let other_at = r
            .find(" other target")
            .filter(|&i| !r[..i].contains("target"));
        let probe = match other_at {
            Some(i) => format!("{}{}", &r[..i], &r[i + " other".len()..]),
            None => r.to_string(),
        };
        let (mut spec, _, rest) = counted_targets(&probe)?;
        if other_at.is_some() {
            if b.targets.is_empty() {
                return None;
            }
            spec.distinct_from = (0..b.targets.len() as u8).collect();
        }
        let r = &r[r.len() - rest.len()..];
        let rest = r;
        let text = format!("each of {}", &s["each of ".len()..s.len() - rest.len()]);
        let slot = b.add_target(spec, text.trim());
        return Some((Sel::Target(slot), rest.to_string()));
    }
    let mut items: Vec<Sel> = Vec::new();
    let mut rest = s.to_string();
    loop {
        let (sel, r) = recipient_item(&rest, src, items.last(), b)?;
        items.push(sel);
        rest = r;
        let t = rest.trim_start();
        if let Some(r2) = t.strip_prefix("and ") {
            if starts_recipient(r2) {
                rest = r2.to_string();
                continue;
            }
        }
        break;
    }
    let sel = if items.len() == 1 {
        items.pop().unwrap()
    } else {
        Sel::Union(items)
    };
    Some((sel, rest))
}

/// "AMOUNT damage divided as you choose among COUNTED-TARGETS". CR 601.2d: the division
/// is chosen as the spell is cast (or the ability put on the stack); each target gets at
/// least 1. "Any number of targets" may be zero targets (CR 107.1c), and never more than
/// the amount.
fn divided_damage(src: &Sel, amount: Value, r2: &str, b: &mut Builder) -> Option<(Effect, String)> {
    let (mut spec, any_number, tail) = counted_targets(r2)?;
    // "Up to N targets" may also be zero targets (Ravenous Gigantotherium's ruling).
    if any_number {
        spec.min = Value::c(0);
        spec.max = amount.clone();
    }
    spec.divide = Some(amount);
    let slot = b.add_target(spec, "targets (divided)");
    Some((
        Effect::DealDividedDamage {
            source: src.clone(),
            slot,
        },
        tail.to_string(),
    ))
}

/// One "AMOUNT damage to RECIPIENTS" part. Returns the effect and the unparsed tail.
fn damage_part(
    src: &Sel,
    s: &str,
    where_x: &Option<Value>,
    b: &mut Builder,
) -> Option<(Effect, String)> {
    let s = s.trim_start();
    if let Some(r) = s.strip_prefix("damage equal to ") {
        let (v, r2) = value_phrase(r, b)?;
        if let Some(r3) = strip(r2.trim_start(), "divided as you choose among ") {
            return divided_damage(src, v, r3, b);
        }
        let r3 = r2.trim_start().strip_prefix("to ")?.to_string();
        let (to, tail) = recipients(&r3, src, b)?;
        return Some((damage(src, v, to), tail));
    }
    if let Some(r) = s.strip_prefix("damage to ") {
        let before = b.it.clone();
        let (to, tail) = recipients(r, src, b)?;
        let r2 = tail.trim_start().strip_prefix("equal to ")?.to_string();
        // "Exile cards ... until you exile a nonland card. ~ deals damage to any target
        // equal to that card's mana value": "that card" is the card named before, never
        // the permanent or player the damage is dealt to (who stays "it" afterwards).
        let (v, tail2) = if r2.starts_with("that card") {
            let recipient = std::mem::replace(&mut b.it, before);
            let read = value_phrase(&r2, b);
            b.it = recipient;
            read?
        } else {
            value_phrase(&r2, b)?
        };
        return Some((damage(src, v, to), tail2));
    }
    // CR 107.1a: "half X damage, rounded up, to you" (Eternal Flame): rounded as the
    // text says.
    if let Some(h) = s.strip_prefix("half ") {
        let (amount, r) = amount_phrase(h, where_x)?;
        let r = strip(r, "damage")?;
        let (up, r) = match r.strip_prefix(", rounded up,") {
            Some(r) => (true, r),
            None => (false, r.strip_prefix(", rounded down,")?),
        };
        let r = strip(r, "to")?;
        let (to, tail) = recipients(r, src, b)?;
        let half = Value::Div(Box::new(amount), 2, up);
        return Some((damage(src, half, to), tail));
    }
    let (amount, r) = amount_phrase(s, where_x)?;
    let r = strip(r, "damage")?;
    if let Some(r2) = strip(r, "divided as you choose among ") {
        return divided_damage(src, amount, r2, b);
    }
    let r = strip(r, "to")?;
    let (to, tail) = recipients(r, src, b)?;
    Some((damage(src, amount, to), tail))
}

/// The source of a damage clause: "~ deals", "it deals", "target creature deals".
fn damage_source(l: &str, verb: &str, b: &mut Builder) -> Option<(Sel, String)> {
    if let Some(r) = l.strip_prefix(&format!("~{verb}")) {
        return Some((Sel::This, r.to_string()));
    }
    let (sel, rest) = object_ref(l, b)?;
    let r = rest.trim_start().strip_prefix(verb.trim_start())?;
    Some((sel, r.to_string()))
}

fn damage_clause(l: &str, b: &mut Builder, verb: &str) -> Option<Effect> {
    // ", where x is VALUE" defines X for the whole clause.
    let (l, where_text) = match l.split_once(", where x is ") {
        Some((head, v)) => (head, Some(v)),
        None => (l, None),
    };
    let first_target = b.targets.len();
    // The source comes first (its target, if any, is first in the text).
    let (src, rest) = damage_source(l, verb, b)?;
    // "X ... where X is its power": "its" is the source, unless an earlier instruction
    // gave "it" an antecedent of its own ("Amass Orcs 2. When you do, ~ deals X damage
    // ..., where X is the amassed Army's power").
    let where_x = match where_text {
        Some(v) => {
            let saved = b.it.clone();
            if matches!(b.it, Sel::This)
                || super::oracle_hardening_referents::is_no_referent(&b.it)
                || matches!(src, Sel::Target(_))
            {
                b.it = src.clone();
            }
            let (val, tail) = value_phrase(v, b)?;
            b.it = saved;
            if !end(&tail).is_empty() {
                return None;
            }
            Some(val)
        }
        None => None,
    };
    let mut effects = Vec::new();
    let mut r = rest;
    loop {
        let (mut e, tail) = damage_part(&src, &r, &where_x, b)?;
        // "deals damage equal to N to target player and that much damage to up to one
        // target creature" (Dragonspark Reactor): a later part's "that much" is the amount
        // the previous part states, dealt even if that part's recipient became illegal
        // (CR 608.2b).
        if let (Effect::DealDamage { amount, .. }, Some(Effect::DealDamage { amount: prev, .. })) =
            (&mut e, effects.last())
        {
            if matches!(amount, Value::EventAmount) {
                *amount = prev.clone();
            }
        }
        effects.push(e);
        let t = end(&tail);
        if t.is_empty() {
            break;
        }
        r = t.strip_prefix("and ")?.to_string();
    }
    // The defined X is also the number of targets ("to each of up to X targets, where X
    // is the number of times he was kicked").
    if let Some(x) = &where_x {
        let x = super::r107_numbers::nonnegative(x.clone());
        for i in first_target..b.targets.len() {
            b.targets[i] = super::r107_numbers::substitute_x_in_target(&b.targets[i], &x)?;
        }
    }
    Some(Effect::seq(effects))
}

/// Damage clauses the core damage pattern doesn't handle.
fn p_damage(l: &str, b: &mut Builder) -> Option<Effect> {
    // "you may have ~ deal 3 damage to ..." (the controller chooses).
    if let Some(r) = l.strip_prefix("you may have ") {
        let e = damage_clause(r, b, " deal ")?;
        return Some(Effect::May {
            who: PlayerRef::You,
            effect: Box::new(e),
        });
    }
    // "each creature deals damage to itself equal to its power".
    if let Some(r) = l.strip_prefix("each ") {
        let (f, _, rest) = parse_object_phrase(r)?;
        let t = rest.trim();
        if t == "deals damage to itself equal to its power" {
            const EACH: Var = vars::USER + 41;
            let me = Sel::Var(EACH);
            return Some(Effect::ForEach {
                sel: Sel::All(f),
                var: EACH,
                effect: Box::new(damage(
                    &me,
                    Value::PowerOf(Box::new(me.clone())),
                    me.clone(),
                )),
            });
        }
        return None;
    }
    damage_clause(l, b, " deals ")
}

inventory::submit! { EffectPattern { name: "damage_removal: damage", priority: 50, parse: p_damage } }

// ---------------------------------------------------------------------------
// Prevention (CR 615)
// ---------------------------------------------------------------------------

/// Recipients of prevention: targets, "~", "you", pronouns.
fn prevent_recipient(s: &str, b: &mut Builder) -> Option<(Sel, String)> {
    let s = s.trim_start();
    if let Some(r) = word(s, "you") {
        return Some((Sel::Players(PlayerRef::You), r.to_string()));
    }
    for p in ["him", "her"] {
        if let Some(r) = word(s, p) {
            return Some((Sel::This, r.to_string()));
        }
    }
    object_ref(s, b)
}

/// "prevent the next N damage that would be dealt to X this turn", "prevent all [combat]
/// damage that would be dealt to X this turn".
fn p_prevent(l: &str, b: &mut Builder) -> Option<Effect> {
    let r = l.strip_prefix("prevent ")?;
    let (amount, r) = if let Some(r) = r.strip_prefix("the next ") {
        let (n, r) = parse_number(r)?;
        (Some(n), r)
    } else if let Some(r) = r.strip_prefix("all ") {
        (None, r)
    } else {
        return None;
    };
    let r = r.trim_start();
    let (combat_only, r) = match r.strip_prefix("combat ") {
        Some(x) => (true, x),
        None => (false, r),
    };
    let r = r.strip_prefix("damage that would be dealt ")?;
    // "... to X this turn" or "... this turn to X"
    let (to, tail) = if let Some(x) = r.strip_prefix("this turn to ") {
        let (to, tail) = prevent_recipient(x, b)?;
        (to, tail)
    } else {
        let x = r.strip_prefix("to ")?;
        let (to, tail) = prevent_recipient(x, b)?;
        let tail = tail.trim().strip_prefix("this turn")?.to_string();
        (to, tail)
    };
    if !end(&tail).is_empty() {
        return None;
    }
    // A "next N damage" shield on a combat-only basis isn't printed; keep it simple.
    if amount.is_some() && combat_only {
        return None;
    }
    // "All damage that would be dealt to creatures this turn" applies to whatever is a
    // creature when the damage would be dealt (damage_removal_prevention.rs).
    if amount.is_none() && matches!(to, Sel::All(_)) {
        return None;
    }
    Some(Effect::PreventDamage {
        to,
        amount,
        duration: Duration::EndOfTurn,
        combat_only,
        then: None,
    })
}

inventory::submit! { EffectPattern { name: "damage_removal: prevent", priority: 50, parse: p_prevent } }

/// "damage can't be prevented this turn".
fn p_cant_prevent(l: &str, _b: &mut Builder) -> Option<Effect> {
    match l {
        "damage can't be prevented this turn" | "all damage can't be prevented this turn" => {
            Some(Effect::AddRestriction {
                restriction: Restriction::DamageCantBePrevented,
                duration: Duration::EndOfTurn,
            })
        }
        _ => None,
    }
}

inventory::submit! { EffectPattern { name: "damage_removal: can't be prevented", priority: 50, parse: p_cant_prevent } }

// ---------------------------------------------------------------------------
// "If that creature would die this turn, exile it instead" (CR 614.1a, 614.6)
// ---------------------------------------------------------------------------

fn p_exile_instead(l: &str, b: &mut Builder) -> Option<Effect> {
    let r = l.strip_prefix("if ")?;
    let (who, rest) = r.split_once(" would die this turn, ")?;
    if rest != "exile it instead" {
        return None;
    }
    let filter = match who {
        "that creature" | "that creature or planeswalker" | "that permanent" | "it" => {
            Filter::In(Box::new(b.it.clone()))
        }
        "a creature dealt damage this way" => Filter::and(vec![
            Filter::In(Box::new(Sel::Var(vars::DAMAGED))),
            Filter::creature(),
        ]),
        "a permanent dealt damage this way"
        | "a creature or planeswalker dealt damage this way" => {
            Filter::In(Box::new(Sel::Var(vars::DAMAGED)))
        }
        // "If a permanent dealt damage by ~ would die this turn, exile it instead." (a
        // paragraph of its own, Torch the Tower): whatever this spell or ability dealt
        // damage to this turn.
        "a permanent dealt damage by ~" => Filter::DealtDamageThisTurnBy(Box::new(Sel::This)),
        "a creature dealt damage by ~" => Filter::and(vec![
            Filter::creature(),
            Filter::DealtDamageThisTurnBy(Box::new(Sel::This)),
        ]),
        // "the creature an opponent controls": a target named again (Unnatural
        // Aggression).
        w => match super::replacements_4::target_named_again(w, b) {
            Some((sel, rest)) if rest.is_empty() => Filter::In(Box::new(sel)),
            _ => return None,
        },
    };
    // "Dies" means put into a graveyard from the battlefield (CR 700.4).
    Some(Effect::AddReplacement {
        def: ReplacementDef {
            event: ReplacementEvent::ZoneChange {
                filter,
                from: Some(ZoneKind::Battlefield),
                to: Some(ZoneKind::Graveyard),
            },
            action: ReplacementAction::MoveInstead(Destination::zone(ZoneKind::Exile)),
            self_replacement: false,
            optional: false,
        },
        duration: Duration::EndOfTurn,
        uses: None,
    })
}

inventory::submit! { EffectPattern { name: "damage_removal: exile instead", priority: 50, parse: p_exile_instead } }

// ---------------------------------------------------------------------------
// Destroy / exile / bounce
// ---------------------------------------------------------------------------

/// "[up to one] other target ..." / "another target ..." after earlier targets of the
/// same ability: the new targets must be different objects from those (CR 115.3 allows
/// the same object for different instances of "target" unless the text says otherwise).
/// `text` is the reference that was parsed and `rest` what followed it.
fn distinct_from_earlier(b: &mut Builder, before: usize, text: &str, rest: &str) {
    let text = text.trim();
    let consumed = text
        .get(..text.len().saturating_sub(rest.len()))
        .unwrap_or(text);
    if before == 0
        || b.targets.len() == before
        || !(consumed.contains("other target") || consumed.contains("another target"))
    {
        return;
    }
    for t in &mut b.targets[before..] {
        t.distinct_from = (0..before as u8).collect();
    }
}

/// Two object references joined by "and": "target creature and target land".
fn pair_refs(s: &str, b: &mut Builder) -> Option<Sel> {
    let (a, rest) = object_ref(s, b)?;
    let r = rest.trim_start().strip_prefix("and ")?;
    let before = b.targets.len();
    let (c, tail) = object_ref(r, b)?;
    distinct_from_earlier(b, before, r, &tail);
    if !end(&tail).is_empty() {
        return None;
    }
    Some(Sel::Union(vec![a, c]))
}

/// "destroy target creature and target land", "exile target creature and target land".
fn p_pair(l: &str, b: &mut Builder) -> Option<Effect> {
    if let Some(r) = l.strip_prefix("destroy ") {
        let what = pair_refs(r, b)?;
        return Some(Effect::Destroy {
            what,
            no_regen: false,
        });
    }
    if let Some(r) = l.strip_prefix("exile ") {
        let what = pair_refs(r, b)?;
        return Some(Effect::Exile {
            what,
            face_down: false,
            link: false,
        });
    }
    None
}

inventory::submit! { EffectPattern { name: "damage_removal: destroy/exile pair", priority: 50, parse: p_pair } }

/// "exile target nonland permanent an opponent controls until ~ leaves the battlefield",
/// "... until an opponent becomes the monarch" (CR 610.3).
fn p_exile_until(l: &str, b: &mut Builder) -> Option<Effect> {
    let r = l.strip_prefix("exile ")?;
    let (r, until) = if let Some(r) = r.strip_suffix(" until ~ leaves the battlefield") {
        (r, UntilEvent::SourceLeavesBattlefield)
    } else if let Some((r, other)) = r
        .strip_suffix(" leaves the battlefield")
        .and_then(|x| x.split_once(" until target "))
    {
        // "Exile target creature ... until target enchantment you control leaves the
        // battlefield" (Calix, Destiny's Hand): the other target, as the effect begins.
        // The exiled object is named (and targeted) first.
        let n = b.targets.len();
        let (what, tail) = object_ref(r, b)?;
        if !end(&tail).is_empty() || !matches!(what, Sel::Target(_)) {
            b.targets.truncate(n);
            return None;
        }
        let (o, tail) = object_ref(&format!("target {other}"), b)?;
        let Sel::Target(slot) = o else {
            b.targets.truncate(n);
            return None;
        };
        if !end(&tail).is_empty() {
            b.targets.truncate(n);
            return None;
        }
        return Some(Effect::ExileUntil {
            what,
            until: UntilEvent::TargetLeavesBattlefield(slot),
        });
    } else {
        let r = r.strip_suffix(" until an opponent becomes the monarch")?;
        (r, UntilEvent::OpponentBecomesMonarch)
    };
    let (what, tail) = match object_ref(r, b) {
        Some(x) => x,
        // "exile another artifact you control until ~ leaves the battlefield" (Idris): a
        // permanent its controller chooses as the effect resolves.
        None => {
            let one = r
                .strip_prefix("a ")
                .or_else(|| r.strip_prefix("an "))
                .or_else(|| r.starts_with("another ").then_some(r))?;
            let (filter, plural, tail) = parse_object_phrase(one)?;
            if plural || filter.zone().is_some_and(|z| z != ZoneKind::Battlefield) {
                return None;
            }
            let chosen = Sel::Choose {
                chooser: PlayerRef::You,
                filter,
                count: Value::c(1),
                up_to: false,
                store: None,
            };
            (chosen, tail.to_string())
        }
    };
    if !end(&tail).is_empty() {
        return None;
    }
    // Only permanents: the return puts them back onto the battlefield.
    let on_battlefield = match &what {
        Sel::Target(slot) => match &b.targets[*slot as usize].what {
            TargetKind::Object(f) => f.zone().is_none_or(|z| z == ZoneKind::Battlefield),
            _ => false,
        },
        Sel::All(f) => f.zone().is_none_or(|z| z == ZoneKind::Battlefield),
        // "exile another artifact you control until ~ leaves the battlefield" (Idris): a
        // permanent chosen as the effect resolves.
        Sel::Choose { filter, .. } => filter.zone().is_none_or(|z| z == ZoneKind::Battlefield),
        _ => false,
    };
    if !on_battlefield {
        return None;
    }
    Some(Effect::ExileUntil { what, until })
}

inventory::submit! { EffectPattern { name: "damage_removal: exile until", priority: 50, parse: p_exile_until } }

/// Graveyard exile: "exile target player's graveyard", "exile all graveyards", "exile
/// each opponent's graveyard", "exile your graveyard", "exile all cards from target
/// player's graveyard", "exile all creature cards from target player's graveyard".
fn p_exile_graveyard(l: &str, b: &mut Builder) -> Option<Effect> {
    let r = l.strip_prefix("exile ")?;
    // "all [kind] cards from [graveyard]": only the cards of that kind.
    let (kind, r) = match r.strip_prefix("all ").and_then(|x| x.split_once(" from ")) {
        Some(("cards", gy)) => (None, gy),
        Some((kind, gy)) if kind.ends_with(" cards") => {
            (Some(super::card_flow_search::card_filter(kind, b)?), gy)
        }
        _ => (None, r),
    };
    let gy = |rel: Option<PlayerRel>| {
        let mut v = vec![Filter::InZone(ZoneKind::Graveyard)];
        if let Some(rel) = rel {
            v.push(Filter::OwnedBy(rel));
        }
        v.extend(kind.clone());
        Filter::and(v)
    };
    let filter = match r {
        "all graveyards" | "each graveyard" => gy(None),
        "your graveyard" => gy(Some(PlayerRel::You)),
        "each opponent's graveyard" | "all opponents' graveyards" => gy(Some(PlayerRel::Opponent)),
        // (Without a tracked antecedent "that player" still defaults to "you".)
        "that player's graveyard" if !matches!(b.it_player, PlayerRef::You) => {
            gy(Some(player_rel_of(&b.it_player)?))
        }
        "target player's graveyard" | "target opponent's graveyard" => {
            let (pf, text) = if r.starts_with("target player") {
                (PlayerFilter::Any, "target player")
            } else {
                (PlayerFilter::Opponent, "target opponent")
            };
            let slot = b.add_target(TargetSpec::player(pf, text), text);
            b.it_player = PlayerRef::Target(slot);
            gy(Some(PlayerRel::Target(slot)))
        }
        _ => return None,
    };
    Some(Effect::Exile {
        what: Sel::All(filter),
        face_down: false,
        link: false,
    })
}

inventory::submit! { EffectPattern { name: "damage_removal: exile graveyard", priority: 50, parse: p_exile_graveyard } }

/// Non-targeted bounce: "return a land you control to its owner's hand", "return two
/// creatures you control to their owner's hand".
fn p_bounce_choose(l: &str, _b: &mut Builder) -> Option<Effect> {
    let r = l.strip_prefix("return ")?;
    let (n, r) = parse_number(r)?;
    let n = n.as_const()?;
    let (f, _, tail) = parse_object_phrase(r)?;
    let tail = tail.trim();
    // Only permanents the controller controls are chosen this way.
    let yours = match &f {
        Filter::And(v) => v
            .iter()
            .any(|x| matches!(x, Filter::ControlledBy(PlayerRel::You))),
        _ => false,
    };
    if !yours {
        return None;
    }
    if !matches!(
        tail,
        "to its owner's hand" | "to their owner's hand" | "to their owners' hands"
    ) {
        return None;
    }
    Some(Effect::Move {
        what: Sel::Choose {
            chooser: PlayerRef::You,
            filter: f,
            count: Value::c(n),
            up_to: false,
            store: None,
        },
        to: Destination::zone(ZoneKind::Hand),
    })
}

inventory::submit! { EffectPattern { name: "damage_removal: bounce (choose)", priority: 50, parse: p_bounce_choose } }

/// Edicts: "each opponent sacrifices a creature of their choice", "target player
/// sacrifices an artifact or creature of their choice".
fn p_edict(l: &str, b: &mut Builder) -> Option<Effect> {
    let r = l.strip_suffix(" of their choice")?;
    let (who, rest) = player_ref(r, b)?;
    let rest = rest.trim().strip_prefix("sacrifices ")?;
    let (n, r2) = parse_number(rest)?;
    let (f, _, tail) = parse_object_phrase(r2)?;
    if !end(tail).is_empty() {
        return None;
    }
    // "You gain life equal to that creature's toughness": the permanent one player
    // sacrificed this way (last known information).
    if n.as_const() == Some(1)
        && !matches!(
            who,
            PlayerRef::EachOpponent | PlayerRef::EachPlayer | PlayerRef::EachOtherPlayer
        )
    {
        b.it_is_sacrificed();
    }
    Some(Effect::Sacrifice {
        who,
        filter: f,
        count: n,
    })
}

inventory::submit! { EffectPattern { name: "damage_removal: edict", priority: 50, parse: p_edict } }

/// Parses "destroy/exile/sacrifice/return X [to its owner's hand] at end of combat|at
/// the beginning of the next end step" (or with the time first: "at the beginning of the
/// next end step, sacrifice it"). Returns (verb, object text, tail, step).
pub(crate) fn delayed_parts(l: &str) -> Option<(&'static str, &str, TriggerStep)> {
    let (body, step) = if let Some(x) = l.strip_suffix(" at end of combat") {
        (x, TriggerStep::EndOfCombat)
    } else if let Some(x) = l.strip_suffix(" at the beginning of the next end step") {
        (x, TriggerStep::End)
    } else if let Some(x) = l.strip_prefix("at end of combat, ") {
        (x, TriggerStep::EndOfCombat)
    } else if let Some(x) = l.strip_prefix("at the beginning of the next end step, ") {
        (x, TriggerStep::End)
    } else {
        return None;
    };
    let (verb, r) = if let Some(r) = body.strip_prefix("destroy ") {
        ("destroy", r)
    } else if let Some(r) = body.strip_prefix("exile ") {
        ("exile", r)
    } else if let Some(r) = body.strip_prefix("sacrifice ") {
        ("sacrifice", r)
    } else if let Some(r) = body.strip_prefix("return ") {
        ("return", r)
    } else {
        return None;
    };
    Some((verb, r, step))
}

/// Whether the words after the verb name a group ("sacrifice them", "those creatures").
pub(crate) fn names_a_group(r: &str) -> bool {
    ["them", "those ", "the tokens"]
        .iter()
        .any(|p| r.starts_with(p))
}

/// Builds "store the object now; at the step, destroy/exile/bounce it" (CR 603.7).
/// Delayed triggers keep the creating ability's variables, not its targets or event.
/// `several`: the objects are a group ([`names_a_group`]); so are created tokens, as an
/// effect may create more of them than the text says (Doubling Season).
pub(crate) fn delayed_removal(
    verb: &str,
    what: Sel,
    several: bool,
    tail: &str,
    step: TriggerStep,
) -> Option<Effect> {
    let delayed = Sel::Var(DELAYED);
    let several = several || matches!(what, Sel::Var(vars::CREATED) | Sel::Union(_));
    let effect = match (verb, tail) {
        ("destroy", "") => Effect::Destroy {
            what: delayed,
            no_regen: false,
        },
        ("exile", "") => Effect::Exile {
            what: delayed,
            face_down: false,
            link: false,
        },
        // "Sacrifice them": those you still control (as much as possible, CR 609.3).
        ("sacrifice", "") if several => Effect::SacrificeObjects {
            what: Sel::All(Filter::And(vec![
                Filter::In(Box::new(delayed)),
                Filter::ControlledBy(PlayerRel::You),
            ])),
        },
        // "Sacrifice it": only its controller can sacrifice it, so nothing happens if
        // you no longer control it (CR 701.21a).
        ("sacrifice", "") => Effect::If {
            cond: Condition::SelMatches(delayed.clone(), Filter::ControlledBy(PlayerRel::You)),
            then: Box::new(Effect::SacrificeObjects { what: delayed }),
            otherwise: Box::new(Effect::Noop),
        },
        // "Return it to your hand": a card goes to its owner's hand (CR 400.3).
        (
            "return",
            "to its owner's hand"
            | "to their owners' hands"
            | "to their owner's hand"
            | "to your hand",
        ) => Effect::Move {
            what: delayed,
            to: Destination::zone(ZoneKind::Hand),
        },
        _ => return None,
    };
    Some(Effect::seq(vec![
        Effect::Store {
            var: DELAYED,
            sel: what,
        },
        Effect::AtNext {
            step,
            effect: Box::new(effect),
        },
    ]))
}

/// Delayed removal of an object named earlier: "destroy that creature at end of combat",
/// "return that creature to its owner's hand at end of combat", "destroy it at the
/// beginning of the next end step" (CR 603.7).
fn p_delayed_removal(l: &str, b: &mut Builder) -> Option<Effect> {
    let (verb, r, step) = delayed_parts(l)?;
    // "destroy that Wall at end of combat": the creature the trigger is about, by its
    // subtype.
    let renamed = super::basic_effects_targets::that_subtype_as_creature(r);
    let r = renamed.as_deref().unwrap_or(r);
    let n_targets = b.targets.len();
    let (first, tail) = object_ref(r, b)?;
    // "destroy it and ~ at end of combat", "destroy it and all creatures it blocked this
    // turn": both objects.
    let mut sels = vec![first];
    let mut tail = tail;
    if let Some(x) = tail.trim_start().strip_prefix("and ") {
        let x = match x.strip_suffix(" it blocked this turn") {
            Some(h) if matches!(b.it, Sel::This) || sels.iter().any(|s| matches!(s, Sel::This)) => {
                format!("{h} ~ blocked this turn")
            }
            _ => x.to_string(),
        };
        let (second, t2) = object_ref(&x, b)?;
        sels.push(second);
        tail = t2;
    }
    // Only objects named earlier (no new targets for a delayed effect), and only ones that
    // can't have changed zones since: the source or trigger object in the first sentence
    // of a triggered ability, or a targeted permanent. (A pronoun after "create a token"
    // or "return ... to the battlefield" is handled by `f_delayed_after`.) A group of
    // creatures ("all creatures it blocked this turn") is the group at that time.
    if b.targets.len() != n_targets {
        return None;
    }
    let several = sels.len() > 1;
    let safe = |what: &Sel| match what {
        Sel::This | Sel::TriggerObject | Sel::TriggerLki => {
            (b.in_trigger && b.sentences == 0) || (several && matches!(what, Sel::This))
        }
        Sel::AttachedTo => true,
        Sel::Target(n) => matches!(
            &b.targets[*n as usize].what,
            TargetKind::Object(f) if f.zone().is_none_or(|z| z == ZoneKind::Battlefield)
        ),
        Sel::All(_) => several,
        _ => false,
    };
    if !sels.iter().all(safe) {
        return None;
    }
    let what = if several {
        Sel::Union(sels)
    } else {
        sels.pop()?
    };
    delayed_removal(verb, what, names_a_group(r), tail.trim(), step)
}

inventory::submit! { EffectPattern { name: "damage_removal: delayed removal", priority: 50, parse: p_delayed_removal } }

/// "Create a token ... Exile it at the beginning of the next end step", "Return target
/// creature card ... to the battlefield. Exile it at ...": the pronoun names the new
/// objects the previous effect created or put onto the battlefield.
fn f_delayed_after(l: &str, prev: &mut Effect, b: &mut Builder) -> bool {
    // "You may create a token that's a copy of that creature. Exile that token at end of
    // combat." (Mirror Mockery): the tokens an optional instruction created.
    let mut optional_create = false;
    let var = match last_effect(prev) {
        Effect::CreateToken { .. }
        | Effect::CreateTokenWithPT { .. }
        | Effect::CreateTokenCopy { .. } => vars::CREATED,
        Effect::Move { to, .. } if to.zone == ZoneKind::Battlefield => vars::IT,
        _ => {
            if super::tokens_copies_create::last_create(prev).is_none() {
                return false;
            }
            optional_create = true;
            vars::CREATED
        }
    };
    let Some((verb, r, step)) = delayed_parts(l) else {
        return false;
    };
    let mut tail = None;
    for p in [
        "it",
        "them",
        "that token",
        "those tokens",
        "the token",
        "the tokens",
        "that creature",
        "those creatures",
    ] {
        if let Some(x) = word(r, p) {
            tail = Some(x);
            break;
        }
    }
    let Some(tail) = tail else {
        return false;
    };
    let Some(e) = delayed_removal(verb, Sel::Var(var), names_a_group(r), tail.trim(), step) else {
        return false;
    };
    // Later pronouns name the same new objects.
    b.it = Sel::Var(var);
    if optional_create {
        return super::tokens_copies_create::append_after_create(prev, e);
    }
    let old = std::mem::take(prev);
    *prev = Effect::seq(vec![old, e]);
    true
}

inventory::submit! { FollowupPattern { name: "damage_removal: delayed after create/return", priority: 50, apply: f_delayed_after } }

/// The delayed "sacrifice it" created by `delayed_removal` at the end of an effect.
fn delayed_sacrifice(e: &mut Effect) -> Option<&mut Effect> {
    match e {
        Effect::Seq(v) => v.last_mut().and_then(delayed_sacrifice),
        Effect::AtNext { effect, .. } => {
            let e = &mut **effect;
            // "Sacrifice them" (see `delayed_removal`).
            if matches!(e, Effect::SacrificeObjects { .. }) {
                return Some(e);
            }
            match e {
                Effect::If { then, .. } if matches!(**then, Effect::SacrificeObjects { .. }) => {
                    Some(&mut **then)
                }
                _ => None,
            }
        }
        _ => None,
    }
}

/// "At the beginning of the next end step, sacrifice it. If you do, you gain life equal to
/// its toughness.": the "if you do" part happens in the delayed trigger, after the
/// sacrifice, and "it" is the sacrificed permanent (last known information).
fn f_delayed_if_you_do(l: &str, prev: &mut Effect, b: &mut Builder) -> bool {
    let Some(r) = l.strip_prefix("if you do, ") else {
        return false;
    };
    let Some(then) = delayed_sacrifice(prev) else {
        return false;
    };
    let targets = b.targets.len();
    let it = std::mem::replace(&mut b.it, Sel::Var(DELAYED));
    let e = crate::oracle::effects::parse_clause(r, b);
    b.it = it;
    let Some(e) = e.filter(|_| b.targets.len() == targets) else {
        return false;
    };
    let sac = std::mem::replace(then, Effect::Noop);
    *then = Effect::Seq(vec![
        sac,
        Effect::If {
            cond: Condition::PrevHappened,
            then: Box::new(e),
            otherwise: Box::new(Effect::Noop),
        },
    ]);
    true
}

inventory::submit! { FollowupPattern { name: "damage_removal: if you do after a delayed sacrifice", priority: 45, apply: f_delayed_if_you_do } }

// ---------------------------------------------------------------------------
// Follow-up sentences
// ---------------------------------------------------------------------------

/// Marks the last destroy effect (in sequence order) as "can't be regenerated".
fn set_no_regen(e: &mut Effect) -> bool {
    match e {
        Effect::Destroy { no_regen, .. } => {
            *no_regen = true;
            true
        }
        Effect::Seq(v) => v.iter_mut().rev().any(set_no_regen),
        Effect::May { effect, .. } => set_no_regen(effect),
        Effect::If { then, .. } => set_no_regen(then),
        // "Destroy target creature unless its controller pays ...".
        Effect::PayOptional {
            then, otherwise, ..
        } => set_no_regen(otherwise) || set_no_regen(then),
        Effect::ForEach { effect, .. } | Effect::ForEachPlayer { effect, .. } => {
            set_no_regen(effect)
        }
        _ => false,
    }
}

/// "It can't be regenerated." / "They can't be regenerated." / "A creature destroyed this
/// way can't be regenerated." (CR 701.19c).
fn f_no_regen(l: &str, prev: &mut Effect, _b: &mut Builder) -> bool {
    let ok = matches!(
        l,
        "it can't be regenerated"
            | "they can't be regenerated"
            | "that creature can't be regenerated"
            | "the creature can't be regenerated"
            | "a creature destroyed this way can't be regenerated"
            | "creatures destroyed this way can't be regenerated"
            | "permanents destroyed this way can't be regenerated"
            | "artifacts destroyed this way can't be regenerated"
            | "lands destroyed this way can't be regenerated"
    );
    ok && set_no_regen(prev)
}

inventory::submit! { FollowupPattern { name: "damage_removal: can't be regenerated", priority: 50, apply: f_no_regen } }

/// The last effect of a sequence (in execution order).
fn last_effect(e: &Effect) -> &Effect {
    match e {
        Effect::Seq(v) => v.last().map_or(e, last_effect),
        other => other,
    }
}

/// "to the battlefield [tapped] [transformed] under its owner's control" etc. `owned`
/// is the selection whose owners control the returned objects.
pub(crate) fn battlefield_destination(s: &str, owned: Sel) -> Option<Destination> {
    let mut r = s.strip_prefix("to the battlefield")?.trim_start();
    let mut d = Destination::battlefield();
    let mut owner = false;
    loop {
        if let Some(x) = r.strip_prefix("tapped") {
            d.tapped = true;
            r = x.trim_start();
        } else if let Some(x) = r.strip_prefix("face down") {
            // "return it to the battlefield face down" (Shorecrasher Elemental): a 2/2
            // face-down creature that can be turned face up for its morph cost (CR 708.2).
            d.face_down = true;
            r = x.trim_start();
        } else if let Some(x) = r
            .strip_prefix("and attacking")
            .or_else(|| r.strip_prefix("attacking"))
        {
            // "tapped and attacking" (The Neutrinos): attacking, never declared as an
            // attacker (CR 506.3, 508.4).
            d.attacking = true;
            r = x.trim_start();
        } else if let Some(x) = r
            .strip_prefix("transformed")
            // CR 712.11a: "converted" also means with its back face up.
            .or_else(|| r.strip_prefix("converted"))
        {
            d.transformed = true;
            r = x.trim_start();
        } else if let Some(x) = r
            .strip_prefix("under its owner's control")
            .or_else(|| r.strip_prefix("under their owner's control"))
            .or_else(|| r.strip_prefix("under their owners' control"))
        {
            owner = true;
            r = x.trim_start();
        } else if let Some(x) = r.strip_prefix("under your control") {
            r = x.trim_start();
        } else if let Some(x) = r.strip_prefix("with ") {
            // "with a +1/+1 counter on it" (Parting Gust).
            d.with_counters = super::levels_classes_sagas_transformed::with_counters_on_it(x)?;
            r = "";
        } else {
            break;
        }
    }
    if !r.is_empty() {
        return None;
    }
    d.controller = Some(if owner {
        // Each card returns under its own owner's control (see `move_to_destination`).
        PlayerRef::OwnerOf(Box::new(owned))
    } else {
        PlayerRef::You
    });
    Some(d)
}

/// "[Exile X], then return it to the battlefield under its owner's control" and "Return
/// that card to the battlefield under its owner's control at the beginning of the next
/// end step" (or "At the beginning of the next end step, return that card ...") after an
/// exile: the returned object is the card in exile — a new object
/// (CR 400.7), not the original target. Also "You may exile ~. If you do, return it to
/// the battlefield under its owner's control." (Estrid's Invocation).
fn f_return_exiled(l: &str, prev: &mut Effect, b: &mut Builder) -> bool {
    let (l, if_you_do) = match l.strip_prefix("if you do, ") {
        Some(r) => (r, true),
        None => (l, false),
    };
    let what = match (last_effect(prev), if_you_do) {
        // "Exile up to one target creature ... If you do, return it ..." (Roll-Roll-Roll-
        // Roll): only if something was exiled.
        (Effect::Exile { what, .. }, _) => what.clone(),
        (Effect::May { effect, .. }, true) => match &**effect {
            Effect::Exile { what, .. } => what.clone(),
            _ => return false,
        },
        _ => return false,
    };
    // "At the beginning of the next end step, return that card ..." (Long Road Home).
    let (l, leading_step) = match l.strip_prefix("at the beginning of the next end step, ") {
        Some(r) => (r, true),
        None => (l, false),
    };
    let Some(r) = l.strip_prefix("return ") else {
        return false;
    };
    let mut pronoun_it = false;
    let mut plural = false;
    let mut rest = None;
    for p in [
        "it ",
        "that card ",
        "them ",
        "those cards ",
        "the exiled card ",
        "the exiled cards ",
        "that creature ",
    ] {
        if let Some(x) = r.strip_prefix(p) {
            pronoun_it = p == "it ";
            plural = matches!(p, "them " | "those cards ");
            rest = Some(x);
            break;
        }
    }
    let Some(rest) = rest else {
        return false;
    };
    // The pronoun must name what was just exiled.
    // "Exile all creatures. ... return those cards ..." (Planar Guide): every card the
    // exile moved.
    let same = format!("{:?}", b.it) == format!("{what:?}")
        || (pronoun_it && matches!(what, Sel::This))
        || (plural && matches!(what, Sel::All(_)));
    if !same {
        return false;
    }
    let (dest_s, step) = match rest.strip_suffix(" at the beginning of the next end step") {
        Some(x) => (x, Some(TriggerStep::End)),
        None if leading_step => (rest, Some(TriggerStep::End)),
        None => (rest, None),
    };
    let effects = match step {
        None => {
            let Some(dest) = battlefield_destination(dest_s, Sel::Var(vars::IT)) else {
                return false;
            };
            // "It gains first strike until end of turn": the returned permanent.
            b.it = Sel::Var(vars::IT);
            vec![Effect::Move {
                what: Sel::Var(vars::IT),
                to: dest,
            }]
        }
        Some(step) => {
            // The delayed trigger keeps this ability's variables (CR 603.7c).
            let Some(dest) = battlefield_destination(dest_s, Sel::Var(DELAYED)) else {
                return false;
            };
            vec![
                Effect::Store {
                    var: DELAYED,
                    sel: Sel::Var(vars::IT),
                },
                Effect::AtNext {
                    step,
                    effect: Box::new(Effect::Move {
                        what: Sel::Var(DELAYED),
                        to: dest,
                    }),
                },
            ]
        }
    };
    let effects = if if_you_do {
        vec![Effect::If {
            cond: Condition::PrevHappened,
            then: Box::new(Effect::seq(effects)),
            otherwise: Box::new(Effect::Noop),
        }]
    } else {
        effects
    };
    let old = std::mem::take(prev);
    let mut v = vec![old];
    v.extend(effects);
    *prev = Effect::seq(v);
    true
}

inventory::submit! { FollowupPattern { name: "damage_removal: return exiled", priority: 40, apply: f_return_exiled } }

/// "Exile X target creatures, then investigate X times. Return the exiled cards to the
/// battlefield tapped under their owners' control at the beginning of the next end step."
/// (Disorder in the Court): "the exiled cards" are what the sentence's exile moved, even
/// with another instruction after it; they're remembered right after the exile (CR 400.7,
/// 603.7c).
fn f_return_the_exiled_cards_later(l: &str, prev: &mut Effect, _b: &mut Builder) -> bool {
    let l = end(l);
    let Some(rest) = l
        .strip_prefix("return the exiled cards ")
        .or_else(|| l.strip_prefix("return the exiled card "))
    else {
        return false;
    };
    let Some(dest_s) = rest.strip_suffix(" at the beginning of the next end step") else {
        return false;
    };
    let Effect::Seq(v) = prev else {
        return false;
    };
    let exiles: Vec<usize> = v
        .iter()
        .enumerate()
        .filter(|(_, e)| matches!(e, Effect::Exile { .. }))
        .map(|(i, _)| i)
        .collect();
    // One exile, followed by other instructions (right after it, `f_return_exiled`).
    let [i] = exiles[..] else {
        return false;
    };
    if i + 1 == v.len() {
        return false;
    }
    let Some(dest) = battlefield_destination(dest_s, Sel::Var(DELAYED)) else {
        return false;
    };
    v.insert(
        i + 1,
        Effect::Store {
            var: DELAYED,
            sel: Sel::Var(vars::IT),
        },
    );
    v.push(Effect::AtNext {
        step: TriggerStep::End,
        effect: Box::new(Effect::Move {
            what: Sel::Var(DELAYED),
            to: dest,
        }),
    });
    true
}

inventory::submit! { FollowupPattern { name: "damage_removal: return the exiled cards later, after other instructions", priority: 41, apply: f_return_the_exiled_cards_later } }

/// "Exile up to one other target creature. At the beginning of the next end step, you may
/// pay {3}{B}. If you don't, return that card to the battlefield under its owner's
/// control." (Koya, Death from Above): the return is what the delayed ability does if the
/// cost isn't paid (CR 603.7, 118.12), and "that card" is the card in exile, a new object
/// (CR 400.7) remembered when the delayed ability is created.
fn f_unpaid_return_exiled(l: &str, prev: &mut Effect, b: &mut Builder) -> bool {
    let Some(r) = l.strip_prefix("if you don't, return ") else {
        return false;
    };
    let Some(dest_s) = ["that card ", "it "].iter().find_map(|p| r.strip_prefix(p)) else {
        return false;
    };
    // "That card" is the target the first sentence exiled: the exile left it in the
    // ability's "it" variable when the delayed ability was created.
    if !matches!(b.it, Sel::Target(_)) {
        return false;
    }
    let Effect::DelayedTrigger { body, .. } = &mut *prev else {
        return false;
    };
    let Effect::PayOptional {
        then, otherwise, ..
    } = &mut body.effect
    else {
        return false;
    };
    if !matches!(**then, Effect::Noop) || !matches!(**otherwise, Effect::Noop) {
        return false;
    }
    let Some(dest) = battlefield_destination(dest_s, Sel::Var(DELAYED)) else {
        return false;
    };
    **otherwise = Effect::Move {
        what: Sel::Var(DELAYED),
        to: dest,
    };
    let delayed = std::mem::take(prev);
    *prev = Effect::seq(vec![
        Effect::Store {
            var: DELAYED,
            sel: Sel::Var(vars::IT),
        },
        delayed,
    ]);
    true
}

inventory::submit! { FollowupPattern { name: "damage_removal: unless paid, return exiled", priority: 40, apply: f_unpaid_return_exiled } }
