//! "Repeat this process" (CR 608.2c): open-ended repetition of a spell's or ability's
//! instructions.
//!
//! The text before "repeat this process" is the process ([`Effect::RepeatProcess`]'s
//! body). Whether it's performed again is decided after each pass, from that pass's
//! results: "If it's a permanent card, you may put it onto the battlefield. If you do,
//! repeat this process" repeats only after a pass in which the card was put onto the
//! battlefield, and "You may repeat this process any number of times" asks again after
//! every pass. The instruction to repeat is part of the process, so each repetition can
//! repeat it again.
//!
//! Everything happens while the spell or ability resolves: state-based actions aren't
//! checked and triggered abilities wait until it has finished resolving (CR 608.2,
//! 117.5) — a player whose life total drops to 0 may still choose to continue.
//!
//! A process can go on forever because the cards it mills come back to the library: with
//! Painter's Servant, Grindstone ("Target player mills two cards. If two cards that share a
//! color were milled this way, repeat this process.") against a library of Darksteel Colossus
//! and Progenitus. If they come back only because their owner chooses their own effects over
//! one that exiles them (Leyline of the Void, Rest in Peace), the owner must in the end make
//! another choice (CR 733.3): [`Returns`] recognizes that the process has come back to a
//! state it was in, and in the next pass at least one of the cards whose return is a choice
//! must go elsewhere: the owner chooses for each of them, and once the others have been put
//! back, the last can't be. The process then goes on with the cards that are left, so of
//! Grindstone's two cards one is exiled and the other, which shares a color with nothing,
//! stays. (Helm of Obedience, a process of its own, does the same in `kw/mill_until.rs`.)
//!
//! A loop the rules leave to the players ("any number of times") ends when its player
//! stops. As a safeguard against agents that never stop and processes that change
//! nothing, the process ends after [`MAX_PASSES`] such passes (a stand-in for the shortcut
//! the players would agree on, CR 733.2a). A process of mandatory actions only that never
//! ends (two such cards and nothing that exiles them) ends that way too, where the rules make
//! the game a draw (CR 733.4; register `endless-process-stops-at-a-limit`, a deviation).

use crate::ability::*;
use crate::eval::Ctx;
use crate::events::Event;
use crate::game::Game;
use crate::object::Zone;
use crate::replacement::MoveEv;
use crate::types::*;
use std::collections::{HashMap, HashSet};

/// Set (to 1) in [`Ctx::nums`] while the current pass of a process has asked to repeat.
pub const REPEAT_REQUESTED: Var = u16::MAX - 608;

/// The most passes a process is performed in one resolution without a library it mills losing a
/// card (one it loses can't come back, so that can't go on forever).
pub const MAX_PASSES: u32 = 1000;

/// How many passes a player whose choices keep a process going may choose so while each pass
/// does something more than move the cards (Grist, the Hunger Tide creates a token): the game
/// is in no state it was in before, so they may go on as long as they like, but not forever.
const GROWING_PASSES: u32 = MAX_PASSES / 2;

/// What one pass of a process does to the cards of libraries.
#[derive(Clone, Debug, Default)]
pub struct Pass {
    /// The cards the pass moved from a library, or would have, and whose library.
    moved: Vec<(ObjectId, PlayerId)>,
    /// The size of that library before the first of them moved.
    size: usize,
    /// Those whose owner chose between effects that put them back into the library and ones
    /// that put them elsewhere.
    chosen: HashSet<ObjectId>,
    /// The cards in libraries that were in `chosen` in an earlier pass, if one of those this
    /// pass moves must leave the library.
    one_must_leave: Option<HashSet<ObjectId>>,
    /// Those of them moving now whose owner hasn't chosen yet.
    waiting: Vec<ObjectId>,
}

/// Records the cards about to move from a library in the current pass.
pub fn moving(g: &mut Game, moves: &[MoveEv]) {
    let Some(mut pass) = g.process_pass.take() else {
        return;
    };
    let cards: Vec<(ObjectId, PlayerId)> = moves
        .iter()
        .filter_map(|m| match g.obj(m.obj).zone {
            Zone::Library(p) => Some((m.obj, p)),
            _ => None,
        })
        .collect();
    if let Some(back) = &pass.one_must_leave {
        pass.waiting = cards
            .iter()
            .map(|(c, _)| *c)
            .filter(|c| back.contains(c))
            .collect();
    }
    if let (true, Some((_, p))) = (pass.moved.is_empty(), cards.first()) {
        pass.size = g.player(*p).library.len();
    }
    pass.moved.extend(cards);
    g.process_pass = Some(pass);
}

