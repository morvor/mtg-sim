//! Oracle patterns for flipping coins (CR 705) and rolling dice (CR 706):
//!
//! - "Flip a coin." / "Flip two coins." / "Flip a coin until you lose a flip.", followed by
//!   "If you win/lose the flip, ..." or "If the coin comes up heads/tails, ..." (a flip
//!   that only cares about heads or tails has no winner, CR 705.2).
//! - "Roll a d20." / "Roll two six-sided dice and ignore the lower roll." / "Roll a d20
//!   and add [value]." / "roll five six-sided dice and store those results on it", with a
//!   results table printed on the following lines ("1—9 | ...", "20 | ...", "15+ | ...")
//!   that is part of the same ability (CR 706.3a, 706.3b), and "(You may) roll again"
//!   (CR 706.3c).
//! - "... equal to the result" (CR 706.4), "if you rolled doubles" (CR 706.5).
//! - Statics: extra dice and ignored rolls (CR 706.6), "flip two coins and ignore one",
//!   fixed flip results (CR 705.3), optional die-roll modifiers (CR 706.2a), and stored
//!   results (CR 706.8).
//! - Triggers: "whenever you roll a die's highest natural result", "whenever you lose a
//!   coin flip".

use super::{
    BlockGroupPattern, ConditionPattern, EffectPattern, FollowupPattern, StaticPattern,
    TriggerPattern,
};
use crate::ability::*;
use crate::dice::*;
use crate::oracle::effects::{parse_clause, parse_effect_text, parse_sentence, Builder};
use crate::oracle::phrases::*;
use crate::oracle::CompileContext;
use smol_str::SmolStr;

// ---------------------------------------------------------------------------
// Results tables
// ---------------------------------------------------------------------------

/// "1—9 | text" → (1, Some(9), text); "20 | text" → (20, Some(20), text); "15+ | text" →
/// (15, None, text).
pub(super) fn table_row(line: &str) -> Option<(i64, Option<i64>, &str)> {
    // "1 — It has base toughness 1 until end of turn." (Six-Sided Die): a row printed with
    // a dash after a single number.
    let (range, text) = line.trim().split_once(" | ").or_else(|| {
        let (n, text) = line.trim().split_once(" — ")?;
        // "1 or 2 — ..." (Comet, Stellar Pup): two results.
        let digits = |s: &str| !s.is_empty() && s.chars().all(|c| c.is_ascii_digit());
        (digits(n)
            || n.split_once(" or ")
                .is_some_and(|(a, b)| digits(a) && digits(b)))
        .then_some((n, text))
    })?;
    let range = range.trim();
    // "1 or 2": two consecutive results.
    if let Some((a, b)) = range.split_once(" or ") {
        if let (Ok(a), Ok(b)) = (a.trim().parse::<i64>(), b.trim().parse::<i64>()) {
            return (b == a + 1).then_some((a, Some(b), text));
        }
    }
    // "9 or less | ..." (Druid of the Emerald Grove): every result up to N.
    if let Some(n) = range.strip_suffix(" or less") {
        return Some((i64::MIN, Some(n.trim().parse().ok()?), text));
    }
    if let Some(n) = range.strip_suffix('+') {
        return Some((n.trim().parse().ok()?, None, text));
    }
    for sep in ['—', '–', '-'] {
        if let Some((a, b)) = range.split_once(sep) {
            return Some((a.trim().parse().ok()?, Some(b.trim().parse().ok()?), text));
        }
    }
    let n: i64 = range.parse().ok()?;
    Some((n, Some(n), text))
}

/// The lines of a results table join the ability that rolls (CR 706.3b), as further
/// sentences of its effect text.
fn group_table_rows(blocks: Vec<String>, _ctx: &CompileContext) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for b in blocks {
        match out.last_mut() {
            Some(last)
                if table_row(&b).is_some()
                    && (b.contains(" | ") || last.to_lowercase().contains("roll ")) =>
            {
                // "{T}: Exile ... Roll a d20. Activate only as a sorcery. / 1—9 | ..."
                // (Wizard's Spellbook): the rows belong to the effect, before the
                // activation restriction.
                match last.rfind(" Activate only ") {
                    Some(i) if last[i..].trim_end().ends_with('.') => {
                        last.insert_str(i, &format!(" {}", b.trim()));
                    }
                    _ => {
                        last.push(' ');
                        last.push_str(b.trim());
                    }
                }
            }
            _ => out.push(b),
        }
    }
    out
}

