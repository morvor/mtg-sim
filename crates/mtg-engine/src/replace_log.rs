//! An opt-in log of the replacement pipeline (CR 614–616), for comparing it with the
//! clean-room reference `mtg-replace-ref` (`crates/mtg-replace-compare`).
//!
//! When the environment variable `MTG_REPLACE_LOG` names a directory, or while
//! [`capture`] runs on the current thread, every event offered to the pipeline
//! ([`Game::replace`] and its variants) is recorded as a [`Record`]: a snapshot of the game
//! as the event is proposed (players, the objects involved and every permanent, with their
//! characteristics now and, for an entering permanent, as it would exist on the
//! battlefield), the replacement, prevention and "can't" effects that exist, the event, the
//! effects the pipeline offered and applied at each step, the decisions players made, and
//! the events that came out. Events replaced together as one simultaneous zone change
//! (`Game::move_objects`) or one batch of damage share a `batch`; the events that come
//! after them as part of the same action (payments of "as enters" costs, damage results,
//! effects performed after the replacement) are `followup`s of it.
//!
//! The log changes nothing the engine does. With neither the variable nor a capture, each
//! hook is a thread-local flag check.

use crate::decision::{Answer, Decision};
use crate::game::Game;
use crate::object::Zone;
use crate::replacement::ReplEvent;
use crate::types::*;
use serde::{Deserialize, Serialize};
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::Write;
use std::sync::{Mutex, OnceLock};

/// The environment variable naming the log directory.
pub const LOG_ENV: &str = "MTG_REPLACE_LOG";

/// One event offered to the replacement pipeline, with what happened to it.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Record {
    /// The test (thread name) or capture label.
    pub label: String,
    /// Position in this thread's log.
    pub seq: u64,
    /// The simultaneous batch the event belongs to (`None`: alone).
    pub batch: Option<u64>,
    /// The batch this event follows from (a payment, damage result or additional effect
    /// of that batch's replacement), if any.
    pub followup: Option<u64>,
    /// Which entry point: "replace", "self_only", "later_tokens".
    pub entry: String,
    pub state: StateSnap,
    pub statics: Vec<StaticSnap>,
    pub instances: Vec<InstanceSnap>,
    pub restrictions: Vec<RestrictionSnap>,
    /// Named custom static abilities (`StaticEffect::Custom`): some are replacement
    /// effects outside the pipeline (paying life, Ashiok, Wicked Manipulator).
    pub customs: Vec<CustomSnap>,
    pub event: EvSnap,
    /// For a permanent entering the battlefield: it as it would exist there.
    pub entering: Option<ObjSnap>,
    /// Each choice among applicable effects the pipeline made (nested calls included).
    pub steps: Vec<StepSnap>,
    pub decisions: Vec<DecisionSnap>,
    pub results: Vec<EvSnap>,
    /// Events offered to the pipeline while this one was being replaced.
    pub nested: Vec<NestedSnap>,
    /// A followup that happened before the batch's own events were performed (a payment
    /// or sacrifice of an "as enters" cost, CR 614.12b, 702.82a).
    pub pre: bool,
    /// The batch among what follows from another that this was done for, before that batch's
    /// own events were performed: the card discarded for a token copy of Mox Diamond, whose
    /// entering follows from its creation.
    pub paid_for: Option<u64>,
    /// The effects that aren't applied to damage of it that's dealt to something else than it was
    /// to be, though they could be: they had their one opportunity to affect the damage dealt at
    /// that time before (CR 614.5, `damage_together.rs`).
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub too_late: Vec<TooLate>,
    /// Players who won or lost the game while the event was being replaced.
    pub won: Vec<u8>,
    pub lost: Vec<u8>,
    /// What an effect had happen instead of the event of the record with this `seq`, or with
    /// what it changed that event into, once the events at the same time had happened, as
    /// part of the same event (`Game::do_waiting_instead`).
    pub instead_of: Option<u64>,
    /// An effect replaced all that the event this loss of life is part of does to reduce a life
    /// total ("If your life total would be reduced to 0 or less"): these players' other losses
    /// in it, in records of their own before this one, don't happen either
    /// (`Game::replace_reduction`).
    pub losses_replaced: Vec<u8>,
    /// In an "after" record: the objects the batch's events named and each object they
    /// became since (CR 400.7), (named id, later id).
    pub renamed: Vec<(u32, u32)>,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct StateSnap {
    /// Teams share a life total (Two-Headed Giant, CR 810.9).
    pub shared_life: bool,
    /// The game uses limited ranges of influence (CR 801).
    pub limited_range: bool,
    pub turn: u32,
    pub active: u8,
    pub step: String,
    pub players: Vec<PlayerSnap>,
    pub objects: Vec<ObjSnap>,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct PlayerSnap {
    pub id: u8,
    pub life: i32,
    pub counters: BTreeMap<String, u32>,
    /// Library, top card first.
    pub library: Vec<u32>,
    /// Cards drawn in the current step, if it is one of their draw steps.
    pub drawn_in_draw_step: u32,
    pub lost: bool,
    pub won: bool,
    /// An effect says this player can't win the game (CR 104.3f, 101.2).
    pub cant_win: bool,
    /// Damage would be dealt to this player as though its source had infect (Phyrexian Unlife).
    pub damage_as_infect: bool,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct ObjSnap {
    pub id: u32,
    pub name: String,
    pub owner: u8,
    pub controller: u8,
    /// A permanent an effect gives its controller control of (Act of Treason): that ends as
    /// that player leaves the game, while one that entered under their control is exiled then
    /// (CR 800.4a).
    pub control_effect: bool,
    /// "battlefield", "graveyard", "library", "hand", "stack", "exile", "command", ...
    pub zone: String,
    /// It has left that zone, or is phased out: the source of an effect or of damage, as it
    /// last existed there.
    pub gone: bool,
    pub token: bool,
    pub types: Vec<String>,
    pub subtypes: Vec<String>,
    /// It's every creature type, which `subtypes` doesn't list (changeling, Maskwood Nexus).
    pub every_creature_type: bool,
    pub colors: Vec<String>,
    pub keywords: Vec<String>,
    /// Its total toxic value (CR 702.164b).
    pub toxic: u32,
    pub power: Option<i32>,
    pub toughness: Option<i32>,
    pub tapped: bool,
    pub damage: u32,
    pub counters: BTreeMap<String, u32>,
    pub in_combat: bool,
    pub timestamp: u64,
    pub face_down: bool,
    /// A spell or permanent that was cast.
    pub cast: bool,
    /// The object an Aura or Equipment is attached to.
    pub attached_to: Option<u32>,
    /// A merged permanent (CR 731).
    pub merged: bool,
    /// A copy of a card or of a spell (CR 707.10, 707.12): neither a card nor a token.
    pub copy: bool,
    /// A spell another player gained control of than the one who controls it by default
    /// (CR 110.2b).
    pub taken: bool,
    /// An instruction to transform it would (CR 701.27a, 701.27d: a double-faced permanent, not a token
    /// that isn't one or a permanent that "can't transform").
    pub can_transform: bool,
    /// Its abilities' texts (only for an entering permanent as it would exist).
    pub texts: Vec<String>,
    /// Its static replacement abilities (for an entering permanent as it would exist, and
    /// for a card in a graveyard or in exile it may enter as a copy of).
    pub repls: Vec<ReplSnap>,
}

/// A static replacement ability of an entering permanent.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct ReplSnap {
    pub uid: u64,
    pub text: String,
    pub def: serde_json::Value,
    /// The static ability has a condition.
    pub conditional: bool,
    /// The number of counters an "enters with" effect would put, evaluated as the event is
    /// proposed (an amount that isn't a constant: X, kicker, colors spent ...).
    pub amount: Option<i64>,
    /// For an "as this enters" effect that is one "if [condition], [do something]"
    /// instruction (kicker, escape, "enters tapped unless you control ..."): whether the
    /// condition holds as the event is proposed.
    pub cond: Option<bool>,
}

/// The number an "enters with N counters" definition would put, evaluated for `source`
/// (`None`: another action, or a constant). The counters an "enter as a copy" ability's own
/// addition has it enter with (Altered Ego's X, CR 707.9e) are such a definition too.
fn enter_amount(
    g: &Game,
    d: &crate::ability::ReplacementDef,
    source: ObjectId,
    controller: PlayerId,
    ev: &ReplEvent,
) -> Option<i64> {
    use crate::ability::{Effect, ReplacementAction};
    let v = match &d.action {
        ReplacementAction::EnterWithCounters(_, v) => v,
        ReplacementAction::AsEnters(e) => match e.as_ref() {
            Effect::EnterCopyExtra { effect, .. } => match effect.as_ref() {
                Effect::EnterWithCounters { n, .. } => n,
                _ => return None,
            },
            _ => return None,
        },
        _ => return None,
    };
    match ev {
        ReplEvent::Move(m) if v.as_const().is_none() && m.to == Zone::Battlefield => {
            let ctx = crate::eval::Ctx::new(Some(source), controller);
            Some(i64::from(g.enter_counters_amount(&ctx, Some(source), m, v)))
        }
        _ => None,
    }
}

/// An object's static replacement abilities (for a card a permanent may enter as a copy of).
fn own_repls(g: &Game, id: ObjectId) -> Vec<ReplSnap> {
    g.obj(id)
        .chars
        .abilities
        .iter()
        .filter_map(|a| match &a.kind {
            crate::ability::AbilityKind::Static(s) => match &s.effect {
                crate::ability::StaticEffect::Replacement(d) => Some(ReplSnap {
                    uid: a.uid,
                    text: a.text.clone(),
                    def: serde_json::to_value(d).unwrap_or_default(),
                    conditional: s.condition.is_some(),
                    amount: None,
                    cond: None,
                }),
                _ => None,
            },
            _ => None,
        })
        .collect()
}

/// Whether the condition of an "as this enters, if [condition], [do something]" definition
/// of the entering object holds (`None`: another action), evaluated in the context the
/// pipeline runs the instruction in (`Game::replace`'s `AsEnters`: the entering object as
/// its source, the spell's X; `controller`: who'll control it), in the game as it is (the
/// permanent not yet on the battlefield).
fn enter_if_holds(
    g: &Game,
    d: &crate::ability::ReplacementDef,
    controller: PlayerId,
    ev: &ReplEvent,
) -> Option<bool> {
    let ReplEvent::Move(m) = ev else {
        return None;
    };
    match &d.action {
        crate::ability::ReplacementAction::AsEnters(e) => match e.as_ref() {
            crate::ability::Effect::If { cond, .. } => {
                let mut ctx = crate::eval::Ctx::new(Some(m.obj), controller);
                ctx.cast = m.etb.cast.clone();
                ctx.x = m.etb.cast.as_ref().and_then(|ci| ci.x).unwrap_or(0);
                ctx.entering = Some(crate::eval::EntryMods::default());
                Some(g.eval_cond(cond, &ctx))
            }
            _ => None,
        },
        _ => None,
    }
}

/// A static ability generating a replacement effect.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct StaticSnap {
    /// See [`ReplSnap::amount`].
    pub amount: Option<i64>,
    /// The static ability has a condition (it holds as the event is proposed).
    pub conditional: bool,
    /// That condition (`Condition`), when there's one.
    pub condition: Option<serde_json::Value>,
    pub source: u32,
    pub source_name: String,
    pub controller: u8,
    pub timestamp: u64,
    pub uid: u64,
    pub text: String,
    pub def: serde_json::Value,
}

