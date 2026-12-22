//! A roll's results given per die with a bulleted table of indicated abilities (CR 706.3a,
//! 706.5; Celebr-8000):
//!
//! "At the beginning of combat on your turn, roll two six-sided dice. For each result of 1,
//! ~ gets +1/+1 until end of turn. For each other result, it gains the indicated ability
//! until end of turn. If you rolled doubles, it also gains double strike until end of turn.
//! • 2 — menace • 3 — vigilance • 4 — lifelink • 5 — flying • 6 — indestructible"
//!
//! Each die's result picks its row of the roll's results table: "for each result of N" is
//! the row for N, and each bullet "N — [ability]" is a row whose instruction is "For each
//! other result" with the indicated ability put in. Two 1s give +2/+2. A result outside
//! the table (a modified roll) picks no row (Celebr-8000's ruling).

use super::AbilityPattern;
use crate::ability::*;
use crate::dice::ResultRow;
use crate::oracle::effects::Builder;
use crate::oracle::CompileContext;

/// One instruction in a body whose "it" is the source.
fn instruction(text: &str, ctx: &CompileContext) -> Option<Effect> {
    let mut b = Builder::new(ctx);
    let e = crate::oracle::effects::parse_effect_text(text, &mut b)?;
    b.targets.is_empty().then_some(e)
}

/// The first die roll in `e` without a table gets `rows`; whether there was one.
fn add_table(e: &mut Effect, rows: &[ResultRow]) -> bool {
    match e {
        Effect::RollDice(r) if r.table.is_empty() && r.sides >= 2 => {
            r.table = rows.to_vec();
            true
        }
        Effect::Seq(v) => v.iter_mut().any(|x| add_table(x, rows)),
        _ => false,
    }
}

fn die_result_table(block: &str, ctx: &CompileContext) -> Option<Vec<Ability>> {
    let mut lines = block.lines();
    let head = lines.next()?;
    let bullets: Vec<&str> = lines.collect();
    if bullets.is_empty() {
        return None;
    }
    // "• 2 — menace"
    let mut indicated = Vec::new();
    for b in &bullets {
        let (n, what) = b.strip_prefix("• ")?.split_once(" — ")?;
        indicated.push((
            n.trim().parse::<i64>().ok()?,
            what.trim().trim_end_matches('.'),
        ));
    }
    // "For each result of 1, [instruction]." and "For each other result, it gains the
    // indicated ability until end of turn."
    let (before, rest) = head.split_once(" For each result of ")?;
    let (n, rest) = rest.split_once(", ")?;
    let n: i64 = n.parse().ok()?;
    let (own, rest) = rest.split_once(". For each other result, ")?;
    let (other, after) = rest.split_once(". ")?;
    let other_inst = other.strip_prefix("it ")?;
    if !other_inst.contains("the indicated ability") {
        return None;
    }
    let mut rows = vec![ResultRow {
        lo: n,
        hi: Some(n),
        effect: instruction(&format!("{own}."), ctx)?,
    }];
    for (k, what) in indicated {
        if k == n {
            return None;
        }
        let inst = other_inst.replace("the indicated ability", what);
        rows.push(ResultRow {
            lo: k,
            hi: Some(k),
            effect: instruction(&format!("~ {inst}."), ctx)?,
        });
    }
    // The rest: the trigger, the roll, and what follows the table's sentences ("If you
    // rolled doubles, it also gains double strike ...": "it" is still the source).
    let after = after.replacen(", it also gains ", ", ~ gains ", 1);
    let compiled = format!("{before} {after}");
    let parsed = crate::oracle::parse_ability(&compiled, ctx)?;
    let [a] = parsed.as_slice() else { return None };
    let mut kind = a.kind.clone();
    let body = match &mut kind {
        AbilityKind::Triggered(t) => &mut t.body,
        AbilityKind::Activated(x) => &mut x.body,
        AbilityKind::Spell(s) => &mut s.body,
        _ => return None,
    };
    if !add_table(&mut body.effect, &rows) {
        return None;
    }
    Some(vec![AbilityDef::new(kind, block)])
}

inventory::submit! { AbilityPattern { name: "roll dice. For each result of N, ... For each other result, ... the indicated ability. • N — [ability]", priority: 50, parse: die_result_table } }