inventory::submit! { BlockGroupPattern { name: "r706 results table", priority: 80, group: group_table_rows } }

/// The last die roll in an effect (the one a table row or "roll again" belongs to).
pub(super) fn last_roll(e: &mut Effect) -> Option<&mut DieRoll> {
    match e {
        Effect::RollDice(r) => Some(r),
        Effect::Seq(v) => v.iter_mut().rev().find_map(last_roll),
        Effect::May { effect, .. } => last_roll(effect),
        // "Roll a six-sided die. If the result is ...": a roll made only if a condition
        // holds ("if you do, roll a d20").
        Effect::If {
            then, otherwise, ..
        } if matches!(**otherwise, Effect::Noop) => last_roll(then),
        _ => None,
    }
}

/// A results table row after the sentence that rolls, or a further sentence of the last
/// row's effect.
fn f_table_row(l: &str, prev: &mut Effect, b: &mut Builder) -> bool {
    let Some(roll) = last_roll(prev) else {
        return false;
    };
    if let Some((lo, hi, text)) = table_row(l) {
        let rows = roll.table.clone();
        let e = match parse_row_text(text, b, &rows) {
            Some(e) => e,
            // "Exile target spell, then roll a d20. / 1—14 | You may cast the exiled card
            // ...": a row that continues the instruction before the roll.
            None => match super::dice_coins_4::row_after_header(text, prev, b).or_else(|| {
                let bonus = last_roll(prev)?.bonus.clone();
                super::dice_coins_4::row_about_counted(text, bonus.as_ref())
            }) {
                Some(e) => e,
                None => return false,
            },
        };
        let Some(roll) = last_roll(prev) else {
            return false;
        };
        roll.table.push(ResultRow { lo, hi, effect: e });
        return true;
    }
    // A sentence after a row continues that row's effect.
    let Some(row) = roll.table.last_mut() else {
        return false;
    };
    // "(You may) roll again." (CR 706.3c) is an instruction of its own, never about the
    // row's earlier instruction.
    let again = matches!(end(l), "roll again" | "you may roll again");
    if !again && crate::oracle_ext::apply_followup_ext(l, &mut row.effect, b) {
        return true;
    }
    let Some(e) = parse_sentence(l, b) else {
        return false;
    };
    let old = std::mem::take(&mut row.effect);
    row.effect = Effect::seq(vec![old, e]);
    true
}

inventory::submit! { FollowupPattern { name: "r706 results table row", priority: 10, apply: f_table_row } }

/// A row's effect: one sentence (a row ends at its period; further sentences are added
/// by [`f_table_row`]).
fn parse_row_text(text: &str, b: &mut Builder, rows: &[ResultRow]) -> Option<Effect> {
    let mut t = end(text.trim());
    // "1 | Trapped! — You lose 3 life.": a row's flavor words have no rules meaning.
    if let Some((flavor, rest)) = t.split_once(" — ") {
        if flavor.split_whitespace().count() <= 4 && !flavor.contains([',', '.', '|']) {
            t = rest;
        }
    }
    // "10—19 | Create two of those tokens.": the tokens an earlier row creates.
    if let Some(r) = t.strip_prefix("create ") {
        if let Some(n) = r
            .strip_suffix(" of those tokens")
            .and_then(|n| parse_number(n).filter(|(_, rest)| rest.trim().is_empty()))
        {
            let mut e = rows.iter().rev().find_map(|row| match &row.effect {
                e @ (Effect::CreateToken { .. } | Effect::CreateTokenCopy { .. }) => {
                    Some(e.clone())
                }
                _ => None,
            })?;
            if let Effect::CreateToken { count, .. } | Effect::CreateTokenCopy { count, .. } =
                &mut e
            {
                *count = n.0;
            }
            return Some(e);
        }
    }
    // "[+2], then create ..." (Comet, Stellar Pup): loyalty symbols as instructions.
    if let Some(r) = super::dice_coins_4::row_with_loyalty_symbols(t) {
        return parse_effect_text(&r, b);
    }
    // Read as an effect text of its own (with its own referents).
    parse_effect_text(t, b)
}

// ---------------------------------------------------------------------------
// Rolling dice
// ---------------------------------------------------------------------------