/// Whether `card`, whose owner is about to choose between putting it back into the library
/// and putting it elsewhere, can't be put back (CR 733.3): one of the cards moving must go
/// elsewhere, and the others whose return was a choice have been put back.
pub fn must_leave(g: &Game, card: ObjectId) -> bool {
    g.process_pass
        .as_ref()
        .is_some_and(|p| p.one_must_leave.is_some() && p.waiting == [card])
}

/// The owner of `card` made that choice: whether it's put back.
pub fn chose(g: &mut Game, card: ObjectId, back: bool) {
    let Some(pass) = &mut g.process_pass else {
        return;
    };
    pass.chosen.insert(card);
    pass.waiting.retain(|c| *c != card);
    if !back {
        pass.one_must_leave = None;
    }
}

/// The cards of one player's library that a process keeps moving and that keep coming back.
#[derive(Default)]
struct Returns {
    player: Option<PlayerId>,
    /// The library's size after the last pass.
    size: usize,
    /// The cards in the library that came back since it last lost a card.
    lately: HashSet<ObjectId>,
    /// Those that came back because their owner chose so.
    chosen: HashSet<ObjectId>,
    /// Since the library last lost a card: whether it was shuffled, and the orders it was in
    /// after a pass, each card named by the object it was first seen as (`first`), since a
    /// card that comes back is a new object.
    shuffled: bool,
    orders: HashSet<Vec<ObjectId>>,
    first: HashMap<ObjectId, ObjectId>,
    /// The number of the last pass in which the library lost a card.
    lost_in: u32,
}

impl Returns {
    /// Follows what the last pass did, and returns whether in the next one a card whose
    /// return was a choice must leave the library (CR 733.3): the process would only bring
    /// the game back to a state it was in. That's so when every card in the library was
    /// moved from it and came back, and it's in the same order as before or was shuffled.
    /// `did`: what the game had done before and after the pass; `passes`: how many there
    /// have been.
    fn after(&mut self, g: &Game, pass: &Pass, did: [Done; 2], passes: u32) -> bool {
        let Some(p) = pass.moved.first().map(|(_, p)| *p) else {
            return false;
        };
        if pass.moved.iter().any(|(_, q)| *q != p) {
            *self = Returns {
                lost_in: self.lost_in,
                ..Default::default()
            };
            return false;
        }
        let library = &g.player(p).library;
        if self.player != Some(p) {
            *self = Returns {
                player: Some(p),
                size: library.len(),
                lost_in: self.lost_in,
                ..Default::default()
            };
        }
        let mut lost_one = library.len() < pass.size.max(self.size);
        self.size = library.len();
        for (card, _) in &pass.moved {
            let now = g.current(*card);
            for set in [&mut self.lately, &mut self.chosen] {
                set.remove(card);
            }
            let first = self.first.remove(card).unwrap_or(*card);
            if g.obj(now).zone != Zone::Library(p) {
                lost_one = true;
                continue;
            }
            self.lately.insert(now);
            self.first.insert(now, first);
            if pass.chosen.contains(card) {
                self.chosen.insert(now);
            }
        }
        if lost_one {
            self.lost_in = passes;
            self.lately.clear();
            self.orders.clear();
            self.shuffled = false;
        }
        self.shuffled |= !lost_one && did[1].shuffles > did[0].shuffles;
        let order = library
            .iter()
            .map(|c| self.first.get(c).copied().unwrap_or(*c))
            .collect();
        let same_order = !self.orders.insert(order);
        if !library.iter().any(|c| self.chosen.contains(c)) {
            return false;
        }
        let grew = did[1].more > did[0].more;
        library.iter().all(|c| self.lately.contains(c))
            && ((self.shuffled || same_order) && !grew || passes >= GROWING_PASSES)
    }
}

/// What the engine records of a card revealed and put back into a library.
const QUIET: [&str; 5] = [
    crate::reveal::REVEALED,
    crate::zones::TOP_REVEALED,
    crate::zones::PUT_ON_TOP,
    crate::zones::PUT_ON_BOTTOM,
    crate::zones::PUT_FROM_TOP,
];