/// A replacement effect created by a resolved spell or ability (a shield, "this turn").
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct InstanceSnap {
    pub id: u32,
    pub source: Option<u32>,
    pub source_name: String,
    pub controller: u8,
    pub timestamp: u64,
    pub def: serde_json::Value,
    pub uses: Option<u32>,
    pub objects: Option<Vec<u32>>,
    pub remaining: Option<u32>,
}

/// A named custom static ability.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct CustomSnap {
    pub source: u32,
    pub source_name: String,
    pub controller: u8,
    pub name: String,
}

/// A "can't" effect from a static ability or a resolved spell or ability.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct RestrictionSnap {
    /// "static" (a static ability's) or "rule" (a resolved spell's or ability's, with
    /// `objects`); empty in logs from before nversion-replacement-3.
    pub kind: String,
    /// The objects a resolved effect's restriction was locked to.
    pub objects: Option<Vec<u32>>,
    pub source: Option<u32>,
    pub source_name: String,
    pub controller: u8,
    pub restriction: serde_json::Value,
}

/// A candidate effect at one step of the pipeline.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct CandSnap {
    /// "static:<obj>:<uid>", "instance:<id>" or "player:<p>:<uid>".
    pub key: String,
    pub source: Option<u32>,
    pub controller: u8,
    pub text: String,
    /// CR 616.1a–e class (0 = self-replacement, 1 = a "can't" effect, CR 614.17c, 2–4 =
    /// CR 616.1b–d, 5 = an instruction's own effect on what enters, judged by the permanent,
    /// 6 = any other).
    pub class: u8,
    pub optional: bool,
    /// The definition of an effect the rules give an entering permanent (its loyalty,
    /// defense or lore counters, CR 306.5b, 310.4b, 715.3a), which no ability or effect in
    /// the snapshot has.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub def: Option<serde_json::Value>,
    /// An effect that would have other damage, dealt at the same time, dealt to this event's
    /// recipient instead, and may come first (`damage_together.rs`).
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub on_other_damage: bool,
}

/// An effect that isn't applied to damage it could be applied to ([`Record::too_late`]).
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct TooLate {
    pub effect: CandSnap,
    /// The damage as it would be dealt then.
    pub event: EvSnap,
}

