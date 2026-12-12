//! "If you would roll one or more six-sided dice, instead roll them and you may exchange
//! one result with ~'s base power or base toughness." (Vedalken Squirrel-Whacker;
//! [`DiceStatic::ExchangeWithBasePT`]).
//!
//! When a player the ability applies to rolls dice of that kind, once the results are
//! known (after the modifiers, CR 706.2; ruling: "After rolling one or more six-sided dice
//! and seeing the results, you decide"), they may exchange one die's result with the
//! source's base power or base toughness (CR 208.4b: the values after layers 7a and 7b):
//! that die's result becomes the old value, and an effect that sets the base power or
//! toughness to the old result applies in layer 7b (CR 613.4b), with a new timestamp. The
//! exchanged result is the roll's result for everything that uses it, its triggers
//! included; its natural result doesn't change (interpretation
//! `die-result-exchange-after-modifiers`). The ability functions only on the battlefield,
//! so the source's own as-enters rolls aren't affected (ruling), and the planar die has no
//! numerical result to exchange (CR 706.7: planar rolls don't come here). Each such
//! ability offers one exchange (each is a separate replacement, CR 614.5), in the order
//! the rolling player chooses (CR 616.1).

use crate::ability::*;
use crate::dice::{applies_to, statics, DiceStatic, RolledDie};
use crate::eval::Ctx;
use crate::game::Game;
use crate::types::{CardType, ObjectId, PlayerId};

/// Offers `p` the exchanges of the active [`DiceStatic::ExchangeWithBasePT`] abilities that
/// apply to their roll of `dice` (`bonus`: the instruction's own modifier).
pub fn apply(g: &mut Game, p: PlayerId, dice: &mut [RolledDie], bonus: i64) {
    let sources: Vec<(ObjectId, u32)> = statics(g)
        .into_iter()
        .filter_map(|(src, ctl, _, d)| match d {
            DiceStatic::ExchangeWithBasePT { who, sides } if applies_to(g, who, ctl, p) => {
                Some((src, sides))
            }
            _ => None,
        })
        .collect();
    // Each is a replacement of the roll: the rolling player chooses which to apply next
    // (CR 616.1, 616.1e), until none is left (616.1f).
    let mut left: Vec<(ObjectId, u32)> = sources
        .into_iter()
        .filter(|(_, sides)| dice.iter().any(|d| d.sides == *sides))
        .collect();
    while !left.is_empty() {
        let k = if left.len() == 1 {
            0
        } else {
            let opts = left
                .iter()
                .map(|(src, _)| format!("{} ({src})", g.obj(*src).chars.name))
                .collect();
            g.ask_option(
                p,
                None,
                "Choose the die-roll replacement effect to apply next",
                opts,
            )
            .min(left.len() - 1)
        };
        let (src, sides) = left.remove(k);
        exchange(g, p, src, sides, dice, bonus);
    }
}

/// Offers `p` the exchange of one `sides`-sided die result with `src`'s base power or base
/// toughness.
fn exchange(
    g: &mut Game,
    p: PlayerId,
    src: ObjectId,
    sides: u32,
    dice: &mut [RolledDie],
    bonus: i64,
) {
    if !g.is_live(src) {
        return;
    }
    g.recompute();
    let o = g.obj(src);
    if !o.is(CardType::Creature) {
        return;
    }
    let (power, toughness) = o.base_pt;
    let mut opts = vec!["Don't exchange".to_string()];
    // (die index, power?, the base value)
    let mut picks: Vec<(usize, bool, i64)> = Vec::new();
    for (i, d) in dice.iter().enumerate().filter(|(_, d)| d.sides == sides) {
        let r = d.result() + bonus;
        for (is_power, v) in [(true, power), (false, toughness)] {
            let Some(v) = v else { continue };
            let what = if is_power { "power" } else { "toughness" };
            opts.push(format!(
                "Exchange die {} (result {r}) with its base {what} {v}",
                i + 1
            ));
            picks.push((i, is_power, i64::from(v)));
        }
    }
    let k = g.ask_option(
        p,
        Some(src),
        "Exchange one result with its base power or base toughness?",
        opts,
    );
    let Some(&(i, is_power, v)) = k.checked_sub(1).and_then(|k| picks.get(k)) else {
        return;
    };
    let d = &mut dice[i];
    let result = d.result() + bonus;
    // The die's result becomes the base value ...
    d.adjust = v - bonus - d.natural;
    // ... and the base value becomes the result (layer 7b, CR 613.4b).
    let n = Some(Value::c(
        result.clamp(i32::MIN as i64, i32::MAX as i64) as i32
    ));
    let set = if is_power {
        Modification::SetPT(n, None)
    } else {
        Modification::SetPT(None, n)
    };
    let mut ctx = Ctx::new(Some(src), g.obj(src).controller);
    g.exec(
        &Effect::Modify {
            what: Sel::This,
            mods: vec![set],
            duration: Duration::Permanent,
        },
        &mut ctx,
    );
    g.log(|_| {
        format!(
            "{p} exchanges a die result of {result} with base {} {v}",
            if is_power { "power" } else { "toughness" }
        )
    });
}
