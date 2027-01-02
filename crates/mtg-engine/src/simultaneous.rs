//! "Each player ..." instructions (CR 101.4, 608.2e, 608.2f): [`Effect::ForEachPlayer`],
//! and instructions performed for each of several objects ([`Effect::ForEach`]).
//!
//! The body's instructions (its separate sentences or clauses) are performed one after
//! another, each one by all the players before the next (CR 608.2e). For each instruction,
//! first each player makes the choices it requires, in APNAP order, knowing the choices
//! made before theirs (CR 101.4, 101.4b; cards chosen in a hidden zone stay face down,
//! 101.4a); then the instruction is performed for all of them at the same time:
//!
//! * the objects they move change zones in one simultaneous zone change, so none of
//!   them enters early enough to affect how the others enter (CR 614.12; a Clone can't
//!   copy a creature entering with it), and choices for replacement effects that modify
//!   how they enter are made only then, in APNAP order (CR 616.1);
//! * so do those one verb puts in several places ([`Effect::OneMove`], `one_move.rs`), and
//!   those they shuffle into libraries, which are then shuffled (Collision of Realms: "All
//!   creatures are shuffled into their owners' libraries at the same time.");
//! * the permanents they sacrifice are sacrificed together (CR 701.21a);
//! * the token copies they create are created together, so none of them enters early
//!   enough to affect how the others enter (CR 614.12; Zndrsplt's Judgment, Parallel
//!   Evolution);
//! * the cards they discard are discarded once all of them have chosen;
//! * "[effect] unless they pay [life / sacrifice ... / discard ...]": each decides whether
//!   to pay and chooses what to pay with, then the payments are made with the others'
//!   actions (CR 101.4, 118.12; Killing Wave, Torment of Hailfire); mana is paid as each
//!   decides to pay it, before the actions (Whirlwind Denial, Tariff, Fade Away);
//! * damage dealt to each of them is dealt at once, so a source with lifelink causes one
//!   life gain event (CR 120.3f, 608.2f);
//! * a search: each searches, then the cards found are moved together (also "for each land
//!   destroyed this way, its controller may search ...": a player searching the same
//!   library again continues the same search, one search for all those cards, then shuffles
//!   that library once, CR 701.23h);
//! * the cards they mill are put into the graveyards at once;
//! * life gained or lost: each amount is determined before anyone's life total changes,
//!   and the life the instruction has one player gain is one life gain event;
//! * the tokens they create are created together, the same tokens for the same player as
//!   one creation (unless each one's attack that player, or a later instruction refers to
//!   each one's: they're then each one's own creation, `Instruction::tokens_apart`), and
//!   the counters put on
//!   objects no one chooses are put on each object as one event, with a part for each
//!   player putting them ("for each opponent, you create a token", "for each opponent who
//!   does, put a +1/+1 counter on each creature you control": one instruction, one event;
//!   `for_each_events`, `counters_together`);
//! * the cards they have one player draw are one instruction to draw that many cards
//!   ("for each opponent who can't, you draw a card"; [`combine_draws`]), also as payments
//!   ("... unless its controller has you draw a card"; [`combine_drawn_payments`]);
//! * control changes: every player's objects are determined (and chosen, by whoever
//!   chooses them, each chooser knowing the earlier choices) before any control changes,
//!   then control of all of them changes at the same time ("each player gains control of
//!   all creatures their opponents control" swaps them; Aminatou, Scrambleverse rulings).
//!
//! An instruction that isn't one of those is performed for each player in turn, in APNAP
//! order (CR 608.2f); "you may ..." questions, conditions, "choose one" and what "[that
//! player]" does are still settled for every player before any of them acts. One action
//! with what records it ("may have ~ deal 5 damage to them", noting who did) is that
//! action. Either way the instruction is one event: its events
//! form one batch for "one or more" triggers (CR 603.2c) and are checked for triggers
//! once it's done (see `trigger_timing`).
//!
//! The same holds when one player chooses for several players ("for each player, destroy up
//! to one nonbasic land that player controls", Krenko's Buzzcrusher), and for an instruction
//! performed for each of several objects ("each creature deals damage to itself equal to its
//! power", "for each of those tokens, you may attach an Equipment you control to it"): that
//! player makes every choice first, one after another, and the instruction is then performed
//! for all of them at the same time (CR 608.2f; register
//! `choices-for-each-player-made-in-turn`). What the instruction uses up (an object it
//! moves, sacrifices, discards, destroys or attaches) can be chosen only once: a later
//! choice of that player's doesn't offer it again ([`Picks`]).
//!
//! Each player's instructions see what their own earlier instructions did ("it", "if they
//! do", "that many", an X they defined, choices stored for later): every player has their
//! own view of those results, starting from the state before the "each player"
//! instruction. What is collected from all of them is shared: a variable an instruction
//! adds to ("the chosen creatures": each player's choice added to the others'), a number
//! an instruction updates from its own value (a running total, or whether a player has
//! paid yet), and what an [`Effect::Custom`] instruction stores (the compiler collects the
//! players' choices that way, e.g. who accepted an offer).

use crate::ability::*;
use crate::eval::Ctx;
use crate::events::{Event, MoveCause};
use crate::game::Game;
use crate::keywords::KeywordKind;
use crate::object::Zone;
use crate::replacement::{EtbInfo, MoveEv, TokenCreate};
use crate::types::*;
use std::collections::{BTreeMap, BTreeSet};

/// Performs `body` for each of `players` ([`Effect::ForEachPlayer`]).
pub fn for_each_player(g: &mut Game, players: Vec<PlayerId>, body: &Effect, ctx: &mut Ctx) {
    // "Each player [does something]": the body performed as each of them.
    let (as_player, inner) = match body {
        Effect::AsPlayer { who, effect } => (Some(who), &**effect),
        e => (None, e),
    };
    // "Each opponent sacrifices an artifact creature and a nonartifact creature" (Perilous
    // Predicament): the instruction for one player, "for each of you, ...", performed as
    // the iterated player is that player's own instructions, which all the players
    // perform together (each choosing in turn, then the sacrifices at once: CR 101.4,
    // 608.2e), not one player's whole instruction after another's.
    let inner = match (as_player, inner) {
        (
            Some(PlayerRef::Iterated),
            Effect::ForEachPlayer {
                who: PlayerRef::You,
                effect,
            },
        ) => &**effect,
        (_, e) => e,
    };
    let items = players.into_iter().map(Item::Player).collect();
    let frames = Frames::new(g, items, as_player, ctx);
    run(g, frames, inner, ctx);
}

/// Performs `body` for each of `objects`, bound to `var` ([`Effect::ForEach`]).
pub fn for_each_object(g: &mut Game, objects: Vec<Entity>, var: Var, body: &Effect, ctx: &mut Ctx) {
    let items = objects.into_iter().map(|e| Item::Object(var, e)).collect();
    let mut frames = Frames::new(g, items, None, ctx);
    // "For each attacking creature, its owner puts it on their choice of ...": the player
    // who makes each object's choice does so in APNAP order (CR 101.4; Aetherspouts), not
    // its controller.
    if let Some(who) = deciding_player(body) {
        let order = g.pregame_order_or_apnap();
        let pos = |p: PlayerId| order.iter().position(|x| *x == p).unwrap_or(usize::MAX);
        frames.frames.sort_by_cached_key(|f| match f.item {
            Item::Object(v, e) => {
                let mut c = ctx.clone();
                c.vars.insert(v, vec![e]);
                g.eval_player(who, &c).map_or(usize::MAX, pos)
            }
            Item::Player(p) => pos(p),
        });
    }
    // Who orders each player's objects (CR 608.2f; `per_object_order`).
    let objects: Vec<Entity> = frames
        .frames
        .iter()
        .filter_map(|f| match f.item {
            Item::Object(_, e) => Some(e),
            Item::Player(_) => None,
        })
        .collect();
    let deciding = deciding_player(body);
    frames.order = Some(crate::per_object_order::ObjectOrder::new(
        g, &objects, var, deciding, ctx,
    ));
    run(g, frames, body, ctx);
}

/// The player named as making the choice in a "for each object" body that starts with
/// one ("its owner chooses ...", "its owner puts it on their choice of ...", "return it to its
/// owner's hand unless that player pays {3}").
fn deciding_player(body: &Effect) -> Option<&PlayerRef> {
    match body {
        Effect::ChooseOne { who, .. } | Effect::AsPlayer { who, .. } => Some(who),
        // (Not "unless any player pays 1 life", Cleansing.)
        Effect::PayOptional {
            who: who @ (PlayerRef::ControllerOf(_) | PlayerRef::OwnerOf(_)),
            ..
        } => Some(who),
        _ => None,
    }
}

/// What an instruction is performed for.
#[derive(Clone, Copy, Debug)]
enum Item {
    /// A player ("each player").
    Player(PlayerId),
    /// An object, bound to a variable.
    Object(Var, Entity),
}

fn run(g: &mut Game, mut frames: Frames, body: &Effect, ctx: &mut Ctx) {
    if frames.frames.is_empty() {
        return;
    }
    let groups = instructions(body);
    // CR 733.6: "That player may pay {1}. If that player doesn't, ..." (Tidal Flats), as
    // for a sequence of instructions (`shortcuts::unless_follows`).
    let outer = ctx.nums.get(&crate::shortcuts::UNLESS_FOLLOWS).copied();
    for (i, group) in groups.iter().enumerate() {
        if i > 0 {
            // The previous instruction is done (CR 608.2c, 608.2e).
            g.action_boundary();
            g.check_state_triggers();
        }
        let next = groups
            .get(i + 1)
            .and_then(|n| n.pre.first().or(n.action.as_ref()));
        crate::shortcuts::mark_unless(ctx, next, outer);
        let cost_mark = crate::draw_rules::mark_offered_cost(ctx, next);
        // One instruction, one event.
        g.end_event_batch();
        g.batch_hold += 1;
        g.atomically(|g| {
            perform_instruction(g, group, &groups[i + 1..], &mut frames, ctx);
            g.batch_hold -= 1;
            // What replacement effects left for after the event (CR 615.5).
            g.run_post_replacement_effects();
        });
        crate::draw_rules::restore_cost_mark(ctx, cost_mark);
        if g.result.is_some() || g.end.restart.is_some() {
            break;
        }
    }
    crate::shortcuts::restore_unless_mark(ctx, outer);
    frames.finish(ctx);
}

/// One instruction of the body, with the bookkeeping around it: what it needs chosen or
/// stored first (`pre`) and what records its results afterwards (`post`).
#[derive(Debug, Default)]
struct Instruction {
    pre: Vec<Effect>,
    action: Option<Effect>,
    post: Vec<Effect>,
    /// A later instruction of the body refers to the tokens this one creates for each
    /// player or object ("For each opponent, create two ... tokens with flying that attack
    /// that opponent this turn if able. They gain haste until end of turn.", Furygale
    /// Flocking): each part's tokens are its own, so the parts' creations aren't combined
    /// into one (see [`Plan::Tokens`]).
    tokens_apart: bool,
}

impl Instruction {
    /// What's performed after the `k`th of its effects (what it needs chosen or stored first,
    /// then the action), `later` being the instructions after it.
    fn after<'a>(
        &'a self,
        k: usize,
        later: &'a [Instruction],
    ) -> impl Iterator<Item = &'a Effect> + Clone {
        let of = |i: &'a Instruction| i.pre.iter().chain(&i.action).chain(&i.post);
        of(self).skip(k + 1).chain(later.iter().flat_map(of))
    }
}

/// The body's instructions (CR 608.2e: its separate sentences and clauses).
fn instructions(body: &Effect) -> Vec<Instruction> {
    let list: Vec<Effect> = match body {
        Effect::Seq(v) if !crate::trigger_timing::creates_tokens_together(v) => v.clone(),
        e => vec![e.clone()],
    };
    let list = list.into_iter().flat_map(each_players_instructions);
    let mut out: Vec<Instruction> = Vec::new();
    let mut pending: Vec<Effect> = Vec::new();
    for e in list {
        if makes_choice(&e) {
            // A choice ("choose a creature type") belongs to the instruction it's for.
            pending.push(e);
        } else if is_bookkeeping(&e) {
            // Storing results ("it", "that many") belongs to the instruction before.
            match out.last_mut() {
                Some(last) if pending.is_empty() => last.post.push(e),
                _ => pending.push(e),
            }
        } else {
            out.push(Instruction {
                pre: std::mem::take(&mut pending),
                action: Some(e),
                ..Default::default()
            });
        }
    }
    if !pending.is_empty() {
        match out.last_mut() {
            Some(last) => last.post.extend(pending),
            None => out.push(Instruction {
                pre: pending,
                ..Default::default()
            }),
        }
    }
    // "... create two ... tokens ... that attack that opponent this turn if able. They gain
    // haste ...": a later instruction (not bookkeeping that only collects them) refers to
    // the tokens an instruction creates for each.
    let refers: Vec<bool> = out
        .iter()
        .map(|later| {
            later
                .pre
                .iter()
                .chain(&later.action)
                .any(|e| reads_var(e, vars::CREATED))
        })
        .collect();
    for (i, ins) in out.iter_mut().enumerate() {
        ins.tokens_apart = refers[i + 1..].iter().any(|r| *r);
    }
    out
}

/// What a body has the player it's performed for do ("each opponent may draw a card and create a
/// ... token": those who accepted), as separate instructions: each is performed for all those
/// players before the next (CR 608.2e), so their tokens are created together (Tempt with Bunnies).
/// "Create a [token] and a [token]" is one of them.
fn each_players_instructions(e: Effect) -> Vec<Effect> {
    use crate::trigger_timing::creates_tokens_together;
    let acts = |e: &Effect| match e {
        Effect::Seq(v) => creates_tokens_together(v),
        e => matches!(
            e,
            Effect::Draw { .. }
                | Effect::CreateToken { .. }
                | Effect::GainLife { .. }
                | Effect::LoseLife { .. }
        ),
    };
    let parts = match &e {
        Effect::AsPlayer {
            who: PlayerRef::Iterated,
            effect,
        } => match &**effect {
            Effect::Seq(v) if !creates_tokens_together(v) && v.iter().all(acts) => v,
            _ => return vec![e],
        },
        _ => return vec![e],
    };
    parts
        .iter()
        .map(|part| Effect::AsPlayer {
            who: PlayerRef::Iterated,
            effect: Box::new(part.clone()),
        })
        .collect()
}

/// Whether `e` reads the variable `var` (`{"Var": n}` in its serialized form: `Sel::Var`,
/// `Value::Var`, `PlayerRef::Var`).
fn reads_var(e: &Effect, var: Var) -> bool {
    fn reads(j: &serde_json::Value, var: Var) -> bool {
        match j {
            serde_json::Value::Object(m) => m
                .iter()
                .any(|(k, x)| (k == "Var" && x.as_u64() == Some(u64::from(var))) || reads(x, var)),
            serde_json::Value::Array(a) => a.iter().any(|x| reads(x, var)),
            _ => false,
        }
    }
    serde_json::to_value(e).is_ok_and(|j| reads(&j, var))
}

/// An instruction that only records something for the instructions after it.
fn is_bookkeeping(e: &Effect) -> bool {
    matches!(
        e,
        Effect::Noop
            | Effect::Store { .. }
            | Effect::StoreValue { .. }
            | Effect::Note { .. }
            | Effect::SetX { .. }
            | Effect::Custom(_)
    )
}

/// An instruction that adds to what's collected from all the players: a custom one, one
/// that stores a variable together with what it already holds, or one that stores a
/// number it also reads — a running total, or a note that something has already happened
/// ("any player may pay ... If a player does, ...": the effect follows the first payment
/// only, while the players after it still get the option, CR 118.12).
fn collects(e: &Effect) -> bool {
    adds_to_collected(e) || updates_number(e)
}