/// "a d20", "two d4", "a six-sided die", "five six-sided dice", "x six-sided dice".
fn dice_phrase(s: &str) -> Option<(Value, u32, &str)> {
    let (n, r) = parse_number(s)?;
    let r = r.trim_start();
    let (w, rest) = split_word(r);
    if let Some(d) = w.strip_prefix('d') {
        if let Ok(sides) = d.trim_end_matches([',', '.']).parse::<u32>() {
            return Some((n, sides, rest));
        }
    }
    let (sides, r) = sided(r)?;
    let r = strip(r, "dice").or_else(|| strip(r, "die"))?;
    Some((n, sides, r))
}

/// "six-sided " → 6.
fn sided(r: &str) -> Option<(u32, &str)> {
    let (w, rest) = split_word(r);
    let n = w.strip_suffix("-sided")?;
    let (v, _) = parse_number(n)?;
    let Value::Const(v) = v else {
        return None;
    };
    Some((v as u32, rest))
}

fn p_roll(l: &str, b: &mut Builder) -> Option<Effect> {
    let l = end(l);
    let (who, r) = if let Some(r) = l.strip_prefix("roll ") {
        (PlayerRef::You, r)
    } else if let Some(r) = l.strip_prefix("you roll ") {
        (PlayerRef::You, r)
    } else {
        return None;
    };
    let (count, sides, rest) = dice_phrase(r)?;
    let mut spec = DieRoll::new(sides);
    spec.who = who;
    spec.count = count;
    let mut r = rest.trim().to_string();
    while !r.is_empty() {
        let next = if let Some(x) = r.strip_prefix("and ignore the lower roll") {
            spec.ignore = DiceIgnore::Lowest(1);
            x.to_string()
        } else if let Some(x) = r.strip_prefix("and ignore the lowest roll") {
            spec.ignore = DiceIgnore::Lowest(1);
            x.to_string()
        } else if let Some(x) = r.strip_prefix("and ignore all but the highest roll") {
            spec.ignore = DiceIgnore::AllButHighest;
            x.to_string()
        } else if let Some(x) = r.strip_prefix("and store those results on it") {
            spec.store_on = Some(Sel::This);
            x.to_string()
        } else if let Some(x) = r.strip_prefix("and store those results on ~") {
            spec.store_on = Some(Sel::This);
            x.to_string()
        } else if let Some(x) = r.strip_prefix("for each player being attacked") {
            // Only opponents can be attacked (CR 508.1b).
            spec.count = Value::Custom(SmolStr::new(
                crate::kw::value_counts::OPPONENTS_BEING_ATTACKED,
            ));
            x.to_string()
        } else if let Some(x) = r.strip_prefix("and choose one result") {
            spec.choose_one = true;
            x.to_string()
        } else if let Some(x) = r.strip_prefix("and subtract ") {
            // "Roll a d20 and subtract the number of cards in your hand." (The Deck of Many
            // Things): a modifier that decreases the result (CR 706.2).
            let (v, rest) = crate::oracle::statics::parse_value_phrase(x, b)?;
            spec.bonus = Some(Value::Diff(Box::new(Value::c(0)), Box::new(v)));
            rest
        } else if let Some(x) = r.strip_prefix("and add ") {
            let (v, rest) = crate::oracle::statics::parse_value_phrase(x, b)?;
            spec.bonus = Some(v);
            rest
        } else {
            return None;
        };
        r = next.trim().to_string();
    }
    Some(Effect::RollDice(Box::new(spec)))
}

inventory::submit! { EffectPattern { name: "r706 roll dice", priority: 0, parse: p_roll } }

fn p_roll_again(l: &str, _b: &mut Builder) -> Option<Effect> {
    match end(l) {
        "roll again" => Some(Effect::Custom(SmolStr::new(ROLL_AGAIN))),
        _ => None,
    }
}

inventory::submit! { EffectPattern { name: "r706 roll again", priority: 0, parse: p_roll_again } }

fn p_reroll_stored(l: &str, _b: &mut Builder) -> Option<Effect> {
    match end(l) {
        "reroll any number of ~'s stored results" | "reroll any number of its stored results" => {
            Some(Effect::Custom(SmolStr::new(REROLL_STORED)))
        }
        _ => None,
    }
}

inventory::submit! { EffectPattern { name: "r706 reroll stored results", priority: 0, parse: p_reroll_stored } }