/// How much of the kinds [`Returns::after`] asks about the game has done this turn.
#[derive(Clone, Copy)]
struct Done {
    /// How often a library was shuffled.
    shuffles: usize,
    /// The events other than a process's own that leave the game as it was (cards milled,
    /// revealed and put back into the library, shuffles), and abilities that triggered.
    more: usize,
}

impl Done {
    fn so_far(g: &Game) -> Done {
        let mut done = Done {
            shuffles: 0,
            more: g.pending_triggers.len(),
        };
        for e in g.turn_events.iter().chain(&g.events) {
            match e {
                Event::Shuffled { .. } | Event::ShuffledByAnother { .. } => done.shuffles += 1,
                Event::Milled { .. } | Event::BatchBoundary => {}
                Event::ZoneChange {
                    from: Zone::Library(p),
                    to: Zone::Library(q),
                    ..
                } if p == q => {}
                Event::Custom { name, .. } if QUIET.contains(&name.as_str()) => {}
                _ => done.more += 1,
            }
        }
        done
    }
}

/// Performs `body` (the process), again after each pass that performed
/// [`Effect::RepeatThisProcess`].
pub fn run(g: &mut Game, body: &Effect, ctx: &mut Ctx) {
    // A process nested in another keeps the outer pass's request.
    let outer = ctx.nums.remove(&REPEAT_REQUESTED);
    let outer_pass = g.process_pass.take();
    let mut returns = Returns::default();
    let mut one_must_leave = None;
    let mut passes = 0;
    let mut before = Done::so_far(g);
    loop {
        passes += 1;
        if passes > 1 {
            // "If you do" in a pass is about that pass's instructions, not an earlier
            // pass's.
            ctx.prev_happened = false;
        }
        g.process_pass = Some(Box::new(Pass {
            one_must_leave: one_must_leave.take(),
            ..Default::default()
        }));
        g.exec(body, ctx);
        let pass = g.process_pass.take().unwrap_or_default();
        let again = ctx.nums.remove(&REPEAT_REQUESTED).is_some();
        if !again || g.is_over() {
            break;
        }
        let now = Done::so_far(g);
        if returns.after(g, &pass, [before, now], passes) {
            one_must_leave = Some(returns.chosen.clone());
        }
        before = now;
        if passes - returns.lost_in >= MAX_PASSES {
            break;
        }
    }
    g.process_pass = outer_pass;
    if let Some(v) = outer {
        ctx.nums.insert(REPEAT_REQUESTED, v);
    }
}

/// "repeat this process": the process is performed again once the current pass ends.
pub fn request(ctx: &mut Ctx) {
    ctx.nums.insert(REPEAT_REQUESTED, 1);
}

/// Whether `e` contains an instruction to repeat its process that isn't already inside a
/// process of its own.
pub fn has_open_repeat(e: &Effect) -> bool {
    match e {
        Effect::RepeatThisProcess => true,
        Effect::RepeatProcess { .. } => false,
        Effect::Seq(v) => v.iter().any(has_open_repeat),
        Effect::If {
            then, otherwise, ..
        }
        | Effect::PayOptional {
            then, otherwise, ..
        } => has_open_repeat(then) || has_open_repeat(otherwise),
        Effect::May { effect, .. }
        | Effect::AsPlayer { effect, .. }
        | Effect::ForEachPlayer { effect, .. }
        | Effect::InTurnOrder { effect, .. }
        | Effect::ForEach { effect, .. } => has_open_repeat(effect),
        _ => false,
    }
}

/// Whether `a` has an instruction to repeat its process that no process contains: one
/// the compiler couldn't place ("... unless you pay {3} and repeat this process" in a
/// coin flip's result). Performing it would do nothing, so such text isn't supported.
pub fn has_stray_repeat(a: &AbilityDef) -> bool {
    fn walk(v: &serde_json::Value) -> bool {
        match v {
            serde_json::Value::String(s) => s == "RepeatThisProcess",
            serde_json::Value::Object(m) => m.iter().any(|(k, x)| k != "RepeatProcess" && walk(x)),
            serde_json::Value::Array(a) => a.iter().any(walk),
            _ => false,
        }
    }
    serde_json::to_value(&a.kind).is_ok_and(|v| walk(&v))
}