fn adds_to_collected(e: &Effect) -> bool {
    fn mentions(sel: &Sel, var: Var) -> bool {
        match sel {
            Sel::Var(v) => *v == var,
            Sel::Union(v) => v.iter().any(|s| mentions(s, var)),
            _ => false,
        }
    }
    match e {
        Effect::Custom(_) => true,
        // Each player's own piles (`piles.rs`).
        Effect::Piles(a) => a.collects(),
        Effect::Store { var, sel } => mentions(sel, *var),
        // A store made on a coin flip's result ("flip a coin for each creature. Destroy
        // each creature whose coin comes up tails": the objects whose coins came up tails,
        // collected over the flips).
        Effect::FlipCoins(c) => [&c.on_win, &c.on_lose, &c.on_heads, &c.on_tails]
            .into_iter()
            .any(adds_to_collected),
        Effect::May { effect, .. } | Effect::AsPlayer { effect, .. } => adds_to_collected(effect),
        // A choice each of several players makes, added to what was chosen before, in
        // each pass of a loop ("For each fellowship vote, the voter chooses a creature they
        // control."): collected over the passes too.
        Effect::ForEachPlayer { effect, .. } => adds_to_collected(effect),
        Effect::If {
            then, otherwise, ..
        }
        | Effect::PayOptional {
            then, otherwise, ..
        } => adds_to_collected(then) || adds_to_collected(otherwise),
        Effect::Seq(v) => v.iter().any(adds_to_collected),
        _ => false,
    }
}

/// Whether `e` stores a number ([`Effect::StoreValue`]) under a variable it also reads.
fn updates_number(e: &Effect) -> bool {
    fn stored(e: &Effect, out: &mut Vec<Var>) {
        match e {
            Effect::StoreValue { var, .. } => out.push(*var),
            Effect::FlipCoins(c) => {
                for e in [&c.on_win, &c.on_lose, &c.on_heads, &c.on_tails] {
                    stored(e, out);
                }
            }
            Effect::May { effect, .. } | Effect::AsPlayer { effect, .. } => stored(effect, out),
            Effect::If {
                then, otherwise, ..
            }
            | Effect::PayOptional {
                then, otherwise, ..
            } => {
                stored(then, out);
                stored(otherwise, out);
            }
            Effect::Seq(v) => v.iter().for_each(|x| stored(x, out)),
            _ => {}
        }
    }
    // A variable is read as `{"Var": n}` (`Value::Var`, `Sel::Var`, `PlayerRef::Var`);
    // the variable an instruction stores into is its `var` field.
    fn reads(j: &serde_json::Value, vars: &[Var]) -> bool {
        match j {
            serde_json::Value::Object(m) => m.iter().any(|(k, x)| {
                (k == "Var"
                    && x.as_u64()
                        .is_some_and(|n| vars.iter().any(|v| u64::from(*v) == n)))
                    || reads(x, vars)
            }),
            serde_json::Value::Array(a) => a.iter().any(|x| reads(x, vars)),
            _ => false,
        }
    }
    let mut vars = Vec::new();
    stored(e, &mut vars);
    !vars.is_empty() && serde_json::to_value(e).is_ok_and(|j| reads(&j, &vars))
}

/// A decision that only records what the player decided ("each opponent may [accept the
/// offer]": the compiler records who accepted): made by each player in turn, and known
/// to the players deciding after them (CR 101.4b).
fn records_decision(e: &Effect) -> bool {
    match e {
        Effect::May { effect, .. } => is_bookkeeping(effect) || records_decision(effect),
        Effect::If {
            then, otherwise, ..
        } => {
            (records_decision(then) || is_bookkeeping(then))
                && (records_decision(otherwise) || is_bookkeeping(otherwise))
                && !(is_bookkeeping(then) && is_bookkeeping(otherwise))
        }
        Effect::Seq(v) => {
            v.iter().any(records_decision)
                && v.iter().all(|x| records_decision(x) || is_bookkeeping(x))
        }
        _ => false,
    }
}

/// An instruction that only makes a choice for the instruction after it.
fn makes_choice(e: &Effect) -> bool {
    match e {
        Effect::Choose { .. } => true,
        e if records_decision(e) => true,
        Effect::Store { sel, .. } => has_choice(sel),
        _ => false,
    }
}

pub(crate) fn has_choice(sel: &Sel) -> bool {
    match sel {
        Sel::Choose { .. } | Sel::AtRandom { .. } => true,
        Sel::Union(v) => v.iter().any(has_choice),
        _ => false,
    }
}

/// The players who choose objects for `sel`.
fn choosers(g: &Game, sel: &Sel, ctx: &Ctx, out: &mut Vec<PlayerId>) {
    match sel {
        Sel::Choose { chooser, .. } => {
            out.push(g.eval_player(chooser, ctx).unwrap_or(ctx.controller))
        }
        Sel::Union(v) => v.iter().for_each(|s| choosers(g, s, ctx, out)),
        _ => {}
    }
}

/// The objects chosen so far for this instruction by each player choosing something the
/// instruction uses up (moves, sacrifices, discards, destroys or attaches): a player who
/// chooses for several players or objects can't choose the same one twice, since it's acted
/// on once.
type Picks = std::cell::RefCell<Vec<(PlayerId, ObjectId)>>;

/// The parts of the instruction planned before the one being planned.
#[derive(Clone, Copy)]
struct Earlier<'a> {
    plans: &'a [Option<Plan>],
    picks: &'a Picks,
}

impl Earlier<'_> {
    /// Whether `p` creates tokens for an earlier part.
    fn creates_tokens(&self, p: PlayerId) -> bool {
        let of_p = |pl: &Plan| matches!(pl, Plan::Tokens { tokens, .. } if tokens.iter().any(|t| t.0 == p));
        self.plans.iter().flatten().any(of_p)
    }

    /// `sel` without what its chooser has already chosen for an earlier part.
    fn narrowed(&self, g: &Game, sel: &Sel, ctx: &Ctx) -> Sel {
        match sel {
            Sel::Choose {
                chooser,
                filter,
                count,
                up_to,
                store,
            } => {
                let by = g.eval_player(chooser, ctx).unwrap_or(ctx.controller);
                let taken = self.taken(by);
                if taken.is_empty() {
                    return sel.clone();
                }
                Sel::Choose {
                    chooser: chooser.clone(),
                    filter: Filter::and(vec![filter.clone(), Filter::not(Filter::Objects(taken))]),
                    count: count.clone(),
                    up_to: *up_to,
                    store: *store,
                }
            }
            Sel::Union(v) => Sel::Union(v.iter().map(|s| self.narrowed(g, s, ctx)).collect()),
            other => other.clone(),
        }
    }

    fn taken(&self, by: PlayerId) -> Vec<ObjectId> {
        let picks = self.picks.borrow();
        picks.iter().filter(|x| x.0 == by).map(|x| x.1).collect()
    }

    /// Notes what was chosen for `sel`, an object the instruction uses up: the player who
    /// chose it can't choose it again, and the players choosing later know the choice
    /// (CR 101.4b).
    fn note(&self, g: &mut Game, sel: &Sel, objs: &[ObjectId], ctx: &Ctx) {
        if let Some(by) = note_choice(g, sel, objs, ctx) {
            self.used(by, objs);
        }
    }

    fn used(&self, by: PlayerId, objs: &[ObjectId]) {
        let mut picks = self.picks.borrow_mut();
        picks.extend(objs.iter().map(|o| (by, *o)));
    }
}

/// Records what was chosen for `sel` for the players choosing after its chooser (CR
/// 101.4b); returns the chooser, if it involved a choice a player made.
fn note_choice(g: &mut Game, sel: &Sel, objs: &[ObjectId], ctx: &Ctx) -> Option<PlayerId> {
    let mut by = Vec::new();
    choosers(g, sel, ctx, &mut by);
    let by = by.first().copied()?;
    g.record_apnap_choice(by, objs.to_vec());
    Some(by)
}

/// Whether every choice in `sels` is made by `p` (or there are none, if `p` is `None`).
fn chosen_by(g: &Game, sels: &[&Sel], ctx: &Ctx, p: Option<PlayerId>) -> bool {
    let mut who = Vec::new();
    for s in sels {
        choosers(g, s, ctx, &mut who);
    }
    who.iter().all(|c| Some(*c) == p)
}

/// One player's (or object's) view of what their instructions did.
#[derive(Clone, Debug)]
struct Frame {
    /// What this is for.
    item: Item,
    /// Who performs the instructions ("you"); `None` if that player is undefined, in which
    /// case nothing is done for this one.
    actor: Option<PlayerId>,
    /// Variables this player's instructions stored (`None`: removed).
    vars: BTreeMap<Var, Option<Vec<Entity>>>,
    nums: BTreeMap<Var, Option<i64>>,
    prev_happened: bool,
    only_started: bool,
    prev_value: i64,
    /// Whether this player's instructions set `prev_value` (an amount they lost, ...).
    prev_set: bool,
    prev_affected: Vec<Entity>,
    /// How many times over this player's last instruction was carried out, for their "when they
    /// do" (CR 603.12a): one player's Doubling Season doubles that player's tokens alone.
    reflexive_times: Option<crate::eval::TimesDone>,
    /// The value of X this player's instructions defined ("..., then loses life equal to
    /// the result": each player's own roll).
    x: i32,
    x_defined: bool,
}

/// The object (or player) a "for each" instruction is being performed for
/// ([`performed_for`]).
const PERFORMED_FOR: Var = vars::USER + 52_110;

/// Which of several objects or players an instruction is performed for, while it's performed
/// for one after another: a land, for "For each land, destroy that land unless any player
/// pays 1 life."
pub(crate) fn performed_for(ctx: &Ctx) -> Option<Entity> {
    ctx.vars
        .get(&PERFORMED_FOR)
        .and_then(|v| v.first().copied())
        .or_else(|| ctx.iter_player.map(Entity::Player))
}

impl Frame {
    /// The player this is for, if it's for one.
    fn player(&self) -> Option<PlayerId> {
        match self.item {
            Item::Player(p) => Some(p),
            Item::Object(..) => None,
        }
    }
}

struct Frames {
    /// In APNAP order (CR 101.4, 608.2f).
    frames: Vec<Frame>,
    base_vars: BTreeMap<Var, Vec<Entity>>,
    base_nums: BTreeMap<Var, i64>,
    /// Variables some player's instructions stored.
    local_vars: BTreeSet<Var>,
    local_nums: BTreeSet<Var>,
    controller: PlayerId,
    resolving: Option<PlayerId>,
    iter: Option<PlayerId>,
    as_player: bool,
    /// For objects: who orders each player's objects (CR 608.2f).
    order: Option<crate::per_object_order::ObjectOrder>,
}

/// What `ctx` held when a player's instruction began.
struct Snapshot {
    vars: BTreeMap<Var, Vec<Entity>>,
    nums: BTreeMap<Var, i64>,
    /// Whether the number had been set before this part (`Ctx::prev_value_set`).
    prev_value_set: bool,
}

impl Frames {
    fn new(g: &Game, mut items: Vec<Item>, as_player: Option<&PlayerRef>, ctx: &Ctx) -> Frames {
        // Players act in APNAP order (CR 101.4, 608.2f) — with shared team turns, the
        // active team's players first (CR 805.6), as for other simultaneous choices (see
        // `Game::apnap_round`). Objects are taken by their controllers in that order too
        // ("for each of those creatures, its controller ...": the active player's first,
        // CR 101.4), otherwise in the order given (the sort is stable).
        let order = g.pregame_order_or_apnap();
        let pos = |p: PlayerId| order.iter().position(|x| *x == p).unwrap_or(usize::MAX);
        items.sort_by_key(|i| match i {
            Item::Player(p) => pos(*p),
            Item::Object(_, Entity::Player(p)) => pos(*p),
            Item::Object(_, Entity::Object(o)) => g.try_obj(*o).map_or(0, |x| pos(x.controller)),
        });
        let frames = items
            .into_iter()
            .map(|item| {
                let actor = match (as_player, item) {
                    (Some(who), Item::Player(p)) => {
                        let mut c = ctx.clone();
                        c.iter_player = Some(p);
                        g.eval_player(who, &c)
                    }
                    (Some(who), Item::Object(..)) => g.eval_player(who, ctx),
                    (None, _) => Some(ctx.controller),
                };
                Frame {
                    item,
                    actor,
                    vars: BTreeMap::new(),
                    nums: BTreeMap::new(),
                    prev_happened: ctx.prev_happened,
                    only_started: ctx.only_started,
                    prev_value: ctx.prev_value(),
                    prev_set: false,
                    prev_affected: ctx.prev_affected.clone(),
                    reflexive_times: ctx.reflexive_times.clone(),
                    x: ctx.x,
                    x_defined: ctx.x_defined,
                }
            })
            .collect();
        Frames {
            frames,
            base_vars: ctx.vars.clone(),
            base_nums: ctx.nums.clone(),
            local_vars: BTreeSet::new(),
            local_nums: BTreeSet::new(),
            controller: ctx.controller,
            resolving: ctx.resolving_controller,
            iter: ctx.iter_player,
            as_player: as_player.is_some(),
            order: None,
        }
    }

    /// Sets `ctx` up for frame `i`'s player.
    fn enter(&self, i: usize, ctx: &mut Ctx) -> Snapshot {
        let f = &self.frames[i];
        ctx.iter_player = match f.item {
            Item::Player(p) => Some(p),
            Item::Object(..) => self.iter,
        };
        ctx.controller = f.actor.unwrap_or(self.controller);
        ctx.resolving_controller = if self.as_player {
            Some(self.resolving.unwrap_or(self.controller))
        } else {
            self.resolving
        };
        for k in &self.local_vars {
            let v = match f.vars.get(k) {
                Some(v) => v.clone(),
                None => self.base_vars.get(k).cloned(),
            };
            match v {
                Some(v) => {
                    ctx.vars.insert(*k, v);
                }
                None => {
                    ctx.vars.remove(k);
                }
            }
        }
        for k in &self.local_nums {
            let v = match f.nums.get(k) {
                Some(v) => *v,
                None => self.base_nums.get(k).copied(),
            };
            match v {
                Some(v) => {
                    ctx.nums.insert(*k, v);
                }
                None => {
                    ctx.nums.remove(k);
                }
            }
        }
        if let Item::Object(var, e) = f.item {
            ctx.vars.insert(var, vec![e]);
            ctx.vars.insert(PERFORMED_FOR, vec![e]);
        }
        ctx.prev_happened = f.prev_happened;
        ctx.only_started = f.only_started;
        ctx.restore_prev_value(f.prev_value);
        // Whether this part sets the number is seen by the flag, not by a change of value:
        // a part setting it to the value it had still counts.
        let outer_set = std::mem::replace(&mut ctx.prev_value_set, false);
        ctx.prev_affected = f.prev_affected.clone();
        ctx.reflexive_times = f.reflexive_times.clone();
        ctx.x = f.x;
        ctx.x_defined = f.x_defined;
        Snapshot {
            vars: ctx.vars.clone(),
            nums: ctx.nums.clone(),
            prev_value_set: outer_set,
        }
    }