/// "... equal to the result" (CR 706.4): the amount is the roll's result ("that result" /
/// "the other result" after "roll two d4 and choose one result"). The amount is read as
/// X: "create a number of tokens equal to that result" is "create X tokens", "scry a
/// number of cards equal to the result" is "scry X", "gain life equal to the result" is
/// "gain X life".
fn p_equal_to_result(l: &str, b: &mut Builder) -> Option<Effect> {
    let l = end(l);
    let l = l.strip_prefix("you ").unwrap_or(l);
    let mut candidates: Vec<(String, Value)> = Vec::new();
    for (phrase, value) in [
        (
            " equal to the result",
            Value::Custom(SmolStr::new(THE_RESULT)),
        ),
        (
            " equal to that result",
            Value::Custom(SmolStr::new(THE_RESULT)),
        ),
        (" equal to the other result", Value::Var(OTHER)),
        (
            " equal to the total of those results",
            Value::Custom(SmolStr::new(THE_RESULT)),
        ),
    ] {
        let Some(pos) = l.find(phrase) else {
            continue;
        };
        let (x, after) = (&l[..pos], &l[pos + phrase.len()..]);
        if !(after.is_empty() || after.starts_with(',')) {
            continue;
        }
        if let Some(i) = x.rfind(" a number of ") {
            let (head, tail) = (&x[..i], &x[i + " a number of ".len()..]);
            candidates.push((format!("{head} x {tail}{after}"), value.clone()));
            // "scry a number of cards" is "scry x".
            if tail == "cards" {
                candidates.push((format!("{head} x{after}"), value.clone()));
            }
        } else if after.is_empty() {
            // "gain life", "draw cards", "deals damage": "gain x life".
            for noun in ["life", "cards", "damage"] {
                if let Some(head) = x.strip_suffix(&format!(" {noun}")) {
                    candidates.push((format!("{head} x {noun}"), value.clone()));
                    break;
                }
            }
        }
    }
    if let Some(x) = l.strip_suffix(", where x is the result") {
        candidates.push((x.to_string(), Value::Custom(SmolStr::new(THE_RESULT))));
    }
    for (rewritten, value) in candidates {
        let saved = (b.targets.len(), b.it.clone(), b.it_player.clone());
        if let Some(e) = parse_clause(&rewritten, b) {
            return Some(set_x_after_roll(value, e));
        }
        b.targets.truncate(saved.0);
        (b.it, b.it_player) = (saved.1, saved.2);
    }
    None
}

/// X set to `value` for `e`: before it, or, when the clause itself rolls ("roll a d4 and
/// create a number of Treasure tokens equal to the result"), right after its last roll,
/// since the result is that roll's (CR 706.4).
fn set_x_after_roll(value: Value, e: Effect) -> Effect {
    if let Effect::Seq(mut v) = e {
        if let Some(i) = v.iter().rposition(|x| matches!(x, Effect::RollDice(_))) {
            v.insert(i + 1, Effect::SetX { value });
            return Effect::Seq(v);
        }
        return Effect::seq(vec![Effect::SetX { value }, Effect::Seq(v)]);
    }
    Effect::seq(vec![Effect::SetX { value }, e])
}

inventory::submit! { EffectPattern { name: "r706 equal to the result", priority: 0, parse: p_equal_to_result } }

/// "Roll a six-sided die. If the result is 3 or less, you lose that much life." (CR 706.4):
/// after a roll without a results table, "that much" / "that many" is the roll's result
/// (not an amount from the event that triggered the ability).
fn f_that_much_result(l: &str, prev: &mut Effect, b: &mut Builder) -> bool {
    let Some(roll) = last_roll(prev) else {
        return false;
    };
    if !roll.table.is_empty() || !(l.contains("that much") || l.contains("that many")) {
        return false;
    }
    let rewritten = l.replace("that much", "x").replace("that many", "x");
    let Some(e) = parse_sentence(&rewritten, b) else {
        return false;
    };
    let old = std::mem::take(prev);
    *prev = Effect::seq(vec![
        old,
        Effect::SetX {
            value: Value::Custom(SmolStr::new(THE_RESULT)),
        },
        e,
    ]);
    true
}

inventory::submit! { FollowupPattern { name: "r706 that much (the result)", priority: 5, apply: f_that_much_result } }

