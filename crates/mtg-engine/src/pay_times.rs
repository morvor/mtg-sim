//! "You may pay [cost] any number of times" as an effect resolves
//! ([`Effect::PayAnyNumberOfTimes`], the Adversaries of Innistrad: Midnight Hunt): how many
//! times is one choice, announced as the effect is applied (CR 608.2d), of a number the player
//! could pay for in all (CR 118.3); the cost is then paid that often.

use crate::ability::{Cost, CostPart, Value};
use crate::eval::Ctx;
use crate::game::Game;

/// The most times offered (a cost of {0} has no limit).
const MOST: i64 = 1000;

/// The controller of the effect pays `cost` as many times as they choose; X is that many for
/// what follows.
pub(crate) fn run(g: &mut Game, cost: &Cost, ctx: &mut Ctx) {
    let p = ctx.controller;
    let times = |g: &Game, n: i64, ctx: &Ctx| {
        let part = CostPart::Repeated {
            cost: Box::new(cost.clone()),
            times: Value::c(n as i32),
        };
        crate::kw::cumulative_upkeep::expand_repeated(g, &Cost::free().with(part), ctx)
    };
    let mut most = 0;
    // CR 800.4f: a player who has left the game doesn't pay.
    if !crate::multiplayer::cant_pay(g, p) {
        while most < MOST && crate::entry_costs::can_pay(g, p, &times(g, most + 1, ctx), ctx) {
            most += 1;
        }
    }
    let mut paid = 0;
    if most > 0 {
        let prompt = format!("Pay {} how many times?", crate::prompts::cost(cost));
        let n = g.ask_number(p, ctx.source, &prompt, 0, most);
        g.last_paid = None;
        if n > 0 {
            let total = times(g, n, ctx);
            if crate::entry_costs::pay(g, p, &total, ctx) {
                crate::kw::payment_mana::note(g, ctx);
                crate::cost_effects::note_paid(g, &total, ctx);
                paid = n;
            }
            g.last_paid = None;
        }
    }
    ctx.x = paid as i32;
    ctx.x_defined = true;
    ctx.prev_happened = paid > 0;
    ctx.set_done(paid > 0, false);
}