    /// Records what frame `i`'s player's instruction did; what a `shared` instruction
    /// stored is everyone's.
    fn leave(&mut self, i: usize, ctx: &mut Ctx, before: Snapshot, shared: bool) {
        let f = &mut self.frames[i];
        f.prev_happened = ctx.prev_happened;
        f.only_started = ctx.only_started;
        f.prev_set |= ctx.prev_value_set;
        f.prev_value = ctx.prev_value();
        ctx.prev_value_set |= before.prev_value_set;
        f.prev_affected = ctx.prev_affected.clone();
        f.reflexive_times = ctx.reflexive_times.clone();
        f.x = ctx.x;
        f.x_defined = ctx.x_defined;
        if shared {
            return;
        }
        let keys: BTreeSet<Var> = before.vars.keys().chain(ctx.vars.keys()).copied().collect();
        for k in keys {
            let now = ctx.vars.get(&k);
            if now != before.vars.get(&k) {
                f.vars.insert(k, now.cloned());
                self.local_vars.insert(k);
            }
        }
        let keys: BTreeSet<Var> = before.nums.keys().chain(ctx.nums.keys()).copied().collect();
        for k in keys {
            let now = ctx.nums.get(&k);
            if now != before.nums.get(&k) {
                f.nums.insert(k, now.copied());
                self.local_nums.insert(k);
            }
        }
    }

    /// Performs `e` as frame `i`'s player.
    fn run(&mut self, g: &mut Game, i: usize, e: &Effect, ctx: &mut Ctx) {
        let before = self.enter(i, ctx);
        g.exec(e, ctx);
        self.leave(i, ctx, before, collects(e));
    }

    /// Restores what the "each player" instruction changed in `ctx`; the results of the
    /// last player's instructions stay, as for any repeated instruction, except "it",
    /// which becomes what all the players' instructions acted on.
    fn finish(&self, ctx: &mut Ctx) {
        ctx.iter_player = self.iter;
        // The variables bound to each object are what they were before.
        if let Some(Item::Object(var, _)) = self.frames.first().map(|f| f.item) {
            for var in [var, PERFORMED_FOR] {
                match self.base_vars.get(&var) {
                    Some(v) => {
                        ctx.vars.insert(var, v.clone());
                    }
                    None => {
                        ctx.vars.remove(&var);
                    }
                }
            }
        }
        // "Each opponent who has three or more poison counters exiles the top card of their
        // library face down. You may look at and play those cards ..." (Ixhel, Scion of
        // Atraxa): what "it" came to mean for each player (the objects their instructions
        // acted on) is, after them, all of those objects, not only the last player's
        // (CR 608.2c: later text refers to what the earlier instructions did).
        // The same for the tokens each player created ("Each player creates a Treasure
        // token. Tap those tokens.").
        // Likewise the cards each player discarded and the permanents each sacrificed
        // ("Each player may discard a card. If a creature card was discarded this way,
        // ...").
        // And the cards each player drew ("Any number of target opponents each draw a
        // card. Put an ingredient counter on ~, then put an ingredient counter on it for
        // each card drawn this way.", Communal Brewing).
        // And the objects and players each player's part dealt damage to ("each creature
        // dealt damage this way", CR 608.2c).
        for var in [
            vars::IT,
            vars::CREATED,
            crate::discard_rules::DISCARDED,
            vars::SACRIFICED,
            vars::REVEALED,
            crate::draw_rules::DRAWN_THIS_WAY,
            vars::DAMAGED,
            vars::DAMAGED_PLAYERS,
            crate::merge::MOVED_AS_ONE,
        ] {
            if !matches!(self.frames.first().map(|f| f.item), Some(Item::Player(_)))
                || !self.local_vars.contains(&var)
            {
                continue;
            }
            let mut all: Vec<Entity> = Vec::new();
            for f in &self.frames {
                let Some(mine) = f.vars.get(&var) else {
                    continue;
                };
                for e in mine.iter().flatten() {
                    if !all.contains(e) {
                        all.push(*e);
                    }
                }
            }
            ctx.vars.insert(var, all);
        }
        // "The excess damage dealt this way" (CR 120.10): each player's part's, together.
        if matches!(self.frames.first().map(|f| f.item), Some(Item::Player(_)))
            && self.local_nums.contains(&vars::EXCESS)
        {
            let total: i64 = self
                .frames
                .iter()
                .filter_map(|f| f.nums.get(&vars::EXCESS).copied().flatten())
                .sum();
            ctx.nums.insert(vars::EXCESS, total);
        }
        // "Each opponent loses two times X life. You gain life equal to the life lost this
        // way.": the amount of each player's instructions, all of them together (CR
        // 608.2c), counting every part that set it, whatever value it had before
        // (`Ctx::prev_value_set`). No part setting it leaves it as it was before the
        // instruction, as an instruction whose condition didn't hold does.
        if matches!(self.frames.first().map(|f| f.item), Some(Item::Player(_)))
            && self.frames.iter().any(|f| f.prev_set)
        {
            ctx.set_prev_value(
                self.frames
                    .iter()
                    .filter(|f| f.prev_set)
                    .map(|f| f.prev_value)
                    .sum(),
            );
        } else if self.frames.iter().any(|f| f.prev_set) {
            ctx.prev_value_set = true;
        }
        ctx.controller = self.controller;
        ctx.resolving_controller = self.resolving;
    }
}

/// One player's part of an instruction, with the choices made.
#[derive(Debug)]
enum Plan {
    /// Nothing to do ("you may" declined).
    Nothing,
    /// Zone changes, made together with the other players'.
    Move {
        moves: Vec<MoveEv>,
        battlefield: bool,
        /// For an "exile" instruction: what it exiles and whether face down, for what
        /// `Game::exec` records after the move (`record`).
        exiled: Option<(Sel, bool)>,
    },
    /// What one verb puts in several places ([`Effect::OneMove`]), or some of the cards a
    /// player revealed somewhere ([`Effect::DigStep`]): the instructions, and what they
    /// recorded, to be moved together with the other players'.
    OneMove(Effect, crate::one_move::Part),
    /// Objects to shuffle into libraries, together with the other players'.
    Shuffle(crate::shuffle_rules::Shuffling),
    /// Permanents to sacrifice; `chosen`: the instruction, if the player chose them as it
    /// was performed ("sacrifice a creature").
    Sacrifice {
        what: Vec<(ObjectId, PlayerId)>,
        chosen: Option<Effect>,
    },
    Discard {
        player: PlayerId,
        cards: Vec<ObjectId>,
        random: bool,
    },
    /// Permanents to destroy, destroyed together with the other parts' (CR 608.2f).
    Destroy {
        what: Vec<ObjectId>,
        cause: crate::event_causes::Cause,
        no_regen: bool,
    },
    /// Objects and what each is to become attached to, together with the other parts'
    /// (CR 608.2f, 701.3).
    Attach(Vec<(ObjectId, Entity)>),
    Damage {
        srcs: Vec<ObjectId>,
        evs: Vec<(ObjectId, Entity, u32)>,
    },
    /// A search: the cards found, to be moved together with the other players'.
    Search {
        searched: bool,
        owner: PlayerId,
        searcher: PlayerId,
        found: Vec<ObjectId>,
        to: Destination,
        reveal: bool,
        shuffle: bool,
    },
    /// A control change, made together with the other players' (`None`: nothing).
    Control(Option<crate::control_change::Grant>),
    /// What the player chose to pay for "[effect] unless they pay N life" or "unless they
    /// have you draw a card", paid together with the other players' actions (CR 101.4,
    /// 118.12).
    Pay { player: PlayerId, cost: Cost },
    /// Tokens to create (controller, token, how many, source), created together with the
    /// other players' (CR 101.4, 614.12): the same tokens for the same player as one
    /// creation (`for_each_events`), unless `apart`.
    Tokens {
        tokens: Vec<(PlayerId, TokenCreate, u32, Option<ObjectId>)>,
        /// Planned from a plain creation instruction, recorded as `Effect::CreateToken`
        /// records it ("that many", "if you do").
        as_creation: bool,
        /// This part's tokens are its own ([`Instruction::tokens_apart`], or they attack its
        /// player): created at the same time as the other parts', but not combined with them.
        apart: bool,
        /// What tokens that enter attacking may attack, each its controller's choice as it's
        /// created (CR 508.4; `Game::token_attack_options`).
        attack_options: Vec<Entity>,
    },
    /// Life the player gains, gained with what the other players' parts gain them: one
    /// life gain event for each player (`for_each_events`).
    GainLife { player: PlayerId, n: u32 },
    /// Life the player loses, at the same time as what the other parts have players lose
    /// and gain (CR 608.2e, 608.2f), as an event of its own.
    LoseLife { player: PlayerId, n: u32 },
    /// Cards the player mills, at the same time as the other parts' (CR 608.2e, 608.2f).
    Mill { player: PlayerId, n: u32 },
    /// Counters to put on objects chosen by no one, put with the other parts' counters:
    /// one event for each object, with a part for each putter (`for_each_events`).
    Counters {
        how: crate::event_causes::CounterPut,
        what: Vec<Entity>,
        kind: CounterKind,
        n: u32,
    },
    /// Performed for this player in turn (CR 608.2f).
    Exec(Effect),
    /// One action and what records it ("may have ~ deal 5 damage to them", noting who
    /// did): the action is planned with the other players' (one event, CR 608.2f), then
    /// the records are made for this player (see `perform_instruction`, which takes them
    /// apart).
    Then(Box<Plan>, Vec<Effect>),
}

impl Plan {
    /// Whether it does nothing: what a player chose to do turned out to be impossible.
    fn does_nothing(&self) -> bool {
        match self {
            Plan::Nothing => true,
            Plan::Move { moves, .. } => moves.is_empty(),
            Plan::OneMove(_, part) => part.is_empty(),
            Plan::Shuffle(part) => part.is_empty(),
            Plan::Sacrifice { what, .. } => what.is_empty(),
            Plan::Discard { cards, .. } => cards.is_empty(),
            Plan::Destroy { what, .. } => what.is_empty(),
            Plan::Attach(pairs) => pairs.is_empty(),
            Plan::Damage { evs, .. } => evs.is_empty(),
            Plan::Control(grant) => grant.is_none(),
            Plan::Tokens { tokens, .. } => tokens.is_empty(),
            Plan::Counters { what, .. } => what.is_empty(),
            Plan::Then(plan, _) => plan.does_nothing(),
            Plan::Search { .. }
            | Plan::Pay { .. }
            | Plan::GainLife { .. }
            | Plan::LoseLife { .. }
            | Plan::Mill { .. }
            | Plan::Exec(_) => false,
        }
    }

    /// Leaves out the objects that have left since this was planned, to pay for another part (a
    /// Spirit sacrificed for the mana that pays for another one, Cut the Tethers).
    fn leave_out_gone(&mut self, g: &Game) {
        match self {
            Plan::Move { moves, .. } => moves.retain(|m| g.is_live(m.obj)),
            Plan::Sacrifice { what, .. } => what.retain(|(o, _)| g.is_live(*o)),
            Plan::Destroy { what, .. } => what.retain(|o| g.is_live(*o)),
            Plan::Discard { cards, .. } => cards.retain(|c| g.is_live(*c)),
            _ => {}
        }
    }
}

/// What performing a plan did, for the player's results.
#[derive(Debug, Default)]
struct Outcome {
    moved: Vec<Option<ObjectId>>,
    /// Whether any of the moves was started (`Game::move_objects_started`).
    started: bool,
    /// What became of the objects of a `Plan::OneMove`.
    one_move: Option<crate::one_move::Moved>,
    created: Vec<ObjectId>,
    /// What got counters (`Plan::Counters`).
    countered: Vec<Entity>,
    /// How much life the player lost (`Plan::LoseLife`).
    life_lost: u32,
    /// What the player milled (`Plan::Mill`).
    milled: crate::mill_rules::Milled,
    sacrificed: Vec<(ObjectId, ObjectId)>,
    discarded: Vec<ObjectId>,
    /// What the permanents destroyed became (`Plan::Destroy`).
    destroyed: Vec<ObjectId>,
    /// Whether anything became attached (`Plan::Attach`).
    attached: bool,
    damage_from: usize,
    damage_to: usize,
    /// The damage events (positions in `Game::events`) that count as this part's: each
    /// event of the instruction's damage counts for one part (`claim_damage`).
    damage_events: Vec<(usize, u32)>,
}

/// Whether frame `i`'s player's choices for `e` can all be made before anyone performs
/// it, and its action combined with the other players'.
fn plannable(g: &Game, e: &Effect, ctx: &Ctx, p: Option<PlayerId>) -> bool {
    match e {
        Effect::Noop => true,
        Effect::May { effect, .. } => plannable(g, effect, ctx, p),
        // "For each creature, its controller may draw a card", "each player who controls a
        // creature sacrifices a creature; each other player draws a card", "its owner puts
        // it on their choice of the top or bottom of their library" (Aetherspouts): what
        // "[that player]" does, the condition and the option chosen are settled for every
        // player before any of them acts (CR 101.4, 608.2e); a part that can't be planned
        // is then performed for each player in turn (`plan`).
        Effect::AsPlayer { .. } | Effect::If { .. } | Effect::ChooseOne { .. } => true,
        // "Each player who shuffled a nontoken creature into their library this way reveals
        // cards ... until they reveal a creature card, then puts that card onto the battlefield
        // and the rest on the bottom of their library" (Collision of Realms): each reveals and
        // chooses in turn, then all the cards move (CR 101.4, 608.2e). So do "all permanent
        // cards they revealed this way", then "the rest" (Over the Top).
        Effect::OneMove(_) => p.is_some(),
        Effect::DigStep(step) => p.is_some() && puts_somewhere(step),
        // Whoever chooses, the choices are all made first (CR 101.4, 608.2f; register
        // `choices-for-each-player-made-in-turn`).
        Effect::Move { .. }
        | Effect::Exile { .. }
        | Effect::ShuffleInto { .. }
        | Effect::ShuffleIntoLibrary { .. }
        | Effect::SacrificeObjects { .. }
        | Effect::Destroy { .. }
        | Effect::Attach { .. }
        | Effect::DealDamage { .. }
        | Effect::AddCounters { .. } => true,
        // "Each player loses life equal to the number of creatures they control" (Stronghold
        // Discipline): the amounts are fixed, then they all lose life at the same time.
        Effect::Sacrifice { who, .. }
        | Effect::Discard { who, .. }
        | Effect::LoseLife { who, .. }
        | Effect::Mill { who, .. } => g.eval_players(who, ctx).len() == 1,
        // (A player gaining life for each of several objects or players:
        // `for_each_events`.)
        Effect::GainLife { who, .. } => p.is_some_and(|p| g.eval_players(who, ctx) == [p]),
        // "Each friend creates a token that's a copy of a creature they control"
        // (Zndrsplt's Judgment): the players choose in turn, then the tokens are created
        // (CR 101.4, 608.2e). "For each creature token on the battlefield, its controller
        // creates a token that's a copy of that creature" (Parallel Evolution): all the
        // copies are created at the same time (CR 608.2f, 614.12). Whoever chooses what's
        // copied, the same object can be copied again.
        Effect::CreateTokenCopy { .. } => true,
        // "Each foe chooses one untapped creature they control, then taps the rest"
        // (Regna's Sanction): the players choose in turn, then the permanents are all
        // tapped together (CR 101.4, 608.2e).
        Effect::Tap { .. } | Effect::Untap { .. } => true,
        // Whoever makes the choices: no control changes until all are made.
        Effect::GainControl { .. } => true,
        // "For each creature, its controller sacrifices it unless they pay X life" (Killing
        // Wave): each player decides whether to pay, then they all pay and sacrifice
        // together (CR 101.4, 118.12). So with "unless its controller has you draw a card"
        // (Decoy Gambit).
        Effect::PayOptional {
            who,
            cost,
            then,
            otherwise,
        } => {
            let payers = g.eval_players(who, ctx);
            // "Each opponent loses 3 life unless that player sacrifices a nonland
            // permanent or discards a card" (Torment of Hailfire): each player chooses
            // what to sacrifice or discard, then it's done together (CR 101.4).
            let own_objects = choice_cost(cost).is_some() && p.is_some_and(|p| payers == vec![p]);
            let one = payers.len() == 1
                && (life_amount(cost).is_some() || own_objects || has_drawn(cost).is_some());
            let as_decided = paid_as_decided(&payers, cost);
            (one || as_decided)
                && matches!(**then, Effect::Noop)
                // "... loses 3 life unless ...": the amount is fixed as it's planned.
                && (plannable(g, otherwise, ctx, p)
                    || matches!(**otherwise, Effect::LoseLife { .. } | Effect::GainLife { .. })
                    // "For each opponent, you create a token unless that player sacrifices
                    // a creature" (Acererak the Archlich): each decides, then the
                    // sacrifices and the token creation happen together (CR 101.4).
                    || token_plan(g, otherwise, ctx).is_some()
                    // Performed for each of them once all have decided, unless there's more to
                    // decide first ("may pay {1} or {2}", Winter's Chill).
                    || as_decided && !matches!(**otherwise, Effect::PayOptional { .. }))
        }
        // "Each opponent may search their library ...", "for each land destroyed this way,
        // its controller may search their library ..." (Krenko's Buzzcrusher): each searcher
        // searches their own part, then the found cards move together (CR 701.23i), also
        // when one player searches for each of several players.
        Effect::Search { who, whose, .. } => {
            let searchers = g.eval_players(who, ctx);
            searchers.len() == 1 && g.eval_player(whose, ctx).is_some()
        }
        _ => false,
    }
}