fn c_doubles(c: &str) -> Option<Condition> {
    if c == "you rolled doubles" {
        return Some(Condition::Custom(SmolStr::new(ROLLED_DOUBLES)));
    }
    // "the result is greater than the damage dealt or the result is 12" (Sword of Hours).
    if let Some((a, b)) = c.split_once(" or the result is ") {
        if a.starts_with("the result is ") {
            let a = c_doubles(a)?;
            let b = c_doubles(&format!("the result is {b}"))?;
            return Some(Condition::Or(vec![a, b]));
        }
    }
    // "the result is 1", "the result is 15 or greater".
    let r = c.strip_prefix("the result is ")?;
    // "the result is greater than the damage dealt": the damage dealt in the event that
    // triggered the ability.
    if let Some(cmp) = [
        ("greater than the damage dealt", Cmp::Gt),
        ("less than the damage dealt", Cmp::Lt),
    ]
    .into_iter()
    .find_map(|(p, cmp)| (r == p).then_some(cmp))
    {
        return Some(Condition::Compare(
            Value::Custom(SmolStr::new(THE_RESULT)),
            cmp,
            Value::EventAmount,
        ));
    }
    // "the result is equal to or less than the number of Robots you control" (Clowning
    // Around): compared with a value determined as the condition is checked.
    for (p, cmp) in [
        ("equal to or less than ", Cmp::Le),
        ("less than or equal to ", Cmp::Le),
        ("equal to or greater than ", Cmp::Ge),
        ("greater than or equal to ", Cmp::Ge),
        ("less than ", Cmp::Lt),
        ("greater than ", Cmp::Gt),
        ("equal to ", Cmp::Eq),
    ] {
        if let Some(v) = r.strip_prefix(p) {
            return Some(Condition::Compare(
                Value::Custom(SmolStr::new(THE_RESULT)),
                cmp,
                super::statics::parse_amount(v, None)?,
            ));
        }
    }
    let (n, cmp) = if let Some(n) = r
        .strip_suffix(" or greater")
        .or_else(|| r.strip_suffix(" or higher"))
    {
        (n, Cmp::Ge)
    } else if let Some(n) = r
        .strip_suffix(" or less")
        .or_else(|| r.strip_suffix(" or lower"))
    {
        (n, Cmp::Le)
    } else {
        (r, Cmp::Eq)
    };
    let n: i32 = n.trim().parse().ok()?;
    Some(Condition::Compare(
        Value::Custom(SmolStr::new(THE_RESULT)),
        cmp,
        Value::c(n),
    ))
}

inventory::submit! { ConditionPattern { name: "r706 rolled doubles", priority: 0, parse: c_doubles } }

// ---------------------------------------------------------------------------
// Flipping coins
// ---------------------------------------------------------------------------

fn p_flip(l: &str, _b: &mut Builder) -> Option<Effect> {
    let l = end(l);
    let r = l
        .strip_prefix("flip ")
        .or_else(|| l.strip_prefix("you flip "))?;
    let mut spec = CoinFlip::new();
    if r == "a coin until you lose a flip" {
        spec.until_lose = true;
        return Some(Effect::FlipCoins(Box::new(spec)));
    }
    // "Flip a coin until you lose a flip or choose to stop flipping." (Fiery Gambit)
    if r == "a coin until you lose a flip or choose to stop flipping" {
        spec.until_lose = true;
        spec.may_stop = true;
        return Some(Effect::FlipCoins(Box::new(spec)));
    }
    let (n, rest) = parse_number(r)?;
    if !matches!(rest.trim(), "coin" | "coins") {
        return None;
    }
    spec.count = n;
    Some(Effect::FlipCoins(Box::new(spec)))
}

inventory::submit! { EffectPattern { name: "r705 flip coins", priority: 0, parse: p_flip } }

/// "[effect] for each flip you won", "... for each coin that comes up heads".
fn p_for_each_flip(l: &str, b: &mut Builder) -> Option<Effect> {
    let l = end(l);
    let (head, var) = [
        (" for each flip you won", WINS),
        (" for each flip you win", WINS),
        (" for each flip you lost", LOSSES),
        (" for each flip you lose", LOSSES),
        (" for each coin that comes up heads", HEADS),
        (" for each coin that comes up tails", TAILS),
    ]
    .into_iter()
    .find_map(|(suffix, var)| l.strip_suffix(suffix).map(|h| (h, var)))?;
    let e = parse_clause(head, b)?;
    Some(Effect::Repeat {
        times: Value::Var(var),
        effect: Box::new(e),
    })
}

inventory::submit! { EffectPattern { name: "r705 for each flip", priority: 0, parse: p_for_each_flip } }