/// The process that would go on forever if a player kept choosing to have a card put back into
/// its library ([`StepSnap::no_return`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum NoReturn {
    /// Cards milled until something is (Helm of Obedience, `kw/mill_until.rs`).
    MillUntil,
    /// "Repeat this process" (Grindstone, `repeat_process.rs`).
    RepeatedProcess,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct StepSnap {
    /// Nesting depth of the pipeline call (0: the record's own event).
    pub depth: u32,
    /// The event the step chose an effect for.
    pub event: EvSnap,
    /// The effects of the class the choice was among (CR 616.1a–e).
    pub cands: Vec<CandSnap>,
    pub chooser: u8,
    pub picked: usize,
    /// The player was asked (several options).
    pub asked: bool,
    /// The effects that would put the card back into its library weren't offered beside the
    /// others: its player may not choose them forever (CR 733.3).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub no_return: Option<NoReturn>,
    /// It wasn't applied to this event: an optional effect its controller declined, or one
    /// chosen for other damage dealt at the same time (`damage_together.rs`).
    pub declined: bool,
    /// The player chose it before the event was proposed, so none of this record's decisions
    /// is that choice (`asked`): for a resolving spell, among these effects and those applied
    /// outside the pipeline (`keyword_impls::choose_resolved_spell_destination`).
    pub chosen_before: bool,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct DecisionSnap {
    pub player: u8,
    pub decision: serde_json::Value,
    pub answer: serde_json::Value,
    /// What the engine made of the answer, where a default depends on the question (a
    /// yes/no question's default).
    #[serde(default)]
    pub resolved: Option<serde_json::Value>,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct NestedSnap {
    /// The simultaneous batch it belongs to (`None`: alone).
    pub batch: Option<u64>,
    pub depth: u32,
    pub event: EvSnap,
    pub results: Vec<EvSnap>,
}

fn yes() -> bool {
    true
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub enum EvSnap {
    Move {
        obj: u32,
        from: String,
        to: String,
        cause: String,
        by: Option<u8>,
        source: Option<u32>,
        tapped: bool,
        counters: BTreeMap<String, u32>,
        controller: Option<u8>,
        copy_of: Option<u32>,
        transformed: bool,
        face_down: bool,
        cast: bool,
        attacking: bool,
        /// The object it's put onto the battlefield attached to.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        attached_to: Option<u32>,
    },
    Damage {
        source: u32,
        target: EntSnap,
        amount: u32,
        combat: bool,
        preventable: bool,
    },
    Draw {
        player: u8,
    },
    GainLife {
        player: u8,
        amount: u32,
    },
    LoseLife {
        player: u8,
        amount: u32,
        from_damage: bool,
        /// The player pays that life (CR 119.4).
        #[serde(default)]
        paid: bool,
    },
    AddCounters {
        target: EntSnap,
        kind: String,
        n: u32,
        origin: String,
        by: Option<u8>,
    },
    /// Counters several players put at once, one event: each part's player, number and origin
    /// (`counters_together.rs`).
    AddCountersTogether {
        target: EntSnap,
        kind: String,
        parts: Vec<(Option<u8>, u32, String)>,
    },
    CreateTokens {
        controller: u8,
        count: u32,
        name: String,
        types: Vec<String>,
        tapped: bool,
        copy_of: Option<u32>,
        /// Whether an effect creates them, rather than the payment of a cost (CR 614.16).
        /// (Records from before this was recorded don't say.)
        #[serde(default = "yes")]
        by_effect: bool,
    },
    Destroy {
        obj: u32,
        source: Option<u32>,
        by: Option<u8>,
        /// Regeneration doesn't apply to it ("can't be regenerated", CR 701.19c).
        #[serde(default)]
        cant_regenerate: bool,
    },
    LoseGame {
        player: u8,
    },
    Action {
        kind: String,
        player: u8,
        object: Option<u32>,
        amount: u32,
    },
    #[default]
    None,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum EntSnap {
    Player(u8),
    Object(u32),
}

impl From<Entity> for EntSnap {
    fn from(e: Entity) -> Self {
        match e {
            Entity::Player(p) => EntSnap::Player(p.0),
            Entity::Object(o) => EntSnap::Object(o.0),
        }
    }
}

// ---------------------------------------------------------------------------
// Sink
// ---------------------------------------------------------------------------

#[derive(Default)]
struct State {
    /// Records captured by [`capture`] on this thread.
    capture: Option<Vec<Record>>,
    /// Open records: the outermost first; nested pipeline calls are noted in it.
    open: Option<Record>,
    /// Steps made before their event is opened ([`hold_steps`]).
    held: Option<Vec<StepSnap>>,
    depth: u32,
    next_seq: u64,
    batch: Option<u64>,
    followup: Option<u64>,
    /// The batch whose followups are being logged has performed its own events.
    performed: bool,
    /// The batches among those followups that have been offered and haven't performed their
    /// own events yet, outermost first.
    unperformed: Vec<u64>,
    /// The batch inside the open record that nested pipeline calls belong to.
    nested_batch: Option<u64>,
    /// Batches one of whose events was logged (until what follows from them is done).
    logged_batches: Vec<u64>,
    /// The objects the events logged since the batch began name.
    batch_objects: Vec<u32>,
    /// The last decision asked was logged (for [`resolved_answer`]).
    last_logged: bool,
    /// Decisions made in a batch before its first event was offered (a shield split).
    pending: Vec<DecisionSnap>,
    label: Option<String>,
    /// A top-level event outside any batch whose replacement left instructions for after it
    /// (CR 121.7: "draw that many cards instead"): it was made a batch of its own, and
    /// [`post_begin`] makes those instructions its followups. Or a batch whose followups wait
    /// for the rest of its instruction ([`followup_end`]).
    pending_post: Option<u64>,
    /// What's being done now is done instead of this record's event ([`instead_of`]).
    instead_of: Option<u64>,
}

thread_local! {
    static STATE: RefCell<State> = RefCell::new(State::default());
    static CAPTURING: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
    static PAYING: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
    static OFF: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

/// Runs `f`, in which a player loses the life they pay ([`EvSnap::LoseLife`]).
pub(crate) fn paying<R>(f: impl FnOnce() -> R) -> R {
    let outer = PAYING.replace(true);
    let r = f();
    PAYING.set(outer);
    r
}

fn file_sink() -> &'static Option<Mutex<std::fs::File>> {
    static LOG: OnceLock<Option<Mutex<std::fs::File>>> = OnceLock::new();
    LOG.get_or_init(|| {
        let dir = std::path::PathBuf::from(std::env::var_os(LOG_ENV)?);
        std::fs::create_dir_all(&dir).ok()?;
        let nanos = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_or(0, |d| d.as_nanos());
        let path = dir.join(format!("{}-{nanos}.jsonl", std::process::id()));
        let file = std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(path)
            .ok()?;
        Some(Mutex::new(file))
    })
}

/// A batch id no other batch of this process has (threads log into one file).
fn next_batch_id() -> u64 {
    static NEXT: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(1);
    NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed)
}

/// The thread's name (a test's name), or its id: records of different threads are
/// grouped apart.
fn thread_label() -> String {
    let t = std::thread::current();
    match t.name() {
        Some(n) if n != "main" => n.to_string(),
        _ => format!("{:?}", t.id()),
    }
}

/// Whether the log is on for this thread.
#[inline]
pub fn enabled() -> bool {
    CAPTURING.with(|c| c.get()) || file_sink().is_some() && !OFF.get()
}

/// Runs `f` with the log off on this thread, whatever `MTG_REPLACE_LOG` says: for a test that
/// creates thousands of tokens at once, each of which would be worked out on its own
/// (`alike_tokens.rs`) and have a record with the whole board in it.
pub fn off<R>(f: impl FnOnce() -> R) -> R {
    let outer = OFF.replace(true);
    let r = f();
    OFF.set(outer);
    r
}

/// Runs `f` with the log captured on this thread (whatever `MTG_REPLACE_LOG` says), and
/// returns its records. `label` names them.
pub fn capture<R>(label: &str, f: impl FnOnce() -> R) -> (R, Vec<Record>) {
    let outer_flag = CAPTURING.with(|c| c.replace(true));
    let outer = STATE.with(|s| {
        let mut s = s.borrow_mut();
        let prev = (s.capture.replace(Vec::new()), s.label.replace(label.into()));
        prev
    });
    let r = f();
    let recs = STATE.with(|s| {
        let mut s = s.borrow_mut();
        let recs = s.capture.take().unwrap_or_default();
        s.capture = outer.0;
        s.label = outer.1;
        recs
    });
    CAPTURING.with(|c| c.set(outer_flag));
    (r, recs)
}

/// Runs `f`, which tries something out in a copy of the game, without logging it.
pub(crate) fn unlogged<R>(f: impl FnOnce() -> R) -> R {
    let apart = State {
        capture: Some(Vec::new()),
        ..State::default()
    };
    let outer = STATE.with(|s| s.replace(apart));
    let r = f();
    STATE.with(|s| s.replace(outer));
    r
}

fn emit(rec: Record) {
    let captured = STATE.with(|s| {
        let mut s = s.borrow_mut();
        match s.capture.as_mut() {
            Some(v) => {
                v.push(rec.clone());
                true
            }
            None => false,
        }
    });
    if captured {
        return;
    }
    if let Some(m) = file_sink() {
        if let (Ok(line), Ok(mut f)) = (serde_json::to_string(&rec), m.lock()) {
            let _ = writeln!(f, "{line}");
        }
    }
}

/// What [`begin`] opened; [`end`] closes it. Dropped without [`end`] (a panic unwinding
/// through the pipeline), it closes the record unfinished, so the log goes on cleanly.
pub struct Token(TokenKind);

enum TokenKind {
    /// Nothing is logged.
    Off,
    /// A record (the outermost pipeline call).
    Record,
    /// A pipeline call nested in a record: its index in `nested`.
    Nested(usize),
}

impl Drop for Token {
    fn drop(&mut self) {
        match self.0 {
            TokenKind::Off => {}
            TokenKind::Nested(_) => STATE.with(|s| {
                let mut s = s.borrow_mut();
                s.depth = s.depth.saturating_sub(1);
            }),
            TokenKind::Record => STATE.with(|s| {
                let mut s = s.borrow_mut();
                s.open = None;
                s.depth = 0;
            }),
        }
    }
}

/// What [`suspend`] put aside.
#[derive(Clone, Debug, Default)]
pub enum Suspended {
    #[default]
    Off,
    Record(Box<Record>),
    Nested(usize),
}

/// The event `tok` opened waits for others offered at the same time: until [`resume`], nothing
/// is noted in its record.
pub fn suspend(mut tok: Token) -> Suspended {
    match std::mem::replace(&mut tok.0, TokenKind::Off) {
        TokenKind::Off => Suspended::Off,
        TokenKind::Record => match STATE.with(|s| s.borrow_mut().open.take()) {
            Some(rec) => Suspended::Record(Box::new(rec)),
            None => Suspended::Off,
        },
        TokenKind::Nested(i) => STATE.with(|s| {
            let mut s = s.borrow_mut();
            s.depth = s.depth.saturating_sub(1);
            Suspended::Nested(i)
        }),
    }
}

/// The pipeline goes on with an event put aside by [`suspend`]. What was decided in between, about
/// several of them, is noted in its record.
pub fn resume(log: Suspended) -> Token {
    match log {
        Suspended::Off => Token(TokenKind::Off),
        Suspended::Record(mut rec) => STATE.with(|s| {
            let mut s = s.borrow_mut();
            rec.decisions.append(&mut s.pending);
            s.open = Some(*rec);
            s.depth = 0;
            Token(TokenKind::Record)
        }),
        Suspended::Nested(i) => STATE.with(|s| {
            s.borrow_mut().depth += 1;
            Token(TokenKind::Nested(i))
        }),
    }
}

/// A new game begins: what a game that ended in a panic left open is dropped.
pub fn new_game() {
    if !enabled() {
        return;
    }
    STATE.with(|s| {
        let mut s = s.borrow_mut();
        if s.open.is_none() {
            s.batch = None;
            s.followup = None;
            s.performed = false;
            s.unperformed.clear();
            s.nested_batch = None;
            s.instead_of = None;
            s.pending.clear();
            s.logged_batches.clear();
            s.batch_objects.clear();
        }
    });
}

/// What [`batch_begin`] opened.
pub enum BatchMark {
    /// A batch of its own: the enclosing batch and followup.
    Top(Option<u64>, Option<u64>),
    /// A batch inside a record (a replacement's own instruction): the enclosing one.
    Nested(Option<u64>),
}

fn prev_is_top_level(m: &BatchMark) -> bool {
    matches!(m, BatchMark::Top(None, None))
}

/// A simultaneous batch begins (`Game::move_objects`, `Game::deal_damage_batch`,
/// `Game::create_tokens`).
pub fn batch_begin() -> Option<BatchMark> {
    if !enabled() {
        return None;
    }
    STATE.with(|s| {
        let mut s = s.borrow_mut();
        let id = next_batch_id();
        if s.open.is_some() {
            return Some(BatchMark::Nested(s.nested_batch.replace(id)));
        }
        let prev = BatchMark::Top(s.batch.replace(id), s.followup);
        if s.followup.is_none() {
            s.pending.clear();
            if prev_is_top_level(&prev) {
                s.batch_objects.clear();
            }
        }
        Some(prev)
    })
}

/// The batch's events have been offered; what follows (until [`followup_end`]) follows
/// from it.
pub fn batch_end(prev: &Option<BatchMark>) -> Option<Option<u64>> {
    let prev = prev.as_ref()?;
    STATE.with(|s| {
        let mut s = s.borrow_mut();
        let prev_batch = match prev {
            BatchMark::Nested(outer) => {
                s.nested_batch = *outer;
                return None;
            }
            BatchMark::Top(b, _) => *b,
        };
        let id = s.batch;
        s.batch = prev_batch;
        if s.followup.is_none() {
            s.pending.clear();
        }
        // An enclosing followup stays the one (the batch is then part of it).
        let outer = s.followup;
        if outer.is_none() {
            s.followup = id;
            s.performed = false;
            s.unperformed.clear();
        } else {
            s.unperformed.extend(id);
        }
        Some(outer)
    })
}

/// The batch [`batch_end`] closed (`log`) has performed its own events: what follows from
/// it now happens after them.
pub fn batch_performed(log: &Option<Option<u64>>) {
    match log {
        Some(None) => STATE.with(|s| s.borrow_mut().performed = true),
        Some(Some(_)) => STATE.with(|s| {
            s.borrow_mut().unperformed.pop();
        }),
        None => {}
    }
}

/// The event being replaced: its record's `seq`.
pub fn open_record() -> Option<u64> {
    if !enabled() {
        return None;
    }
    STATE.with(|s| s.borrow().open.as_ref().map(|r| r.seq))
}

/// From now on, what's logged is done instead of the event of the record `of`
/// ([`Record::instead_of`]). Returns what it was before.
pub fn instead_of(of: Option<u64>) -> Option<u64> {
    if !enabled() {
        return None;
    }
    STATE.with(|s| std::mem::replace(&mut s.borrow_mut().instead_of, of))
}

/// The record whose event what's being done now is done instead of ([`instead_of`]).
pub fn doing_instead_of() -> Option<u64> {
    if !enabled() {
        return None;
    }
    STATE.with(|s| s.borrow().instead_of)
}

/// The instructions replacement effects left for after an event are about to run: when
/// the event was a top-level one outside any batch (see `pending_post`), what they do
/// follows from it until [`followup_end`].
pub fn post_begin() -> Option<Option<u64>> {
    if !enabled() {
        return None;
    }
    STATE.with(|s| {
        let mut s = s.borrow_mut();
        let b = s.pending_post.take()?;
        if s.followup.is_some() || s.batch.is_some() || s.open.is_some() {
            return None;
        }
        s.followup = Some(b);
        s.performed = true;
        Some(None)
    })
}

/// The events following from a batch have happened: the game afterwards is logged as a
/// record of entry "after" (its `followup` is the batch).
pub fn followup_end(g: &Game, outer: Option<Option<u64>>) {
    let Some(outer) = outer else {
        return;
    };
    // What the batch's replacements left for after it waits for the rest of the instruction it
    // belongs to ("each player", `Game::batch_hold`): it follows from the batch as it runs.
    if outer.is_none() && g.batch_hold > 0 && g.post_replacement_effects.len() > g.rider_floor {
        STATE.with(|s| {
            let mut s = s.borrow_mut();
            s.pending_post = s.followup.take();
        });
        return;
    }
    let done = STATE.with(|s| {
        let mut s = s.borrow_mut();
        let cur = s.followup;
        s.followup = outer;
        if outer.is_none() {
            let logged = cur.is_some_and(|c| s.logged_batches.contains(&c));
            s.logged_batches.clear();
            let objs = std::mem::take(&mut s.batch_objects);
            cur.filter(|_| logged).map(|c| (c, s.label.clone(), objs))
        } else {
            None
        }
    });
    if let Some((batch, label, objs)) = done {
        // Each object the batch's events named, and every object it became since.
        let mut renamed = Vec::new();
        for o in objs {
            let mut x = ObjectId(o);
            let mut steps = 0;
            while let Some(n) = g.objects.get(x.0 as usize).and_then(|ob| ob.next) {
                renamed.push((o, n.0));
                x = n;
                steps += 1;
                if steps > 64 {
                    break;
                }
            }
        }
        let rec = Record {
            renamed,
            label: label.unwrap_or_else(thread_label),
            followup: Some(batch),
            entry: "after".into(),
            state: state_snap(g, None),
            ..Default::default()
        };
        emit(rec);
    }
}

/// An event is offered to the pipeline.
pub fn begin(g: &mut Game, ev: &ReplEvent, entry: &str) -> Token {
    if !enabled() {
        return Token(TokenKind::Off);
    }
    let nested = STATE.with(|s| {
        let mut s = s.borrow_mut();
        for o in ev_objects(ev) {
            if !s.batch_objects.contains(&o.0) {
                s.batch_objects.push(o.0);
            }
        }
        if s.open.is_some() {
            s.depth += 1;
            let depth = s.depth;
            let batch = s.nested_batch;
            let open = s.open.as_mut().unwrap();
            open.nested.push(NestedSnap {
                batch,
                depth,
                event: ev_snap(g, ev),
                results: vec![],
            });
            Some(open.nested.len() - 1)
        } else {
            None
        }
    });
    if let Some(i) = nested {
        return Token(TokenKind::Nested(i));
    }
    // Within a batch (or what follows from it) one of whose events was logged, every event
    // is: an effect used up meanwhile mustn't hide the rest of it.
    let in_batch = STATE.with(|s| {
        let s = s.borrow();
        [s.batch, s.followup]
            .into_iter()
            .flatten()
            .any(|b| s.logged_batches.contains(&b))
    });
    // A permanent entering may bring its own replacement effects ("as this enters"), also for
    // what moves at the same time as it (a land leaving as Lotus Vale enters, offered first,
    // can't be sacrificed for it, CR 614.13a).
    let entering =
        !g.entering.is_empty() || matches!(ev, ReplEvent::Move(m) if m.to == Zone::Battlefield);
    if !in_batch
        && !entering
        && g.statics.replacements.is_empty()
        && g.replacements.is_empty()
        && g.statics.restrictions.is_empty()
        && g.rule_effects.is_empty()
    {
        return Token(TokenKind::Off);
    }
    if g.dirty {
        g.recompute();
    }
    let entering = match ev {
        ReplEvent::Move(m)
            if m.to == Zone::Battlefield && g.obj(m.obj).zone != Zone::Battlefield =>
        {
            let id = m.obj;
            let (mut o, defs, ctl) = g.with_hypothetical_entry(m, |g| {
                let mut o = obj_snap(g, id);
                o.texts = g
                    .obj(id)
                    .chars
                    .abilities
                    .iter()
                    .map(|a| a.text.clone())
                    .collect();
                let ctl = g.entering_controller(m);
                let mut defs = Vec::new();
                o.repls = g
                    .obj(id)
                    .chars
                    .abilities
                    .iter()
                    .filter_map(|a| match &a.kind {
                        crate::ability::AbilityKind::Static(s) => match &s.effect {
                            crate::ability::StaticEffect::Replacement(d) => {
                                defs.push(d.clone());
                                Some(ReplSnap {
                                    uid: a.uid,
                                    text: a.text.clone(),
                                    def: serde_json::to_value(d).unwrap_or_default(),
                                    conditional: s.condition.is_some(),
                                    amount: None,
                                    cond: None,
                                })
                            }
                            _ => None,
                        },
                        _ => None,
                    })
                    .collect();
                (o, defs, ctl)
            });
            // Amounts are computed as the pipeline computes them: in the game as it is,
            // not with the permanent already there (a card counting the cards in its own
            // graveyard counts itself, Golgari Grave-Troll's ruling; Ambitious
            // Dragonborn's isn't counted by a creature counting creatures).
            if g.dirty {
                g.recompute();
            }
            for (r, d) in o.repls.iter_mut().zip(&defs) {
                r.amount = enter_amount(g, d, id, ctl, ev);
                r.cond = enter_if_holds(g, d, ctl, ev);
            }
            Some(o)
        }
        _ => None,
    };
    let mut rec = Record {
        entry: entry.into(),
        state: state_snap(g, Some(ev)),
        statics: g
            .statics
            .replacements
            .iter()
            .map(|(s, c, ts, a, d)| StaticSnap {
                amount: enter_amount(g, d, *s, *c, ev),
                conditional: matches!(&a.kind,
                    crate::ability::AbilityKind::Static(st) if st.condition.is_some()),
                condition: match &a.kind {
                    crate::ability::AbilityKind::Static(st) => st
                        .condition
                        .as_ref()
                        .and_then(|c| serde_json::to_value(c).ok()),
                    _ => None,
                },
                source: s.0,
                source_name: g.obj(*s).chars.name.to_string(),
                controller: c.0,
                timestamp: *ts,
                uid: a.uid,
                text: a.text.clone(),
                def: serde_json::to_value(d).unwrap_or_default(),
            })
            .collect(),
        instances: g
            .replacements
            .iter()
            .map(|r| InstanceSnap {
                id: r.id,
                source: r.source.map(|s| s.0),
                source_name: r
                    .source
                    .map(|s| g.obj(s).chars.name.to_string())
                    .unwrap_or_default(),
                controller: r.controller.0,
                timestamp: r.timestamp,
                def: serde_json::to_value(&r.def).unwrap_or_default(),
                uses: r.uses,
                objects: r.objects.as_ref().map(|v| v.iter().map(|o| o.0).collect()),
                remaining: r.remaining,
            })
            .collect(),
        restrictions: g
            .statics
            .restrictions
            .iter()
            .map(|(s, c, r)| RestrictionSnap {
                kind: "static".into(),
                objects: None,
                source: Some(s.0),
                source_name: g.obj(*s).chars.name.to_string(),
                controller: c.0,
                restriction: serde_json::to_value(r).unwrap_or_default(),
            })
            .chain(g.rule_effects.iter().map(|e| {
                RestrictionSnap {
                    kind: "rule".into(),
                    objects: e.objects.as_ref().map(|v| v.iter().map(|o| o.0).collect()),
                    source: e.source.map(|s| s.0),
                    source_name: e
                        .source
                        .map(|s| g.obj(s).chars.name.to_string())
                        .unwrap_or_default(),
                    controller: e.controller.0,
                    restriction: serde_json::to_value(&e.restriction).unwrap_or_default(),
                }
            }))
            .collect(),
        customs: g
            .statics
            .customs
            .iter()
            .map(|(s, c, n)| CustomSnap {
                source: s.0,
                source_name: g.obj(*s).chars.name.to_string(),
                controller: c.0,
                name: n.to_string(),
            })
            .collect(),
        event: ev_snap(g, ev),
        entering,
        ..Default::default()
    };
    // A permanent that may enter as a copy of a card in a graveyard or in exile (Body
    // Double, Echoing Deeps, The Mimeoplasm): those cards, with their own replacement
    // abilities (what a copy of one has, CR 707.2, 614.12).
    let copies = rec.entering.as_ref().is_some_and(|e| {
        e.repls.iter().any(|r| {
            r.def.get("action").is_some_and(|a| {
                a.get("EnterAsCopy").is_some()
                    || a.pointer("/AsEnters/Procedure/EnterAsCopyOfOneExiled")
                        .is_some()
            })
        })
    });
    if copies {
        let cards: Vec<ObjectId> = g
            .players
            .iter()
            .flat_map(|p| p.graveyard.iter().copied())
            .chain(g.exile.iter().copied())
            .collect();
        for c in cards {
            if rec.state.objects.iter().any(|o| o.id == c.0) {
                continue;
            }
            let mut o = obj_snap(g, c);
            o.repls = own_repls(g, c);
            rec.state.objects.push(o);
        }
    }
    STATE.with(|s| {
        let mut s = s.borrow_mut();
        rec.seq = s.next_seq;
        s.next_seq += 1;
        rec.batch = s.batch;
        rec.followup = s.followup;
        rec.pre = s.followup.is_some() && !s.performed;
        rec.paid_for = s.unperformed.last().copied();
        rec.label = s.label.clone().unwrap_or_else(thread_label);
        rec.instead_of = s.instead_of;
        rec.decisions = std::mem::take(&mut s.pending);
        if rec.followup.is_none() {
            s.pending_post = None;
        }
        s.depth = 0;
        s.nested_batch = None;
        for b in [rec.batch, rec.followup].into_iter().flatten() {
            if !s.logged_batches.contains(&b) {
                s.logged_batches.push(b);
            }
        }
        s.open = Some(rec);
    });
    Token(TokenKind::Record)
}

/// The pipeline is done with the event [`begin`] opened: `out` happen.
pub fn end(g: &Game, mut tok: Token, out: &[ReplEvent]) {
    let kind = std::mem::replace(&mut tok.0, TokenKind::Off);
    match kind {
        TokenKind::Off => {}
        TokenKind::Nested(i) => STATE.with(|s| {
            let mut s = s.borrow_mut();
            s.depth = s.depth.saturating_sub(1);
            if let Some(n) = s.open.as_mut().and_then(|r| r.nested.get_mut(i)) {
                n.results = result_snaps(g, out);
            }
        }),
        TokenKind::Record => {
            let rec = STATE.with(|s| s.borrow_mut().open.take());
            if let Some(mut rec) = rec {
                rec.results = result_snaps(g, out);
                // Instructions its replacement left for after it: they follow from it.
                if rec.batch.is_none()
                    && rec.followup.is_none()
                    && g.post_replacement_effects.len() > g.rider_floor
                {
                    let b = next_batch_id();
                    rec.batch = Some(b);
                    STATE.with(|s| {
                        let mut s = s.borrow_mut();
                        s.pending_post = Some(b);
                        s.logged_batches.push(b);
                    });
                }
                let winners: Vec<PlayerId> = match &g.result {
                    Some(crate::game::GameResult::Win(w)) => w.clone(),
                    _ => vec![],
                };
                for (p, before) in g.players.iter().zip(&rec.state.players) {
                    if (p.has_won || winners.contains(&p.id)) && !before.won {
                        rec.won.push(p.id.0);
                    }
                    if p.has_lost && !before.lost {
                        rec.lost.push(p.id.0);
                    }
                }
                emit(rec);
            }
        }
    }
}

/// One step of the pipeline chose `picked` among `cands` (asked: the player chose).
pub fn step(
    g: &Game,
    ev: &ReplEvent,
    cands: Vec<CandSnap>,
    chooser: PlayerId,
    picked: usize,
    asked: bool,
    no_return: Option<NoReturn>,
) {
    note_step(StepSnap {
        event: ev_snap(g, ev),
        cands,
        chooser: chooser.0,
        picked,
        asked,
        no_return,
        ..Default::default()
    });
}

/// An instruction to draw `n` cards, followed while the open record's event is replaced, is
/// replaced itself by an effect on as many draws ("If an opponent would draw two or more
/// cards", CR 121.2a), `picked` among `cands`: a step of that record. (If none is open, the
/// log has only the draws that come of it.)
pub(crate) fn draws_replaced(
    player: PlayerId,
    n: u32,
    cands: Vec<CandSnap>,
    picked: usize,
    asked: bool,
) {
    note_step(StepSnap {
        event: EvSnap::Action {
            kind: "DrawCards".into(),
            player: player.0,
            object: None,
            amount: n,
        },
        cands,
        chooser: player.0,
        picked,
        asked,
        ..Default::default()
    });
}

/// Notes a step in the open record, or among those held for the next ([`hold_steps`]).
fn note_step(mut step: StepSnap) {
    STATE.with(|s| {
        let s = &mut *s.borrow_mut();
        step.depth = s.depth;
        if let Some(steps) = s.open.as_mut().map(|r| &mut r.steps).or(s.held.as_mut()) {
            steps.push(step);
        }
    });
}

/// An effect's key as the log has it ([`CandSnap::key`]).
pub(crate) fn key_name(key: crate::replacement::ReplKey) -> String {
    use crate::replacement::ReplKey;
    match key {
        ReplKey::Static(o, u) => format!("static:{}:{u}", o.0),
        ReplKey::Instance(i) => format!("instance:{i}"),
        ReplKey::Player(p, u) => format!("player:{}:{u}", p.0),
    }
}

/// The steps that follow are the first steps of an event that isn't opened yet
/// (`Game::replace_entering_controller`): kept for [`held_steps`], unless a record is open
/// (they're then noted in it as they come).
pub fn hold_steps() {
    if enabled() {
        STATE.with(|s| {
            let mut s = s.borrow_mut();
            s.held = s.open.is_none().then(Vec::new);
        });
    }
}

/// The steps kept since [`hold_steps`], to note with [`earlier_steps`] once their event is
/// opened.
pub fn held_steps() -> Vec<StepSnap> {
    if !enabled() {
        return vec![];
    }
    STATE.with(|s| s.borrow_mut().held.take().unwrap_or_default())
}

/// Steps of the event [`begin`] just opened that were made before it ([`hold_steps`]).
pub fn earlier_steps(steps: Vec<StepSnap>) {
    if steps.is_empty() {
        return;
    }
    STATE.with(|s| {
        if let Some(r) = s.borrow_mut().open.as_mut() {
            r.steps.extend(steps);
        }
    });
}

/// The effect the last step picked, one the rules give the entering permanent
/// ([`CandSnap::def`]), does what its player chose: `def` (a Saga with read ahead's lore
/// counters, CR 702.155b).
pub fn picked_def(def: &crate::ability::ReplacementDef) {
    if !enabled() {
        return;
    }
    STATE.with(|s| {
        let mut s = s.borrow_mut();
        let step = s.open.as_mut().and_then(|r| r.steps.last_mut());
        if let Some(c) = step.and_then(|st| st.cands.get_mut(st.picked)) {
            c.def = serde_json::to_value(def).ok();
        }
    });
}

/// `effects` aren't applied to `ev`, damage of the event whose record `log` is
/// ([`Record::too_late`]).
pub fn too_late(log: &mut Suspended, ev: EvSnap, effects: impl Iterator<Item = CandSnap>) {
    if let Suspended::Record(rec) = log {
        rec.too_late.extend(effects.map(|effect| TooLate {
            effect,
            event: ev.clone(),
        }));
    }
}

/// The effect the last step picked replaces every loss of life of `players` in the event the
/// open record's is part of ([`Record::losses_replaced`]).
pub fn losses_replaced(players: &[PlayerId]) {
    if !enabled() {
        return;
    }
    STATE.with(|s| {
        if let Some(r) = s.borrow_mut().open.as_mut() {
            r.losses_replaced = players.iter().map(|p| p.0).collect();
        }
    });
}

/// The optional effect the last step picked was declined.
pub fn declined() {
    last_step(|st| st.declined = true);
}

/// The effect the last step picked had been chosen before ([`StepSnap::chosen_before`]).
pub fn chosen_before() {
    last_step(|st| st.chosen_before = true);
}

/// Changes the last step noted, if the log is on.
fn last_step(f: impl FnOnce(&mut StepSnap)) {
    if !enabled() {
        return;
    }
    STATE.with(|s| {
        let s = &mut *s.borrow_mut();
        let steps = s.open.as_mut().map(|r| &mut r.steps).or(s.held.as_mut());
        if let Some(st) = steps.and_then(|v| v.last_mut()) {
            f(st);
        }
    });
}

/// A player made a decision (noted while a record or a batch is open).
pub fn decision(player: PlayerId, d: &Decision, a: &Answer) {
    if !enabled() {
        return;
    }
    STATE.with(|s| {
        let mut s = s.borrow_mut();
        s.last_logged = false;
        if s.open.is_none() && s.batch.is_none() && s.followup.is_none() {
            return;
        }
        s.last_logged = true;
        let snap = DecisionSnap {
            player: player.0,
            decision: serde_json::to_value(d).unwrap_or_default(),
            answer: serde_json::to_value(a).unwrap_or_default(),
            resolved: None,
        };
        match s.open.as_mut() {
            Some(r) => r.decisions.push(snap),
            None => s.pending.push(snap),
        }
    });
}

/// What the engine made of the answer to the decision just noted (`DecisionSnap::resolved`).
pub fn resolved_answer(a: Answer) {
    if !enabled() {
        return;
    }
    STATE.with(|s| {
        let mut s = s.borrow_mut();
        if !std::mem::take(&mut s.last_logged) {
            return;
        }
        let last = match s.open.as_mut() {
            Some(r) => r.decisions.last_mut(),
            None => s.pending.last_mut(),
        };
        if let Some(d) = last {
            if d.resolved.is_none() {
                d.resolved = serde_json::to_value(&a).ok();
            }
        }
    });
}

// ---------------------------------------------------------------------------
// Snapshots
// ---------------------------------------------------------------------------

pub fn zone_name(z: Zone) -> String {
    match z {
        Zone::Library(_) => "library",
        Zone::Hand(_) => "hand",
        Zone::Battlefield => "battlefield",
        Zone::Graveyard(_) => "graveyard",
        Zone::Stack => "stack",
        Zone::Exile => "exile",
        Zone::Command => "command",
        Zone::Ante => "ante",
        Zone::Outside(_) => "outside",
        Zone::Nowhere => "nowhere",
    }
    .into()
}

fn lower<T: std::fmt::Debug>(t: T) -> String {
    format!("{t:?}").to_lowercase()
}

pub fn obj_snap(g: &Game, id: ObjectId) -> ObjSnap {
    let o = g.obj(id);
    let c = &o.chars;
    let keywords = [
        crate::keywords::KeywordKind::Infect,
        crate::keywords::KeywordKind::Wither,
        crate::keywords::KeywordKind::Lifelink,
        crate::keywords::KeywordKind::Indestructible,
        crate::keywords::KeywordKind::Deathtouch,
        crate::keywords::KeywordKind::Toxic,
        crate::keywords::KeywordKind::Changeling,
        crate::keywords::KeywordKind::Reconfigure,
    ]
    .into_iter()
    .filter(|k| o.has_keyword(*k))
    .map(lower)
    .collect();
    ObjSnap {
        id: id.0,
        name: c.name.to_string(),
        owner: o.owner.0,
        controller: o.controller.0,
        control_effect: o.zone == Zone::Battlefield && o.controller != o.base_controller,
        zone: zone_name(o.zone),
        gone: o.next.is_some() || o.phased_out,
        token: matches!(o.kind, crate::object::ObjKind::Token),
        types: c.card_types.iter().map(lower).collect(),
        subtypes: c.subtypes.iter().map(|s| s.to_string()).collect(),
        every_creature_type: crate::kw::changeling::every_creature_type(c),
        colors: c.colors.iter().map(lower).collect(),
        keywords,
        toxic: crate::keyword_impls::total_toxic_value(g, id),
        power: c.power,
        toughness: c.toughness,
        tapped: o.tapped,
        damage: o.damage,
        counters: o
            .counters
            .iter()
            .map(|(k, n)| (k.to_string(), *n))
            .collect(),
        in_combat: g.combat.as_ref().is_some_and(|c| {
            c.attackers.iter().any(|a| a.id == id) || c.blockers.iter().any(|b| b.id == id)
        }),
        timestamp: o.timestamp,
        face_down: o.face_down,
        cast: o.cast.is_some(),
        attached_to: match o.attached_to {
            Some(Entity::Object(x)) => Some(x.0),
            _ => None,
        },
        merged: !o.merged_with.is_empty(),
        copy: matches!(
            o.kind,
            crate::object::ObjKind::CardCopy | crate::object::ObjKind::SpellCopy
        ),
        taken: o.zone == Zone::Stack && o.controller != o.base_controller,
        can_transform: o.zone == Zone::Battlefield && crate::transform_rules::can_transform(g, id),
        texts: vec![],
        repls: vec![],
    }
}

fn state_snap(g: &Game, ev: Option<&ReplEvent>) -> StateSnap {
    let mut ids: Vec<ObjectId> = g.battlefield.clone();
    let mut add = |id: ObjectId| {
        if (id.0 as usize) < g.objects.len() && !ids.contains(&id) {
            ids.push(id);
        }
    };
    for p in &g.players {
        for c in p.library.iter().rev().take(10) {
            add(*c);
        }
        for c in &p.hand {
            add(*c);
        }
    }
    for s in &g.statics.replacements {
        add(s.0);
    }
    for r in &g.replacements {
        if let Some(s) = r.source {
            add(s);
        }
    }
    for s in &g.statics.restrictions {
        add(s.0);
    }
    for id in ev.map(ev_objects).unwrap_or_default() {
        add(id);
    }
    // A player about to lose: their graveyard too (Lich's Mirror's replacement moves it).
    if let Some(ReplEvent::LoseGame { player }) = ev {
        for c in &g.player(*player).graveyard {
            add(*c);
        }
    }
    StateSnap {
        shared_life: g.config.variant == crate::game::Variant::TwoHeadedGiant,
        limited_range: g.config.range_of_influence.is_some() || !g.config.player_ranges.is_empty(),
        turn: g.turn.number,
        active: g.turn.active.0,
        step: format!("{:?}", g.turn.step),
        players: g
            .players
            .iter()
            .map(|p| PlayerSnap {
                id: p.id.0,
                life: p.life,
                counters: p
                    .counters
                    .iter()
                    .map(|(k, n)| (k.to_string(), *n))
                    .collect(),
                // `Player::library` is bottom first.
                library: p.library.iter().rev().map(|o| o.0).collect(),
                drawn_in_draw_step: u32::from(
                    g.turn.step == crate::turn::Step::Draw
                        && !crate::draw_rules::next_draw_is_first_in_draw_step(g, p.id)
                        && g.active_players().contains(&p.id),
                ),
                lost: p.has_lost,
                won: p.has_won,
                cant_win: g.cant_win_game(p.id),
                damage_as_infect: crate::game_rules::damage_as_though_infect(g, p.id),
            })
            .collect(),
        objects: ids.into_iter().map(|id| obj_snap(g, id)).collect(),
    }
}

fn ev_objects(ev: &ReplEvent) -> Vec<ObjectId> {
    match ev {
        ReplEvent::Move(m) => [Some(m.obj), m.etb.copy_of, m.source]
            .into_iter()
            .flatten()
            .collect(),
        ReplEvent::Damage { source, target, .. } => [Some(*source), target.object()]
            .into_iter()
            .flatten()
            .collect(),
        ReplEvent::AddCounters { target, source, .. } => {
            [target.object(), *source].into_iter().flatten().collect()
        }
        ReplEvent::AddCountersTogether { target, parts, .. } => (target.object().into_iter())
            .chain(parts.iter().filter_map(|p| p.0.source))
            .collect(),
        ReplEvent::CreateTokens { source, spec, .. } => {
            [*source, spec.copy_of].into_iter().flatten().collect()
        }
        ReplEvent::Destroy { obj, source, .. } => {
            [Some(*obj), *source].into_iter().flatten().collect()
        }
        ReplEvent::Action { object, .. } => object.iter().copied().collect(),
        _ => vec![],
    }
}

fn result_snaps(g: &Game, out: &[ReplEvent]) -> Vec<EvSnap> {
    out.iter().map(|e| ev_snap(g, e)).collect()
}

pub fn ev_snap(g: &Game, ev: &ReplEvent) -> EvSnap {
    let live = |o: ObjectId| (o.0 as usize) < g.objects.len();
    match ev {
        ReplEvent::Move(m) => EvSnap::Move {
            obj: m.obj.0,
            from: if live(m.obj) {
                zone_name(g.obj(m.obj).zone)
            } else {
                String::new()
            },
            to: zone_name(m.to),
            cause: format!("{:?}", m.cause),
            by: m.by.map(|p| p.0),
            source: m.source.map(|s| s.0),
            tapped: m.etb.tapped,
            counters: m
                .etb
                .counters
                .iter()
                .map(|(k, n)| (k.to_string(), *n))
                .chain(
                    m.etb
                        .counters_by
                        .iter()
                        .map(|(k, n, _)| (k.to_string(), *n)),
                )
                .fold(BTreeMap::new(), |mut acc, (k, n)| {
                    *acc.entry(k).or_insert(0) += n;
                    acc
                }),
            // (Who'll control a permanent spell another player gained control of: that
            // player, CR 110.2b.)
            controller: m.etb.controller.map(|p| match m.to {
                Zone::Battlefield => g.entering_controller(m).0,
                _ => p.0,
            }),
            copy_of: m.etb.copy_of.map(|o| o.0),
            transformed: m.etb.transformed,
            face_down: m.etb.face_down.is_some(),
            cast: m.etb.cast.is_some(),
            attacking: m.etb.attacking.is_some(),
            attached_to: match m.etb.attach_to {
                Some(Entity::Object(to)) => Some(to.0),
                _ => None,
            },
        },
        ReplEvent::Damage {
            source,
            target,
            amount,
            combat,
        } => EvSnap::Damage {
            source: source.0,
            target: (*target).into(),
            amount: *amount,
            combat: *combat,
            preventable: !crate::prevention::damage_event_cant_be_prevented(
                g, *source, *target, *combat,
            ),
        },
        ReplEvent::Draw { player } => EvSnap::Draw { player: player.0 },
        ReplEvent::GainLife { player, amount } => EvSnap::GainLife {
            player: player.0,
            amount: *amount,
        },
        ReplEvent::LoseLife {
            player,
            amount,
            from_damage,
        } => EvSnap::LoseLife {
            player: player.0,
            amount: *amount,
            from_damage: *from_damage,
            paid: PAYING.get(),
        },
        ReplEvent::AddCounters {
            target,
            kind,
            n,
            by,
            origin,
            ..
        } => EvSnap::AddCounters {
            target: (*target).into(),
            kind: kind.to_string(),
            n: *n,
            origin: format!("{origin:?}"),
            by: by.map(|p| p.0),
        },
        ReplEvent::AddCountersTogether {
            target,
            kind,
            parts,
        } => EvSnap::AddCountersTogether {
            target: (*target).into(),
            kind: kind.to_string(),
            parts: parts
                .iter()
                .map(|(how, n)| (how.by.map(|p| p.0), *n, format!("{:?}", how.origin)))
                .collect(),
        },
        ReplEvent::CreateTokens {
            controller,
            spec,
            count,
            by_effect,
            ..
        } => EvSnap::CreateTokens {
            by_effect: *by_effect,
            controller: controller.0,
            count: *count,
            name: spec.chars.name.to_string(),
            types: spec.chars.card_types.iter().map(lower).collect(),
            tapped: spec.tapped,
            copy_of: spec.copy_of.map(|o| o.0),
        },
        ReplEvent::Destroy { obj, source, by } => EvSnap::Destroy {
            obj: obj.0,
            source: source.map(|s| s.0),
            by: by.map(|p| p.0),
            cant_regenerate: {
                let keys = g.regeneration_keys();
                (g.is_live(*obj)
                    && g.restricted_obj(*obj, |r| match r {
                        crate::ability::Restriction::CantBeRegenerated(f) => Some(f),
                        _ => None,
                    }))
                    || (!keys.is_empty()
                        && g.repl_context
                            .last()
                            .is_some_and(|c| keys.iter().all(|k| c.contains(k))))
            },
        },
        ReplEvent::LoseGame { player } => EvSnap::LoseGame { player: player.0 },
        ReplEvent::Action {
            kind,
            player,
            object,
            amount,
        } => EvSnap::Action {
            kind: format!("{kind:?}"),
            player: player.0,
            object: object.map(|o| o.0),
            amount: *amount,
        },
    }
}