/// Whether `step` only puts cards already looked at or revealed somewhere.
fn puts_somewhere(step: &DigStep) -> bool {
    matches!(step, DigStep::Take { .. } | DigStep::Rest { .. })
}

/// The life `cost` consists of, if it's only a payment of life.
fn life_amount(cost: &Cost) -> Option<Value> {
    match (&cost.mana, cost.parts.as_slice()) {
        (None, [CostPart::PayLife(v)]) => Some(v.clone()),
        _ => None,
    }
}

/// Whether `cost` is only a payment of mana.
fn only_mana(cost: &Cost) -> bool {
    let of_a_card = |c: &CostPart| matches!(c, CostPart::PayManaCostOf(_));
    (cost.mana.is_some() || !cost.parts.is_empty()) && cost.parts.iter().all(of_a_card)
}

/// Whether what `payers` pay is paid as each of them decides to, before what it stops is done
/// for all the players or objects: mana ("... chooses which spells and/or abilities to pay for,
/// then pays that amount. Then each other opponent in turn order does the same. Then all spells
/// and abilities that weren't paid for are countered at the same time.", Whirlwind Denial's
/// ruling), and life several players may pay for one object ("destroy that land unless any
/// player pays 1 life", Cleansing).
fn paid_as_decided(payers: &[PlayerId], cost: &Cost) -> bool {
    only_mana(cost) || payers.len() > 1 && life_amount(cost).is_some()
}

/// The player `cost` has draw cards, and how many, if that's all it is ("unless its controller
/// has you draw a card").
fn has_drawn(cost: &Cost) -> Option<(&PlayerRef, i32)> {
    match cost.parts.as_slice() {
        [CostPart::Effect(e)] if cost.mana.is_none() => match &**e {
            Effect::Draw {
                who,
                n: Value::Const(n),
            } => Some((who, *n)),
            _ => None,
        },
        _ => None,
    }
}

/// The cost of having `who` draw `n` cards.
fn drawing_cost(who: PlayerRef, n: i32) -> Cost {
    let n = Value::Const(n);
    Cost::free().with(CostPart::Effect(Box::new(Effect::Draw { who, n })))
}

/// A cost that is only sacrificing or discarding chosen objects: its one part.
fn choice_cost(cost: &Cost) -> Option<&CostPart> {
    match (&cost.mana, cost.parts.as_slice()) {
        (None, [part @ (CostPart::Sacrifice { .. } | CostPart::Discard { random: false, .. })]) => {
            Some(part)
        }
        _ => None,
    }
}

/// What `q` may sacrifice or discard to pay `part` (see [`choice_cost`]), as paying it
/// would offer (`Game::pay_cost`): the candidates and how many to choose, if enough of
/// them can be chosen.
fn choice_cost_candidates(
    g: &Game,
    q: PlayerId,
    part: &CostPart,
    ctx: &Ctx,
) -> Option<(Vec<ObjectId>, u32)> {
    let (filter, n, cands): (&Filter, u32, Vec<ObjectId>) = match part {
        CostPart::Sacrifice { filter, count } => (
            filter,
            g.eval_value(count, ctx).max(0) as u32,
            g.objects_matching(filter, ctx)
                .into_iter()
                .filter(|o| g.obj(*o).controller == q && g.may_sacrifice_for_cost(*o, ctx))
                .collect(),
        ),
        CostPart::Discard { filter, count, .. } => (
            filter,
            g.eval_value(count, ctx).max(0) as u32,
            g.player(q)
                .hand
                .iter()
                .copied()
                .filter(|c| crate::draw_rules::usable_for_cost(g, *c, filter, ctx))
                .collect(),
        ),
        _ => return None,
    };
    crate::target_groups::can_choose_together(g, filter, &cands, n as usize, ctx)
        .then_some((cands, n))
}

/// `q`'s choice among `cands` of what to sacrifice or discard to pay `part`, made now and
/// performed with the other players' actions.
fn plan_choice_cost(
    g: &mut Game,
    q: PlayerId,
    part: &CostPart,
    (cands, n): (Vec<ObjectId>, u32),
    ctx: &Ctx,
) -> Plan {
    let (filter, prompt) = match part {
        CostPart::Sacrifice { filter, .. } => (filter, "Choose permanents to sacrifice (cost)"),
        CostPart::Discard { filter, .. } => (filter, "Choose cards to discard (cost)"),
        _ => return Plan::Nothing,
    };
    let pick =
        crate::target_groups::choose_together(g, q, ctx.source, prompt, filter, cands, n, n, ctx);
    // CR 101.4a: cards chosen in a hand stay face down until discarded.
    g.record_apnap_choice(q, pick.clone());
    match part {
        CostPart::Sacrifice { .. } => Plan::Sacrifice {
            what: pick.into_iter().map(|o| (o, q)).collect(),
            chosen: None,
        },
        _ => Plan::Discard {
            player: q,
            cards: pick,
            random: false,
        },
    }
}

/// The objects a player chose to put counters on, until the counters are put on them.
const PLANNED_COUNTERS: Var = vars::USER + 10_141;
/// The permanents a player chose to tap or untap, until they are.
const PLANNED_TAPPED: Var = vars::USER + 10_145;
/// The cards a player chose to exile until something happens, until they're exiled.
const PLANNED_EXILED: Var = vars::USER + 10_146;

/// Makes `p`'s choices for `e` (CR 101.4) and returns what they'll do.
fn plan(g: &mut Game, e: &Effect, ctx: &mut Ctx, p: Option<PlayerId>, earlier: Earlier) -> Plan {
    let asking = crate::prompts::begin(g, e, ctx);
    let plan = plan_effect(g, e, ctx, p, earlier);
    g.asking = asking;
    plan
}