/// "Flip five coins. Take an extra turn after this one for each coin that comes up heads."
/// A flip that only cares about heads or tails has no call, winner, or loser (CR 705.2);
/// one that counts flips won or lost has a call.
fn f_for_each_flip(l: &str, prev: &mut Effect, b: &mut Builder) -> bool {
    if last_flip(prev).is_none() {
        return false;
    }
    let Some(e) = p_for_each_flip(l, b) else {
        return false;
    };
    let heads_or_tails = matches!(
        &e,
        Effect::Repeat { times: Value::Var(v), .. } if *v == HEADS || *v == TAILS
    );
    let Some(f) = last_flip(prev) else {
        return false;
    };
    let wl = !matches!(f.on_win, Effect::Noop) || !matches!(f.on_lose, Effect::Noop);
    f.call = wl || !heads_or_tails;
    let old = std::mem::take(prev);
    *prev = Effect::seq(vec![old, e]);
    true
}

inventory::submit! { FollowupPattern { name: "r705 for each flip after the flip", priority: 10, apply: f_for_each_flip } }

/// "Flip five coins. Target opponent skips their next X turns, where X is the number of coins
/// that came up heads." (Ral Zarek, Guest Lecturer): flips that only count heads or tails
/// have no call, winner, or loser (CR 705.2).
fn f_number_of_heads_or_tails(l: &str, prev: &mut Effect, b: &mut Builder) -> bool {
    let counts = |side: &str| l.contains(&format!("the number of coins that came up {side}"));
    if !counts("heads") && !counts("tails") || last_flip(prev).is_none() {
        return false;
    }
    let Some(e) = parse_sentence(l, b) else {
        return false;
    };
    let Some(f) = last_flip(prev) else {
        return false;
    };
    if matches!((&f.on_win, &f.on_lose), (Effect::Noop, Effect::Noop)) {
        f.call = false;
    }
    let old = std::mem::take(prev);
    *prev = Effect::seq(vec![old, e]);
    true
}

inventory::submit! { FollowupPattern { name: "r705 the number of coins that came up heads", priority: 10, apply: f_number_of_heads_or_tails } }

/// Whether the effect's last coin flip is part of a delayed triggered ability.
fn in_delayed(e: &Effect) -> bool {
    match e {
        Effect::FlipCoins(_) => false,
        Effect::Seq(v) => v.last().is_some_and(in_delayed),
        Effect::If { then, .. } => in_delayed(then),
        Effect::May { effect, .. } => in_delayed(effect),
        Effect::AtNext { .. } | Effect::DelayedTrigger { .. } => true,
        _ => false,
    }
}

/// Where a delayed flip keeps the target with index `i` ([`keep_targets`]).
const KEPT_TARGET: Var = vars::USER + 8510;

/// `Sel::Target(i)` references in `e` replaced by variables holding them, and the
/// instructions that store them.
fn keep_targets(e: &Effect) -> (Vec<Effect>, Option<Effect>) {
    use serde_json::Value as J;
    fn walk(v: J, used: &mut Vec<u64>) -> J {
        match v {
            J::Object(mut m) => {
                if m.len() == 1 {
                    if let Some(J::Number(n)) = m.get("Target") {
                        let i = n.as_u64().unwrap_or(0);
                        if !used.contains(&i) {
                            used.push(i);
                        }
                        m.remove("Target");
                        m.insert("Var".into(), J::Number((KEPT_TARGET as u64 + i).into()));
                        return J::Object(m);
                    }
                }
                J::Object(m.into_iter().map(|(k, v)| (k, walk(v, used))).collect())
            }
            J::Array(a) => J::Array(a.into_iter().map(|x| walk(x, used)).collect()),
            other => other,
        }
    }
    let Ok(json) = serde_json::to_value(e) else {
        return (vec![], None);
    };
    let mut used = Vec::new();
    let kept: Option<Effect> = serde_json::from_value(walk(json, &mut used)).ok();
    let stores = used
        .into_iter()
        .map(|i| Effect::Store {
            var: KEPT_TARGET + i as Var,
            sel: Sel::Target(i as u8),
        })
        .collect();
    (stores, kept)
}