fn plan_effect(
    g: &mut Game,
    e: &Effect,
    ctx: &mut Ctx,
    p: Option<PlayerId>,
    earlier: Earlier,
) -> Plan {
    match e {
        Effect::Noop => Plan::Nothing,
        Effect::OneMove(inner) if p.is_some() => {
            Plan::OneMove((**inner).clone(), crate::one_move::record(g, inner, ctx))
        }
        Effect::DigStep(step) if p.is_some() && puts_somewhere(step) => {
            Plan::OneMove(e.clone(), crate::one_move::record(g, e, ctx))
        }
        Effect::May { who, effect } => {
            let asker = g.eval_player(who, ctx).unwrap_or(ctx.controller);
            // CR 121.2b, 121.3: a player can't choose to draw more cards than they may.
            let yes = crate::draw_rules::can_offer(g, effect, ctx) && {
                let prompt = crate::prompts::may(g, asker, effect, ctx);
                g.ask_yes_no(asker, ctx.source, &prompt, true)
            };
            ctx.prev_happened = yes;
            if yes {
                // "Do this only once each turn." (as `Game::exec` notes it).
                let before = crate::once_each_turn::chosen(g, ctx);
                // Only what the rest can be done with is offered first (CR 608.2d).
                let narrowed = crate::draw_rules::possible_first_choice(g, effect, ctx);
                let plan = plan(g, narrowed.as_ref().unwrap_or(effect), ctx, p, earlier);
                crate::once_each_turn::performed(g, ctx, before, !plan.does_nothing());
                plan
            } else {
                crate::once_each_turn::offered(g, ctx, false);
                Plan::Nothing
            }
        }
        // "Its controller sacrifices it": planned as that player (see `Game::exec`).
        Effect::AsPlayer { who, effect } => {
            let Some(q) = g.eval_player(who, ctx) else {
                return Plan::Nothing;
            };
            let saved = ctx.controller;
            let saved_resolving = ctx.resolving_controller;
            ctx.resolving_controller.get_or_insert(saved);
            ctx.controller = q;
            let plan = plan(g, effect, ctx, p, earlier);
            ctx.controller = saved;
            ctx.resolving_controller = saved_resolving;
            // Performed later, still as that player ("put a +1/+1 counter on each creature
            // they control": theirs, not the resolving player's).
            let as_them = |e: Effect| Effect::AsPlayer {
                who: who.clone(),
                effect: Box::new(e),
            };
            match plan {
                Plan::Exec(inner) => Plan::Exec(as_them(inner)),
                Plan::Then(plan, records) => {
                    Plan::Then(plan, records.into_iter().map(as_them).collect())
                }
                plan => plan,
            }
        }
        Effect::If {
            cond,
            then,
            otherwise,
        } => {
            if g.if_holds(cond, then, ctx) {
                plan(g, then, ctx, p, earlier)
            } else {
                // An instruction whose condition didn't hold wasn't done (as in
                // `Game::exec`).
                if matches!(**otherwise, Effect::Noop) {
                    ctx.prev_happened = false;
                }
                plan(g, otherwise, ctx, p, earlier)
            }
        }
        Effect::ChooseOne { who, options } => {
            let chooser = g.eval_player(who, ctx).unwrap_or(ctx.controller);
            // Not an impossible option while another can be done (CR 608.2d).
            let ok = crate::impossible_options::choosable(g, options, ctx);
            let labels = ok.iter().map(|i| options[*i].0.clone()).collect();
            let k = crate::prompts::ask_option_of(g, chooser, options, labels, ctx);
            let i = ok.get(k).copied().unwrap_or(usize::MAX);
            match options.get(i) {
                Some((_, chosen)) => plan(g, chosen, ctx, p, earlier),
                None => Plan::Nothing,
            }
        }
        Effect::Move { what, to } => {
            let what = &earlier.narrowed(g, what, ctx);
            let what = &crate::attach::only_enterable(g, what, to, ctx);
            let mut objs: Vec<ObjectId> = g
                .resolve_objects(what, ctx)
                .into_iter()
                .flat_map(|o| g.found_to_move(what, o, ctx))
                .collect();
            earlier.note(g, what, &objs, ctx);
            // As `Game::exec` moves them: what's on the battlefield already can't be put onto
            // it (CR 101.3).
            if to.zone == ZoneKind::Battlefield {
                objs.retain(|o| g.obj(*o).zone != Zone::Battlefield);
            }
            let mut moves = g.destination_moves(objs, to, ctx);
            g.put_by_chooser(what, to, ctx, &mut moves);
            Plan::Move {
                moves,
                battlefield: to.zone == ZoneKind::Battlefield,
                exiled: None,
            }
        }
        Effect::Exile {
            what, face_down, ..
        } => {
            let what = &earlier.narrowed(g, what, ctx);
            let objs = g.resolve_objects(what, ctx);
            earlier.note(g, what, &objs, ctx);
            // As `Game::exec` exiles them: what an earlier part of the effect or the cost
            // moved (CR 400.7j), and not what the spell or ability can't cause its player to
            // exile (CR 101.2; The Master, Multiplied).
            let objs: Vec<ObjectId> = objs
                .into_iter()
                .flat_map(|o| g.found_to_move(what, o, ctx))
                .collect();
            let cause = crate::rule_statics::sacrifice_causes::cause_of(ctx);
            let moves = objs
                .iter()
                .filter(|o| g.is_live(**o))
                .filter(|o| {
                    cause.as_ref().is_none_or(|c| {
                        !crate::rule_statics::sacrifice_causes::forbidden(g, **o, c, true)
                    })
                })
                .map(|o| MoveEv {
                    obj: *o,
                    to: Zone::Exile,
                    pos: LibraryPosition::Top,
                    cause: MoveCause::Exile,
                    by: Some(ctx.controller),
                    etb: EtbInfo {
                        face_down: face_down.then_some(KeywordKind::Morph),
                        // CR 607.2a: exiled with the ability's source, for the abilities
                        // linked to it.
                        link: Some(ctx.link),
                        ..Default::default()
                    },
                    source: ctx.source,
                })
                .collect();
            Plan::Move {
                moves,
                battlefield: false,
                exiled: Some((what.clone(), *face_down)),
            }
        }
        Effect::ShuffleInto { what } | Effect::ShuffleIntoLibrary { what, .. } => {
            let what = &earlier.narrowed(g, what, ctx);
            let (part, objs) = crate::shuffle_rules::plan(g, e, what, ctx);
            earlier.note(g, what, &objs, ctx);
            Plan::Shuffle(part)
        }
        Effect::SacrificeObjects { what } => {
            let own_source = matches!(what, Sel::This);
            let what = &earlier.narrowed(g, what, ctx);
            let objs = g.resolve_objects(what, ctx);
            earlier.note(g, what, &objs, ctx);
            // A sacrifice this spell or ability can't cause (Sigarda, Host of Herons) doesn't
            // happen, as `Game::exec` performs it (CR 701.21).
            let cause = crate::rule_statics::sacrifice_causes::cause_of(ctx);
            let what = objs
                .into_iter()
                .filter(|o| g.is_live(*o))
                .filter(|o| !g.sacrifice_forbidden(*o, cause.as_ref()))
                .filter(|o| !own_source || g.obj(*o).controller == ctx.controller)
                .map(|o| (o, g.obj(o).controller))
                .collect();
            Plan::Sacrifice { what, chosen: None }
        }
        // Permanents destroyed together with the other parts' (CR 608.2f): Giant Albatross.
        Effect::Destroy { what, no_regen } => {
            // A permanent chosen as it's destroyed must be one that can be (CR 702.12b).
            let what = &crate::impossible_options::destroyable_choice(what);
            let what = &earlier.narrowed(g, what, ctx);
            let objs = g.resolve_objects(what, ctx);
            earlier.note(g, what, &objs, ctx);
            Plan::Destroy {
                what: g.all_present(objs),
                cause: crate::event_causes::Cause::of(ctx),
                no_regen: *no_regen,
            }
        }
        // "For each of those tokens, you may attach an Equipment you control to it"
        // (Goldwardens' Gambit's ruling: "You choose which Equipment to attach to each
        // token, then attach those Equipment all at once."): what's attached and to what is
        // chosen as `Game::exec` chooses it.
        Effect::Attach { what, to } => {
            let what = &earlier.narrowed(g, what, ctx);
            let objs = g.resolve_objects(what, ctx);
            earlier.note(g, what, &objs, ctx);
            let to = crate::attach::recipient_for_all(g, to, &objs, ctx);
            let named = g.resolve_sel(&to, ctx);
            Plan::Attach(crate::attach::choose_recipients(g, named, &objs, ctx))
        }
        // "For each opponent, exile a creature card they revealed this way until ~ leaves the
        // battlefield" (Valki, God of Lies): the cards are chosen first.
        Effect::ExileUntil { what, until } if has_choice(what) => {
            let what = &earlier.narrowed(g, what, ctx);
            let objs = g.resolve_objects(what, ctx);
            earlier.note(g, what, &objs, ctx);
            let objs = objs.into_iter().map(Entity::Object).collect();
            ctx.vars.insert(PLANNED_EXILED, objs);
            Plan::Exec(Effect::ExileUntil {
                what: Sel::Var(PLANNED_EXILED),
                until: until.clone(),
            })
        }
        Effect::Tap { what } | Effect::Untap { what } if has_choice(what) => {
            // A permanent chosen as it's tapped or untapped must be one that can be (CR 701.26).
            let tap = matches!(e, Effect::Tap { .. });
            let what = &crate::impossible_options::turnable_choice(g, what, tap, ctx);
            let what = &earlier.narrowed(g, what, ctx);
            let chosen = g.resolve_sel(what, ctx);
            let objs: Vec<ObjectId> = chosen.iter().filter_map(|e| e.object()).collect();
            earlier.note(g, what, &objs, ctx);
            ctx.vars.insert(PLANNED_TAPPED, chosen);
            let what = Sel::Var(PLANNED_TAPPED);
            Plan::Exec(match e {
                Effect::Tap { .. } => Effect::Tap { what },
                _ => Effect::Untap { what },
            })
        }
        Effect::Sacrifice { who, filter, count } if plannable(g, e, ctx, p) => {
            let Some(q) = g.eval_player(who, ctx) else {
                return Plan::Nothing;
            };
            let n = g.eval_value(count, ctx).max(0) as u32;
            let cause = crate::rule_statics::sacrifice_causes::cause_of(ctx);
            let taken = earlier.taken(q);
            let cands: Vec<ObjectId> = g
                .objects_matching(filter, ctx)
                .into_iter()
                .filter(|o| g.obj(*o).controller == q && !g.sacrifice_forbidden(*o, cause.as_ref()))
                .filter(|o| !taken.contains(o))
                .collect();
            let k = n.min(cands.len() as u32);
            let pick = g.ask_objects(q, ctx.source, "Choose permanents to sacrifice", cands, k, k);
            earlier.used(q, &pick);
            g.record_apnap_choice(q, pick.clone());
            Plan::Sacrifice {
                what: pick.into_iter().map(|o| (o, q)).collect(),
                chosen: Some(e.clone()),
            }
        }
        Effect::Discard {
            who,
            n,
            random,
            filter,
        } if plannable(g, e, ctx, p) => {
            let Some(q) = g.eval_player(who, ctx) else {
                return Plan::Nothing;
            };
            let k = g.eval_value(n, ctx).max(0) as u32;
            let taken = earlier.taken(q);
            // Only cards can be discarded (CR 701.9a, 108.2, 111.8).
            let hand: Vec<ObjectId> = g
                .player(q)
                .hand
                .clone()
                .into_iter()
                .filter(|c| g.obj(*c).is_card() && g.matches(*c, filter, ctx))
                .filter(|c| !taken.contains(c))
                .collect();
            let k = k.min(hand.len() as u32);
            let cards = if *random {
                use rand::seq::SliceRandom;
                let mut h = hand;
                h.shuffle(g.rng_for(q));
                h.into_iter().take(k as usize).collect()
            } else if crate::discard_rules::no_choice(filter, n, k, &hand) {
                hand
            } else {
                g.ask_objects(q, ctx.source, "Choose cards to discard", hand, k, k)
            };
            // CR 101.4a: cards chosen in a hand stay face down until discarded.
            g.record_apnap_choice(q, cards.clone());
            earlier.used(q, &cards);
            Plan::Discard {
                player: q,
                cards,
                random: *random,
            }
        }
        Effect::DealDamage { source, amount, to } => {
            let multi = matches!(source, Sel::All(_) | Sel::Union(_));
            let srcs: Vec<ObjectId> = if multi {
                g.resolve_objects(source, ctx)
            } else {
                g.damage_source(source, ctx).into_iter().collect()
            };
            let recipients = g.resolve_sel(to, ctx);
            let mut evs = Vec::new();
            for &src in &srcs {
                let saved =
                    multi.then(|| ctx.vars.insert(vars::AFFECTED, vec![Entity::Object(src)]));
                let n = g.eval_value(amount, ctx).max(0) as u32;
                match saved {
                    Some(Some(v)) => {
                        ctx.vars.insert(vars::AFFECTED, v);
                    }
                    Some(None) => {
                        ctx.vars.remove(&vars::AFFECTED);
                    }
                    None => {}
                }
                evs.extend(recipients.iter().map(|r| (src, *r, n)));
            }
            Plan::Damage { srcs, evs }
        }
        Effect::Search {
            who,
            whose,
            filter,
            count,
            to,
            reveal,
            shuffle,
        } if plannable(g, e, ctx, p) => {
            // "Then shuffle and put that card on top" doesn't move the card (CR 701.24b):
            // done in turn.
            if *shuffle
                && to.zone == ZoneKind::Library
                && matches!(to.position, LibraryPosition::Top)
            {
                return Plan::Exec(e.clone());
            }
            let searcher = g.eval_player(who, ctx).unwrap_or(ctx.controller);
            // Whose library: "their library" is the searcher's, as `Game::exec` reads it
            // (which also reads the cards' description with the searcher as "they").
            let mut c = ctx.clone();
            c.iter_player = Some(searcher);
            let owner = g.eval_player(whose, &c).unwrap_or(searcher);
            // A player searching the same library again in this instruction ("for each land
            // destroyed this way, its controller may search ...", two of theirs) continues
            // the same search: it's one search for all those cards (CR 701.23h), so a card
            // found for an earlier part can't be found again, and the cards found move
            // together (and the library is shuffled once, `perform_plans`).
            let taken: Vec<ObjectId> = earlier
                .plans
                .iter()
                .flatten()
                .filter_map(|pl| match pl {
                    Plan::Search {
                        searcher: s,
                        owner: o,
                        found,
                        ..
                    } if *s == searcher && *o == owner => Some(found.clone()),
                    _ => None,
                })
                .flatten()
                .collect();
            let n = g.eval_value(count, ctx).max(0) as u32;
            // CR 118.12b: whether the player searched.
            let searched = crate::search_rules::can_search(g, searcher, owner, &c);
            // CR 701.23i: the players search, then the found cards move.
            let found = crate::library::search_excluding(g, searcher, owner, filter, n, &taken, &c);
            Plan::Search {
                searched,
                owner,
                searcher,
                found,
                to: to.clone(),
                reveal: *reveal,
                shuffle: *shuffle,
            }
        }
        Effect::GainControl {
            what,
            who,
            duration,
        } => {
            let grant = crate::control_change::plan_gain_control(g, what, who, duration, ctx);
            if has_choice(what) {
                let mut by = Vec::new();
                choosers(g, what, ctx, &mut by);
                if let (Some(c), Some(gr)) = (by.first(), &grant) {
                    g.record_apnap_choice(*c, gr.objs.clone());
                }
            }
            Plan::Control(grant)
        }
        Effect::PayOptional {
            who,
            cost,
            then,
            otherwise,
        } if plannable(g, e, ctx, p) => {
            if paid_as_decided(&g.eval_players(who, ctx), cost) {
                if g.offer_payment(who, cost, then, otherwise, ctx) {
                    return Plan::Nothing;
                }
                return token_plan(g, otherwise, ctx)
                    .unwrap_or_else(|| plan(g, otherwise, ctx, p, earlier));
            }
            // CR 733.6: whether a decline is declining the [B] of "[A] unless [B]".
            let unless = crate::shortcuts::is_unless_payment(then, otherwise, ctx);
            if let (Some(q), Some(part)) = (g.eval_player(who, ctx), choice_cost(cost)) {
                // "You" in the cost is the player who pays it ("for each opponent, you
                // create ... unless that player sacrifices a creature"), and paying it is
                // still caused by the resolving spell or ability, as paying it would see it
                // (`Game::pay_cost`).
                let payer = crate::event_causes::payer_ctx(ctx, q);
                let cands = (!crate::multiplayer::cant_pay(g, q)
                    && crate::entry_costs::can_pay(g, q, cost, ctx))
                .then(|| choice_cost_candidates(g, q, part, &payer))
                .flatten();
                let can = cands.is_some();
                let pays = can && {
                    let prompt = crate::prompts::pay(g, q, cost, then, otherwise, ctx);
                    g.ask_yes_no(q, ctx.source, &prompt, false)
                };
                ctx.prev_happened = pays;
                crate::once_each_turn::offered(g, ctx, pays);
                return match cands.filter(|_| pays) {
                    Some(cands) => plan_choice_cost(g, q, part, cands, &payer),
                    None => {
                        // CR 733.6: declining the [B] of "[A] unless [B]".
                        if can && unless {
                            crate::shortcuts::declined_unless(g);
                        }
                        token_plan(g, otherwise, ctx)
                            .unwrap_or_else(|| plan(g, otherwise, ctx, p, earlier))
                    }
                };
            }
            let Some(q) = g.eval_player(who, ctx) else {
                return Plan::Nothing;
            };
            // What was already chosen to be paid in this instruction.
            let paid = earlier.plans.iter().flatten().filter_map(|pl| match pl {
                Plan::Pay { player, cost } => Some((*player, cost)),
                _ => None,
            });
            let (cost, total) = if let Some(n) = life_amount(cost) {
                let n = g.eval_value(&n, ctx).max(0);
                // The life this player already chose to pay counts against what they can pay
                // (CR 119.4).
                let committed: i64 = paid
                    .filter(|(player, _)| *player == q)
                    .filter_map(|(_, cost)| life_amount(cost))
                    .map(|n| g.eval_value(&n, ctx))
                    .sum();
                let life = |n: i64| Cost::free().with(CostPart::PayLife(Value::Const(n as i32)));
                (life(n), life(n + committed))
            } else if let Some((who, n)) = has_drawn(cost) {
                // The cards the players before had that player ("you") draw count against how
                // many they can draw (CR 121.2b).
                let drawing = g.eval_players(who, ctx);
                let committed: i32 = paid
                    .filter_map(|(_, cost)| has_drawn(cost))
                    .filter(|(w, _)| g.eval_players(w, ctx) == drawing)
                    .map(|(_, n)| n)
                    .sum();
                let total = drawing_cost(who.clone(), n + committed);
                (cost.clone(), total)
            } else {
                return Plan::Nothing;
            };
            let can =
                !crate::multiplayer::cant_pay(g, q) && g.can_pay_cost(q, &total, ctx.source, ctx);
            let pays = can && {
                let prompt = crate::prompts::pay(g, q, &cost, then, otherwise, ctx);
                g.ask_yes_no(q, ctx.source, &prompt, false)
            };
            ctx.prev_happened = pays;
            crate::once_each_turn::offered(g, ctx, pays);
            if pays {
                Plan::Pay { player: q, cost }
            } else {
                // CR 733.6: declining the [B] of "[A] unless [B]".
                if can && unless {
                    crate::shortcuts::declined_unless(g);
                }
                token_plan(g, otherwise, ctx).unwrap_or_else(|| plan(g, otherwise, ctx, p, earlier))
            }
        }
        // "Each player loses a third of their life": every amount is determined before
        // anyone's life changes (CR 608.2f) — in Two-Headed Giant the teammates look at
        // the shared total (CR 810.9).
        // "Each player may put two +1/+1 counters on a creature they control": the
        // creature is chosen now, the counters are put on once every player has chosen
        // (CR 101.4; Orzhov Advokist). ("Put a counter on either of them" keeps "them",
        // as `Game::exec` does: chosen in turn.)
        Effect::AddCounters { what, kind, n } if has_choice(what) => {
            let among_them = matches!(what, Sel::Choose { filter: Filter::In(s), .. }
                if matches!(**s, Sel::Var(v) if v == vars::IT));
            if among_them {
                return Plan::Exec(e.clone());
            }
            // Only what can have the counters can be chosen (Agitator Ant's ruling).
            let what = crate::kw::counter_choice::chosen_for_counters(what, kind);
            let chosen = g.resolve_sel(&what, ctx);
            let objs: Vec<ObjectId> = chosen.iter().filter_map(|e| e.object()).collect();
            note_choice(g, &what, &objs, ctx);
            ctx.vars.insert(PLANNED_COUNTERS, chosen);
            Plan::Exec(Effect::AddCounters {
                what: Sel::Var(PLANNED_COUNTERS),
                kind: kind.clone(),
                n: Value::Const(g.eval_value(n, ctx) as i32),
            })
        }
        // "Each friend creates a token that's a copy of a creature they control": the
        // creature is chosen now, and the tokens are created at the same time once every
        // player has chosen (Zndrsplt's Judgment's rulings; CR 101.4), as
        // `Effect::CreateTokenCopy` creates them.
        Effect::CreateTokenCopy {
            of,
            count,
            controller,
            tapped,
            attacking,
            mods,
        } => {
            let sources = crate::copy_rules::token_copy_sources(g, of, ctx);
            // A choice of what to copy is known to the players choosing after its chooser
            // (CR 101.4b); copies of objects nobody chose are no one's choice.
            if has_choice(of) {
                let mut by = Vec::new();
                choosers(g, of, ctx, &mut by);
                if let Some(c) = by.first() {
                    g.record_apnap_choice(*c, sources.clone());
                }
            }
            let n = crate::token_limit::amount_created(g, count, ctx);
            let attack_options = g.token_attack_targets(*attacking, ctx);
            let players = g.eval_players(controller, ctx);
            let fixed = g.fix_mods(&crate::granted_captures::confine_to_created(mods), ctx);
            let mut tokens = Vec::new();
            for q in players {
                for s in &sources {
                    let spec = TokenCreate {
                        chars: g.obj(*s).copiable.clone(),
                        card: g.obj(*s).card.clone(),
                        tapped: *tapped,
                        attacking: attack_options.first().copied(),
                        copy_of: Some(*s),
                        copy_exceptions: fixed.clone(),
                    };
                    tokens.push((q, spec, n, ctx.source));
                }
            }
            Plan::Tokens {
                tokens,
                as_creation: false,
                apart: false,
                attack_options,
            }
        }
        // "Each player who controls the most creatures investigates" (No Witnesses): each creates
        // a Clue at the same time as the others (CR 101.4, 701.16a). Those of a player who
        // investigates several times are created one after another (register
        // `sequential-investigations-are-separate-events`).
        Effect::KeywordAction {
            action: KeywordAction::Investigate,
            who,
            n,
            ..
        } => {
            let once = g.eval_value(n, ctx) == 1;
            let clue = match g.eval_players(who, ctx)[..] {
                [q] if once && !earlier.creates_tokens(q) => {
                    crate::keyword_actions::clue(q, ctx.source)
                }
                _ => None,
            };
            let Some(clue) = clue else {
                return Plan::Exec(e.clone());
            };
            let clue = Plan::Tokens {
                tokens: vec![clue],
                as_creation: false,
                apart: false,
                attack_options: vec![],
            };
            let noted = Effect::AsPlayer {
                who: who.clone(),
                effect: Box::new(Effect::Custom(
                    crate::keyword_actions::HAS_INVESTIGATED.into(),
                )),
            };
            Plan::Then(Box::new(clue), vec![noted])
        }
        // "For each opponent, create a tapped token that's a copy of the exiled card attacking
        // that opponent" (Mardu Siegebreaker): created at the same time as the other parts'
        // tokens (CR 608.2f), but what a part's tokens attack is part of what they're created
        // as, so they're a creation of their own (register
        // `for-each-tokens-counters-life-one-event`).
        Effect::TokensJoinCombat {
            effect,
            attacking: Some(at),
            blocking: None,
        } if attacking_creation(effect).is_some() => {
            let (before, create) = attacking_creation(effect).expect("just checked");
            let saved = ctx.vars.remove(&crate::tokens::TOKEN_DEFENDER);
            let at = g.eval_player(at, ctx).map(Entity::Player);
            ctx.set_var(crate::tokens::TOKEN_DEFENDER, at.into_iter().collect());
            for e in before {
                g.exec(e, ctx);
            }
            let mut plan = plan(g, create, ctx, p, earlier);
            match saved {
                Some(v) => ctx.set_var(crate::tokens::TOKEN_DEFENDER, v),
                None => {
                    ctx.vars.remove(&crate::tokens::TOKEN_DEFENDER);
                }
            }
            if let Plan::Tokens { apart, .. } = &mut plan {
                *apart = true;
            }
            plan
        }
        // "Any player may have ~ deal 5 damage to them" (and the note that a player did):
        // one action with what records it, planned like the action alone, so the damage is
        // dealt to every player who chose it at once (CR 101.4, 608.2f; one life gain event
        // for a source with lifelink, CR 120.3f).
        // What's stored first for the action ("it", what an Equipment is attached to) is
        // stored now.
        Effect::Seq(v) if one_action_then_records(&v[stored_first(v)..]) => {
            let (first, rest) = v.split_at(stored_first(v));
            for e in first {
                g.exec(e, ctx);
            }
            let (action, records) = rest.split_first().expect("a non-empty sequence");
            match plan(g, action, ctx, p, earlier) {
                Plan::Exec(action) => {
                    let mut v = vec![action];
                    v.extend(records.iter().cloned());
                    Plan::Exec(Effect::Seq(v))
                }
                plan => Plan::Then(Box::new(plan), records.to_vec()),
            }
        }
        Effect::LoseLife { who, n } => {
            let k = g.eval_value(n, ctx).max(0) as u32;
            match g.eval_players(who, ctx).as_slice() {
                [q] => Plan::LoseLife { player: *q, n: k },
                _ => Plan::Exec(Effect::LoseLife {
                    who: who.clone(),
                    n: Value::Const(k as i32),
                }),
            }
        }
        Effect::Mill { who, n } => {
            let k = g.eval_value(n, ctx).max(0) as u32;
            match g.eval_players(who, ctx).as_slice() {
                [q] => Plan::Mill { player: *q, n: k },
                _ => Plan::Exec(Effect::Mill {
                    who: who.clone(),
                    n: Value::Const(k as i32),
                }),
            }
        }
        // One "for each" instruction's life gain, counters and tokens: one event with the
        // other parts' (`for_each_events`).
        Effect::GainLife { who, n } => {
            let k = g.eval_value(n, ctx).max(0) as u32;
            match g.eval_players(who, ctx).as_slice() {
                [q] if crate::draw_rules::times_named(g, who, ctx).is_none() => {
                    Plan::GainLife { player: *q, n: k }
                }
                _ => Plan::Exec(Effect::GainLife {
                    who: who.clone(),
                    n: Value::Const(k as i32),
                }),
            }
        }
        Effect::AddCounters { what, kind, n } if !has_choice(what) => {
            let k = g.eval_value(n, ctx).max(0) as u32;
            let on = g.resolve_sel(what, ctx);
            let what = g.found_after_moves(on, ctx);
            Plan::Counters {
                how: crate::event_causes::CounterPut::of(ctx),
                what,
                kind: kind.clone(),
                n: k,
            }
        }
        Effect::CreateToken { .. } => match token_plan(g, e, ctx) {
            Some(Plan::Tokens {
                tokens,
                attack_options,
                ..
            }) => Plan::Tokens {
                tokens,
                as_creation: true,
                apart: false,
                attack_options,
            },
            _ => Plan::Exec(e.clone()),
        },
        other => Plan::Exec(other.clone()),
    }
}

/// The creation in "create ... tapped and attacking that player [or a planeswalker they
/// control]" (`e`, the effect of an [`Effect::TokensJoinCombat`]), after what adds the
/// planeswalkers to what may be attacked.
fn attacking_creation(e: &Effect) -> Option<(&[Effect], &Effect)> {
    let (before, create) = match e {
        Effect::Seq(v) => match v.as_slice() {
            [before @ .., create]
                if (before.iter()).all(|e| {
                    matches!(e, Effect::Custom(c)
                    if c == crate::kw::token_creation_rules::OR_THEIR_PLANESWALKERS)
                }) =>
            {
                (before, create)
            }
            _ => return None,
        },
        e => (&[][..], e),
    };
    matches!(
        create,
        Effect::CreateToken {
            attacking: true,
            ..
        } | Effect::CreateTokenCopy {
            attacking: true,
            ..
        }
    )
    .then_some((before, create))
}

/// The tokens "[create tokens] unless [a player pays]" creates when the player declines:
/// created with the other players' actions (CR 101.4), as [`Plan::Tokens`].
fn token_plan(g: &Game, e: &Effect, ctx: &Ctx) -> Option<Plan> {
    let Effect::CreateToken {
        spec,
        count,
        controller,
        tapped,
        attacking,
    } = e
    else {
        return None;
    };
    let n = crate::token_limit::amount_created(g, count, ctx);
    let attack_options = g.token_attack_targets(*attacking, ctx);
    let tokens = g
        .eval_players(controller, ctx)
        .into_iter()
        .map(|q| {
            let tc = TokenCreate {
                chars: crate::tokens::token_characteristics_in(g, spec, ctx),
                card: crate::tokens::predefined_card(spec),
                tapped: *tapped,
                attacking: attack_options.first().copied(),
                copy_of: None,
                copy_exceptions: vec![],
            };
            (q, tc, n, ctx.source)
        })
        .collect();
    Some(Plan::Tokens {
        tokens,
        as_creation: false,
        apart: false,
        attack_options,
    })
}

/// Performs one instruction for every player (see the module documentation).
fn perform_instruction(
    g: &mut Game,
    ins: &Instruction,
    later: &[Instruction],
    frames: &mut Frames,
    ctx: &mut Ctx,
) {
    let n = frames.frames.len();
    let round = g.apnap_choices.len();
    // Which players' parts are planned (their choices made first); the others perform the
    // whole instruction in turn.
    let mut plans: Vec<Option<Plan>> = (0..n).map(|_| None).collect();
    let picks = Picks::default();
    // What records each player's planned action, made after it (`Plan::Then`).
    let mut records: Vec<Vec<Effect>> = vec![Vec::new(); n];
    for i in 0..n {
        if frames.frames[i].actor.is_none() {
            continue;
        }
        choose_next_to_pay_for(g, i, ins, frames, ctx);
        let before = frames.enter(i, ctx);
        let p = frames.frames[i].player();
        let early = match &ins.action {
            Some(a) => ins.pre.is_empty() || plannable(g, a, ctx, p),
            None => true,
        };
        frames.leave(i, ctx, before, true);
        if !early {
            continue;
        }
        for (k, e) in ins.pre.iter().enumerate() {
            let prior = stored_objects(e, ctx);
            let asking = crate::prompts::follow(g, e, ins.after(k, later), ctx);
            frames.run(g, i, e, ctx);
            g.asking = asking;
            record_choice(g, e, p, ctx, &prior);
        }
        let plan = match &ins.action {
            Some(a) => {
                let asking = crate::prompts::follow(g, a, ins.after(ins.pre.len(), later), ctx);
                let before = frames.enter(i, ctx);
                let earlier = Earlier {
                    plans: &plans[..i],
                    picks: &picks,
                };
                let plan = plan(g, a, ctx, p, earlier);
                frames.leave(i, ctx, before, false);
                g.asking = asking;
                plan
            }
            None => Plan::Nothing,
        };
        let mut plan = plan;
        while let Plan::Then(inner, then) = plan {
            records[i].splice(0..0, then);
            plan = *inner;
        }
        if let Plan::Tokens { apart, .. } = &mut plan {
            *apart |= ins.tokens_apart;
        }
        plans[i] = Some(plan);
    }
    // A permanent a player chose to sacrifice for one object and then used to pay for another
    // isn't there to be sacrificed: they choose another one ("you can't sacrifice one creature
    // in order to pay for another and thereby avoid payment for the first", Fade Away's
    // ruling).
    for i in 0..n {
        let again = match &plans[i] {
            Some(Plan::Sacrifice {
                what,
                chosen: Some(e),
            }) if what.iter().any(|(o, _)| !g.is_live(*o)) => e.clone(),
            _ => continue,
        };
        let before = frames.enter(i, ctx);
        let earlier = Earlier {
            plans: &plans[..i],
            picks: &picks,
        };
        let plan = plan(g, &again, ctx, frames.frames[i].player(), earlier);
        frames.leave(i, ctx, before, false);
        plans[i] = Some(plan);
    }
    for plan in plans.iter_mut().flatten() {
        plan.leave_out_gone(g);
    }
    combine_draws(g, &mut plans, frames, ctx);
    combine_drawn_payments(g, &mut plans, frames, ctx);
    // Whether any part is an action performed for all of them at once: the first process
    // then follows it, as a batch of its own (CR 608.2f, 603.2c).
    let simultaneous_done = plans.iter().any(|p| {
        p.as_ref()
            .is_some_and(|p| !matches!(p, Plan::Nothing | Plan::Exec(_)))
    });
    let mut outcomes = perform_plans(g, &mut plans, frames, ctx);
    g.end_apnap_choices(round);
    let mut process_done = simultaneous_done;
    for i in 0..n {
        if frames.frames[i].actor.is_none() {
            continue;
        }
        choose_next_object(
            g,
            i,
            ins,
            frames,
            &mut plans,
            &mut outcomes,
            &mut records,
            ctx.source,
        );
        let outcome = std::mem::take(&mut outcomes[i]);
        // A process of several steps ("reveals cards until ..., puts that card onto the
        // battlefield, then shuffles") can't be performed simultaneously: it's performed
        // for each player or object individually (CR 608.2f), one after another, so the
        // events of an earlier one happened before a later one began: a permanent put
        // onto the battlefield by a later one doesn't see an earlier one enter.
        let individual = performed_individually(&plans[i], ins);
        if individual && process_done {
            let hold = std::mem::replace(&mut g.batch_hold, 0);
            g.sequential_step();
            g.batch_hold = hold;
        }
        process_done |= individual;
        match plans[i].take() {
            None => {
                // The whole instruction, for this player, in turn (CR 608.2f).
                for (k, e) in ins.pre.iter().chain(&ins.action).enumerate() {
                    // (A question names this player, not the one before.)
                    let before = frames.enter(i, ctx);
                    let asking = crate::prompts::follow(g, e, ins.after(k, later), ctx);
                    frames.leave(i, ctx, before, true);
                    frames.run(g, i, e, ctx);
                    g.asking = asking;
                }
            }
            Some(Plan::Exec(e)) => frames.run(g, i, &e, ctx),
            Some(plan) => {
                let before = frames.enter(i, ctx);
                // (Of this instruction, not an earlier one, as in `Game::exec`.)
                ctx.reflexive_times = None;
                record(g, plan, outcome, ctx);
                frames.leave(i, ctx, before, false);
            }
        }
        for e in &records[i] {
            frames.run(g, i, e, ctx);
        }
        for e in &ins.post {
            frames.run(g, i, e, ctx);
        }
    }
}

/// "For each opponent who can't, you draw a card" (Refurbished Familiar), "for each creature
/// exiled this way, its controller draws a card" (Martyr's Cry): a player who would draw for
/// several of the parts is given one instruction to draw all those cards (CR 121.2a;
/// `for_each_events`). The first part that draws then does it for all of them, the players
/// drawing in turn order (CR 121.2c).
fn combine_draws(g: &Game, plans: &mut [Option<Plan>], frames: &mut Frames, ctx: &mut Ctx) {
    let mut parts: Vec<usize> = Vec::new();
    let mut cards: BTreeMap<PlayerId, u32> = BTreeMap::new();
    let mut several = false;
    for (i, plan) in plans.iter().enumerate() {
        let Some(Plan::Exec(Effect::Draw { who, n })) = plan else {
            continue;
        };
        let before = frames.enter(i, ctx);
        let k = g.eval_value(n, ctx).max(0) as u32;
        let times = crate::draw_rules::times_named(g, who, ctx);
        for p in g.eval_players(who, ctx) {
            several |= cards.contains_key(&p);
            *cards.entry(p).or_default() += k * crate::draw_rules::times_of(&times, p);
        }
        frames.leave(i, ctx, before, true);
        parts.push(i);
    }
    if !several {
        return;
    }
    let players = crate::draw_rules::draw_order(g, cards.keys().copied().collect());
    let draw = |p: PlayerId| Effect::Draw {
        who: PlayerRef::Player(p),
        n: Value::Const(cards[&p] as i32),
    };
    let mut draws: Vec<Effect> = players.into_iter().map(draw).collect();
    let all = match draws.len() {
        1 => draws.remove(0),
        _ => Effect::Seq(draws),
    };
    for i in &parts {
        plans[*i] = Some(Plan::Nothing);
    }
    plans[parts[0]] = Some(Plan::Exec(all));
}

/// The same for what several players have one player draw as a payment (Decoy Gambit: "After
/// all choices are made, you draw the appropriate number of cards."): the first of them pays
/// for the whole draw, and nothing is left to pay for the others.
fn combine_drawn_payments(
    g: &Game,
    plans: &mut [Option<Plan>],
    frames: &mut Frames,
    ctx: &mut Ctx,
) {
    let mut firsts: Vec<(Vec<PlayerId>, usize)> = Vec::new();
    for i in 0..plans.len() {
        let Some(Plan::Pay { cost, .. }) = &plans[i] else {
            continue;
        };
        let Some((who, n)) = has_drawn(cost) else {
            continue;
        };
        let before = frames.enter(i, ctx);
        let drawing = g.eval_players(who, ctx);
        frames.leave(i, ctx, before, true);
        let Some((_, first)) = firsts.iter().find(|(players, _)| *players == drawing) else {
            firsts.push((drawing, i));
            continue;
        };
        if let Some(Plan::Pay { cost, .. }) = &mut plans[*first] {
            if let Some((who, before)) = has_drawn(cost) {
                *cost = drawing_cost(who.clone(), before + n);
            }
        }
        if let Some(Plan::Pay { cost, .. }) = &mut plans[i] {
            *cost = Cost::free();
        }
    }
}

/// Before frame `i`'s object is performed for on its own, the player who orders its
/// player's group chooses which of the group's objects not yet performed for comes next
/// (CR 608.2f; `per_object_order`): it's moved to position `i`, the others keeping their
/// order (with its plan, outcome and records).
#[allow(clippy::too_many_arguments)]
fn choose_next_object(
    g: &mut Game,
    i: usize,
    ins: &Instruction,
    frames: &mut Frames,
    plans: &mut [Option<Plan>],
    outcomes: &mut [Outcome],
    records: &mut [Vec<Effect>],
    source: Option<ObjectId>,
) {
    let Some(order) = &frames.order else {
        return;
    };
    // Only a process of several steps, which can't be processed simultaneously, is
    // performed for one object after another; any other action is processed for all of
    // them at the same time (608.2f: "In most cases, each such action is processed
    // simultaneously"), so their order can't matter (Double Trouble's doubling, Canopy
    // Gargantuan's counters), even where it's carried out one object at a time here.
    let alone = |p: &Option<Plan>| performed_individually(p, ins);
    let entity = |f: &Frame| match f.item {
        Item::Object(_, e) => e,
        Item::Player(p) => Entity::Player(p),
    };
    if !alone(&plans[i])
        || !ins
            .action
            .as_ref()
            .is_some_and(|a| crate::per_object_order::depends_on(a, order.var))
    {
        return;
    }
    let Some((group, chooser)) = order.group_of(entity(&frames.frames[i])) else {
        return;
    };
    let options: Vec<usize> = (i..frames.frames.len())
        .filter(|&j| {
            frames.frames[j].actor.is_some()
                && alone(&plans[j])
                && order.group_of(entity(&frames.frames[j])).map(|x| x.0) == Some(group)
        })
        .collect();
    if options.len() < 2 {
        return;
    }
    let entities: Vec<Entity> = options.iter().map(|&j| entity(&frames.frames[j])).collect();
    let j = options[crate::per_object_order::choose_next(g, chooser, source, &entities)];
    frames.frames[i..=j].rotate_right(1);
    plans[i..=j].rotate_right(1);
    outcomes[i..=j].rotate_right(1);
    records[i..=j].rotate_right(1);
}