pub(crate) fn last_flip(e: &mut Effect) -> Option<&mut CoinFlip> {
    match e {
        Effect::FlipCoins(f) => Some(f),
        Effect::Seq(v) => v.iter_mut().rev().find_map(last_flip),
        // "If they don't, you flip a coin. If you win the flip, ...": the results are
        // part of the conditional flip.
        Effect::If {
            then, otherwise, ..
        } if matches!(**otherwise, Effect::Noop) => last_flip(then),
        // "At the beginning of your upkeep, you may flip a coin. If you win the flip, ..."
        Effect::May { effect, .. } => last_flip(effect),
        // "Flip a coin at the beginning of the next end step. If you lose the flip, ...":
        // the results are part of the delayed flip.
        Effect::AtNext { effect, .. } => last_flip(effect),
        Effect::DelayedTrigger {
            body, once: true, ..
        } => last_flip(&mut body.effect),
        // "Flip a coin for each opponent you have", "for each blocking creature, flip a
        // coin" (`dice_coin_ext`): one flip for each.
        Effect::ForEach { effect, .. } | Effect::ForEachPlayer { effect, .. } => last_flip(effect),
        _ => None,
    }
}

/// "If you win the flip, X." / "If you lose the flip, X." / "If the coin comes up heads,
/// X." / "If it comes up tails, X." after a coin flip.
fn f_flip_result(l: &str, prev: &mut Effect, b: &mut Builder) -> bool {
    // "When you win the flip, copy that spell." (Breeches, the Blastmaker): a triggered
    // ability for the flip's result (`dice_coins_5`).
    if super::dice_coins_5::when_flip_result(l, prev, b) {
        return true;
    }
    let Some(r) = l.strip_prefix("if ") else {
        return false;
    };
    let Some((cond, rest)) = r.split_once(", ") else {
        return false;
    };
    #[derive(PartialEq)]
    enum Which {
        Win,
        Lose,
        Heads,
        Tails,
    }
    // "If they lose the flip" (the player who flipped, CR 705.2); "if both coins come up
    // heads": every coin flipped came up heads.
    let which = match cond {
        "you win the flip" | "they win the flip" | "that player wins the flip" => Which::Win,
        "you lose the flip" | "they lose the flip" | "that player loses the flip" => Which::Lose,
        "the coin comes up heads" | "it comes up heads" | "both coins come up heads" => {
            Which::Heads
        }
        "the coin comes up tails" | "it comes up tails" | "both coins come up tails" => {
            Which::Tails
        }
        _ => return false,
    };
    if (cond.starts_with("they ") || cond.starts_with("that player "))
        && !last_flip(prev).is_some_and(|f| !matches!(f.who, PlayerRef::You))
    {
        return false;
    }
    if cond.starts_with("both ")
        && !last_flip(prev).is_some_and(|f| matches!(f.count, Value::Const(2)))
    {
        return false;
    }
    if last_flip(prev).is_none() {
        return false;
    }
    let Some(mut e) = parse_clause(rest, b) else {
        return false;
    };
    // A flip in a delayed triggered ability: the ability's targets are kept in variables
    // when the delayed ability is created (CR 603.7c).
    if in_delayed(prev) {
        let (stores, kept) = keep_targets(&e);
        let Some(kept) = kept else {
            return false;
        };
        e = kept;
        if !stores.is_empty() {
            let old = std::mem::take(prev);
            let mut v = stores;
            v.push(old);
            *prev = Effect::seq(v);
        }
    }
    let Some(f) = last_flip(prev) else {
        return false;
    };
    match which {
        Which::Win => f.on_win = e,
        Which::Lose => f.on_lose = e,
        Which::Heads => f.on_heads = e,
        Which::Tails => f.on_tails = e,
    }
    // CR 705.2: an effect that cares only about heads or tails has no call.
    let wl = !matches!(f.on_win, Effect::Noop) || !matches!(f.on_lose, Effect::Noop);
    let ht = !matches!(f.on_heads, Effect::Noop) || !matches!(f.on_tails, Effect::Noop);
    f.call = wl || !ht;
    true
}

inventory::submit! { FollowupPattern { name: "r705 coin flip results", priority: 10, apply: f_flip_result } }

// ---------------------------------------------------------------------------
// Statics
// ---------------------------------------------------------------------------

fn dice_static(d: DiceStatic, text: &str) -> Vec<Ability> {
    vec![AbilityDef::new(
        AbilityKind::Static(StaticAbility::new(StaticEffect::Dice(d))),
        text,
    )]
}