/// "For each of those cards, put that card into your hand unless any opponent pays 3 life"
/// (Sword-Point Diplomacy, its ruling of 2017-09-29: "each opponent in turn order chooses
/// whether to pay life for one card before proceeding to the next card. You choose the order to
/// perform this process for the cards"): before several players decide whether to pay for an
/// object, the player who orders its group chooses which of the group's remaining objects that
/// is, as the players know what was decided for the earlier ones (CR 608.2f). It's moved to
/// position `i`; none from there on is planned yet.
fn choose_next_to_pay_for(
    g: &mut Game,
    i: usize,
    ins: &Instruction,
    frames: &mut Frames,
    ctx: &mut Ctx,
) {
    let Some(action @ Effect::PayOptional { who, cost, .. }) = &ins.action else {
        return;
    };
    let before = frames.enter(i, ctx);
    let payers = g.eval_players(who, ctx);
    frames.leave(i, ctx, before, true);
    if payers.len() < 2 || !paid_as_decided(&payers, cost) {
        return;
    }
    let Some(order) = &frames.order else {
        return;
    };
    if !crate::per_object_order::depends_on(action, order.var) {
        return;
    }
    let group_of = |f: &Frame| match f.item {
        Item::Object(_, e) => order.group_of(e),
        Item::Player(_) => None,
    };
    let Some((group, chooser)) = group_of(&frames.frames[i]) else {
        return;
    };
    let options: Vec<(usize, Entity)> = (i..frames.frames.len())
        .filter(|&j| frames.frames[j].actor.is_some())
        .filter_map(|j| match frames.frames[j].item {
            Item::Object(_, e) if group_of(&frames.frames[j])?.0 == group => Some((j, e)),
            _ => None,
        })
        .collect();
    if options.len() < 2 {
        return;
    }
    let entities: Vec<Entity> = options.iter().map(|(_, e)| *e).collect();
    let k = crate::per_object_order::choose_next(g, chooser, ctx.source, &entities);
    frames.frames[i..=options[k].0].rotate_right(1);
}

/// Whether one player's or object's part of `ins`, planned as `plan`, is a process of
/// several steps, which can't be processed simultaneously with the others' (CR 608.2f; see
/// [`perform_instruction`]).
fn performed_individually(plan: &Option<Plan>, ins: &Instruction) -> bool {
    match plan {
        Some(Plan::Exec(e)) => is_process(e),
        None => ins.action.as_ref().is_some_and(is_process),
        Some(_) => false,
    }
}

/// Whether `e` is a process of several steps performed by one player (see
/// [`perform_instruction`]): at least two of its instructions are actions that happen in
/// the game. One action with bookkeeping around it ("may have ~ deal 5 damage to them",
/// recording who did; "search for a basic land card and put it onto the battlefield",
/// recording who searched; "exile a card from their hand and may play that card") is
/// still one action, performed for all of them as one event.
fn is_process(e: &Effect) -> bool {
    match e {
        Effect::AsPlayer { effect, .. } | Effect::May { effect, .. } => is_process(effect),
        Effect::Seq(v) => {
            !crate::trigger_timing::creates_tokens_together(v)
                && v.iter().map(process_steps).sum::<usize>() > 1
        }
        _ => false,
    }
}

/// How many actions that happen in the game `e` consists of, for [`is_process`]:
/// bookkeeping and play permissions granted aren't events.
fn process_steps(e: &Effect) -> usize {
    match e {
        Effect::Seq(v) => v.iter().map(process_steps).sum(),
        Effect::GrantPlayPermission { .. } => 0,
        // One of the branches is performed ("if no one has yet, note that a player did").
        Effect::If {
            then, otherwise, ..
        } => process_steps(then).max(process_steps(otherwise)),
        e if is_bookkeeping(e) => 0,
        _ => 1,
    }
}

/// How many of a sequence's first effects only store what the next one uses, without a
/// choice.
fn stored_first(v: &[Effect]) -> usize {
    v.iter()
        .take_while(|e| matches!(e, Effect::Store { sel, .. } if !has_choice(sel)))
        .count()
}

/// Whether a part is one action (not itself a sequence) followed only by what records it or
/// grants permissions (see [`process_steps`]).
fn one_action_then_records(v: &[Effect]) -> bool {
    match v.split_first() {
        Some((action, records)) => {
            !matches!(action, Effect::Seq(_))
                && process_steps(action) == 1
                && !records.is_empty()
                && records.iter().all(|r| process_steps(r) == 0)
        }
        None => false,
    }
}

/// Records the objects a player chose for an instruction ("choose a card in your hand",
/// stored for the move afterwards): the players choosing after them know the choice
/// (CR 101.4b), except a card chosen in a hidden zone, which stays face down (CR 101.4a).
/// Only what this player added is theirs: a variable shared by every player's choice
/// ("each player chooses two creatures they control. Exile them") already holds the
/// earlier players' choices (`prior`).
fn record_choice(g: &mut Game, e: &Effect, p: Option<PlayerId>, ctx: &Ctx, prior: &[ObjectId]) {
    let (Some(p), Effect::Store { var, sel }) = (p, e) else {
        return;
    };
    if has_choice(sel) && chosen_by(g, &[sel], ctx, Some(p)) {
        let chosen = ctx
            .var_objects(*var)
            .into_iter()
            .filter(|o| !prior.contains(o))
            .collect();
        g.record_apnap_choice(p, chosen);
    }
}

/// The objects the variable an instruction stores into holds before it runs.
fn stored_objects(e: &Effect, ctx: &Ctx) -> Vec<ObjectId> {
    match e {
        Effect::Store { var, .. } => ctx.var_objects(*var),
        _ => Vec::new(),
    }
}

/// Performs the planned actions of all the players together; returns what each did.
fn perform_plans(
    g: &mut Game,
    plans: &mut [Option<Plan>],
    frames: &mut Frames,
    ctx: &mut Ctx,
) -> Vec<Outcome> {
    let mut out: Vec<Outcome> = (0..plans.len()).map(|_| Outcome::default()).collect();
    // What the players chose to pay (CR 118.12), paid with the other actions: first, as a card
    // drawn is ("After you've drawn, the appropriate creatures are all simultaneously returned
    // to their owners' hands.", Decoy Gambit's ruling).
    for (i, plan) in plans.iter().enumerate() {
        if let Some(Plan::Pay { player, cost }) = plan {
            let before = frames.enter(i, ctx);
            g.last_paid = None;
            if g.pay_cost(*player, cost, ctx.source, ctx) {
                crate::cost_effects::note_paid(g, cost, ctx);
            }
            frames.leave(i, ctx, before, true);
        }
    }
    // Sacrifices (CR 701.21a): at the same time.
    let mut sac: Vec<(ObjectId, PlayerId)> = Vec::new();
    for plan in plans.iter().flatten() {
        if let Plan::Sacrifice { what, .. } = plan {
            for x in what {
                if !sac.contains(x) {
                    sac.push(*x);
                }
            }
        }
    }
    if !sac.is_empty() {
        let res = g.sacrifice_simultaneously(&sac);
        for (i, plan) in plans.iter().enumerate() {
            if let Some(Plan::Sacrifice { what, .. }) = plan {
                out[i].sacrificed = res
                    .iter()
                    .filter(|(old, _)| what.iter().any(|(o, _)| o == old))
                    .copied()
                    .collect();
            }
        }
    }
    // Destructions (CR 701.8): at the same time. A permanent two players chose is destroyed
    // once and counts for the first of them, in APNAP order, as for a zone change.
    for no_regen in [false, true] {
        let mut what: Vec<ObjectId> = Vec::new();
        let mut by: Vec<usize> = Vec::new();
        let mut why = None;
        for (i, plan) in plans.iter().enumerate() {
            let Some(Plan::Destroy {
                what: these,
                cause,
                no_regen: nr,
            }) = plan
            else {
                continue;
            };
            if *nr != no_regen {
                continue;
            }
            why = Some(*cause);
            for o in these {
                if !what.contains(o) {
                    what.push(*o);
                    by.push(i);
                }
            }
        }
        let Some(cause) = why else {
            continue;
        };
        for new in g.destroy_all_by(what.clone(), cause, no_regen) {
            let old = g.obj(new).prev;
            if let Some(k) = what.iter().position(|o| Some(*o) == old) {
                out[by[k]].destroyed.push(new);
            }
        }
    }
    // Zone changes, including the cards found by searches: one simultaneous move.
    for (i, plan) in plans.iter_mut().enumerate() {
        if let Some(Plan::Search {
            searcher,
            owner,
            found,
            reveal,
            ..
        }) = plan
        {
            let before = frames.enter(i, ctx);
            // A rule that deals with the found cards instead ("they exile each card they
            // find").
            if !found.is_empty() && crate::cast_rules::search_found(g, *searcher, *owner, found) {
                found.clear();
            } else if *reveal {
                // CR 701.23e: revealed only if the effect says so.
                crate::reveal::reveal_in(g, *searcher, found, Some(ctx));
            }
            frames.leave(i, ctx, before, true);
        }
    }
    let mut moves: Vec<MoveEv> = Vec::new();
    let mut ranges: Vec<std::ops::Range<usize>> = vec![0..0; plans.len()];
    for i in 0..plans.len() {
        let these: Vec<MoveEv> = match &plans[i] {
            Some(Plan::Move { moves, .. }) => moves.clone(),
            Some(Plan::Search {
                found,
                to,
                searcher,
                ..
            }) if !found.is_empty() => {
                let found = found.clone();
                let to = to.clone();
                let before = frames.enter(i, ctx);
                let m = g.found_card_moves(*searcher, found, &to, ctx);
                frames.leave(i, ctx, before, true);
                m
            }
            _ => vec![],
        };
        let start = moves.len();
        // An object two players chose is moved once (by the first in APNAP order).
        for m in these {
            if !moves.iter().any(|x| x.obj == m.obj) {
                moves.push(m);
            }
        }
        ranges[i] = start..moves.len();
    }
    if !moves.is_empty() {
        let (res, started) = g.move_objects_started(moves);
        for (i, r) in ranges.into_iter().enumerate() {
            out[i].moved = res[r.clone()].to_vec();
            out[i].started = started[r].contains(&true);
        }
    }
    let (at, mut parts): (Vec<usize>, Vec<_>) = plans
        .iter_mut()
        .enumerate()
        .filter_map(|(i, p)| match p {
            Some(Plan::OneMove(_, part)) => Some((i, part)),
            _ => None,
        })
        .unzip();
    for (i, moved) in at.into_iter().zip(crate::one_move::perform(g, &mut parts)) {
        out[i].one_move = Some(moved);
    }
    let (at, parts): (Vec<usize>, Vec<_>) = plans
        .iter()
        .enumerate()
        .filter_map(|(i, p)| match p {
            Some(Plan::Shuffle(part)) => Some((i, part.clone())),
            _ => None,
        })
        .unzip();
    if !parts.is_empty() {
        let done = crate::shuffle_rules::perform(g, &parts);
        for (i, (moved, started)) in at.into_iter().zip(done) {
            out[i].moved = moved.into_iter().map(Some).collect();
            out[i].started = started;
        }
    }
    // Then the searchers shuffle, in APNAP order, each library they searched once: a player
    // who searched the same library again in this instruction made one search (CR 701.23h).
    let mut shuffled: Vec<(PlayerId, PlayerId)> = Vec::new();
    for plan in plans.iter().flatten() {
        if let Plan::Search {
            searcher,
            owner,
            shuffle: true,
            ..
        } = plan
        {
            if !shuffled.contains(&(*searcher, *owner)) {
                shuffled.push((*searcher, *owner));
                g.shuffle_library(*owner);
            }
        }
    }
    // Tokens: created at the same time (CR 101.4, 614.12), the same tokens for the same
    // player as one creation, except a part's own (`apart`).
    let mut tokens = Vec::new();
    let mut created_by = Vec::new();
    let mut groups = Vec::new();
    let mut attack_options = Vec::new();
    for (i, plan) in plans.iter().enumerate() {
        if let Some(Plan::Tokens {
            tokens: these,
            apart,
            attack_options: theirs,
            ..
        }) = plan
        {
            attack_options.push(theirs.clone());
            for t in these {
                tokens.push(t.clone());
                created_by.push(i);
                groups.push(if *apart { i + 1 } else { 0 });
            }
        }
    }
    if !tokens.is_empty() {
        let outer = std::mem::replace(&mut g.token_attack_options, attack_options);
        let made = g.create_tokens_in_groups(tokens, &groups);
        g.token_attack_options = outer;
        for (i, made) in created_by.into_iter().zip(made) {
            out[i].created.extend(made);
        }
    }
    // Life gained: one life gain event for each player, whatever the number of parts that
    // gain them life (Suffer the Past's ruling; `for_each_events`).
    let mut gains: Vec<(PlayerId, u32)> = Vec::new();
    for plan in plans.iter().flatten() {
        if let Plan::GainLife { player, n } = plan {
            match gains.iter_mut().find(|(q, _)| q == player) {
                Some(x) => x.1 += n,
                None => gains.push((*player, *n)),
            }
        }
    }
    // Life lost: an event for each part, all of it at the same time as the life gained.
    let mut changes: Vec<(PlayerId, i64)> = Vec::new();
    let mut losing: Vec<usize> = Vec::new();
    for (i, plan) in plans.iter().enumerate() {
        if let Some(Plan::LoseLife { player, n }) = plan {
            changes.push((*player, -i64::from(*n)));
            losing.push(i);
        }
    }
    changes.extend(gains.into_iter().map(|(p, n)| (p, i64::from(n))));
    let changed = g.change_life_together(&changes);
    for (i, n) in losing.into_iter().zip(changed) {
        out[i].life_lost = n;
    }
    // Cards milled: each player's own, all put into the graveyards at once.
    let (milling, mills): (Vec<usize>, Vec<(PlayerId, u32)>) = plans
        .iter()
        .enumerate()
        .filter_map(|(i, plan)| match plan {
            Some(Plan::Mill { player, n }) => Some((i, (*player, *n))),
            _ => None,
        })
        .unzip();
    if !mills.is_empty() {
        for (i, milled) in milling.into_iter().zip(g.mill_together(&mills)) {
            out[i].milled = milled;
        }
    }
    // Counters: one event for each object and kind, with a part for each player putting them
    // (`for_each_events`, `counters_together.rs`).
    type Parts = Vec<(crate::event_causes::CounterPut, u32)>;
    let mut puts: Vec<(Entity, CounterKind, Parts, Vec<usize>)> = Vec::new();
    for (i, plan) in plans.iter().enumerate() {
        let Some(Plan::Counters { how, what, kind, n }) = plan else {
            continue;
        };
        for t in what {
            let at = puts.iter().position(|x| x.0 == *t && x.1 == *kind);
            let at = at.unwrap_or_else(|| {
                puts.push((*t, kind.clone(), vec![], vec![]));
                puts.len() - 1
            });
            puts[at].2.push((*how, *n));
            puts[at].3.push(i);
        }
    }
    for (t, kind, parts, by) in puts {
        let placed = g.put_counters_together(t, &kind, parts);
        for i in by {
            let Some(Plan::Counters { how, .. }) = &plans[i] else {
                continue;
            };
            let theirs = placed.iter().any(|p| p.0.by == how.by && p.1 > 0);
            if theirs && !out[i].countered.contains(&t) {
                out[i].countered.push(t);
            }
        }
    }
    // Discards: the chosen cards, once everyone has chosen, at the same time (CR 701.9a,
    // 404.3).
    let mut discards: Vec<(usize, (PlayerId, ObjectId))> = Vec::new();
    for (i, plan) in plans.iter().enumerate() {
        if let Some(Plan::Discard { player, cards, .. }) = plan {
            discards.extend(cards.iter().map(|c| (i, (*player, *c))));
        }
    }
    if !discards.is_empty() {
        let cards: Vec<(PlayerId, ObjectId)> = discards.iter().map(|(_, pc)| *pc).collect();
        let res = g.discard_together(&cards, ctx.source);
        let random = |i: usize| matches!(plans[i], Some(Plan::Discard { random: true, .. }));
        let at_random: Vec<bool> = discards.iter().map(|(i, _)| random(*i)).collect();
        if at_random.contains(&true) {
            let kept = |(n, r): (&Option<ObjectId>, &bool)| n.filter(|_| *r);
            let done: Vec<_> = res.iter().zip(&at_random).map(kept).collect();
            crate::random_acts::discarded(g, &cards, &done, ctx.source);
        }
        for ((i, _), n) in discards.into_iter().zip(res) {
            if let Some(n) = n {
                out[i].discarded.push(n);
            }
        }
    }
    // Control changes: at the same time.
    let mut changed_control = false;
    for (i, plan) in plans.iter().enumerate() {
        if let Some(Plan::Control(Some(grant))) = plan {
            let before = frames.enter(i, ctx);
            crate::control_change::apply(g, grant, ctx);
            frames.leave(i, ctx, before, true);
            changed_control = true;
        }
    }
    if changed_control {
        g.recompute();
    }
    // Attachments: at the same time (CR 701.3, 613.7m). An object two players chose is
    // attached as the first of them, in APNAP order, chose.
    let mut attach: Vec<(ObjectId, Entity)> = Vec::new();
    for plan in plans.iter().flatten() {
        if let Plan::Attach(pairs) = plan {
            attach.extend(crate::attach::present_pairs(g, pairs));
        }
    }
    if !attach.is_empty() {
        let attached: Vec<(ObjectId, Option<Entity>)> = g
            .attach_together(attach)
            .into_iter()
            .map(|o| (o, g.obj(o).attached_to))
            .collect();
        for (i, plan) in plans.iter().enumerate() {
            if let Some(Plan::Attach(pairs)) = plan {
                let did = |(o, t): &(ObjectId, Option<Entity>)| {
                    t.is_some_and(|t| pairs.contains(&(*o, t)))
                };
                out[i].attached = attached.iter().any(did);
            }
        }
    }
    // Damage: dealt at once (CR 120.3f, 702.15e).
    let evs: Vec<(ObjectId, Entity, u32)> = plans
        .iter()
        .flatten()
        .flat_map(|p| match p {
            Plan::Damage { evs, .. } => evs.clone(),
            _ => vec![],
        })
        .collect();
    if !evs.is_empty() {
        let from = g.events.len();
        g.deal_damage_batch(evs, false);
        let to = g.events.len();
        let claims = claim_damage(g, plans, from, to);
        for (o, claimed) in out.iter_mut().zip(claims) {
            o.damage_from = from;
            o.damage_to = to;
            o.damage_events = claimed;
        }
    }
    out
}

/// How much of each damage event dealt by the instruction's damage (`Game::events[from..to]`)
/// counts for each part. The damage from one source to one recipient is one event however
/// many parts dealt it (`Game::deal_damage_batch` merges it), so it's shared out: each part
/// that planned damage from that source to that recipient, in APNAP order, counts up to the
/// damage it planned, and damage prevented is taken from the last ones; damage a replacement
/// effect added is shared in proportion to what each planned (doubled, each part's is
/// doubled), what can't be shared evenly going 1 to each from the first on. The excess
/// damage dealt to a recipient counts for the first part with damage counted to it (CR
/// 120.10: what "those sources together" dealt). So "the damage dealt this way" of the parts
/// together is the damage dealt, each part's own is what it dealt (register
/// `each-player-shared-damage-counted-once`). One list of (event position, amount) per plan.
fn claim_damage(
    g: &Game,
    plans: &[Option<Plan>],
    from: usize,
    to: usize,
) -> Vec<Vec<(usize, u32)>> {
    let planned = |i: usize, pair: (ObjectId, Entity)| -> u32 {
        match &plans[i] {
            Some(Plan::Damage { evs, .. }) => evs
                .iter()
                .filter(|(s, t, _)| (*s, *t) == pair)
                .map(|(_, _, a)| *a)
                .sum(),
            _ => 0,
        }
    };
    let mut out: Vec<Vec<(usize, u32)>> = vec![Vec::new(); plans.len()];
    for k in from..to.min(g.events.len()) {
        match &g.events[k] {
            Event::Damage {
                source,
                target,
                amount,
                ..
            } => {
                let pair = (*source, *target);
                let parts: Vec<(usize, u32)> = (0..plans.len())
                    .map(|i| (i, planned(i, pair)))
                    .filter(|(_, a)| *a > 0)
                    .collect();
                if parts.is_empty() {
                    continue;
                }
                let total: u64 = parts.iter().map(|(_, a)| u64::from(*a)).sum();
                let more = u64::from(*amount) > total;
                let mut left = *amount;
                let mut shares: Vec<(usize, u32)> = Vec::new();
                for (i, a) in &parts {
                    // (No more than `amount`, as `a` is no more than `total`.)
                    let share = if more {
                        (u64::from(*amount) * u64::from(*a) / total) as u32
                    } else {
                        left.min(*a)
                    };
                    left -= share;
                    shares.push((*i, share));
                }
                // The rounding leaves less than 1 for each part.
                for (_, share) in shares.iter_mut().take(left as usize) {
                    *share += 1;
                }
                for (i, share) in shares {
                    if share > 0 {
                        out[i].push((k, share));
                    }
                }
            }
            Event::ExcessDamage { obj, amount, .. } => {
                let to_it = |i: usize| {
                    out[i].iter().any(|(e, _)| {
                        matches!(&g.events[*e], Event::Damage { target, .. } if *target == Entity::Object(*obj))
                    })
                };
                if let Some(i) = (0..plans.len()).find(|i| to_it(*i)) {
                    out[i].push((k, *amount));
                }
            }
            _ => {}
        }
    }
    out
}

/// Records what a player's planned action did (as the effect itself would have).
fn record(g: &mut Game, plan: Plan, outcome: Outcome, ctx: &mut Ctx) {
    match plan {
        // (`Plan::Then` is taken apart before the plans are performed.)
        Plan::Nothing | Plan::Exec(_) | Plan::Then(..) => {}
        Plan::Control(grant) => crate::control_change::record(grant.as_ref(), ctx),
        Plan::Pay { .. } => ctx.prev_happened = true,
        Plan::GainLife { .. } => {}
        // As `Effect::LoseLife` records it.
        Plan::LoseLife { .. } => ctx.set_prev_value(i64::from(outcome.life_lost)),
        // As `Effect::Mill` records it.
        Plan::Mill { n, .. } => crate::mill_rules::note(ctx, n, vec![outcome.milled]),
        Plan::OneMove(inner, mut part) => {
            if let Some(moved) = outcome.one_move {
                crate::one_move::note(g, &inner, &mut part, moved, ctx);
            }
        }
        Plan::Shuffle(_) => {
            let moved = outcome.moved.into_iter().flatten().collect();
            crate::shuffle_rules::record(g, moved, outcome.started, ctx);
        }
        Plan::Counters { .. } => {
            // As `Effect::AddCounters` records them: whether any was put, and "it".
            ctx.prev_happened = !outcome.countered.is_empty();
            if !outcome.countered.is_empty() {
                ctx.set_var(vars::IT, outcome.countered);
            }
        }
        Plan::Tokens {
            tokens,
            as_creation,
            ..
        } => {
            if as_creation {
                // As `Effect::CreateToken` records them: "that many" counts every token
                // made; "when you do" counts only the tokens the instruction specifies, not
                // the ones a replacement effect creates instead (Ajani, Nacatl Avenger's
                // ruling), and twice as many is creating them twice (CR 603.12a); "if you
                // do" holds whatever tokens were created (CR 118.12).
                let specified: Vec<_> = tokens.iter().map(|t| &t.1.chars).collect();
                let n = tokens.iter().fold(0u32, |n, t| n.saturating_add(t.2));
                let (any, times) = crate::tokens::times_created(g, &outcome.created, &specified, n);
                ctx.set_prev_value(outcome.created.len() as i64);
                ctx.set_done(any, n > 0);
                ctx.reflexive_times = times.filter(|_| tokens.len() == 1);
            }
            // As `Effect::CreateTokenCopy` records them: "tokens created with ~" (CR
            // 607.1d), "the exiled card" of an ability the exceptions gave them, and
            // "those tokens".
            g.link_to_creator(ctx, &outcome.created);
            crate::granted_captures::keep_created_exiled(g, ctx, &outcome.created);
            ctx.set_var(
                vars::CREATED,
                outcome.created.into_iter().map(Entity::Object).collect(),
            );
        }
        Plan::Move {
            moves,
            battlefield,
            exiled,
        } => {
            let res: Vec<ObjectId> = outcome.moved.into_iter().flatten().collect();
            // CR 713.8c, 731.3c: a melded or merged permanent became several cards.
            let mut res = crate::merge::found_moved(g, res, ctx);
            // What `Game::exec`'s "exile" records after the move: cards looked at and exiled
            // face down stay seen (CR 406.3), the source moved, the cards dug.
            if let Some((what, face_down)) = &exiled {
                if *face_down {
                    let looked = ctx.vars.get(&vars::DUG).cloned().unwrap_or_default();
                    let seen: Vec<ObjectId> = res
                        .iter()
                        .copied()
                        .filter(|n| {
                            g.obj(*n)
                                .prev
                                .is_some_and(|p| looked.contains(&Entity::Object(p)))
                        })
                        .collect();
                    crate::zones::looked_then_exiled(g, ctx.controller, &seen);
                }
                crate::zones::note_source_moved(ctx, what, &res);
                if matches!(what, Sel::TopOfLibrary(..)) {
                    crate::dig_steps::set_dug(
                        ctx,
                        res.iter().map(|o| Entity::Object(*o)).collect(),
                    );
                }
            }
            if battlefield {
                // A card put somewhere else instead (Containment Priest, CR 614.6) didn't
                // enter: "it" refers only to what's on the battlefield (as in `Game::exec`).
                res.retain(|o| g.obj(*o).zone == Zone::Battlefield);
                g.link_to_creator(ctx, &res);
            }
            let to_hidden = moves.iter().any(|m| !m.to.is_public());
            crate::zones::note_moved_to_hidden(g, ctx, &res, to_hidden);
            ctx.prev_affected = res.iter().map(|o| Entity::Object(*o)).collect();
            // "If they do": whether the move was started, wherever a replacement effect put
            // the card (CR 118.12).
            ctx.set_done(!res.is_empty(), outcome.started);
            ctx.set_var(vars::IT, res.into_iter().map(Entity::Object).collect());
        }
        Plan::Sacrifice { what, chosen } => {
            let all: Vec<ObjectId> = outcome.sacrificed.iter().map(|(_, n)| *n).collect();
            let sacrificed: Vec<Entity> = outcome
                .sacrificed
                .iter()
                .map(|(o, _)| Entity::Object(*o))
                .collect();
            if chosen.is_some() {
                ctx.prev_affected
                    .extend(what.iter().map(|(o, _)| Entity::Object(*o)));
                ctx.set_prev_value(all.len() as i64);
            }
            ctx.prev_happened = !all.is_empty();
            let found = crate::merge::found_moved(g, all, ctx);
            ctx.set_var(vars::IT, found.into_iter().map(Entity::Object).collect());
            if !sacrificed.is_empty() {
                ctx.set_var(vars::SACRIFICED, sacrificed);
            }
        }
        // As `Game::exec` records a destruction.
        Plan::Destroy { .. } => {
            let res = outcome.destroyed;
            ctx.prev_affected = res.iter().map(|o| Entity::Object(*o)).collect();
            let lki = res
                .iter()
                .filter_map(|o| g.obj(*o).prev)
                .map(Entity::Object);
            ctx.set_var(crate::kw::value_results::DESTROYED, lki.collect());
            let found = crate::merge::found_moved(g, res, ctx);
            ctx.set_var(vars::IT, found.into_iter().map(Entity::Object).collect());
        }
        // "If you do": as `Game::exec` records attaching.
        Plan::Attach(_) => ctx.prev_happened = outcome.attached,
        Plan::Discard { .. } => {
            let discarded: Vec<Entity> =
                outcome.discarded.into_iter().map(Entity::Object).collect();
            ctx.set_prev_value(discarded.len() as i64);
            ctx.prev_happened = !discarded.is_empty();
            ctx.prev_affected = discarded.clone();
            ctx.set_var(crate::discard_rules::DISCARDED, discarded.clone());
            ctx.set_var(vars::IT, discarded);
        }
        Plan::Damage { srcs, .. } => {
            // This player's part of the damage: the events from its sources to its
            // recipients that count for it (`claim_damage`).
            let from = outcome.damage_from.min(g.events.len());
            let to = outcome.damage_to.min(g.events.len());
            let mine: Vec<Event> = (from..to)
                .filter_map(|k| {
                    let share = || {
                        outcome
                            .damage_events
                            .iter()
                            .find(|(e, _)| *e == k)
                            .map(|(_, a)| *a)
                    };
                    match g.events[k].clone() {
                        Event::Damage {
                            source,
                            target,
                            combat,
                            ..
                        } => share().map(|amount| Event::Damage {
                            source,
                            target,
                            amount,
                            combat,
                        }),
                        // The excess damage dealt to its recipients that counts for it.
                        e @ Event::ExcessDamage { .. } => share().map(|_| e),
                        e => Some(e),
                    }
                })
                .collect();
            let mut damaged: Vec<Entity> = Vec::new();
            let mut players: Vec<Entity> = Vec::new();
            let mut total = 0i64;
            for ev in &mine {
                if let Event::Damage {
                    source,
                    target,
                    amount,
                    ..
                } = ev
                {
                    if srcs.contains(source) {
                        total += *amount as i64;
                        let list = match target {
                            Entity::Object(_) => &mut damaged,
                            Entity::Player(_) => &mut players,
                        };
                        if *amount > 0 && !list.contains(target) {
                            list.push(*target);
                        }
                    }
                }
            }
            ctx.prev_affected = damaged.clone();
            ctx.set_var(vars::DAMAGED, damaged);
            ctx.set_var(vars::DAMAGED_PLAYERS, players);
            ctx.set_prev_value(total);
            ctx.nums
                .insert(vars::EXCESS, crate::excess_damage::excess_in(&mine));
        }
        Plan::Search { searched, .. } => {
            let res: Vec<ObjectId> = outcome.moved.into_iter().flatten().collect();
            ctx.prev_affected = res.iter().map(|o| Entity::Object(*o)).collect();
            ctx.prev_happened = searched;
            ctx.set_var(vars::IT, res.into_iter().map(Entity::Object).collect());
        }
    }
}