fn s_dice(l: &str, text: &str, _ctx: &CompileContext) -> Option<Vec<Ability>> {
    let l = end(l);
    let d = match l {
        "if you would roll one or more dice, instead roll that many dice plus one and ignore the lowest roll" => {
            DiceStatic::ExtraDie { who: PlayerRel::You }
        }
        "if you would flip a coin, instead flip two coins and ignore one" => {
            DiceStatic::ExtraCoin { who: PlayerRel::You }
        }
        "the first time you flip one or more coins each turn, those coins come up heads and you win those flips" => {
            DiceStatic::FirstFlipsWin { who: PlayerRel::You }
        }
        "you may tap ~ to increase the result of a die any player rolled by 1" => {
            DiceStatic::Modifier(DieModifier {
                whose: PlayerRel::Any,
                kind: ModifierKind::Add(1),
                cost: Cost {
                    mana: None,
                    parts: vec![CostPart::Tap],
                },
                once_per_turn: false,
                natural: None,
                sides: None,
                text: text.to_string(),
            })
        }
        "once each turn, you may pay {1} to reroll one or more dice you rolled" => {
            DiceStatic::Modifier(DieModifier {
                whose: PlayerRel::You,
                kind: ModifierKind::Reroll,
                cost: Cost::mana(crate::mana::ManaCost::parse("{1}")?),
                once_per_turn: true,
                natural: None,
                sides: None,
                text: text.to_string(),
            })
        }
        _ => {
            // "If you roll a 3 on a six-sided die, you may reroll that die."
            let r = l.strip_prefix("if you roll a ")?;
            let (n, r) = r.split_once(" on a ")?;
            let (sides, r) = sided(r)?;
            if r.trim() != "die, you may reroll that die" {
                return None;
            }
            DiceStatic::Modifier(DieModifier {
                whose: PlayerRel::You,
                kind: ModifierKind::Reroll,
                cost: Cost::free(),
                once_per_turn: false,
                natural: Some(n.parse().ok()?),
                sides: Some(sides),
                text: text.to_string(),
            })
        }
    };
    Some(dice_static(d, text))
}

inventory::submit! { StaticPattern { name: "r705-706 dice statics", priority: 0, parse: s_dice } }

/// "~ gets +X/+X, where X is the greatest number of stored results on it of the same
/// value." (CR 706.8a)
fn s_stored_results(l: &str, text: &str, _ctx: &CompileContext) -> Option<Vec<Ability>> {
    if end(l)
        != "~ gets +x/+x, where x is the greatest number of stored results on it of the same value"
    {
        return None;
    }
    let v = Value::Custom(SmolStr::new(STORED_SAME));
    Some(vec![AbilityDef::new(
        AbilityKind::Static(StaticAbility::new(StaticEffect::Continuous {
            affected: Filter::Source,
            mods: vec![Modification::ModifyPT(v.clone(), v)],
        })),
        text,
    )])
}

inventory::submit! { StaticPattern { name: "r706 stored results", priority: 0, parse: s_stored_results } }

// ---------------------------------------------------------------------------
// Triggers
// ---------------------------------------------------------------------------

fn t_dice_coins(r: &str) -> Option<(TriggerCond, Sel, PlayerRef)> {
    let r = end(r);
    let (rel, rest) = if let Some(x) = r.strip_prefix("you ") {
        (PlayerRel::You, x)
    } else if let Some(x) = r.strip_prefix("a player ") {
        (PlayerRel::Any, x)
    } else if let Some(x) = r.strip_prefix("an opponent ") {
        (PlayerRel::Opponent, x)
    } else {
        return None;
    };
    let cond = match rest {
        "roll a die's highest natural result" | "rolls a die's highest natural result" => {
            let who = match rel {
                PlayerRel::Any => "any",
                PlayerRel::Opponent => "opponent",
                _ => "you",
            };
            TriggerCond::Custom(SmolStr::new(format!("{NATURAL_MAX}:{who}")))
        }
        "lose a coin flip" | "loses a coin flip" => TriggerCond::Where {
            trigger: Box::new(TriggerCond::FlipCoin(rel)),
            cond: Condition::Compare(Value::EventAmount, Cmp::Eq, Value::c(0)),
        },
        _ => return None,
    };
    Some((cond, Sel::None, PlayerRef::TriggerPlayer))
}

inventory::submit! { TriggerPattern { name: "r705-706 dice and coin triggers", priority: 0, parse: t_dice_coins } }
