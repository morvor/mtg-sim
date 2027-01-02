//! Applying CR 614–616 to events.
//!
//! The run takes a list of *steps*; each step is a set of events that would happen at
//! the same time. For each step:
//!
//! 1. Each event is offered to the replacement and prevention effects (CR 616.1): the
//!    events are taken in APNAP order of the player who makes their choices (101.4,
//!    616.1); for each, the applicable effects are found, narrowed by 616.1g and
//!    616.1a–d, and one is chosen (a recorded decision when there are several) and
//!    applied; this repeats with the effects that are now applicable (616.1f, 616.2),
//!    each effect applying at most once to an event and the events that replace it
//!    (614.5). Damage from several sources, or to several recipients, that an effect's text
//!    treats as one event (700.1) is chosen for and changed together: see
//!    [`Engine::apply_to_damage`] and README reading 32.
//! 2. An effect either modifies the event (it stays in the loop) or replaces it with a
//!    sequence of new events, which inherit the set of effects already applied (614.5).
//!    They are part of the same step ("A modified event occurs instead", 614.6) and join
//!    its other events in the loop, up to the first card draw: draws, and what the
//!    sequence has after them, follow the step (121.7).
//! 3. Applying an effect to an entering permanent only settles what will be done (a cost,
//!    the objects it moves as it enters). That is done once every event of the step has been
//!    through the loop, all of it together, before the permanents enter (README reading 12).
//! 4. The results of the damage that will be dealt (120.3, 120.4c) go through the loop
//!    after the rest; then the losses of life of a player with an effect that asks what the
//!    step makes of their life total ([`Pattern::LifeReduced`]); and last "your life total
//!    becomes N", which counts all of it (README reading 25). The events that end it
//!    unreplaced happen together (one output group, zone changes last), then what follows
//!    them (draws, "then", 615.5), as steps of their own.
//!
//! The effects of static abilities (and "can't" effects) that apply to a step are those
//! whose sources were there as the step was proposed (614.4); see [`Frame`].

use crate::decision::*;
use crate::effect::*;
use crate::event::*;
use crate::model::*;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet, VecDeque};
use std::rc::Rc;

/// The input of a run (also its JSON format).
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Input {
    pub state: GameState,
    pub effects: Vec<Effect>,
    pub restrictions: Vec<Restriction>,
    /// Steps in order; the events of one step would happen at the same time.
    pub steps: Vec<Vec<Event>>,
    pub policy: Policy,
}

/// One application of an effect to an event.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Application {
    pub effect: EffectId,
    /// The 616.1 step it was chosen under.
    pub rule: String,
    /// The event as it was before the effect applied.
    pub event: Event,
    /// What happened: "modified", "replaced", "prevented", "no effect".
    pub result: String,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Ignored {
    pub event: Event,
    pub reason: String,
}

/// A prevention effect preventing damage in one simultaneous step (CR 615.13: one
/// record per effect per step, for "whenever damage is prevented" triggers).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Prevented {
    pub effect: EffectId,
    pub amount: u32,
    pub recipients: Vec<Target>,
}

/// Something a "skip ... then ..." effect (CR 614.10b) schedules for the next
/// occurrence that isn't skipped.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Scheduled {
    pub skipped: Event,
    pub events: Vec<Event>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Outcome {
    /// The events that happened, in order; each group happened at the same time.
    pub groups: Vec<Vec<Event>>,
    pub decisions: Vec<Decision>,
    pub applications: Vec<Application>,
    pub ignored: Vec<Ignored>,
    pub prevented: Vec<Prevented>,
    pub scheduled: Vec<Scheduled>,
    /// The game is a draw: every player left lost at once (CR 104.4a), or the additional
    /// effects of prevention effects formed a loop nobody can stop (104.4b, 733.4).
    #[serde(default)]
    pub draw: bool,
    pub state: GameState,
    /// The effects afterwards (uses and shields updated).
    pub effects: Vec<Effect>,
}

impl Outcome {
    /// All events that happened, flattened.
    pub fn events(&self) -> Vec<&Event> {
        self.groups.iter().flatten().collect()
    }
    pub fn applied(&self) -> Vec<EffectId> {
        self.applications.iter().map(|a| a.effect).collect()
    }
}

/// Run the reference on an input.
pub fn run(input: &Input) -> Outcome {
    let restrictions = input.restrictions.iter().cloned().map(|r| Restriction {
        pattern: r.pattern.of_restriction(),
        ..r
    });
    let mut e = Engine {
        state: input.state.clone(),
        effects: input.effects.clone(),
        restrictions: restrictions.collect(),
        policy: &input.policy,
        next_answer: 0,
        out: Outcome::default(),
        entering: vec![],
        frames: vec![],
        lineages: 0,
        game_over: false,
        thens: vec![],
        gains: vec![],
        damage_life: vec![],
        split_off: vec![],
        side: vec![],
        owed: vec![],
        step_life: vec![],
        settled_losses: vec![],
        foreseen: None,
        barred: vec![],
        requiring: None,
    };
    for step in &input.steps {
        let tidied = step.iter().map(|ev| {
            let mut ev = ev.clone();
            ev.tidy();
            Pending::new(ev)
        });
        e.run_step(tidied.collect());
        e.barred.clear();
    }
    e.out.state = e.state;
    e.out.effects = e.effects;
    e.out
}

/// Run on a JSON [`Input`], returning a JSON [`Outcome`].
pub fn run_json(input: &str) -> Result<String, serde_json::Error> {
    let input: Input = serde_json::from_str(input)?;
    serde_json::to_string_pretty(&run(&input))
}

#[derive(Clone, Debug)]
struct Pending {
    ev: Event,
    /// Effects that already had their opportunity on this event or the event it
    /// replaced (CR 614.5).
    applied: BTreeSet<EffectId>,
    /// Steps to run after the step this event (or whatever replaced it) happens in.
    after: Vec<Vec<Pending>>,
    /// The life this "as enters" payment committed when it was chosen (CR 614.12b),
    /// released as the payment is made (or replaced).
    commits: Option<(PlayerId, i64)>,
    /// Which of its step's proposed events this one is, or comes from (see
    /// [`Frame::moved`]; 0: not in a step yet).
    lineage: usize,
    /// It is a result of damage, or replaces one: damage dealt instead of a result has
    /// results on which the effects already applied get no new opportunity (CR 614.5).
    of_result: bool,
    /// It is part of a damage event: damage, a result of damage, or what replaces either.
    of_damage: bool,
    /// What the effects applied to this entering permanent have players do (a cost, the
    /// objects moved as it enters, CR 614.13). Applying an effect only settles that it will
    /// be done: it's done once every event of the step has been worked out (README reading
    /// 12).
    costs: Vec<EntryCost>,
    /// "You may [have it happen]": the player asked as it would, and the object that has them
    /// choose.
    may: Option<(PlayerId, Option<ObjectId>)>,
    /// It is an additional effect of a prevention effect (CR 615.5), a new event.
    additional: bool,
    /// The additional effects it comes from, the last one first (see [`Link`]).
    chain: Option<Rc<Link>>,
    /// Damage: the effects its player chose to apply to it along with other damage, before
    /// any other effect on it (see [`Engine::others_first`]).
    settled: BTreeSet<EffectId>,
    /// How many copy effects have been applied to this entering permanent.
    copies: u32,
    /// The counters (`counters` and `counter_parts`) it would enter with but for those that go
    /// with the last of them, which another copy effect takes away (CR 707.9e; README reading
    /// 29). None: none go with it.
    without_copy: Option<EnterStatus>,
}

/// An additional effect of a prevention effect (CR 615.5) that led to others: the damage it
/// dealt was prevented by an effect with an additional effect, and so on. The chain is a loop
/// when the same thing would happen in the same game again.
#[derive(Debug)]
struct Link {
    before: Option<Rc<Link>>,
    /// How many links there are up to this one.
    length: usize,
    events: Vec<Event>,
    state: GameState,
    effects: Vec<Effect>,
    /// How many decisions had been made.
    decisions: usize,
}

/// A chain of additional effects this long that doesn't come back to the same game (its
/// damage grows, say) is taken for a loop.
const LONGEST_CHAIN: usize = 256;

#[derive(Clone, Debug)]
struct EntryCost {
    /// Done in this order.
    steps: Vec<Vec<Pending>>,
    /// "As this enters, ...": done only if the permanent enters. False: done instead of its
    /// entering ("sacrifice two untapped lands instead. If you do, ...").
    as_enters: bool,
}

impl Pending {
    fn new(ev: Event) -> Self {
        Pending {
            of_damage: matches!(ev, Event::Damage { .. }),
            ev,
            applied: BTreeSet::new(),
            after: vec![],
            commits: None,
            lineage: 0,
            of_result: false,
            costs: vec![],
            may: None,
            additional: false,
            chain: None,
            settled: BTreeSet::new(),
            copies: 0,
            without_copy: None,
        }
    }
    /// An event that replaces this one, or is a part of it.
    fn child(&self, ev: Event) -> Self {
        Pending {
            ev,
            applied: self.applied.clone(),
            after: vec![],
            commits: None,
            lineage: self.lineage,
            of_result: self.of_result,
            of_damage: self.of_damage,
            costs: vec![],
            may: None,
            additional: false,
            chain: self.chain.clone(),
            settled: BTreeSet::new(),
            copies: 0,
            without_copy: None,
        }
    }
    fn is_draw(&self) -> bool {
        matches!(self.ev, Event::Draw { .. })
    }

    /// A copy effect has this permanent enter as a copy of `src`. The counters that go with
    /// the copy effect applied before it aren't put on it after all (CR 707.9e; README
    /// reading 29); the others it enters with stay.
    fn enter_as_copy(&mut self, src: ObjectId, add_types: &[CardType]) {
        let Event::ZoneChange(z) = &mut self.ev else {
            return;
        };
        self.copies += 1;
        if let Some(without) = self.without_copy.take() {
            z.enter.counters = without.counters;
            z.enter.counter_parts = without.counter_parts;
        }
        z.enter.copy_of = Some(src);
        z.enter.copy_add_types = add_types.to_vec();
        z.enter.chars = None;
    }
}

/// What happens instead of an event: in the same step, and in the steps after it.
type Replacing = (Vec<Pending>, Vec<Vec<Pending>>);

enum Resolution {
    /// The event happens, as modified (an instruction: is carried out).
    Happens(Pending),
    /// The event doesn't happen. The first list happens instead, as a part of the same
    /// step (CR 614.6: "A modified event occurs instead"); the steps follow it.
    Replaced(Vec<Pending>, Vec<Vec<Pending>>),
    /// What an effect does to it depends on what this many of the step's next events turn
    /// into, so it is offered to the effects after them (see [`Engine::unsettled`]).
    After(usize, Pending),
}

enum Applied {
    Continue,
    /// Replaced by a sequence of steps.
    Replaced(Vec<Vec<Pending>>),
    Gone,
}

/// A simultaneous step being processed. The events that replace its events are part of
/// it (CR 614.6), and so are the costs its entering permanents pay, although those
/// happen first.
struct Frame {
    /// The game as the step was proposed. A static ability applies to all of the step's
    /// events if its source was there then, even if it leaves in the step, and to none
    /// of them if it arrives in it (CR 614.4).
    before: GameState,
    /// "The next time ..." effects this step uses up (CR 615.8: once, by everything they
    /// apply to in it).
    used: BTreeSet<EffectId>,
    /// What each prevention effect prevented in the step (CR 615.13).
    prevented: BTreeMap<EffectId, Prevented>,
    /// The objects changing zones in the step, with the proposed event ([`Pending::lineage`])
    /// that moves each: nothing else can move them in it (CR 400.6, 400.7).
    moved: BTreeMap<ObjectId, usize>,
    /// The objects the step's events still to be processed would move.
    to_move: BTreeSet<ObjectId>,
    /// Objects already chosen to change zones as a permanent enters (614.13a).
    chosen: BTreeSet<ObjectId>,
    /// Objects a player already chose to move for another instruction of the step ("sacrifice
    /// a permanent" twice): each can be moved only once (CR 400.6, 701.21a).
    picked: BTreeSet<ObjectId>,
    /// Objects whose counters are removed as a permanent enters: that removes them all, so
    /// another such effect of the step finds none (Thief of Blood's ruling).
    uncountered: BTreeSet<ObjectId>,
    /// Library cards an event of the step takes from the top of the library.
    taken: BTreeSet<ObjectId>,
    /// Life committed to "as enters" payments not yet made (614.12b).
    life_committed: BTreeMap<PlayerId, i64>,
}

impl Frame {
    fn new(state: &GameState) -> Frame {
        Frame {
            before: state.clone(),
            used: BTreeSet::new(),
            prevented: BTreeMap::new(),
            moved: BTreeMap::new(),
            to_move: BTreeSet::new(),
            chosen: BTreeSet::new(),
            picked: BTreeSet::new(),
            uncountered: BTreeSet::new(),
            taken: BTreeSet::new(),
            life_committed: BTreeMap::new(),
        }
    }
}

struct Engine<'a> {
    state: GameState,
    effects: Vec<Effect>,
    restrictions: Vec<Restriction>,
    policy: &'a Policy,
    next_answer: usize,
    out: Outcome,
    /// Objects in the middle of entering the battlefield (CR 614.13a, 614.13b).
    entering: Vec<ObjectId>,
    /// The step being processed (last); below it, the steps in which a cost is being paid
    /// that led to a step of its own.
    frames: Vec<Frame>,
    /// The last [`Pending::lineage`] given out.
    lineages: usize,
    /// A player won or lost: nothing more happens (CR 104.1).
    game_over: bool,
    /// The additional effects of prevention effects (CR 615.5) waiting for the rest of
    /// the step (innermost last), each for all the damage of the step it's about (see
    /// [`happens_once_for`]).
    thens: Vec<Vec<PendingThen>>,
    /// Life gained for each damage event a `prevent_each` effect prevents, to join the
    /// damage event (see [`gains_life`]).
    gains: Vec<Pending>,
    /// For each `run_events` running, what the damage event of its step does to the life
    /// totals, as far as it has been processed (CR 120.4d's example).
    damage_life: Vec<BTreeMap<PlayerId, i64>>,
    /// Events split off the event being resolved (the part of the damage a
    /// `redirect_next` leaves with its recipient), to join the step's queue.
    split_off: Vec<Pending>,
    /// What effects have happen instead of other damage of the step than the event being
    /// resolved, as [`Resolution::Replaced`] has it.
    side: Vec<Replacing>,
    /// What the entering permanents worked out so far need done before they enter.
    owed: Vec<Vec<Vec<Pending>>>,
    /// For each `run_events` running, what the events worked out so far do to the life totals
    /// (see [`Event::SetLife`] and [`Pattern::LifeReduced`]).
    step_life: Vec<BTreeMap<PlayerId, i64>>,
    /// For each `run_events` running, the life lost as it will happen, unless an effect that
    /// asks what becomes of the life total replaces all of it (see [`Engine::life_watched`]).
    settled_losses: Vec<Vec<Pending>>,
    /// The player whose losses are being worked out, and the life total the step leaves them
    /// with as things stand.
    foreseen: Option<(PlayerId, i64)>,
    /// Choices that kept a loop going, which their player can't make again (CR 733.3).
    barred: Vec<Decision>,
    /// The object whose effect is being applied, which requires the choices made for it (CR
    /// 800.4g).
    requiring: Option<ObjectId>,
}

/// The damage an additional effect of a prevention effect counts (CR 615.5, 615.12).
#[derive(Clone, Copy)]
struct DamageCount {
    /// What was prevented ("for each 1 damage prevented this way").
    prevented: u32,
    /// What would have been dealt as the effect was applied, whether or not it could be
    /// prevented ("prevent that damage and remove that many ... counters").
    all: u32,
}

/// See [`Engine::thens`].
struct PendingThen {
    effect: Effect,
    cx: Ctx,
    /// See [`happens_once_for`].
    about: (Option<Target>, Option<ObjectId>),
    at: Pending,
    total: DamageCount,
    /// The life it has a player gain was put into the damage event.
    gained: bool,
}

/// Which of the damage dealt at the same time a `prevent` effect has its additional effect
/// happen once for: the damage to one recipient, from one source, or (`None`) to all of them,
/// from all of them (README reading 26).
/// - From a resolved spell or ability ("the next time target creature would deal damage",
///   "the next 3 damage", "all damage ... this turn"): all of it, "the next instance of damage
///   from that source" (CR 615.8, 615.13), unless the additional effect is about the
///   recipient ("that creature").
/// - From a static ability ("if damage would be dealt to this creature"): the damage to one
///   recipient (Undergrowth Champion's ruling: "will apply once to all that damage"),
///   whether or not it can be prevented (CR 615.12a).
///
/// An additional effect about the source of damage to a player (`ObjExpr::EventObject`)
/// happens for each source.
fn happens_once_for(
    origin: &Origin,
    then: &[Template],
    source: ObjectId,
    recipient: Target,
) -> (Option<Target>, Option<ObjectId>) {
    let is_static = matches!(origin, Origin::Static { .. });
    let (affected, object) = then
        .iter()
        .map(Template::refers_to_event)
        .fold((false, false), |a, b| (a.0 || b.0, a.1 || b.1));
    let about_source = object && matches!(recipient, Target::Player(_));
    (
        (is_static || affected || object).then_some(recipient),
        about_source.then_some(source),
    )
}

/// A prevention effect's additional effect that is part of the damage event rather than
/// something after it (CR 120.4d's example; README reading 23).
fn gains_life(t: &Template) -> bool {
    matches!(t, Template::GainLife { .. })
}

/// Evaluation context for filters: who "you" is and which object "this" is.
#[derive(Clone, Copy)]
struct Ctx {
    you: PlayerId,
    this: Option<ObjectId>,
}

/// An object as a filter sees it.
struct View<'s> {
    id: ObjectId,
    chars: &'s Chars,
    controller: PlayerId,
    owner: PlayerId,
    token: bool,
    zone: Zone,
    cast: bool,
    tapped: bool,
    counters: &'s BTreeMap<String, u32>,
}

fn rel_matches(rel: PlayerRel, p: PlayerId, you: PlayerId) -> bool {
    match rel {
        PlayerRel::You => p == you,
        PlayerRel::Opponent => p != you,
        PlayerRel::Any => true,
        PlayerRel::Is(x) => p == x,
    }
}

fn filter_matches(f: &ObjFilter, v: &View, cx: Ctx) -> bool {
    let c = v.chars;
    (f.types.is_empty() || f.types.iter().any(|t| c.has_type(*t)))
        && !f.not_types.iter().any(|t| c.has_type(*t))
        && (f.colors.is_empty() || f.colors.iter().any(|x| c.colors.contains(x)))
        && (f.subtypes.is_empty()
            || f.subtypes
                .iter()
                .any(|s| c.subtypes.iter().any(|x| x.eq_ignore_ascii_case(s))))
        && !f
            .not_subtypes
            .iter()
            .any(|s| c.subtypes.iter().any(|x| x.eq_ignore_ascii_case(s)))
        && f.name.as_ref().is_none_or(|n| *n == c.name)
        && f.token.is_none_or(|t| t == v.token)
        && f.controller
            .is_none_or(|r| rel_matches(r, v.controller, cx.you))
        && f.owner.is_none_or(|r| rel_matches(r, v.owner, cx.you))
        && f.is.is_none_or(|i| i == v.id)
        && !f.not_is.contains(&v.id)
        && (!f.this || cx.this == Some(v.id))
        && (!f.other || cx.this != Some(v.id))
        && f.cast.is_none_or(|x| x == v.cast)
        && f.tapped.is_none_or(|x| x == v.tapped)
        && f.has_counter
            .as_ref()
            .is_none_or(|k| v.counters.get(k).copied().unwrap_or(0) > 0)
        && f.zone.is_none_or(|z| z == v.zone)
}

impl<'a> Engine<'a> {
    // ------------------------------------------------------------------ views

    /// The object, as it last existed on the battlefield if it left it earlier in the step
    /// being processed (as a cost an entering permanent required), and as it was face up if
    /// it was turned face down then (Ixidron): the step's other events happen at the same
    /// time.
    fn known(&self, id: ObjectId) -> Option<&Object> {
        let now = self.state.obj(id)?;
        self.frames
            .last()
            .and_then(|f| f.before.obj(id))
            .filter(|b| b.zone == Zone::Battlefield)
            .filter(|b| now.zone != Zone::Battlefield || now.face_down && !b.face_down)
            .or(Some(now))
    }

    /// Whether the object left the battlefield earlier in the step being processed.
    fn has_left(&self, id: ObjectId) -> bool {
        self.state
            .obj(id)
            .is_some_and(|o| o.zone != Zone::Battlefield)
            && self.known(id).is_some_and(|o| o.zone == Zone::Battlefield)
    }

    /// Whether the object was on the battlefield as the step being processed was proposed
    /// (one that arrived in it is entering "at the same time").
    fn was_on_battlefield(&self, id: ObjectId) -> bool {
        self.frames
            .last()
            .and_then(|f| f.before.obj(id))
            .is_some_and(|o| o.zone == Zone::Battlefield)
    }

    fn view(&self, id: ObjectId) -> Option<View<'_>> {
        let o = self.known(id)?;
        Some(View {
            id,
            chars: &o.chars,
            controller: o.controller_or_owner(),
            owner: o.owner,
            token: o.token,
            zone: o.zone,
            cast: false,
            tapped: o.tapped,
            counters: &o.counters,
        })
    }

    /// The object as it would exist on the battlefield (CR 614.12).
    fn entering_chars(&self, z: &ZoneChange) -> Chars {
        let o = self.state.obj(z.object);
        let copied = z.enter.copy_of.and_then(|s| {
            // Still face up as the copy effect was applied, if something entering at the
            // same time turned it face down (README reading 30).
            let now = self.state.obj(s)?;
            if now.face_down {
                return self.known(s);
            }
            Some(now)
        });
        let mut c = if let Some(src) = copied {
            src.copiable.clone().unwrap_or_else(|| src.chars.clone())
        } else if let Some(c) = &z.enter.chars {
            c.clone()
        } else {
            o.map(|o| o.chars.clone()).unwrap_or_default()
        };
        for t in &z.enter.copy_add_types {
            if !c.types.contains(t) {
                c.types.push(*t);
            }
        }
        c
    }

    fn would_be_controller(&self, z: &ZoneChange) -> PlayerId {
        z.enter
            .controller
            .or(z.by)
            .unwrap_or_else(|| self.state.obj(z.object).map(|o| o.owner).unwrap_or(0))
    }

    /// Who puts counters an entering permanent is given (CR 122.6a: the player the
    /// effect names, else its controller).
    fn enter_putter(&self, z: &ZoneChange, kind: &str) -> PlayerId {
        z.enter
            .counters_by
            .get(kind)
            .copied()
            .unwrap_or_else(|| self.would_be_controller(z))
    }

    /// Who puts how many counters of a kind on an entering permanent.
    fn enter_parts(&self, z: &ZoneChange, kind: &str) -> Vec<CounterPart> {
        z.enter.parts(kind, self.enter_putter(z, kind))
    }

    /// An effect has a permanent enter with `n` more counters of a kind.
    fn add_enter_counters(&self, p: &mut Pending, kind: &str, n: u32) {
        if let Event::ZoneChange(z) = &mut p.ev {
            let by = self.enter_putter(z, kind);
            z.enter.add_counters(kind, by, n);
            if let Some(without) = &mut p.without_copy {
                without.add_counters(kind, by, n);
            }
        }
    }

    /// The copy effect just applied to `p` has it enter with `n` more counters of a kind, which
    /// go with the copy (README reading 29). An effect puts them, as it does every counter a
    /// permanent enters with (CR 122.6a, 614.16).
    fn add_copy_counters(&self, p: &mut Pending, kind: &str, n: u32) {
        if let Event::ZoneChange(z) = &mut p.ev {
            p.without_copy.get_or_insert_with(|| z.enter.clone());
            let by = self.enter_putter(z, kind);
            z.enter.add_counters(kind, by, n);
        }
    }

    /// The player counters put on `t` belong with when the putter isn't given: the
    /// object's controller (its owner if it has none), or the player (README reading 16).
    fn holder_player(&self, t: Target) -> PlayerId {
        match t {
            Target::Player(p) => p,
            Target::Object(o) => self.known(o).map_or(0, |o| o.controller_or_owner()),
        }
    }

    /// Whose "this permanent" abilities an object has.
    fn holder_of(&self, id: ObjectId) -> ObjectId {
        self.known(id).and_then(|o| o.abilities_from).unwrap_or(id)
    }

    /// Whose abilities an entering object will have; nobody's if it enters as a copy of a
    /// face-down permanent.
    fn entering_holder(&self, z: &ZoneChange) -> Option<ObjectId> {
        match z.enter.copy_of {
            Some(src) => self
                .known(src)
                .is_none_or(Object::has_abilities)
                .then(|| self.holder_of(src)),
            None => Some(z.object),
        }
    }

    fn with_view<R>(&self, id: ObjectId, ev: &Event, f: impl FnOnce(&View) -> R) -> Option<R> {
        if let Some(z) = ev.entering().filter(|z| z.object == id) {
            let chars = self.entering_chars(z);
            let o = self.state.obj(id)?;
            let v = View {
                id,
                chars: &chars,
                controller: self.would_be_controller(z),
                owner: o.owner,
                token: o.token,
                // As it would exist on the battlefield (CR 614.12): "a permanent you
                // control" includes it. Where it comes from is the event's `from`.
                zone: Zone::Battlefield,
                cast: z.enter.cast,
                tapped: z.enter.tapped,
                counters: &z.enter.counters,
            };
            return Some(f(&v));
        }
        self.view(id).map(|v| f(&v))
    }

    fn object_matches(&self, f: &ObjFilter, id: ObjectId, ev: &Event, cx: Ctx) -> bool {
        self.with_view(id, ev, |v| filter_matches(f, v, cx))
            .unwrap_or(false)
    }

    fn recipient_matches(&self, f: &RecipientFilter, t: Target, ev: &Event, cx: Ctx) -> bool {
        match t {
            Target::Player(p) => f.player.is_some_and(|r| rel_matches(r, p, cx.you)),
            Target::Object(o) => f
                .object
                .as_ref()
                .is_some_and(|of| self.object_matches(of, o, ev, cx)),
        }
    }

    /// The player who chooses among effects for this event (CR 616.1).
    fn affected_player(&self, ev: &Event) -> PlayerId {
        let obj_ctrl = |id: ObjectId| self.known(id).map_or(0, |o| o.controller_or_owner());
        match ev {
            Event::ZoneChange(z) => {
                if ev.entering().is_some() {
                    self.would_be_controller(z)
                } else {
                    self.state
                        .obj(z.object)
                        .map(|o| match o.zone {
                            Zone::Battlefield | Zone::Stack => o.controller_or_owner(),
                            _ => o.owner,
                        })
                        .unwrap_or(0)
                }
            }
            Event::Damage { recipient, .. } => match recipient {
                Target::Player(p) => *p,
                Target::Object(o) => obj_ctrl(*o),
            },
            Event::PutCounters { target, .. } | Event::RemoveCounters { target, .. } => {
                match target {
                    Target::Player(p) => *p,
                    Target::Object(o) => obj_ctrl(*o),
                }
            }
            Event::GainLife { player, .. }
            | Event::LoseLife { player, .. }
            | Event::PayLife { player, .. }
            | Event::Draw { player, .. }
            | Event::BeginStep { player, .. }
            | Event::BeginTurn { player }
            | Event::WinGame { player }
            | Event::LoseGame { player }
            | Event::Mill { player, .. }
            | Event::ExileTop { player, .. }
            | Event::LookAtTopPutOneInHand { player, .. }
            | Event::Sacrifice { player, .. }
            | Event::Discard { player, .. }
            | Event::MoveChosen { player, .. }
            | Event::SetLife { player, .. }
            | Event::MoveAll { player, .. } => *player,
            Event::CreateTokens { controller, .. } => *controller,
            Event::MarkDamage { object, .. }
            | Event::Tap { object }
            | Event::Untap { object }
            | Event::TurnFaceDown { object }
            | Event::RemoveAllDamage { object }
            | Event::RemoveFromCombat { object } => obj_ctrl(*object),
        }
    }

    // ------------------------------------------------------------ activity

    /// Whether an effect (or restriction) with this origin and source exists for this
    /// event, and which object is "this" (for a "this permanent" ability, the object
    /// that has it).
    fn origin_active(
        &self,
        origin: &Origin,
        source: Option<ObjectId>,
        ev: &Event,
    ) -> Option<Option<ObjectId>> {
        match origin {
            Origin::Resolved => Some(source),
            Origin::SelfReplacement { spell } => {
                (ev.produced_by() == Some(*spell)).then_some(source)
            }
            Origin::Static { self_only, zones } => {
                let src = source?;
                // A static ability's effect exists while its source is where it works, as
                // the step was proposed (CR 614.4).
                let before = &self.frames.last()?.before;
                if *self_only {
                    // As the object (or a copy of it) enters (CR 614.12).
                    if let Some(z) = ev.entering() {
                        if self.entering_holder(z) == Some(src) {
                            return Some(Some(z.object));
                        }
                    }
                    // Otherwise whatever has the ability, in a zone where it works.
                    let holders: Vec<ObjectId> = before
                        .objects
                        .iter()
                        .filter(|o| {
                            zones.contains(&o.zone)
                                && o.has_abilities()
                                && o.abilities_from.unwrap_or(o.id) == src
                        })
                        .map(|o| o.id)
                        .collect();
                    // Prefer the holder the event is about.
                    let about = event_objects(ev);
                    holders
                        .iter()
                        .find(|h| about.contains(h))
                        .or(holders.first())
                        .map(|h| Some(*h))
                } else {
                    let o = before.obj(src)?;
                    (zones.contains(&o.zone) && o.has_abilities()).then_some(Some(src))
                }
            }
        }
    }

    /// Whom "you" in an effect (or restriction) means. For a static ability it's the current
    /// controller of the object it's on, or its owner if it has no controller (CR 109.5), as
    /// the step was proposed (614.4), whoever controlled it earlier: a permanent goes back to
    /// its owner when the player an effect gave control of it leaves the game (800.4a). The
    /// controller of any other effect doesn't change.
    fn effect_you(
        &self,
        eff_controller: PlayerId,
        origin: &Origin,
        this: Option<ObjectId>,
        ev: &Event,
    ) -> PlayerId {
        let (Origin::Static { self_only, .. }, Some(t)) = (origin, this) else {
            return eff_controller;
        };
        if *self_only {
            if let Some(z) = ev.entering().filter(|z| z.object == t) {
                return self.would_be_controller(z);
            }
        }
        self.frames
            .last()
            .and_then(|f| f.before.obj(t))
            .map_or(eff_controller, |o| o.controller_or_owner())
    }

    fn pattern_matches(&self, pat: &Pattern, ev: &Event, cx: Ctx) -> bool {
        match (pat, ev) {
            (Pattern::AnyOf { patterns }, _) => {
                patterns.iter().any(|p| self.pattern_matches(p, ev, cx))
            }
            (
                Pattern::ZoneChange {
                    object,
                    from,
                    to,
                    causes,
                    by,
                    object_in_from_zone,
                },
                Event::ZoneChange(z),
            ) => {
                (from.is_empty() || from.contains(&z.from))
                    && (to.is_empty() || to.contains(&z.to))
                    && (causes.is_empty() || causes.contains(&z.cause))
                    && by.is_none_or(|r| z.by.is_some_and(|b| rel_matches(r, b, cx.you)))
                    && if *object_in_from_zone {
                        // As it is where it is (Grafdigger's Cage's ruling).
                        self.view(z.object)
                            .is_some_and(|v| filter_matches(object, &v, cx))
                    } else {
                        self.object_matches(object, z.object, ev, cx)
                    }
            }
            (
                Pattern::Damage {
                    source,
                    recipient: rf,
                    combat: cb,
                },
                Event::Damage {
                    source: s,
                    recipient,
                    combat,
                    ..
                },
            ) => {
                cb.is_none_or(|c| c == *combat)
                    && self.object_matches(source, *s, ev, cx)
                    && self.recipient_matches(rf, *recipient, ev, cx)
            }
            (Pattern::GainLife { player }, Event::GainLife { player: p, .. })
            | (Pattern::PayLife { player }, Event::PayLife { player: p, .. })
            | (Pattern::BeginTurn { player }, Event::BeginTurn { player: p })
            | (Pattern::WinGame { player }, Event::WinGame { player: p })
            | (Pattern::LoseGame { player }, Event::LoseGame { player: p }) => {
                rel_matches(*player, *p, cx.you)
            }
            (
                Pattern::LoseLife {
                    player,
                    from_damage,
                },
                Event::LoseLife {
                    player: p,
                    from_damage: fd,
                    ..
                },
            ) => rel_matches(*player, *p, cx.you) && from_damage.is_none_or(|x| x == *fd),
            // "If a player pays life, ... the player loses that much life" (CR 119.4). Paying
            // 0 life loses none (README reading 33).
            (Pattern::LoseLife { .. }, Event::PayLife { .. }) => {
                loss_in_payment(ev).is_some_and(|loss| self.pattern_matches(pat, &loss, cx))
            }
            // The step takes the total down, whatever it was (README reading 25).
            (Pattern::LifeReduced { player, to }, _) => match (life_lost(ev), self.foreseen) {
                (Some((p, n)), Some((q, total))) if p == q && n > 0 => {
                    let life = self.state.player(p).map_or(0, |x| x.life);
                    rel_matches(*player, p, cx.you) && total <= *to && total < life
                }
                _ => false,
            },
            (
                Pattern::PutCounters {
                    on,
                    counter,
                    effect_only,
                    by: by_rel,
                },
                Event::PutCounters {
                    target,
                    counter: k,
                    by_effect,
                    by,
                    parts,
                    ..
                },
            ) => {
                let applies = |by: PlayerId, by_effect: bool| {
                    (!effect_only || by_effect) && by_rel.is_none_or(|r| rel_matches(r, by, cx.you))
                };
                counter.as_ref().is_none_or(|c| c == k)
                    && if parts.is_empty() {
                        let by = by.unwrap_or_else(|| self.holder_player(*target));
                        applies(by, *by_effect)
                    } else {
                        // One player's part is enough (README readings 5 and 6).
                        parts
                            .iter()
                            .any(|p| applies(p.by, p.by_effect.unwrap_or(*by_effect)))
                    }
                    && self.recipient_matches(on, *target, ev, cx)
            }
            (
                Pattern::PutCounters {
                    on,
                    counter,
                    by: by_rel,
                    ..
                },
                Event::ZoneChange(z),
            ) if ev.entering().is_some() => {
                // Counters it would enter with (CR 122.6; put on by a replacement effect),
                // except those that can't be put on it: an event that can't happen isn't
                // modified by replacement effects (CR 614.17c; Solemnity's ruling,
                // "Solemnity stops counters from being put on an artifact, creature,
                // enchantment, or land as it enters the battlefield").
                let chars = self.entering_chars(z);
                let ctrl = self.would_be_controller(z);
                z.enter.counters.iter().any(|(k, n)| {
                    *n > 0
                        && counter.as_ref().is_none_or(|c| c == k)
                        && by_rel.is_none_or(|r| {
                            let parts = self.enter_parts(z, k);
                            parts.iter().any(|p| rel_matches(r, p.by, cx.you))
                        })
                        && !self.probe_entered(
                            z,
                            &chars,
                            ctrl,
                            &Event::PutCounters {
                                target: Target::Object(z.object),
                                counter: k.clone(),
                                amount: *n,
                                by_effect: true,
                                by: Some(self.enter_putter(z, k)),
                                parts: vec![],
                            },
                        )
                }) && self.recipient_matches(on, Target::Object(z.object), ev, cx)
            }
            (
                Pattern::Draw {
                    player,
                    except_first_in_own_draw_step,
                },
                Event::Draw {
                    player: p,
                    count: 1,
                    ..
                },
            ) => {
                rel_matches(*player, *p, cx.you)
                    && !(*except_first_in_own_draw_step && self.is_first_draw_in_own_draw_step(*p))
            }
            (
                Pattern::CreateTokens {
                    controller,
                    effect_only,
                },
                Event::CreateTokens {
                    controller: c,
                    by_effect,
                    ..
                },
            ) => (!effect_only || *by_effect) && rel_matches(*controller, *c, cx.you),
            (Pattern::Mill { player }, Event::Mill { player: p, count }) => {
                *count > 0 && rel_matches(*player, *p, cx.you)
            }
            (Pattern::Tap { object }, Event::Tap { object: o })
            | (Pattern::Untap { object }, Event::Untap { object: o }) => {
                self.object_matches(object, *o, ev, cx)
            }
            (Pattern::BeginStep { player, step }, Event::BeginStep { player: p, step: s }) => {
                step == s && rel_matches(*player, *p, cx.you)
            }
            _ => false,
        }
    }

    fn is_first_draw_in_own_draw_step(&self, p: PlayerId) -> bool {
        self.state.step == Step::Draw
            && self.state.active_player == p
            && self
                .state
                .player(p)
                .is_some_and(|pl| pl.cards_drawn_this_step == 0)
    }

    fn condition_holds(&self, c: &Condition, ev: &Event, cx: Ctx) -> bool {
        match c {
            Condition::YouControl { filter, at_least } => {
                let n = self
                    .state
                    .objects
                    .iter()
                    .filter(|o| o.zone == Zone::Battlefield && o.controller_or_owner() == cx.you)
                    .filter(|o| self.object_matches(filter, o.id, ev, cx))
                    .count();
                n as u32 >= *at_least
            }
            Condition::YourLibraryEmpty => self.library_top(cx.you, usize::MAX).is_empty(),
            Condition::APlayerHasLifeAtMost { life } => self
                .state
                .players
                .iter()
                .any(|p| !p.left_game && p.life <= *life),
            Condition::YourLibraryAtLeastEventAmount => {
                self.library_top(cx.you, usize::MAX).len() as u32 >= ev.amount()
            }
            Condition::MoverControlsAtLeastAsManyAsYou { filter } => {
                let Event::ZoneChange(z) = ev else {
                    return false;
                };
                let Some(mover) = z.by else { return false };
                let count = |p: PlayerId| {
                    self.state
                        .objects
                        .iter()
                        .filter(|o| o.zone == Zone::Battlefield && o.controller_or_owner() == p)
                        .filter(|o| self.object_matches(filter, o.id, ev, cx))
                        .count()
                };
                count(mover) >= count(cx.you)
            }
            Condition::Not { condition } => !self.condition_holds(condition, ev, cx),
            Condition::All { conditions } => {
                conditions.iter().all(|x| self.condition_holds(x, ev, cx))
            }
        }
    }

    /// The effects that could apply to this event now, with their "this" object.
    fn applicable(&self, ev: &Event, applied: &BTreeSet<EffectId>) -> Vec<(usize, Ctx)> {
        // Uses spent by the enclosing steps (this one's are still available to all of it).
        let outer = &self.frames[..self.frames.len().saturating_sub(1)];
        let mut out = vec![];
        for (i, e) in self.effects.iter().enumerate() {
            if applied.contains(&e.id) {
                continue;
            }
            let spent = outer.iter().filter(|f| f.used.contains(&e.id)).count();
            if e.uses.is_some_and(|u| u as usize <= spent) {
                continue;
            }
            if matches!(
                e.action,
                Action::Prevent {
                    amount: PreventAmount::Shield,
                    ..
                } | Action::PreventEach {
                    amount: PreventAmount::Shield,
                    ..
                } | Action::RedirectNext { .. }
            ) && e.shield.unwrap_or(0) == 0
            {
                continue;
            }
            let Some(this) = self.origin_active(&e.origin, e.source, ev) else {
                continue;
            };
            let cx = Ctx {
                you: self.effect_you(e.controller, &e.origin, this, ev),
                this,
            };
            if !self.pattern_matches(&e.pattern, ev, cx) {
                continue;
            }
            if let Some(c) = &e.condition {
                if !self.condition_holds(c, ev, cx) {
                    continue;
                }
            }
            if matches!(e.action, Action::Regenerate) {
                if let Event::ZoneChange(z) = ev {
                    if z.cant_be_regenerated {
                        continue; // CR 701.19c
                    }
                }
            }
            if let (Action::LifeFloor { floor }, Some((player, amount))) =
                (&e.action, life_lost(ev))
            {
                // "Damage that would reduce your life total to less than N": only a damage
                // event that takes it from N or more to less, the life the player gains in
                // it counted (CR 120.4d's example). A life total already less than N goes
                // down as normal (Fortune Thief: "won't apply at all").
                let life = self.state.player(player).map_or(0, |x| x.life);
                let after = self.life_after_damage(player);
                if life < *floor || after.saturating_sub(i64::from(amount)) >= *floor {
                    continue;
                }
            }
            out.push((i, cx));
        }
        out.sort_by_key(|(i, _)| (self.effects[*i].timestamp, self.effects[*i].id));
        out
    }

    /// A "can't" effect stops this event (CR 614.17).
    fn restricted_by(&self, ev: &Event) -> Option<EffectId> {
        if matches!(ev, Event::PayLife { amount: 0, .. }) {
            return None; // CR 119.4b: "even if an effect says players can't pay life"
        }
        for r in &self.restrictions {
            if ev.entering().is_some() && matches!(r.pattern, Pattern::PutCounters { .. }) {
                continue; // counters it would enter with: handled as it enters
            }
            let Some(this) = self.origin_active(&r.origin, r.source, ev) else {
                continue;
            };
            let cx = Ctx {
                you: self.effect_you(r.controller, &r.origin, this, ev),
                this,
            };
            if self.pattern_matches(&r.pattern, ev, cx) {
                return Some(r.id);
            }
        }
        None
    }

    // ------------------------------------------------------------ decisions

    fn decide(
        &mut self,
        chooser: PlayerId,
        kind: DecisionKind,
        rule: &str,
        about: String,
        options: Vec<OptionValue>,
        min: usize,
        max: usize,
    ) -> Vec<usize> {
        // A choice with a single legal answer (one option; all of them, or none, to
        // take) isn't a decision: it isn't recorded and consumes no answer.
        if max == 0 {
            return vec![];
        }
        if min >= options.len() {
            return (0..options.len()).collect();
        }
        let chooser = self.stand_in(chooser, rule);
        let barred = self.barred_options(chooser, kind, &about, &options);
        if !barred.is_empty() {
            // The player must make a different choice (CR 733.3).
            let left: Vec<usize> = (0..options.len()).filter(|i| !barred.contains(i)).collect();
            let kept = left.iter().map(|i| options[*i].clone()).collect();
            let picked = self.decide(chooser, kind, rule, about, kept, min, max);
            return picked.into_iter().map(|i| left[i]).collect();
        }
        let (chosen, defaulted) = self
            .policy
            .answer(&mut self.next_answer, &options, min, max);
        self.out.decisions.push(Decision {
            seq: self.out.decisions.len(),
            chooser,
            kind,
            rule: rule.into(),
            about,
            options,
            min,
            max,
            chosen: chosen.clone(),
            defaulted,
        });
        chosen
    }

    fn decide_one(
        &mut self,
        chooser: PlayerId,
        kind: DecisionKind,
        rule: &str,
        about: String,
        options: Vec<OptionValue>,
    ) -> usize {
        self.decide(chooser, kind, rule, about, options, 1, 1)[0]
    }

    // ------------------------------------------------------------ the loop

    /// The options of a decision its player can't choose again (see [`Engine::barred`]).
    fn barred_options(
        &self,
        chooser: PlayerId,
        kind: DecisionKind,
        about: &str,
        options: &[OptionValue],
    ) -> BTreeSet<usize> {
        self.barred
            .iter()
            .filter(|d| {
                d.chooser == chooser && d.kind == kind && d.about == about && d.options == options
            })
            .flat_map(|d| d.chosen.iter().copied())
            .collect()
    }

    /// The additional effects of a prevention effect are about to happen (CR 615.5): ask
    /// whether they do, if they're optional, and stop them if they would go round a loop for
    /// good (README reading 27). `None`: they don't happen.
    fn begin_additional(&mut self, mut pend: Vec<Pending>) -> Option<Vec<Pending>> {
        if !pend.iter().any(|p| p.additional) {
            return Some(pend);
        }
        let events: Vec<Event> = pend.iter().map(|p| p.ev.clone()).collect();
        let before = pend.iter().find_map(|p| p.chain.clone());
        let mut seen = before.as_deref();
        while let Some(l) = seen {
            if l.events == events && l.effects == self.effects && l.state == self.state {
                break;
            }
            seen = l.before.as_deref();
        }
        let length = before.as_ref().map_or(0, |l| l.length) + 1;
        let decisions = self.out.decisions.len();
        let endless = length > LONGEST_CHAIN;
        if seen.is_some() || endless {
            let since = seen.map_or(0, |l| l.decisions);
            if !self.must_choose_differently(since, endless) {
                self.out.draw = true;
                self.game_over = true;
                return None;
            }
        }
        if let Some((chooser, source)) = pend.iter().find_map(|p| p.may) {
            // An impossible option can't be chosen (CR 608.2d).
            let mut no = !events.iter().any(|ev| self.can_happen(ev));
            if !no {
                let about = describe(&events[0]);
                let options = vec![OptionValue::Yes, OptionValue::No];
                self.requiring = source;
                let asked = self.stand_in(chooser, "615.5");
                let stopped = endless
                    || !self
                        .barred_options(asked, DecisionKind::Optional, &about, &options)
                        .is_empty();
                no = stopped
                    || self.decide_one(asked, DecisionKind::Optional, "615.5", about, options) == 1;
                if stopped {
                    self.out.ignored.push(Ignored {
                        event: events[0].clone(),
                        reason: format!("player {asked} must end the loop (CR 733.3)"),
                    });
                }
            }
            if no {
                return None;
            }
        }
        let link = Rc::new(Link {
            before,
            length,
            events,
            state: self.state.clone(),
            effects: self.effects.clone(),
            decisions,
        });
        for p in &mut pend {
            p.may = None;
            p.chain = Some(link.clone());
        }
        Some(pend)
    }

    /// Whether an event a player may have happen could happen.
    fn can_happen(&self, ev: &Event) -> bool {
        !is_nothing(ev)
            && !self.has_no_player(ev)
            && self.restricted_by(ev).is_none()
            && !matches!(ev, Event::Damage { recipient, .. }
                if !self.can_be_dealt_damage(*recipient))
    }

    /// The game has come back to where it was `since` that many decisions: the first player in
    /// APNAP order who made a choice in the loop, and could make another, must (CR 733.3),
    /// about an optional additional effect if there is one (Channel Harm's ruling). False: there
    /// is no such player, so the loop has only mandatory actions (104.4b, 733.4).
    fn must_choose_differently(&mut self, since: usize, endless: bool) -> bool {
        let made = &self.out.decisions[since..];
        if made.iter().any(|d| self.barred.contains(d)) {
            return true; // Its player is about to have to choose again.
        }
        let mut choices: Vec<Decision> = made
            .iter()
            .filter(|d| d.max == 1)
            .filter(|d| {
                let barred = self.barred_options(d.chooser, d.kind, &d.about, &d.options);
                (0..d.options.len()).any(|i| !barred.contains(&i) && !d.chosen.contains(&i))
            })
            .cloned()
            .collect();
        if endless {
            // Its choices aren't quite the same each time round: only "you may" is certain to
            // stop it.
            return choices.iter().any(|d| d.kind == DecisionKind::Optional);
        }
        choices.sort_by_key(|d| {
            (
                self.state.apnap_rank(d.chooser),
                d.kind != DecisionKind::Optional,
                d.seq,
            )
        });
        let Some(d) = choices.into_iter().next() else {
            return false;
        };
        self.barred.push(d);
        true
    }

    /// Process events that would happen at the same time, then what follows them, each step
    /// with what follows it before the next.
    fn run_step(&mut self, pend: Vec<Pending>) {
        let mut todo = vec![pend];
        while let Some(pend) = todo.pop() {
            if self.game_over || pend.is_empty() {
                continue;
            }
            if let Some(pend) = self.begin_additional(pend) {
                todo.extend(self.run_one_step(pend).into_iter().rev());
            }
        }
    }

    /// Process events that would happen at the same time, and return what follows them.
    fn run_one_step(&mut self, pend: Vec<Pending>) -> Vec<Vec<Pending>> {
        self.frames.push(Frame::new(&self.state));
        let later = self.run_events(pend);
        if let Some(f) = self.frames.pop() {
            // "The next time ..." effects are used up (CR 615.8: by everything they
            // applied to in this step).
            for id in &f.used {
                if let Some(e) = self.effects.iter_mut().find(|e| e.id == *id) {
                    if let Some(u) = e.uses.as_mut() {
                        *u = u.saturating_sub(1);
                    }
                }
            }
            self.out
                .prevented
                .extend(f.prevented.into_values().filter(|p| p.amount > 0));
        }
        later
    }

    /// Put events with the ones of the step still to be processed: in APNAP order of the
    /// player who makes their choices (CR 616.1, 101.4), after that player's others.
    fn join(&self, queue: &mut VecDeque<Pending>, evs: Vec<Pending>) {
        let mut all: Vec<Pending> = queue.drain(..).chain(evs).collect();
        all.sort_by_key(|p| self.state.apnap_rank(self.affected_player(&p.ev)));
        queue.extend(all);
    }

    /// What happens instead of an event of the step joins the step's other events.
    fn take_in(
        &mut self,
        mut now: Vec<Pending>,
        held: &mut VecDeque<Vec<Pending>>,
        queue: &mut VecDeque<Pending>,
        pushed: &mut Vec<ObjectId>,
    ) {
        held.extend(hold_set_life(&mut now));
        // The cards an event takes from the top of a library are settled as it replaces
        // another, before the player's next event in the step is looked at: now, or, if an
        // effect applies to it ("If an opponent would mill one or more cards") or to one
        // before it in the sequence, as their next.
        let mut evs = vec![];
        let mut next = vec![];
        for q in now {
            match q.ev {
                Event::Mill { .. } | Event::ExileTop { .. }
                    if self.restricted_by(&q.ev).is_none() =>
                {
                    if next.is_empty() && self.offered(&q).is_empty() {
                        evs.extend(self.expand(&q));
                    } else {
                        next.push(q);
                    }
                }
                _ => evs.push(q),
            }
        }
        self.note_entering(&evs, pushed);
        for q in next.into_iter().rev() {
            queue.push_front(q);
        }
        self.join(queue, evs);
    }

    /// Process events of the step being processed that happen together (all of them, or
    /// the costs its entering permanents require), and return the steps that follow.
    fn run_events(&mut self, mut pend: Vec<Pending>) -> Vec<Vec<Pending>> {
        let mut pushed: Vec<ObjectId> = vec![];
        for p in &mut pend {
            if p.lineage == 0 {
                self.lineages += 1;
                p.lineage = self.lineages;
            }
            // An "as enters" payment being made now no longer counts as committed.
            if let (Some((pl, n)), Some(f)) = (p.commits.take(), self.frames.last_mut()) {
                if let Some(c) = f.life_committed.get_mut(&pl) {
                    *c -= n;
                }
            }
        }
        // "Your life total becomes N", with what the same sequence does after it: carried out
        // when all else that the step does to life totals is known (CR 119.5, 608.2c).
        let mut held: VecDeque<Vec<Pending>> = hold_set_life(&mut pend).into();
        self.note_entering(&pend, &mut pushed);

        self.thens.push(vec![]);
        self.damage_life.push(BTreeMap::new());
        self.step_life.push(BTreeMap::new());
        self.settled_losses.push(vec![]);
        let outer_gains = std::mem::take(&mut self.gains);
        let mut happens: Vec<Event> = vec![];
        let mut later: Vec<Vec<Pending>> = vec![];
        // The losses of life of players with an effect that asks what the step does to their
        // life total: worked out when all else that it does is known, all of them together.
        let mut losses: Vec<Pending> = vec![];
        // Such losses are all that is left of the step.
        let mut losses_only = false;
        // The additional effects the damage dealt comes from.
        let chain = pend
            .iter()
            .chain(held.iter().flatten())
            .find_map(|p| p.chain.clone());
        // Draws are performed one at a time, one player after another (CR 121.2, 121.2c):
        // what replaces one of several isn't simultaneous with the others.
        let several_draws = pend.iter().filter(|p| p.is_draw()).count() > 1;
        let mut queue = VecDeque::new();
        self.join(&mut queue, pend);
        // How many of `happens` had their damage's results added.
        let mut resulted = 0;
        // The effects applied to damage that replaced a result of damage.
        let mut had: BTreeSet<EffectId> = BTreeSet::new();
        loop {
            while let Some(mut p) = queue.pop_front() {
                if let Some((chooser, source)) = p.may.take() {
                    self.requiring = source;
                    // "You may" as a part of what replaces an event.
                    let options = vec![OptionValue::Yes, OptionValue::No];
                    let kind = DecisionKind::Optional;
                    if !self.can_happen(&p.ev)
                        || self.decide_one(chooser, kind, "608.2d", describe(&p.ev), options) == 1
                    {
                        later.append(&mut p.after);
                        continue;
                    }
                }
                let watched = self.life_watched(&p);
                losses_only &= watched && queue.iter().all(|q| self.life_watched(q));
                if watched && !losses_only {
                    losses.push(p);
                    continue;
                }
                // "Becomes N" settles it, whatever is lost before.
                let becomes = |q: &Pending| match (life_lost(&p.ev), &q.ev) {
                    (Some((player, _)), Event::SetLife { player: x, .. }) => player == *x,
                    _ => false,
                };
                let foresee = watched && !held.iter().flatten().any(becomes);
                let rest: Vec<Event> = queue.iter().map(|p| p.ev.clone()).collect();
                let to_move = rest
                    .iter()
                    .filter(|e| self.restricted_by(e).is_none())
                    .filter_map(|e| match e {
                        Event::ZoneChange(z) => Some(z.object),
                        _ => None,
                    })
                    .collect();
                if let Some(f) = self.frames.last_mut() {
                    f.to_move = to_move;
                }
                let one_of_several_draws = several_draws && p.is_draw();
                let res = self.resolve(p, &mut queue, foresee);
                self.foreseen = None;
                for q in std::mem::take(&mut self.split_off).into_iter().rev() {
                    queue.push_front(q);
                }
                for (now, mut then) in std::mem::take(&mut self.side) {
                    self.take_in(now, &mut held, &mut queue, &mut pushed);
                    later.append(&mut then);
                }
                match res {
                    Resolution::Happens(mut p) if p.ev.is_instruction() => {
                        if let Some(r) = self.restricted_by(&p.ev) {
                            self.out.ignored.push(Ignored {
                                event: p.ev,
                                reason: format!("can't happen (restriction {r}, CR 614.17)"),
                            });
                            continue;
                        }
                        if let Event::Draw {
                            player,
                            count,
                            produced_by,
                        } = p.ev
                        {
                            // One at a time (CR 121.2), after the rest of the step.
                            later.extend((0..count).map(|_| {
                                vec![p.child(Event::Draw {
                                    player,
                                    count: 1,
                                    produced_by,
                                })]
                            }));
                        } else {
                            // One simultaneous step (each player's sacrifice, the milled
                            // cards, the tokens): its events happen with the rest of this
                            // step, their choices in APNAP order (CR 101.4).
                            let evs = self.expand(&p);
                            self.note_entering(&evs, &mut pushed);
                            self.join(&mut queue, evs);
                            if matches!(p.ev, Event::CreateTokens { .. }) {
                                happens.push(p.ev);
                            }
                        }
                        later.append(&mut p.after);
                    }
                    Resolution::Happens(mut p) if watched => {
                        self.note_life(&p, 1);
                        later.append(&mut p.after);
                        if let Some(l) = self.settled_losses.last_mut() {
                            l.push(p);
                        }
                    }
                    Resolution::Happens(mut p) => {
                        self.note_move(&p.ev, p.lineage);
                        if p.of_result && matches!(p.ev, Event::Damage { .. }) {
                            had.extend(&p.applied);
                        }
                        self.note_life(&p, 1);
                        if !p.costs.is_empty() {
                            let enters =
                                p.ev.entering().is_some() && self.restricted_by(&p.ev).is_none();
                            self.owe(std::mem::take(&mut p.costs), enters);
                        }
                        later.append(&mut p.after);
                        happens.push(p.ev);
                    }
                    Resolution::Replaced(now, mut then) if one_of_several_draws => {
                        later.push(now);
                        later.append(&mut then);
                    }
                    Resolution::Replaced(now, mut then) => {
                        self.take_in(now, &mut held, &mut queue, &mut pushed);
                        later.append(&mut then);
                    }
                    Resolution::After(mut n, p) => {
                        // Still in the order of the input among those put off.
                        while p.ev.entering().is_some()
                            && queue
                                .get(n)
                                .is_some_and(|q| q.ev.entering().is_some() && q.lineage < p.lineage)
                        {
                            n += 1;
                        }
                        queue.insert(n.min(queue.len()), p);
                    }
                }
            }
            // How everything in the step happens has been worked out. What the entering
            // permanents need done is done now, all of it at the same time (Thunder-Thrash
            // Elder's ruling: "All creatures devoured this way are sacrificed at the same
            // time."), before anything else of the step happens.
            let owed = std::mem::take(&mut self.owed);
            if !owed.is_empty() {
                let mut costs: Vec<Vec<Pending>> = vec![];
                for (i, step) in owed.into_iter().flat_map(|c| c.into_iter().enumerate()) {
                    if costs.len() <= i {
                        costs.push(vec![]);
                    }
                    costs[i].extend(step);
                }
                for cost in costs {
                    for step in self.run_events(cost) {
                        self.run_step(step);
                    }
                }
                if self.game_over {
                    happens.clear();
                    later.clear();
                    break;
                }
            }
            // The results of the damage dealt (CR 120.3, 120.4c) belong to the same
            // event: they are offered to the effects that exist now (Ali from Cairo
            // destroyed at the same time still applies) and happen with the damage.
            let dealt: Vec<Event> = happens[resulted..]
                .iter()
                .filter(|e| self.damage_is_dealt(e))
                .cloned()
                .collect();
            resulted = happens.len();
            let results = self.damage_results(&dealt);
            // So does the life a prevention effect has a player gain (120.4d's example).
            let gains = self.prevention_gains();
            if results.is_empty() && gains.is_empty() {
                if !losses.is_empty() {
                    self.join(&mut queue, std::mem::take(&mut losses));
                    losses_only = true;
                    continue;
                }
                let Some(mut now) = held.pop_front() else {
                    break;
                };
                let rest = split_at_set_life(&mut now);
                if !rest.is_empty() {
                    held.push_front(rest);
                }
                self.note_entering(&now, &mut pushed);
                self.join(&mut queue, now);
                continue;
            }
            let results = results.into_iter().map(|ev| Pending {
                applied: had.clone(),
                of_result: true,
                of_damage: true,
                chain: chain.clone(),
                ..Pending::new(ev)
            });
            let results = results.chain(gains).collect();
            self.join(&mut queue, results);
        }
        // The prevention effects' additional effects, right after the step (CR 615.5),
        // each once for the damage it's about.
        for t in self.thens.pop().unwrap_or_default() {
            let (Action::Prevent { then, .. } | Action::PreventEach { then, .. }) =
                &t.effect.action
            else {
                continue;
            };
            for tm in then.iter().filter(|tm| !gains_life(tm)) {
                later.push(self.additional_effect(tm, &t.effect, t.cx, &t.at, t.total));
            }
        }

        self.damage_life.pop();
        self.step_life.pop();
        let losses = self.settled_losses.pop().unwrap_or_default();
        if !self.game_over {
            happens.extend(losses.into_iter().map(|p| p.ev));
        }
        self.gains = outer_gains;

        // The events happen.
        // "Can't" effects are checked against the game as it is before any of these
        // simultaneous events happens.
        let mut ready = vec![];
        for mut ev in happens {
            if let Some(r) = self.restricted_by(&ev) {
                self.out.ignored.push(Ignored {
                    event: ev,
                    reason: format!("can't happen (restriction {r}, CR 614.17)"),
                });
                continue;
            }
            self.strip_blocked_counters(&mut ev);
            ready.push(ev);
        }
        // They happen at the same time: the zone changes last, so that damage and its
        // results find the objects where they were (a creature destroyed as it is dealt
        // damage is dealt that damage), and any damage they mark before it's all removed.
        let marks = ready.iter().any(|e| matches!(e, Event::MarkDamage { .. }));
        ready.sort_by_key(|e| match e {
            Event::ZoneChange(_) => 2,
            Event::RemoveAllDamage { .. } if marks => 1,
            _ => 0,
        });
        let mut group = vec![];
        for ev in ready {
            if let Some(done) = self.execute(ev) {
                group.push(done);
            }
        }
        let losers: Vec<PlayerId> = group
            .iter()
            .filter_map(|e| match e {
                Event::LoseGame { player } => Some(*player),
                _ => None,
            })
            .collect();
        if !group.is_empty() {
            self.out.groups.push(group);
        }
        if !losers.is_empty() {
            self.leave_game(&losers);
        } else if self
            .state
            .objects
            .iter()
            .any(|o| !o.control_effects.is_empty())
        {
            self.end_control_effects(&[]);
        }
        for id in pushed {
            if let Some(i) = self.entering.iter().position(|x| *x == id) {
                self.entering.remove(i);
            }
        }
        later
    }

    /// Players who lost leave the game at once (CR 104.5), with every object they own; the
    /// effects giving them control of others end, and what they still control is exiled
    /// (800.4a). If one player is left, that player wins, whatever says they can't (104.2a),
    /// and the game is over; so it is if nobody is (a draw, 104.4a).
    fn leave_game(&mut self, players: &[PlayerId]) {
        for p in &mut self.state.players {
            if players.contains(&p.id) {
                p.left_game = true;
                p.won = false; // CR 104.3f
                p.library.clear();
            }
        }
        for o in &mut self.state.objects {
            if players.contains(&o.owner) {
                o.zone = Zone::Outside;
                o.controller = None;
                forget_control(o);
            }
        }
        self.end_control_effects(players);
        let mut left: Vec<_> = self
            .state
            .players
            .iter_mut()
            .filter(|p| !p.left_game && !p.lost)
            .collect();
        if let [last] = &mut left[..] {
            last.won = true;
        }
        self.game_over = left.is_empty() || left.iter().any(|p| p.won);
        self.out.draw |= left.is_empty();
    }

    /// Control effects end as their player leaves the game (CR 800.4a) or their source leaves
    /// the battlefield: another one still there, or else the player who controls the object by
    /// default, decides who controls it then. What a player who left controls after that is
    /// exiled (800.4a, 800.4c). `leaving`: the players leaving now. README reading 31.
    fn end_control_effects(&mut self, leaving: &[PlayerId]) {
        loop {
            let mut changed = self.settle_control(false);
            // What a static ability of a permanent they still control gives them ends too.
            changed.extend(self.settle_control(true));
            let exiled: Vec<ZoneChange> = self
                .state
                .objects
                .iter()
                .filter(|o| matches!(o.zone, Zone::Battlefield | Zone::Stack))
                .filter(|o| {
                    o.controller.is_some_and(|c| {
                        self.has_left_game(c) && (leaving.contains(&c) || changed.contains(&o.id))
                    })
                })
                .map(|o| ZoneChange::new(o.id, o.zone, Zone::Exile, Cause::Effect))
                .collect();
            let group: Vec<Event> = exiled
                .into_iter()
                .filter_map(|z| self.execute(Event::ZoneChange(z)))
                .collect();
            if group.is_empty() {
                return;
            }
            // Their leaving may end effects of theirs.
            self.out.groups.push(group);
        }
    }

    /// Remove the control effects that have ended and work out who controls the objects they
    /// apply to; returns the objects whose controller or effects changed. A static ability's
    /// effect that gives control to a player who left ends only if `all`: its source may
    /// itself be about to come under another player's control.
    fn settle_control(&mut self, all: bool) -> BTreeSet<ObjectId> {
        let mut changed = BTreeSet::new();
        // Each pass follows one more source whose controller changed.
        for _ in 0..=self.state.objects.len() {
            let mut again = false;
            for i in 0..self.state.objects.len() {
                let o = &self.state.objects[i];
                if !(o.control_effect || !o.control_effects.is_empty())
                    || !matches!(o.zone, Zone::Battlefield | Zone::Stack)
                {
                    continue;
                }
                let default = o.default_controller.unwrap_or(o.owner);
                let (controller, lasting) = if o.control_effects.is_empty() {
                    // Only that there is an effect is known.
                    match o.controller.filter(|c| !self.has_left_game(*c)) {
                        Some(_) => continue,
                        None => (default, vec![]),
                    }
                } else {
                    let mut controller = default;
                    let mut lasting = vec![];
                    for e in &o.control_effects {
                        if let Some(p) = self.control_given(e) {
                            if !self.has_left_game(p) || (e.player.is_none() && !all) {
                                controller = p;
                                lasting.push(e.clone());
                            }
                        }
                    }
                    (controller, lasting)
                };
                if o.controller == Some(controller) && o.control_effects == lasting {
                    continue;
                }
                let o = &mut self.state.objects[i];
                o.controller = Some(controller);
                o.control_effect = !lasting.is_empty();
                o.control_effects = lasting;
                changed.insert(o.id);
                again = true;
            }
            if !again {
                break;
            }
        }
        changed
    }

    /// Whom an effect gives control of its object to; `None` if it has ended.
    fn control_given(&self, e: &ControlEffect) -> Option<PlayerId> {
        let source = match e.source {
            Some(s) => Some(self.state.obj(s).filter(|o| o.zone == Zone::Battlefield)?),
            None => None,
        };
        // A static ability's effect needs the ability (Ixidron may have turned it face down).
        e.player.or_else(|| {
            source
                .filter(|o| o.has_abilities())
                .map(Object::controller_or_owner)
        })
    }

    fn has_left_game(&self, p: PlayerId) -> bool {
        self.state.player(p).is_some_and(|x| x.left_game)
    }

    /// Who makes a choice of a player who may have left the game. If a rule requires it, the
    /// next player in turn order (CR 800.4h); if an object does, a player its controller
    /// chooses: another opponent, as the one who left was (there are no teams here; 800.4g).
    fn stand_in(&mut self, chooser: PlayerId, rule: &str) -> PlayerId {
        if !self.has_left_game(chooser) {
            return chooser;
        }
        let by_a_rule = rule.starts_with("616.1") || rule == "615.7";
        let controller = self
            .requiring
            .filter(|_| !by_a_rule)
            .and_then(|o| self.state.obj(o)?.controller)
            .filter(|c| !self.has_left_game(*c));
        let Some(controller) = controller else {
            return self.state.still_in_game(chooser);
        };
        let others: Vec<PlayerId> = self
            .state
            .players
            .iter()
            .filter(|p| !p.left_game && p.id != controller)
            .map(|p| p.id)
            .collect();
        if others.is_empty() {
            return controller;
        }
        let options = others.iter().map(|p| OptionValue::Player(*p)).collect();
        let about = format!("player {controller} chooses who makes player {chooser}'s choice");
        let kind = DecisionKind::ChoosePlayer;
        others[self.decide_one(controller, kind, "800.4g", about, options)]
    }

    /// Whether an event can't happen because a player has left the game: something that
    /// player would do, get or be given (CR 800.4a), or a token or permanent that would enter
    /// under their control (800.4b).
    fn has_no_player(&self, ev: &Event) -> bool {
        let player = match ev {
            Event::GainLife { player, .. }
            | Event::LoseLife { player, .. }
            | Event::PayLife { player, .. }
            | Event::Draw { player, .. }
            | Event::BeginTurn { player }
            | Event::WinGame { player }
            | Event::LoseGame { player }
            | Event::Mill { player, .. }
            | Event::ExileTop { player, .. }
            | Event::LookAtTopPutOneInHand { player, .. }
            | Event::Sacrifice { player, .. }
            | Event::Discard { player, .. }
            | Event::MoveChosen { player, .. }
            | Event::SetLife { player, .. }
            | Event::MoveAll { player, .. }
            | Event::PutCounters {
                target: Target::Player(player),
                ..
            }
            | Event::RemoveCounters {
                target: Target::Player(player),
                ..
            }
            | Event::CreateTokens {
                controller: player, ..
            } => *player,
            Event::ZoneChange(z) if ev.entering().is_some() => self.would_be_controller(z),
            _ => return false,
        };
        self.state.player(player).is_some_and(|p| p.left_game)
    }

    /// The objects among these events' that are entering the battlefield are, until the
    /// step has happened (CR 614.13a, 614.13b); `pushed` collects them.
    fn note_entering(&mut self, evs: &[Pending], pushed: &mut Vec<ObjectId>) {
        for z in evs.iter().filter_map(|p| p.ev.entering()) {
            self.entering.push(z.object);
            pushed.push(z.object);
        }
    }

    /// An entering permanent has been worked out: what it needs done before it enters will
    /// be done, except, if it doesn't enter after all, what is done "as it enters".
    fn owe(&mut self, costs: Vec<EntryCost>, enters: bool) {
        for c in costs {
            if enters || !c.as_enters {
                self.owed.push(c.steps);
                continue;
            }
            let Some(f) = self.frames.last_mut() else {
                continue;
            };
            for q in c.steps.into_iter().flatten() {
                if let Some((p, n)) = q.commits {
                    *f.life_committed.entry(p).or_default() -= n;
                }
                match &q.ev {
                    Event::ZoneChange(z) => {
                        f.chosen.remove(&z.object);
                    }
                    Event::RemoveCounters {
                        target: Target::Object(o),
                        ..
                    } => {
                        f.uncountered.remove(o);
                    }
                    _ => {}
                }
            }
        }
    }

    /// The life the prevention effects applied so far in this step have players gain: a
    /// part of the damage event (CR 120.4d's example), processed with its results.
    fn prevention_gains(&mut self) -> Vec<Pending> {
        let mut out = std::mem::take(&mut self.gains);
        let mut waiting = self.thens.pop().unwrap_or_default();
        for t in waiting.iter_mut().filter(|t| !t.gained) {
            let (Action::Prevent { then, .. } | Action::PreventEach { then, .. }) =
                &t.effect.action
            else {
                continue;
            };
            for tm in then.iter().filter(|tm| gains_life(tm)) {
                out.extend(self.instantiate(tm, &t.effect, t.cx, &t.at, None, Some(t.total)));
                t.gained = true;
            }
        }
        self.thens.push(waiting);
        for p in &mut out {
            p.of_result = true;
        }
        out
    }

    /// Whether an effect asks what the step does to the life total that this event takes life
    /// from ("if your life total would be reduced to 0 or less"), and could replace the event.
    fn life_watched(&self, p: &Pending) -> bool {
        let Some((player, 1..)) = life_lost(&p.ev) else {
            return false;
        };
        self.restricted_by(&p.ev).is_none()
            && self.effects.iter().any(|e| {
                // Is there such an effect at all?
                if p.applied.contains(&e.id) || !e.pattern.watches_life(|_| true) {
                    return false;
                }
                self.origin_active(&e.origin, e.source, &p.ev)
                    .is_some_and(|this| {
                        let you = self.effect_you(e.controller, &e.origin, this, &p.ev);
                        e.pattern.watches_life(|r| rel_matches(r, player, you))
                    })
            })
    }

    /// The life total the step leaves this player with, as things stand: what is settled, `p`,
    /// and the losses still in the queue (all of them watched, so they can happen).
    fn foresee(&self, p: &Pending, queue: &VecDeque<Pending>) -> Option<(PlayerId, i64)> {
        let (player, _) = life_lost(&p.ev)?;
        let mut total = self.life_so_far(player);
        for q in std::iter::once(p).chain(queue) {
            match life_lost(&q.ev) {
                Some((x, n)) if x == player => total = total.saturating_sub(i64::from(n)),
                _ => {}
            }
        }
        Some((player, total))
    }

    /// A player's life total after what is settled of the step.
    fn life_so_far(&self, player: PlayerId) -> i64 {
        let life = self.state.player(player).map_or(0, |x| x.life);
        let net = self.step_life.last().and_then(|l| l.get(&player));
        life.saturating_add(net.copied().unwrap_or(0))
    }

    /// An effect that asks what the step does to a life total replaces everything the player
    /// loses in it (README reading 25): make `p` one loss of all that. The effects already
    /// applied to any of it get no new opportunity (CR 614.5).
    fn all_life_lost(&mut self, p: &mut Pending, eff: EffectId, queue: &mut VecDeque<Pending>) {
        let Some((player, mut lost)) = life_lost(&p.ev) else {
            return;
        };
        let same = |q: &Pending| {
            life_lost(&q.ev).is_some_and(|(x, _)| x == player) && !q.applied.contains(&eff)
        };
        let queued = std::mem::take(queue);
        let (mut others, left): (Vec<_>, Vec<_>) = queued.into_iter().partition(same);
        queue.extend(left);
        if let Some(l) = self.settled_losses.last_mut() {
            let (settled, left): (Vec<_>, Vec<_>) = std::mem::take(l).into_iter().partition(same);
            *l = left;
            for q in &settled {
                self.note_life(q, -1);
            }
            others.extend(settled);
        }
        if others.is_empty() {
            return;
        }
        let by_damage = |e: &Event| {
            matches!(
                e,
                Event::LoseLife {
                    from_damage: true,
                    ..
                }
            )
        };
        let mut from_damage = by_damage(&p.ev);
        for mut q in others {
            lost = lost.saturating_add(life_lost(&q.ev).map_or(0, |(_, n)| n));
            from_damage &= by_damage(&q.ev);
            p.applied.append(&mut q.applied);
            p.after.append(&mut q.after);
            p.of_damage |= q.of_damage;
        }
        p.ev = Event::LoseLife {
            player,
            amount: lost,
            from_damage,
        };
    }

    /// Note (`sign` 1) what an event that will happen does to a life total, in the step and, if
    /// it is a part of the step's damage event, in that; or that it won't after all (-1).
    fn note_life(&mut self, p: &Pending, sign: i64) {
        let (player, n, in_damage) = match p.ev {
            Event::GainLife { player, amount, .. } => (player, i64::from(amount), p.of_damage),
            Event::LoseLife {
                player,
                amount,
                from_damage,
            } => (player, -i64::from(amount), from_damage),
            Event::PayLife { player, amount } => (player, -i64::from(amount), false),
            _ => return,
        };
        if self.restricted_by(&p.ev).is_some() {
            return;
        }
        let of_damage = in_damage.then(|| self.damage_life.last_mut()).flatten();
        for net in self.step_life.last_mut().into_iter().chain(of_damage) {
            *net.entry(player).or_default() += sign * n;
        }
    }

    /// The life total a player will have from what is already known of the step's damage
    /// event (nothing else in the step counts).
    fn life_after_damage(&self, player: PlayerId) -> i64 {
        let life = self.state.player(player).map_or(0, |x| x.life);
        let net = self.damage_life.last().and_then(|l| l.get(&player));
        life.saturating_add(net.copied().unwrap_or(0))
    }

    /// An event of this lineage moves its object in the step.
    fn note_move(&mut self, ev: &Event, lineage: usize) {
        if let Event::ZoneChange(z) = ev {
            if self.restricted_by(ev).is_none() {
                if let Some(f) = self.frames.last_mut() {
                    f.moved.entry(z.object).or_insert(lineage);
                }
            }
        }
    }

    /// `foresee`: it is one of the losses of life that are all that is left of the step, so what
    /// becomes of the life total can be told.
    fn resolve(
        &mut self,
        mut p: Pending,
        queue: &mut VecDeque<Pending>,
        foresee: bool,
    ) -> Resolution {
        // A zone change of an object that isn't in that zone (any more) never happens:
        // replacement effects have nothing to replace (CR 614.7, 400.7). Neither does a
        // second one of an object another event of the step moves (CR 400.6; Hyena Umbra's
        // ruling: destroyed "in two different ways at the same time, but the result is the
        // same as destroying it once").
        if let Event::ZoneChange(z) = &p.ev {
            let reason = if self.state.obj(z.object).is_none_or(|o| o.zone != z.from) {
                Some("object is no longer in that zone (CR 400.7, 614.7)")
            } else if self
                .frames
                .last()
                .and_then(|f| f.moved.get(&z.object))
                .is_some_and(|l| *l != p.lineage)
            {
                Some("object already changes zones at the same time (CR 400.6)")
            } else {
                None
            };
            if let Some(reason) = reason {
                self.out.ignored.push(Ignored {
                    event: p.ev.clone(),
                    reason: reason.into(),
                });
                return Resolution::Replaced(vec![], p.after);
            }
        }
        loop {
            self.strip_blocked_parts(&mut p.ev);
            if is_nothing(&p.ev) {
                // CR 614.7a, 119.10: no event to replace.
                self.owe(p.costs, false);
                return Resolution::Replaced(vec![], p.after);
            }
            let rest: Vec<Event> = queue.iter().map(|q| q.ev.clone()).collect();
            let rest = rest.as_slice();
            let no_player = self.has_no_player(&p.ev);
            self.foreseen = if foresee {
                self.foresee(&p, queue)
            } else {
                None
            };
            let mut cands = self.offered(&p);
            // CR 616.1g: an effect on an event contained within another can't be chosen
            // until one on the containing event has been. A destruction contains the zone
            // change it is (701.8a, worded as 701.7a has creating a token put it onto the
            // battlefield, the rule's own example): the destruction's effects
            // (regeneration, shield counters) come first.
            if cands
                .iter()
                .any(|(i, _)| on_destruction(&self.effects[*i].pattern))
            {
                cands.retain(|(i, _)| on_destruction(&self.effects[*i].pattern));
            }
            // So does paying life contain losing it.
            self.payment_first(&p.ev, &mut cands);
            if let Some((player, _)) = self.foreseen {
                // An effect that asks what becomes of the life total replaces all the losses at
                // once. So the player may apply those on another of them first (CR 616.1), and
                // those on paying it come first (616.1g).
                let watches =
                    |(i, _): &(usize, Ctx)| self.effects[*i].pattern.watches_life(|_| true);
                if cands.iter().any(watches) {
                    let nothing_else = cands.iter().all(watches);
                    let other = queue.iter().position(|q| {
                        let mut offered = match life_lost(&q.ev) {
                            Some((x, _)) if x == player => self.offered(q),
                            _ => return false,
                        };
                        self.payment_first(&q.ev, &mut offered)
                            || nothing_else && !offered.iter().all(watches)
                    });
                    if let Some(i) = other {
                        return Resolution::After(i + 1, p);
                    }
                }
            }
            if cands.is_empty() {
                if no_player {
                    self.out.ignored.push(Ignored {
                        event: p.ev,
                        reason: "the player has left the game (CR 800.4a, 800.4b)".into(),
                    });
                    self.owe(p.costs, false);
                    return Resolution::Replaced(vec![], p.after);
                }
                return Resolution::Happens(p);
            }
            let next = cands
                .iter()
                .filter_map(|(i, cx)| self.unsettled(&self.effects[*i].action, *cx, &p.ev, rest))
                .max();
            if let Some(n) = next {
                return Resolution::After(n, p);
            }
            let tier = cands
                .iter()
                .map(|(i, _)| self.effects[*i].tier())
                .min()
                .unwrap();
            cands.retain(|(i, _)| self.effects[*i].tier() == tier);
            let pick = if cands.len() == 1 {
                0
            } else {
                let chooser = self.affected_player(&p.ev);
                let options = cands
                    .iter()
                    .map(|(i, _)| OptionValue::Effect(self.effects[*i].id))
                    .collect();
                self.decide_one(
                    chooser,
                    DecisionKind::ApplyEffect,
                    tier.rule(),
                    describe(&p.ev),
                    options,
                )
            };
            let (idx, cx) = cands[pick];
            let eff = self.effects[idx].clone();
            if matches!(p.ev, Event::Damage { .. }) && changes_damage(&eff.action) {
                // With the other damage it applies to at once (README reading 32).
                let (left, replaced) = self.apply_to_damage(&eff, cx, p, queue);
                p = left;
                match replaced {
                    Some((now, then)) => return Resolution::Replaced(now, then),
                    None => continue,
                }
            }
            if self.foreseen.is_some() && eff.pattern.watches_life(|_| true) {
                self.all_life_lost(&mut p, eff.id, queue);
            }
            p.applied.insert(eff.id);
            let before = p.ev.clone();
            let riders = p.after.len();
            let costs = p.costs.len();
            let others = self.set_aside(&eff, cx, &mut p.ev);
            let result = self.apply(&eff, cx, &mut p, rest);
            if let Some(others) = others {
                match result {
                    Applied::Continue => p.ev = before.clone(),
                    // What the other players put is still put.
                    Applied::Gone | Applied::Replaced(_) => self.split_off.push(p.child(others)),
                }
            }
            // Whether it prevented or replaced anything: a prevention's additional effect
            // on damage it couldn't prevent doesn't count (CR 615.12).
            let changed = match result {
                Applied::Continue => {
                    p.ev != before
                        || (!eff.is_prevention() && p.after.len() != riders)
                        || p.costs.len() != costs
                }
                Applied::Gone | Applied::Replaced(_) => true,
            };
            // "The next time ..." is used up only by an event it changed: "If for any
            // reason the shield prevents no damage or replaces no damage, the shield isn't
            // used up" (CR 609.7b, 615.12, 614.9).
            if eff.uses.is_some() && changed {
                if let Some(f) = self.frames.last_mut() {
                    f.used.insert(eff.id);
                }
            }
            let label = match (&result, eff.is_prevention()) {
                (Applied::Gone, true) => "prevented",
                (Applied::Gone, false) => "replaced",
                (Applied::Replaced(_), _) => "replaced",
                (Applied::Continue, _) if p.costs.len() != costs => "replaced",
                (Applied::Continue, _) if changed => "modified",
                (Applied::Continue, _) => "no effect",
            };
            self.out.applications.push(Application {
                effect: eff.id,
                rule: tier.rule().into(),
                event: before,
                result: label.into(),
            });
            match result {
                Applied::Continue => continue,
                Applied::Gone => {
                    self.owe(p.costs, false);
                    return Resolution::Replaced(vec![], p.after);
                }
                Applied::Replaced(steps) => {
                    let (now, mut then) = split_steps(steps);
                    if let Event::ZoneChange(z) = &p.ev {
                        // "Instead exile it and ...": the object moves in the step.
                        if now
                            .iter()
                            .any(|q| matches!(&q.ev, Event::ZoneChange(m) if m.object == z.object))
                        {
                            self.note_move(&p.ev, p.lineage);
                        }
                    }
                    self.owe(p.costs, false);
                    then.extend(p.after);
                    return Resolution::Replaced(now, then);
                }
            }
        }
    }

    /// CR 616.1g: a payment of life contains the loss of it, so of the effects that apply to
    /// one, those on paying (if there are any) come before those on the loss (README reading 33).
    fn payment_first(&self, ev: &Event, cands: &mut Vec<(usize, Ctx)>) -> bool {
        let Some(loss) = loss_in_payment(ev) else {
            return false;
        };
        let on_payment =
            |(i, cx): &(usize, Ctx)| !self.pattern_matches(&self.effects[*i].pattern, &loss, *cx);
        let any = cands.iter().any(on_payment);
        if any {
            cands.retain(on_payment);
        }
        any
    }

    // ------------------------------------------------------ parts of counters

    /// Which parts of the counters several players put a pattern matches: with `by`, those of
    /// the players it names; with `effect_only`, those an effect puts.
    fn matching_parts(&self, pat: &Pattern, ev: &Event, cx: Ctx) -> Vec<bool> {
        let Event::PutCounters { parts, .. } = ev else {
            return vec![];
        };
        parts
            .iter()
            .map(|part| self.pattern_matches(pat, &only_part(ev, *part), cx))
            .collect()
    }

    /// The parts of a counters event that a "can't" effect about who puts them stops don't
    /// happen (CR 614.17); the rest does. (If it stops them all, the event can't happen.)
    fn strip_blocked_parts(&mut self, ev: &mut Event) {
        let Event::PutCounters { parts, .. } = &*ev else {
            return;
        };
        let (mut kept, mut blocked) = (vec![], vec![]);
        for part in parts {
            let alone = only_part(ev, *part);
            match self.restricted_by(&alone) {
                Some(r) => blocked.push(Ignored {
                    event: alone,
                    reason: format!("can't happen (restriction {r}, CR 614.17)"),
                }),
                None => kept.push(*part),
            }
        }
        if !kept.is_empty() && !blocked.is_empty() {
            self.out.ignored.extend(blocked);
            ev.set_parts(&kept);
        }
    }

    /// An effect that asks who puts the counters replaces only those players' parts: leave
    /// them in the event, and return the event of the others, if there are any. (What
    /// `modify_count` does to each part is worked out in [`Engine::modify_parts`].)
    fn set_aside(&self, eff: &Effect, cx: Ctx, ev: &mut Event) -> Option<Event> {
        if matches!(eff.action, Action::ModifyCount { .. } | Action::All { .. }) {
            return None;
        }
        let hits = self.matching_parts(&eff.pattern, ev, cx);
        if hits.iter().all(|h| *h) {
            return None;
        }
        let Event::PutCounters { parts, .. } = &*ev else {
            return None;
        };
        let parts = parts.clone();
        let pick = |hit: bool| -> Vec<CounterPart> {
            let it = parts.iter().zip(&hits).filter(|(_, h)| **h == hit);
            it.map(|(p, _)| *p).collect()
        };
        let mut others = ev.clone();
        others.set_parts(&pick(false));
        ev.set_parts(&pick(true));
        Some(others)
    }

    /// `modify_count` on counters several players put, `about` ([`change_parts`]), and the
    /// players whose parts `chooser` has chosen for a change that is made in one of them.
    fn modify_parts(
        &mut self,
        about: &Event,
        hits: &[bool],
        each: bool,
        how: (u32, u32, i64),
        chooser: PlayerId,
    ) -> (Vec<CounterPart>, Vec<PlayerId>) {
        let Event::PutCounters {
            parts, by_effect, ..
        } = about
        else {
            return (vec![], vec![]);
        };
        let mut chosen = vec![];
        let mut new = change_parts(parts, hits, each, how, |open| {
            let options = open.iter().map(|p| OptionValue::Player(*p)).collect();
            let kind = DecisionKind::CounterPart;
            let k = self.decide_one(chooser, kind, "616.1", describe(about), options);
            chosen.push(open[k]);
            k
        });
        // The effect puts all the parts it applies to, not only what it adds (CR 614.6, 614.16;
        // README reading 5), whichever part a fixed change was made in.
        for (part, hit) in new.iter_mut().zip(hits) {
            part.by_effect = Some(*hit || part.by_effect.unwrap_or(*by_effect));
        }
        (new, chosen)
    }

    /// `modify_count` on the counters of a kind the permanent `p` would enter with: on the parts
    /// `hit` is true of.
    fn modify_entering(
        &mut self,
        p: &mut Pending,
        kind: &str,
        hit: impl Fn(&CounterPart) -> bool,
        each: bool,
        how: (u32, u32, i64),
        chooser: PlayerId,
    ) {
        let Event::ZoneChange(z) = &mut p.ev else {
            return;
        };
        let by = self.enter_putter(z, kind);
        let named = z.enter.counter_parts.contains_key(kind);
        let set = |enter: &mut EnterStatus, new: &[CounterPart]| {
            enter.set_parts(kind, new);
            if !named {
                // Still put by whoever will control it.
                enter.counter_parts.remove(kind);
            }
        };
        let parts = z.enter.parts(kind, by);
        let hits: Vec<bool> = parts.iter().map(&hit).collect();
        let about = Event::PutCounters {
            target: Target::Object(z.object),
            counter: kind.into(),
            amount: total(&parts),
            by_effect: true,
            by: None,
            parts: parts.clone(),
        };
        let (new, chosen) = self.modify_parts(&about, &hits, each, how, chooser);
        set(&mut z.enter, &new);
        // Without the counters that go with a copy effect, the effect would have changed the
        // others alone, a change made in one part in the same one (README reading 29).
        if let Some(without) = &mut p.without_copy {
            let mut others = without.parts(kind, by);
            for part in &parts {
                if others.iter().all(|o| o.by != part.by) {
                    others.push(CounterPart::new(part.by, 0));
                }
            }
            let hits: Vec<bool> = others.iter().map(&hit).collect();
            let new = change_parts(&others, &hits, each, how, |open| {
                let part_of = |who: &PlayerId| open.iter().position(|o| o == who);
                chosen.iter().find_map(part_of).unwrap_or(0)
            });
            set(without, &new);
        }
    }

    // ------------------------------------------------------------ applying

    fn apply(&mut self, eff: &Effect, cx: Ctx, p: &mut Pending, rest: &[Event]) -> Applied {
        let chooser_you = cx.you;
        self.requiring = eff.source;
        match &eff.action {
            Action::ChangeDestination { to, counters } => {
                if let Event::ZoneChange(z) = &mut p.ev {
                    z.to = *to;
                }
                for (k, n) in counters {
                    if *to == Zone::Battlefield {
                        // They're counters it enters with (CR 122.6).
                        self.add_enter_counters(p, k, *n);
                    } else if let Event::ZoneChange(z) = &mut p.ev {
                        let c = z.with_counters.entry(k.clone()).or_default();
                        *c = c.saturating_add(*n);
                    }
                }
                Applied::Continue
            }
            Action::ReplaceWith { events } => {
                let plan = events
                    .iter()
                    .map(|t| self.instantiate(t, eff, cx, p, None, None))
                    .collect();
                Applied::Replaced(plan)
            }
            Action::Before { events } => {
                let steps = self.entry_costs(events, false, eff, cx, p);
                p.costs.push(EntryCost {
                    steps,
                    as_enters: false,
                });
                Applied::Continue
            }
            Action::After { events } => {
                let steps: Vec<Vec<Pending>> = events
                    .iter()
                    .map(|t| self.instantiate(t, eff, cx, p, None, None))
                    .collect();
                p.after.extend(steps);
                Applied::Continue
            }
            Action::IfYouDo {
                optional,
                cost,
                otherwise_to,
            } => {
                // Paid in full or not at all (CR 118.3; README reading 4).
                let payable = self.cost_payable(cost, *optional, cx, &p.ev);
                let mut doing = payable.is_ok();
                if *optional && doing {
                    let i = self.decide_one(
                        chooser_you,
                        DecisionKind::Optional,
                        "614.1a",
                        describe(&p.ev),
                        vec![OptionValue::Yes, OptionValue::No],
                    );
                    doing = i == 0;
                }
                if doing {
                    let steps = self.entry_costs(cost, true, eff, cx, p);
                    p.costs.push(EntryCost {
                        steps,
                        as_enters: false,
                    });
                    return Applied::Continue;
                }
                if let (Err(why), false) = (payable, *optional) {
                    for t in cost {
                        if let Some(event) = self.choice(t, cx, &p.ev, None, None) {
                            self.out.ignored.push(Ignored {
                                event,
                                reason: format!("part of a cost {why}"),
                            });
                        }
                    }
                }
                if let Event::ZoneChange(z) = &mut p.ev {
                    z.to = *otherwise_to;
                }
                Applied::Continue
            }
            Action::EnterTapped { tapped } => {
                if let Event::ZoneChange(z) = &mut p.ev {
                    z.enter.tapped = *tapped;
                }
                Applied::Continue
            }
            Action::EnterWithCounters { counter, amount } => {
                self.add_enter_counters(p, counter, *amount);
                Applied::Continue
            }
            Action::EnterUnderYourControl => {
                if let Event::ZoneChange(z) = &mut p.ev {
                    z.enter.controller = Some(cx.you);
                }
                Applied::Continue
            }
            Action::EnterAsCopy {
                of,
                optional,
                add_types,
                tapped,
            } => {
                let Event::ZoneChange(z) = &p.ev else {
                    return Applied::Continue;
                };
                let me = z.object;
                // On the battlefield unless the filter names another zone or one object
                // (Body Double: "any creature card in a graveyard").
                let in_zone = |o: &Object| match (of.zone, of.is) {
                    (Some(zone), _) => o.zone == zone,
                    (None, Some(_)) => true,
                    (None, None) => o.zone == Zone::Battlefield,
                };
                let mut options: Vec<OptionValue> = self
                    .state
                    .objects
                    .iter()
                    .filter(|o| {
                        in_zone(o)
                            && o.zone != Zone::Outside
                            && o.id != me
                            // Not a permanent entering at the same time (CR 614.12;
                            // Clone's ruling). A card elsewhere is still there as the
                            // choice is made (README reading 15).
                            && (o.zone != Zone::Battlefield || self.was_on_battlefield(o.id))
                    })
                    .filter(|o| filter_matches(of, &self.view(o.id).unwrap(), cx))
                    .map(|o| OptionValue::Object(o.id))
                    .collect();
                if *optional {
                    options.push(OptionValue::No);
                }
                if options.is_empty() || options == [OptionValue::No] {
                    return Applied::Continue;
                }
                let i = if options.len() == 1 {
                    0
                } else {
                    self.decide_one(
                        chooser_you,
                        DecisionKind::CopyChoice,
                        "614.1c",
                        describe(&p.ev),
                        options.clone(),
                    )
                };
                if let OptionValue::Object(src) = &options[i] {
                    p.enter_as_copy(*src, add_types);
                    if let (true, Event::ZoneChange(z)) = (*tapped, &mut p.ev) {
                        // "Enter tapped as a copy": only when a copy is chosen (Vesuva).
                        z.enter.tapped = true;
                    }
                }
                Applied::Continue
            }
            Action::EnterAsCopyOfOneExiled {
                of,
                optional,
                counter,
            } => {
                let choice = ObjectChoice {
                    player: chooser_you,
                    zone: Zone::Graveyard,
                    filter: of,
                    count: Some(2),
                    to: Zone::Exile,
                    cause: Cause::Effect,
                };
                let cands: Vec<ObjectId> = self
                    .state
                    .objects
                    .iter()
                    .filter(|o| o.zone == Zone::Graveyard && self.stays(o.id))
                    .filter(|o| filter_matches(of, &self.view(o.id).unwrap(), cx))
                    .map(|o| o.id)
                    .filter(|o| self.can_move(&choice, *o))
                    .collect();
                // A cost: two or none (The Mimeoplasm's ruling; CR 118.3), and none for a
                // player who has left (800.4f).
                if p.ev.entering().is_none() || cands.len() < 2 || self.has_left_game(chooser_you) {
                    return Applied::Continue;
                }
                let about = describe(&p.ev);
                if *optional {
                    let options = vec![OptionValue::Yes, OptionValue::No];
                    let kind = DecisionKind::Optional;
                    if self.decide_one(chooser_you, kind, "614.12a", about.clone(), options) == 1 {
                        return Applied::Continue;
                    }
                }
                let as_options = |ids: &[ObjectId]| -> Vec<OptionValue> {
                    ids.iter().map(|o| OptionValue::Object(*o)).collect()
                };
                let chosen: Vec<ObjectId> = if cands.len() == 2 {
                    cands
                } else {
                    let kind = DecisionKind::ChooseObjects;
                    let options = as_options(&cands);
                    self.decide(chooser_you, kind, "614.13a", about.clone(), options, 2, 2)
                        .into_iter()
                        .map(|i| cands[i])
                        .collect()
                };
                self.choose_to_move(&chosen);
                let kind = DecisionKind::CopyChoice;
                let i = self.decide_one(chooser_you, kind, "614.1c", about, as_options(&chosen));
                // The power of the other as it is in the graveyard (reading 12); a negative
                // number counts as 0 (CR 107.1b).
                let power = self.view(chosen[1 - i]).and_then(|v| v.chars.power);
                let power = u32::try_from(power.unwrap_or(0).max(0)).unwrap_or(u32::MAX);
                p.enter_as_copy(chosen[i], &[]);
                if power > 0 {
                    self.add_copy_counters(p, counter, power);
                }
                let moves = chosen
                    .iter()
                    .map(|o| {
                        let (from, to) = (Zone::Graveyard, Zone::Exile);
                        let mut m = ZoneChange::new(*o, from, to, Cause::Effect);
                        m.by = Some(chooser_you);
                        p.child(Event::ZoneChange(m))
                    })
                    .collect();
                p.costs.push(EntryCost {
                    steps: vec![moves],
                    as_enters: true,
                });
                Applied::Continue
            }
            Action::EnterBackFaceUp => {
                if let Event::ZoneChange(z) = &mut p.ev {
                    z.enter.back_face_up = true;
                }
                Applied::Continue
            }
            Action::EnterChoose { label, options } => {
                let opts: Vec<OptionValue> = match options {
                    ChoiceSet::Color => Color::ALL.iter().map(|c| OptionValue::Color(*c)).collect(),
                    ChoiceSet::Player => self
                        .state
                        .players
                        .iter()
                        .filter(|p| !p.left_game)
                        .map(|p| OptionValue::Player(p.id))
                        .collect(),
                    ChoiceSet::Opponent => self
                        .state
                        .players
                        .iter()
                        .filter(|p| !p.left_game && p.id != chooser_you)
                        .map(|p| OptionValue::Player(p.id))
                        .collect(),
                    ChoiceSet::Labels(ls) => {
                        ls.iter().map(|l| OptionValue::Label(l.clone())).collect()
                    }
                };
                if opts.is_empty() {
                    return Applied::Continue;
                }
                let i = self.decide_one(
                    chooser_you,
                    DecisionKind::EnterChoice,
                    "614.12a",
                    label.clone(),
                    opts.clone(),
                );
                if let Event::ZoneChange(z) = &mut p.ev {
                    z.enter
                        .choices
                        .insert(label.clone(), option_string(&opts[i]));
                }
                Applied::Continue
            }
            Action::EnterMoveChosen {
                filter,
                from,
                to,
                cause,
                min,
                max,
                counters_each,
            } => {
                let Event::ZoneChange(z) = &p.ev else {
                    return Applied::Continue;
                };
                let me = z.object;
                let choice = ObjectChoice {
                    player: chooser_you,
                    zone: *from,
                    filter,
                    count: None,
                    to: *to,
                    cause: *cause,
                };
                let cands: Vec<ObjectId> = self
                    .state
                    .objects
                    .iter()
                    .filter(|o| o.zone == *from && o.id != me && self.stays(o.id))
                    .filter(|o| filter_matches(filter, &self.view(o.id).unwrap(), cx))
                    .map(|o| o.id)
                    .filter(|o| self.can_move(&choice, *o))
                    .collect();
                let hi = max.map_or(cands.len(), |m| (m as usize).min(cands.len()));
                let lo = (*min as usize).min(hi);
                let chosen: Vec<ObjectId> = if cands.is_empty() || hi == 0 {
                    vec![]
                } else {
                    let opts = cands.iter().map(|o| OptionValue::Object(*o)).collect();
                    let idx = self.decide(
                        chooser_you,
                        DecisionKind::ChooseObjects,
                        "614.13a",
                        describe(&p.ev),
                        opts,
                        lo,
                        hi,
                    );
                    idx.into_iter().map(|i| cands[i]).collect()
                };
                self.choose_to_move(&chosen);
                if let Some((k, n)) = counters_each {
                    self.add_enter_counters(p, k, n.saturating_mul(chosen.len() as u32));
                }
                if chosen.is_empty() {
                    return Applied::Continue;
                }
                let moves = chosen
                    .iter()
                    .map(|o| {
                        let mut m = ZoneChange::new(*o, *from, *to, *cause);
                        m.by = Some(chooser_you);
                        p.child(Event::ZoneChange(m))
                    })
                    .collect();
                p.costs.push(EntryCost {
                    steps: vec![moves],
                    as_enters: true,
                });
                Applied::Continue
            }
            Action::EnterTurnFaceDown { filter } => {
                if p.ev.entering().is_none() {
                    return Applied::Continue;
                }
                let step: Vec<Pending> = self
                    .state
                    .objects
                    .iter()
                    .filter(|o| {
                        o.zone == Zone::Battlefield && !o.face_down && self.was_on_battlefield(o.id)
                    })
                    .filter(|o| filter_matches(filter, &self.view(o.id).unwrap(), cx))
                    .map(|o| p.child(Event::TurnFaceDown { object: o.id }))
                    .collect();
                if !step.is_empty() {
                    p.costs.push(EntryCost {
                        steps: vec![step],
                        as_enters: true,
                    });
                }
                Applied::Continue
            }
            Action::EnterRemoveCounters {
                filter,
                counters_each: (kind, each),
            } => {
                let mut step = vec![];
                let mut removed = 0u32;
                let mut from = vec![];
                for o in &self.state.objects {
                    if o.zone != Zone::Battlefield
                        || !self.was_on_battlefield(o.id)
                        || self
                            .frames
                            .last()
                            .is_some_and(|f| f.uncountered.contains(&o.id))
                        || !filter_matches(filter, &self.view(o.id).unwrap(), cx)
                    {
                        continue;
                    }
                    for (k, n) in o.counters.iter().filter(|(_, n)| **n > 0) {
                        removed = removed.saturating_add(*n);
                        from.push(o.id);
                        step.push(p.child(Event::RemoveCounters {
                            target: Target::Object(o.id),
                            counter: k.clone(),
                            amount: *n,
                        }));
                    }
                }
                if step.is_empty() {
                    return Applied::Continue;
                }
                if let Some(f) = self.frames.last_mut() {
                    f.uncountered.extend(from);
                }
                self.add_enter_counters(p, kind, removed.saturating_mul(*each));
                p.costs.push(EntryCost {
                    steps: vec![step],
                    as_enters: true,
                });
                Applied::Continue
            }
            Action::EnterOptionalCost { cost } => {
                let pay = self.cost_payable(cost, true, cx, &p.ev).is_ok() && {
                    let i = self.decide_one(
                        chooser_you,
                        DecisionKind::Optional,
                        "614.12a",
                        describe(&p.ev),
                        vec![OptionValue::Yes, OptionValue::No],
                    );
                    i == 0
                };
                if !pay {
                    if let Event::ZoneChange(z) = &mut p.ev {
                        z.enter.tapped = true;
                    }
                    return Applied::Continue;
                }
                // Revealing a card: nothing happens (CR 701.20b).
                let mut plan = self.entry_costs(cost, true, eff, cx, p);
                plan.retain(|step| !step.is_empty());
                if plan.is_empty() {
                    // Nothing to do first: it enters with the step's other events (README
                    // reading 18).
                    return Applied::Continue;
                }
                p.costs.push(EntryCost {
                    steps: plan,
                    as_enters: true,
                });
                Applied::Continue
            }
            // Only for damage: see `change_damage`.
            Action::MultiplyDamage { .. }
            | Action::AddDamage { .. }
            | Action::Prevent { .. }
            | Action::PreventEach { .. }
            | Action::Redirect { .. }
            | Action::MayRedirect { .. }
            | Action::RedirectNext { .. } => Applied::Continue,
            Action::LifeFloor { floor } => {
                if let Some((player, amount)) = life_lost(&p.ev) {
                    // The damage event leaves the total at the floor.
                    let left = self.life_after_damage(player).saturating_sub(*floor);
                    set_life_lost(&mut p.ev, left.clamp(0, i64::from(amount)) as u32);
                }
                Applied::Continue
            }
            Action::ModifyCount {
                multiply,
                divide,
                add,
            } => {
                let f = |n: u32| {
                    (i64::from(n).saturating_mul(i64::from(*multiply))
                        / i64::from((*divide).max(1)))
                    .saturating_add(*add)
                    .clamp(0, i64::from(u32::MAX)) as u32
                };
                let (kind, by_rel) = match &eff.pattern {
                    Pattern::PutCounters { counter, by, .. } => (counter.clone(), *by),
                    _ => (None, None),
                };
                let how = (*multiply, *divide, *add);
                let each = asks_who(&eff.pattern);
                let chooser = self.affected_player(&p.ev);
                let hits = self.matching_parts(&eff.pattern, &p.ev, cx);
                if !hits.is_empty() {
                    let (new, _) = self.modify_parts(&p.ev, &hits, each, how, chooser);
                    p.ev.set_parts(&new);
                    return Applied::Continue;
                }
                if let Some(loss) = loss_in_payment(&p.ev) {
                    if self.pattern_matches(&eff.pattern, &loss, cx) {
                        set_life_lost(&mut p.ev, f(loss.amount()));
                        return Applied::Continue;
                    }
                }
                match &mut p.ev {
                    Event::PutCounters {
                        amount: n,
                        by_effect,
                        ..
                    }
                    | Event::CreateTokens {
                        count: n,
                        by_effect,
                        ..
                    } => {
                        *n = f(*n);
                        // This effect puts or creates them now, whatever did before (CR 614.16;
                        // README reading 5).
                        *by_effect = true;
                    }
                    Event::Mill { count, .. } => *count = f(*count),
                    // "If you would gain life, you gain twice that much life instead."
                    Event::GainLife { amount, .. }
                    | Event::LoseLife { amount, .. }
                    | Event::PayLife { amount, .. } => *amount = f(*amount),
                    Event::ZoneChange(z) => {
                        // The kinds the effect applies to: of its kind, put by its player
                        // (Vorinclex: "each of those kinds of counters").
                        let hit =
                            |p: &CounterPart| by_rel.is_none_or(|r| rel_matches(r, p.by, cx.you));
                        let kinds: Vec<String> = z
                            .enter
                            .counters
                            .iter()
                            .filter(|(k, n)| {
                                **n > 0
                                    && kind.as_ref().is_none_or(|c| c == *k)
                                    && self.enter_parts(z, k).iter().any(hit)
                            })
                            .map(|(k, _)| k.clone())
                            .collect();
                        for k in kinds {
                            self.modify_entering(p, &k, hit, each, how, chooser);
                        }
                    }
                    _ => {}
                }
                Applied::Continue
            }
            Action::Regenerate => {
                let Event::ZoneChange(z) = &p.ev else {
                    return Applied::Continue;
                };
                let o = z.object;
                let mut step = vec![
                    p.child(Event::RemoveAllDamage { object: o }),
                    p.child(Event::Tap { object: o }),
                ];
                if self.state.obj(o).is_some_and(|x| x.in_combat) {
                    step.push(p.child(Event::RemoveFromCombat { object: o }));
                }
                Applied::Replaced(vec![step])
            }
            Action::All { actions } => {
                // Counters given along with a copy are part of the copy effect: only if it
                // copies something (README reading 29).
                let copying = actions.iter().any(|a| {
                    matches!(
                        a,
                        Action::EnterAsCopy { .. } | Action::EnterAsCopyOfOneExiled { .. }
                    )
                });
                let copies = p.copies;
                let mut with_copy = vec![];
                for a in actions {
                    if let (true, Action::EnterWithCounters { counter, amount }) = (copying, a) {
                        with_copy.push((counter, *amount));
                        continue;
                    }
                    let part = Effect {
                        action: a.clone(),
                        ..eff.clone()
                    };
                    match self.apply(&part, cx, p, rest) {
                        Applied::Continue => {}
                        other => return other,
                    }
                }
                if p.copies > copies {
                    for (counter, amount) in with_copy {
                        self.add_copy_counters(p, counter, amount);
                    }
                }
                Applied::Continue
            }
            Action::Skip => Applied::Gone,
            Action::SkipThen { then } => {
                let events = then
                    .iter()
                    .flat_map(|t| self.instantiate(t, eff, cx, p, None, None))
                    .map(|x| x.ev)
                    .collect();
                self.out.scheduled.push(Scheduled {
                    skipped: p.ev.clone(),
                    events,
                });
                Applied::Gone
            }
        }
    }

    // ------------------------------------------- damage dealt at the same time

    /// The effects that can be applied to an event now.
    fn offered(&self, p: &Pending) -> Vec<(usize, Ctx)> {
        if self.has_no_player(&p.ev) && p.ev.entering().is_none() {
            return vec![]; // CR 614.7: no event to replace
        }
        let mut cands = self.applicable(&p.ev, &p.applied);
        if self.restricted_by(&p.ev).is_some() {
            // CR 614.17c: only self-replacement effects can modify it.
            cands.retain(|(i, _)| self.effects[*i].tier() == Tier::SelfReplacement);
        }
        cands
    }

    /// Whether an effect that is being applied to the damage `p` applies to `q`, dealt at the
    /// same time, in the same application (CR 700.1; README reading 32): the same player makes
    /// the choices for both (616.1), and the effect's text doesn't tell their sources or
    /// recipients apart.
    fn joins(&self, eff: &Effect, cx: Ctx, p: &Pending, q: &Pending) -> bool {
        let (
            Event::Damage {
                source, recipient, ..
            },
            Event::Damage {
                source: s,
                recipient: r,
                ..
            },
        ) = (&p.ev, &q.ev)
        else {
            return false;
        };
        let once = eff.damage_extent();
        // Instructions about the source of damage to a player ("to that creature").
        let about_source = eff.once_for.is_none()
            && matches!(recipient, Target::Player(_))
            && matches!(&eff.action, Action::ReplaceWith { events } | Action::After { events }
                if events.iter().any(|t| t.refers_to_event().1));
        !is_nothing(&q.ev)
            && q.may.is_none()
            && (source == s || !(once.each_source || about_source))
            && (recipient == r || !once.each_recipient)
            && self.affected_player(&p.ev) == self.affected_player(&q.ev)
            && self
                .offered(q)
                .iter()
                .any(|(i, c)| self.effects[*i].id == eff.id && (c.you, c.this) == (cx.you, cx.this))
    }

    /// Apply an effect to the damage `p` and to all the damage waiting in `queue` that it
    /// applies to at the same time. Returns what is left of `p` (no damage, if it was all
    /// prevented or replaced) and what happens instead of the damage, if the effect replaced
    /// it with something else.
    fn apply_to_damage(
        &mut self,
        eff: &Effect,
        cx: Ctx,
        p: Pending,
        queue: &mut VecDeque<Pending>,
    ) -> (Pending, Option<Replacing>) {
        self.others_first(eff, cx, &p, queue);
        let with: Vec<usize> = (0..queue.len())
            .filter(|i| self.joins(eff, cx, &p, &queue[*i]))
            .collect();
        let rest: Vec<Event> = (0..queue.len())
            .filter(|i| !with.contains(i))
            .map(|i| queue[i].ev.clone())
            .collect();
        let mut parts = vec![p];
        parts.extend(with.iter().map(|i| queue[*i].clone()));
        let before: Vec<(Event, usize)> = parts
            .iter()
            .map(|q| (q.ev.clone(), q.after.len()))
            .collect();
        for q in &mut parts {
            q.applied.insert(eff.id);
        }
        let result = self.change_damage(eff, cx, &mut parts, &rest);
        let mut used = false;
        for (q, (ev, riders)) in parts.iter_mut().zip(before) {
            let gone = !matches!(result, Applied::Continue);
            if gone {
                set_damage(&mut q.ev, 0);
            }
            // A prevention's additional effect on damage it couldn't prevent doesn't count
            // (CR 615.12).
            let changed = q.ev != ev || (!eff.is_prevention() && q.after.len() != riders);
            used |= changed;
            let label = match changed {
                true if gone => "replaced",
                true if eff.is_prevention() && is_nothing(&q.ev) => "prevented",
                true => "modified",
                false => "no effect",
            };
            self.out.applications.push(Application {
                effect: eff.id,
                rule: eff.tier().rule().into(),
                event: ev,
                result: label.into(),
            });
        }
        // "The next time ..." is used up only if it changed something (CR 609.7b, 615.12,
        // 614.9).
        if eff.uses.is_some() && used {
            if let Some(f) = self.frames.last_mut() {
                f.used.insert(eff.id);
            }
        }
        let replaced = match result {
            Applied::Replaced(steps) => {
                let (now, mut then) = split_steps(steps);
                then.extend(parts.iter_mut().flat_map(|q| std::mem::take(&mut q.after)));
                Some((now, then))
            }
            _ => None,
        };
        let mut parts = parts.into_iter();
        let p = parts.next().expect("the damage it was chosen for");
        for (i, q) in with.into_iter().zip(parts) {
            queue[i] = q;
        }
        // Damage a `redirect_next` left with its recipient.
        for q in std::mem::take(&mut self.split_off).into_iter().rev() {
            queue.push_front(q);
        }
        (p, replaced)
    }

    /// An effect is about to be applied to the damage `p`, and at the same time to other
    /// damage waiting in `queue`. Its player may want effects that apply only to some of that
    /// other damage applied before it (CR 616.1e, 616.1f): ask, for each such damage. What `p`
    /// offered them too isn't offered again ("one choice, not one per source", Force Bubble's
    /// ruling). README reading 32.
    ///
    /// They are also asked if a redirection would add to the damage that an effect with
    /// a fixed result applies to once: whether the redirection comes first.
    fn others_first(&mut self, eff: &Effect, cx: Ctx, p: &Pending, queue: &mut VecDeque<Pending>) {
        let mine = self.offered(p);
        while let Some((i, mut options)) = (0..queue.len()).find_map(|i| {
            let options = self.before_joining(eff, cx, p, &mine, queue, i);
            (!options.is_empty()).then_some((i, options))
        }) {
            // `eff` is the effect of the decision without an entry in `options`.
            let own = self.effects.iter().position(|e| e.id == eff.id);
            options.extend(own.map(|j| (j, cx)));
            let tier = options.iter().map(|(j, _)| self.effects[*j].tier()).min();
            let tier = tier.unwrap_or(Tier::Other);
            options.retain(|(j, _)| self.effects[*j].tier() == tier);
            options.sort_by_key(|(j, _)| (self.effects[*j].timestamp, self.effects[*j].id));
            let ids: Vec<EffectId> = options.iter().map(|(j, _)| self.effects[*j].id).collect();
            let pick = self.decide_one(
                self.affected_player(&queue[i].ev),
                DecisionKind::ApplyEffect,
                tier.rule(),
                describe(&queue[i].ev),
                ids.iter().map(|id| OptionValue::Effect(*id)).collect(),
            );
            if ids[pick] == eff.id {
                queue[i].settled.insert(eff.id);
                continue;
            }
            let (j, c) = options[pick];
            let first = self.effects[j].clone();
            let Some(q) = queue.remove(i) else { break };
            let waiting = queue.len();
            let (q, replaced) = self.apply_to_damage(&first, c, q, queue);
            // (Damage split off is put in front.)
            queue.insert((i + queue.len() - waiting).min(queue.len()), q);
            self.side.extend(replaced);
        }
        for q in queue.iter_mut() {
            q.settled.remove(&eff.id);
        }
    }

    /// The effects on the damage `queue[i]` that its player may apply before `eff` is applied to
    /// `p` (see [`Engine::others_first`]). `mine`: the effects `p` offered.
    fn before_joining(
        &self,
        eff: &Effect,
        cx: Ctx,
        p: &Pending,
        mine: &[(usize, Ctx)],
        queue: &VecDeque<Pending>,
        i: usize,
    ) -> Vec<(usize, Ctx)> {
        let q = &queue[i];
        let Event::Damage { recipient, .. } = &q.ev else {
            return vec![];
        };
        if q.settled.contains(&eff.id)
            || is_nothing(&q.ev)
            || q.may.is_some()
            || self.affected_player(&p.ev) != self.affected_player(&q.ev)
        {
            return vec![];
        }
        let mut options = self.offered(q);
        if self.joins(eff, cx, p, q) {
            options.retain(|(j, c)| {
                let e = &self.effects[*j];
                e.id != eff.id
                    && changes_damage(&e.action)
                    && !(mine.iter().any(|(m, _)| m == j) && self.joins(e, *c, p, q))
            });
            return options;
        }
        // Damage as it would be once redirected.
        let moved = |x: &Pending, to: Target| {
            let mut x = x.clone();
            if let Event::Damage { recipient, .. } = &mut x.ev {
                *recipient = to;
            }
            x
        };
        let to = redirects_to(&eff.action).filter(|to| self.can_be_dealt_damage(*to));
        options.retain(|(j, c)| {
            let e = &self.effects[*j];
            if to == Some(*recipient) && counts_applications(&e.action) {
                // The redirection would add the damage it applies to, to `q`'s.
                return std::iter::once(p)
                    .chain(queue.iter().filter(|x| self.joins(eff, cx, p, x)))
                    .any(|x| self.joins(e, *c, q, &moved(x, *recipient)));
            }
            // Redirected first, `q` would be part of what `eff` applies to.
            let Event::Damage { recipient: at, .. } = &p.ev else {
                return false;
            };
            counts_applications(&eff.action)
                && redirects_to(&e.action) == Some(*at)
                && self.can_be_dealt_damage(*at)
                && self.joins(eff, cx, p, &moved(q, *at))
        });
        options
    }

    /// Change the damage in `parts`, the damage dealt at the same time that one application
    /// of an effect is for: `Applied::Replaced` if something else happens instead of all of it.
    /// Each part keeps its source and whether it is combat damage. `rest`: the step's other
    /// events.
    fn change_damage(
        &mut self,
        eff: &Effect,
        cx: Ctx,
        parts: &mut [Pending],
        rest: &[Event],
    ) -> Applied {
        self.requiring = eff.source;
        match &eff.action {
            Action::MultiplyDamage { factor } => {
                for p in parts {
                    let n = p.ev.amount().saturating_mul(*factor);
                    set_damage(&mut p.ev, n);
                }
                Applied::Continue
            }
            Action::AddDamage { amount } => {
                // Once: damage one source deals to one recipient is in several parts only
                // because it was redirected.
                let n = parts[0].ev.amount().saturating_add(*amount);
                set_damage(&mut parts[0].ev, n);
                Applied::Continue
            }
            Action::Prevent { amount, then } | Action::PreventEach { amount, then } => {
                self.prevent_damage(eff, cx, *amount, then, parts, rest);
                Applied::Continue
            }
            Action::Redirect { to } | Action::MayRedirect { to } => {
                // CR 614.9: the effect does nothing if the new recipient can't be dealt
                // damage, or a player involved has left the game.
                if !self.can_be_dealt_damage(*to) {
                    return Applied::Continue;
                }
                if matches!(eff.action, Action::MayRedirect { .. })
                    && self.decide_one(
                        cx.you,
                        DecisionKind::Optional,
                        "614.1a",
                        describe(&parts[0].ev),
                        vec![OptionValue::Yes, OptionValue::No],
                    ) == 1
                {
                    return Applied::Continue;
                }
                for p in parts {
                    if let Event::Damage { recipient, .. } = &mut p.ev {
                        if !self.is_gone(*recipient) {
                            *recipient = *to;
                        }
                    }
                }
                Applied::Continue
            }
            Action::RedirectNext { to } => {
                // CR 614.9 (Harm's Way's ruling: "if that permanent or player can't be dealt
                // damage at the time ..., the damage can't be redirected"); the shield stays.
                if !self.can_be_dealt_damage(*to) {
                    return Applied::Continue;
                }
                for i in 0..parts.len() {
                    let Event::Damage {
                        recipient, amount, ..
                    } = parts[i].ev
                    else {
                        continue;
                    };
                    if self.is_gone(recipient) {
                        continue;
                    }
                    let others = self.shieldable(eff, cx, &parts[i + 1..], rest, false);
                    let n = self.shield_amount(eff, cx, &parts[i].ev, amount, others, false);
                    if n == 0 {
                        continue;
                    }
                    self.spend_shield(eff, n);
                    if n < amount {
                        // The rest of the damage stays with its recipient: an event of its own,
                        // of the same step, which this effect has had its opportunity on (614.5).
                        let mut rest_ev = parts[i].ev.clone();
                        set_damage(&mut rest_ev, amount - n);
                        self.split_off.push(parts[i].child(rest_ev));
                    }
                    if let Event::Damage {
                        recipient, amount, ..
                    } = &mut parts[i].ev
                    {
                        *recipient = *to;
                        *amount = n;
                    }
                }
                Applied::Continue
            }
            Action::All { actions } => {
                for a in actions {
                    let part = Effect {
                        action: a.clone(),
                        ..eff.clone()
                    };
                    match self.change_damage(&part, cx, parts, rest) {
                        Applied::Continue => {}
                        other => return other,
                    }
                }
                Applied::Continue
            }
            // "Instead ...": "that much" is all of the damage.
            _ => {
                let mut whole = parts[0].clone();
                whole.after.clear();
                for p in &parts[1..] {
                    let n = whole.ev.amount().saturating_add(p.ev.amount());
                    set_damage(&mut whole.ev, n);
                    whole.applied.extend(&p.applied);
                    whole.of_result |= p.of_result;
                }
                let result = self.apply(eff, cx, &mut whole, rest);
                parts[0].after.append(&mut whole.after);
                result
            }
        }
    }

    /// Whether this is a player who has left the game.
    fn is_gone(&self, t: Target) -> bool {
        matches!(t, Target::Player(p) if self.state.player(p).is_none_or(|x| x.left_game))
    }

    /// One application of a prevention effect to `parts` (see [`Engine::change_damage`]).
    fn prevent_damage(
        &mut self,
        eff: &Effect,
        cx: Ctx,
        how: PreventAmount,
        then: &[Template],
        parts: &mut [Pending],
        rest: &[Event],
    ) {
        // Damage that can't be prevented: applied, prevents nothing, shields not reduced (CR
        // 615.12).
        let can = |p: &Pending| match p.ev {
            Event::Damage {
                preventable: true,
                amount,
                ..
            } => amount,
            _ => 0,
        };
        let all: u32 = parts.iter().map(can).fold(0, u32::saturating_add);
        // What it prevents in all of the parts together.
        let mut left = match how {
            PreventAmount::Up(k) => k.min(all),
            PreventAmount::HalfRoundedUp => all.div_ceil(2),
            PreventAmount::All | PreventAmount::Shield => all,
        };
        let mut counts = vec![];
        for i in 0..parts.len() {
            let amount = can(&parts[i]);
            let ev = parts[i].ev.clone();
            let n = match how {
                _ if amount == 0 => 0,
                PreventAmount::All => amount,
                PreventAmount::Shield => {
                    let others = self.shieldable(eff, cx, &parts[i + 1..], rest, true);
                    let n = self.shield_amount(eff, cx, &ev, amount, others, true);
                    self.spend_shield(eff, n);
                    n
                }
                PreventAmount::Up(_) | PreventAmount::HalfRoundedUp => {
                    // To several recipients: "you decide how to divide the prevention effect"
                    // (Cover of Winter's ruling).
                    let elsewhere = |q: &&Pending| recipient_of(&q.ev) != recipient_of(&ev);
                    let later = &parts[i + 1..];
                    let others = match later.iter().any(|q| elsewhere(&q)) {
                        true => later.iter().map(can).fold(0, u32::saturating_add),
                        false => 0,
                    };
                    self.divide(
                        left,
                        amount,
                        others,
                        self.affected_player(&ev),
                        "615.10",
                        &ev,
                    )
                }
            };
            left -= n.min(left);
            set_damage(&mut parts[i].ev, ev.amount() - n);
            let Some(recipient) = recipient_of(&ev) else {
                continue;
            };
            if let Some(f) = self.frames.last_mut() {
                let rec = f.prevented.entry(eff.id).or_insert(Prevented {
                    effect: eff.id,
                    amount: 0,
                    recipients: vec![],
                });
                rec.amount = rec.amount.saturating_add(n);
                if n > 0 && !rec.recipients.contains(&recipient) {
                    rec.recipients.push(recipient);
                }
            }
            counts.push(DamageCount {
                prevented: n,
                all: ev.amount(),
            });
        }
        if then.is_empty() {
            return;
        }
        // CR 615.5: the rest of the effect happens right after; not for each of the damage
        // events it applies to at the same time, unless the wording is about each source's.
        if matches!(eff.action, Action::PreventEach { .. })
            || eff.once_for.is_some_and(|o| o.each_source)
        {
            let mut count = DamageCount {
                prevented: 0,
                all: 0,
            };
            for c in counts {
                add_to(&mut count.prevented, c.prevented);
                add_to(&mut count.all, c.all);
            }
            let p = parts[0].clone();
            let steps: Vec<Vec<Pending>> = then
                .iter()
                .filter(|t| !gains_life(t))
                .map(|t| self.additional_effect(t, eff, cx, &p, count))
                .collect();
            parts[0].after.extend(steps);
            for t in then.iter().filter(|t| gains_life(t)) {
                let gains = self.instantiate(t, eff, cx, &p, None, Some(count));
                self.gains.extend(gains);
            }
            return;
        }
        for (p, count) in parts.iter().zip(counts) {
            let Event::Damage {
                source, recipient, ..
            } = p.ev
            else {
                continue;
            };
            let about = happens_once_for(&eff.origin, then, source, recipient);
            let Some(waiting) = self.thens.last_mut() else {
                continue;
            };
            let same =
                |x: &&mut PendingThen| x.effect.id == eff.id && x.about == about && !x.gained;
            match waiting.iter_mut().find(same) {
                Some(x) => {
                    add_to(&mut x.total.prevented, count.prevented);
                    add_to(&mut x.total.all, count.all);
                }
                None => waiting.push(PendingThen {
                    effect: eff.clone(),
                    cx,
                    about,
                    at: p.clone(),
                    total: count,
                    gained: false,
                }),
            }
        }
    }

    fn spend_shield(&mut self, eff: &Effect, n: u32) {
        if let Some(e) = self.effects.iter_mut().find(|e| e.id == eff.id) {
            e.shield = Some(e.shield.unwrap_or(0).saturating_sub(n));
        }
    }

    /// How much damage a shield could still be spent on after the part of an application it
    /// is being spent on: `later`, the parts after it, and what matches in the `rest` of the step.
    fn shieldable(
        &self,
        eff: &Effect,
        cx: Ctx,
        later: &[Pending],
        rest: &[Event],
        prevention: bool,
    ) -> u32 {
        later
            .iter()
            .map(|p| &p.ev)
            .chain(rest)
            .filter(|r| match r {
                Event::Damage { preventable, .. } => *preventable || !prevention,
                _ => false,
            })
            .filter(|r| self.pattern_matches(&eff.pattern, r, cx))
            .map(|r| r.amount())
            .fold(0u32, u32::saturating_add)
    }

    /// How much of a prevention shield to spend on this damage (CR 615.7), or of a
    /// "the next N damage ... is dealt to ... instead" effect's (`prevention` false).
    fn shield_amount(
        &mut self,
        eff: &Effect,
        cx: Ctx,
        ev: &Event,
        amount: u32,
        others: u32,
        prevention: bool,
    ) -> u32 {
        let rem = self
            .effects
            .iter()
            .find(|e| e.id == eff.id)
            .and_then(|e| e.shield)
            .unwrap_or(0);
        // A prevention shield: the player or the controller of the permanent (615.7). The
        // next N damage redirected: "You choose which 2 damage is redirected" (Harm's Way).
        let (chooser, rule) = if prevention {
            (self.affected_player(ev), "615.7")
        } else {
            (cx.you, "614.9")
        };
        self.divide(rem, amount, others, chooser, rule, ev)
    }

    /// How much of the `rem` damage an effect can still prevent or redirect it does of this
    /// event's `amount`, when it could do it of `others` more.
    fn divide(
        &mut self,
        rem: u32,
        amount: u32,
        others: u32,
        chooser: PlayerId,
        rule: &str,
        ev: &Event,
    ) -> u32 {
        let hi = rem.min(amount);
        let lo = rem
            .min(amount.saturating_add(others))
            .saturating_sub(others)
            .min(hi);
        if lo == hi {
            return hi;
        }
        let opts: Vec<OptionValue> = (lo..=hi)
            .rev()
            .map(|n| OptionValue::Amount(n as i64))
            .collect();
        let i = self.decide_one(
            chooser,
            DecisionKind::ShieldAmount,
            rule,
            describe(ev),
            opts,
        );
        hi - i as u32
    }

    /// The steps that do what is required as a permanent enters. The objects it moves are
    /// chosen now (CR 614.13a, 614.12b: what they're spent on can't be paid with them
    /// again), and the life it takes is committed until it's paid. `is_cost`: it is a cost,
    /// already found payable, and what is chosen for one part leaves the others payable (CR
    /// 118.3); else instructions, each followed as far as possible (609.3).
    fn entry_costs(
        &mut self,
        cost: &[Template],
        is_cost: bool,
        eff: &Effect,
        cx: Ctx,
        p: &Pending,
    ) -> Vec<Vec<Pending>> {
        let mut steps = vec![];
        for (i, t) in cost.iter().enumerate() {
            let mut step = vec![];
            for mut q in self.instantiate(t, eff, cx, p, None, None) {
                if let Event::PayLife { player, amount } = q.ev {
                    if let Some(f) = self.frames.last_mut() {
                        *f.life_committed.entry(player).or_default() += amount as i64;
                    }
                    q.commits = Some((player, amount as i64));
                }
                match object_choice(&q.ev) {
                    Some(c) if c.count.is_some() && p.ev.entering().is_some() => {
                        let cands = self.candidates(&c, true);
                        let later: Vec<CostPart> = cost[i + 1..]
                            .iter()
                            .filter(|_| is_cost)
                            .filter_map(|t| self.cost_part(t, cx, &p.ev))
                            .collect();
                        let chosen = if later.is_empty() {
                            self.choose_objects(c.player, cands, c.count, &q.ev)
                        } else {
                            self.choose_leaving(c.player, cands, c.count, &q.ev, &later)
                        };
                        self.choose_to_move(&chosen);
                        step.extend(chosen.into_iter().map(|o| q.child(c.moves(o))));
                    }
                    _ => step.push(q),
                }
            }
            steps.push(step);
        }
        steps
    }

    /// Objects chosen to change zones as a permanent enters can't be chosen for another
    /// (CR 614.13a).
    fn choose_to_move(&mut self, chosen: &[ObjectId]) {
        if let Some(f) = self.frames.last_mut() {
            f.chosen.extend(chosen);
        }
    }

    /// Whether an effect that modifies how a permanent enters can have a player choose this
    /// object to change zones: not one "entering or leaving any zone at the same time that
    /// object is entering" (CR 614.13a), nor one already chosen that way.
    fn stays(&self, id: ObjectId) -> bool {
        !self.entering.contains(&id)
            && self.frames.last().is_none_or(|f| {
                !f.moved.contains_key(&id)
                    && !f.to_move.contains(&id)
                    && !f.taken.contains(&id)
                    && !f.chosen.contains(&id)
                    && f.before.obj(id).map(|o| o.zone) == self.state.obj(id).map(|o| o.zone)
            })
    }

    /// How many of the step's next events have to be processed before this action can be
    /// judged: if it has a player choose objects that will change zones as a permanent
    /// enters, that player's events that may move such objects or not (a destruction that
    /// may be regenerated); if it's a floor on a life total, the life gained in the same
    /// damage event.
    fn unsettled(&self, action: &Action, cx: Ctx, ev: &Event, rest: &[Event]) -> Option<usize> {
        if let (Action::LifeFloor { .. }, Some((player, _))) = (action, life_lost(ev)) {
            // Whether it applies depends on the life the player gains in the damage event.
            return rest
                .iter()
                .rposition(|e| matches!(e, Event::GainLife { player: p, .. } if *p == player))
                .map(|i| i + 1);
        }
        ev.entering()?;
        let from = match action {
            Action::EnterMoveChosen { from, .. } => vec![*from],
            Action::EnterAsCopyOfOneExiled { .. } => vec![Zone::Graveyard],
            Action::EnterOptionalCost { cost }
            | Action::IfYouDo { cost, .. }
            | Action::Before { events: cost } => cost
                .iter()
                .filter_map(|t| {
                    let e = self.choice(t, cx, ev, None, None)?;
                    object_choice(&e)
                        .filter(|c| c.count.is_some())
                        .map(|c| c.zone)
                })
                .collect(),
            _ => return None,
        };
        rest.iter()
            .rposition(|e| {
                e.entering().is_none()
                    && self.affected_player(e) == cx.you
                    && match e {
                        Event::ZoneChange(z) => from.contains(&z.from),
                        _ => object_choice(e).is_some_and(|c| from.contains(&c.zone)),
                    }
            })
            .map(|i| i + 1)
    }

    /// Whether a cost can be paid in full, all its parts together (CR 118.3): one that can't
    /// be isn't offered (608.2d), and none of it is paid (README reading 4). What other
    /// effects of the step already spend is gone (614.12b, 614.13a), and an event that can't
    /// happen can't be paid with (614.17b). A player who has left the game pays nothing, nor,
    /// if it's `optional`, chooses to have it paid (800.4f). The error says why not.
    fn cost_payable(
        &self,
        cost: &[Template],
        optional: bool,
        cx: Ctx,
        ev: &Event,
    ) -> Result<(), &'static str> {
        const LEFT: &str = "for a player who has left the game (CR 800.4f)";
        const SHORT: &str = "that can't be paid in full (CR 118.3)";
        const CANT: &str = "that can't be paid (CR 119.8, 614.17b)";
        if optional && self.has_left_game(cx.you) {
            return Err(LEFT);
        }
        let mut life = self
            .frames
            .last()
            .map(|f| f.life_committed.clone())
            .unwrap_or_default();
        let mut parts = vec![];
        for t in cost {
            // An instruction that names no player is its controller's.
            let p = self.player_expr(t.who().unwrap_or(PlayerExpr::You), cx, ev, None);
            if self.has_left_game(p) {
                return Err(LEFT);
            }
            match t {
                Template::PayLife { amount, .. } => {
                    let amount = self.amount_expr(*amount, ev, None);
                    let payment = Event::PayLife { player: p, amount };
                    if self.restricted_by(&payment).is_some() {
                        return Err(CANT);
                    }
                    let n = i64::from(amount);
                    let paid = life.entry(p).or_default();
                    *paid += n;
                    // CR 119.4, 614.12b
                    if n > 0 && self.state.player(p).is_none_or(|x| x.life < *paid) {
                        return Err(SHORT);
                    }
                }
                Template::Reveal {
                    player,
                    filter,
                    behold,
                } => {
                    if self.revealable(*player, filter, *behold, cx, ev).is_empty() {
                        return Err(SHORT);
                    }
                }
                _ => parts.extend(self.cost_part(t, cx, ev)),
            }
        }
        all_fit(&parts).then_some(()).ok_or(SHORT)
    }

    /// The part of a cost that has a player choose a number of objects to move.
    fn cost_part(&self, t: &Template, cx: Ctx, ev: &Event) -> Option<CostPart> {
        let e = self.choice(t, cx, ev, None, None)?;
        let c = object_choice(&e)?;
        Some(CostPart {
            count: c.count? as usize,
            from: self.candidates(&c, ev.entering().is_some()),
        })
    }

    /// The objects a player can choose to move: not one a "can't" effect keeps where it is
    /// (CR 608.2d, 614.17b), nor, as a permanent enters, one that moves otherwise (614.13a).
    fn candidates(&self, c: &ObjectChoice, entering: bool) -> Vec<ObjectId> {
        let mut cands = self.choosable(c.player, c.zone, c.filter, None);
        cands.retain(|o| (!entering || self.stays(*o)) && self.can_move(c, *o));
        cands
    }

    fn can_move(&self, c: &ObjectChoice, o: ObjectId) -> bool {
        self.restricted_by(&c.moves(o)).is_none()
    }

    /// [`Self::choose_objects`] for a part of a cost that can be paid in full, so that its
    /// `later` parts still can be. An answer that leaves them unpayable isn't valid.
    fn choose_leaving(
        &mut self,
        p: PlayerId,
        mut cands: Vec<ObjectId>,
        count: Option<u32>,
        ev: &Event,
        later: &[CostPart],
    ) -> Vec<ObjectId> {
        let n = count.map_or(cands.len(), |n| n as usize);
        let this = CostPart {
            count: n,
            from: cands.clone(),
        };
        // Whether these can be among the objects chosen.
        let fits = |chosen: &[ObjectId]| {
            let without = |part: &CostPart, count: usize| CostPart {
                count,
                from: (part.from.iter().copied())
                    .filter(|o| !chosen.contains(o))
                    .collect(),
            };
            let mut parts = vec![without(&this, n - chosen.len())];
            parts.extend(later.iter().map(|l| without(l, l.count)));
            all_fit(&parts)
        };
        if n > 0 {
            cands.retain(|o| fits(&[*o]));
        }
        let chosen = self.choose_objects(p, cands.clone(), count, ev);
        if fits(&chosen) {
            return chosen;
        }
        let mut first: Vec<ObjectId> = vec![];
        for o in &cands {
            if first.len() < n {
                first.push(*o);
                if !fits(&first) {
                    first.pop();
                }
            }
        }
        if let Some(d) = self.out.decisions.last_mut() {
            d.chosen = (0..cands.len())
                .filter(|i| first.contains(&cands[*i]))
                .collect();
            d.defaulted = matches!(self.policy, Policy::Scripted(_));
        }
        first
    }

    /// The cards `player` could reveal from their hand (and, to behold, the permanents
    /// they control) matching `filter`, other than the entering object. A card entering
    /// the battlefield from that hand at the same time can be revealed (Port Town's
    /// ruling: "you may reveal the other land"); a permanent entering at the same time
    /// isn't on the battlefield yet.
    fn revealable(
        &self,
        player: PlayerExpr,
        filter: &ObjFilter,
        behold: bool,
        cx: Ctx,
        ev: &Event,
    ) -> Vec<ObjectId> {
        let p = self.player_expr(player, cx, ev, None);
        let me = ev.entering().map(|z| z.object);
        let fcx = Ctx {
            you: p,
            this: cx.this,
        };
        self.state
            .objects
            .iter()
            .filter(|o| Some(o.id) != me)
            .filter(|o| match o.zone {
                Zone::Hand => o.owner == p,
                Zone::Battlefield => {
                    behold && o.controller_or_owner() == p && self.was_on_battlefield(o.id)
                }
                _ => false,
            })
            .filter(|o| filter_matches(filter, &self.view(o.id).unwrap(), fcx))
            .map(|o| o.id)
            .collect()
    }

    /// Objects `p` could choose in `zone` matching `filter` (its "you" is `p`).
    fn choosable(
        &self,
        p: PlayerId,
        zone: Zone,
        filter: &ObjFilter,
        this: Option<ObjectId>,
    ) -> Vec<ObjectId> {
        let cx = Ctx { you: p, this };
        self.state
            .objects
            .iter()
            .filter(|o| o.zone == zone && !self.entering.contains(&o.id))
            .filter(|o| zone != Zone::Battlefield || self.was_on_battlefield(o.id))
            .filter(|o| match zone {
                Zone::Battlefield => o.controller_or_owner() == p,
                Zone::Hand | Zone::Graveyard | Zone::Library => o.owner == p,
                _ => true,
            })
            .filter(|o| filter_matches(filter, &self.view(o.id).unwrap(), cx))
            .map(|o| o.id)
            .collect()
    }

    fn player_expr(&self, e: PlayerExpr, cx: Ctx, ev: &Event, bind: Option<PlayerId>) -> PlayerId {
        match e {
            PlayerExpr::You => cx.you,
            PlayerExpr::EventPlayer => self.affected_player(ev),
            PlayerExpr::Mover => match ev {
                Event::ZoneChange(z) => z.by.unwrap_or_else(|| self.affected_player(ev)),
                _ => self.affected_player(ev),
            },
            PlayerExpr::Each => bind.unwrap_or(cx.you),
            PlayerExpr::Is(p) => p,
        }
    }

    fn amount_expr(&self, a: AmountExpr, ev: &Event, prevented: Option<DamageCount>) -> u32 {
        match a {
            AmountExpr::Fixed(n) => n,
            AmountExpr::EventAmount => prevented.map_or_else(|| ev.amount(), |c| c.prevented),
            AmountExpr::EventDamage => prevented.map_or_else(|| ev.amount(), |c| c.all),
        }
    }

    /// An additional effect of a prevention effect, for `total` damage. "The rest
    /// of the effect takes place immediately afterward" (CR 615.5): these are new events, not
    /// ones that replace the damage, so every effect has its opportunity on them (README
    /// reading 27).
    fn additional_effect(
        &mut self,
        t: &Template,
        eff: &Effect,
        cx: Ctx,
        p: &Pending,
        total: DamageCount,
    ) -> Vec<Pending> {
        self.requiring = eff.source;
        let mut out = self.instantiate(t, eff, cx, p, None, Some(total));
        for q in &mut out {
            q.applied.clear();
            q.lineage = 0;
            q.of_result = false;
            q.of_damage = matches!(q.ev, Event::Damage { .. });
            q.additional = true;
        }
        out
    }

    /// The event of an instruction that has a player choose objects to move.
    fn choice(
        &self,
        t: &Template,
        cx: Ctx,
        ev: &Event,
        bind: Option<PlayerId>,
        prevented: Option<DamageCount>,
    ) -> Option<Event> {
        let pl = |e: PlayerExpr| self.player_expr(e, cx, ev, bind);
        Some(match t {
            Template::Sacrifice {
                player,
                filter,
                count,
            } => Event::Sacrifice {
                player: pl(*player),
                filter: self.bind_this(filter, cx),
                count: *count,
            },
            Template::SacrificeThatMany { player, filter } => Event::Sacrifice {
                player: pl(*player),
                filter: self.bind_this(filter, cx),
                count: Some(self.amount_expr(AmountExpr::EventAmount, ev, prevented)),
            },
            Template::Discard {
                player,
                filter,
                count,
            } => Event::Discard {
                player: pl(*player),
                filter: self.bind_this(filter, cx),
                count: *count,
            },
            Template::MoveChosen {
                player,
                zone,
                filter,
                count,
                to,
            } => Event::MoveChosen {
                player: pl(*player),
                zone: *zone,
                filter: self.bind_this(filter, cx),
                count: *count,
                to: *to,
            },
            _ => return None,
        })
    }

    /// Turn an effect's instruction into events (one simultaneous step).
    fn instantiate(
        &mut self,
        t: &Template,
        eff: &Effect,
        cx: Ctx,
        p: &Pending,
        bind: Option<PlayerId>,
        prevented: Option<DamageCount>,
    ) -> Vec<Pending> {
        let ev = &p.ev;
        let pl = |s: &Self, e: PlayerExpr| s.player_expr(e, cx, ev, bind);
        let amt = |s: &Self, a: AmountExpr| s.amount_expr(a, ev, prevented);
        let out: Vec<Event> = match t {
            Template::MoveEventObject { to } => match ev {
                Event::ZoneChange(z) => {
                    let mut m = z.clone();
                    m.to = *to;
                    m.enter = EnterStatus::default();
                    vec![Event::ZoneChange(m)]
                }
                _ => vec![],
            },
            Template::CreateTokens {
                controller,
                count,
                token,
            } => {
                vec![Event::CreateTokens {
                    controller: pl(self, *controller),
                    count: amt(self, *count),
                    token: token.clone(),
                    by_effect: true,
                }]
            }
            Template::Draw { player, count } => vec![Event::Draw {
                player: pl(self, *player),
                count: amt(self, *count),
                produced_by: None,
            }],
            Template::GainLife { player, amount } => vec![Event::GainLife {
                player: pl(self, *player),
                amount: amt(self, *amount),
                source: eff.source,
            }],
            Template::LoseLife { player, amount } => vec![Event::LoseLife {
                player: pl(self, *player),
                amount: amt(self, *amount),
                from_damage: false,
            }],
            Template::PayLife { player, amount } => vec![Event::PayLife {
                player: pl(self, *player),
                amount: amt(self, *amount),
            }],
            Template::Damage { source, to, amount } => {
                let src = self.obj_expr(*source, eff, ev);
                let recipient = self.recipient_expr(*to, cx, ev, bind);
                match (src, recipient) {
                    (Some(s), Some(r)) => vec![Event::Damage {
                        source: s,
                        recipient: r,
                        amount: amt(self, *amount),
                        combat: false,
                        preventable: true,
                        produced_by: None,
                    }],
                    _ => vec![],
                }
            }
            Template::PutCounters {
                on,
                counter,
                amount,
            } => match self.recipient_expr(*on, cx, ev, bind) {
                Some(r) => vec![Event::PutCounters {
                    target: r,
                    counter: counter.clone(),
                    amount: amt(self, *amount),
                    by_effect: true,
                    // The effect's controller puts them (README reading 16).
                    by: Some(cx.you),
                    parts: vec![],
                }],
                None => vec![],
            },
            Template::RemoveCounters {
                on,
                counter,
                amount,
            } => match self.recipient_expr(*on, cx, ev, bind) {
                Some(r) => vec![Event::RemoveCounters {
                    target: r,
                    counter: counter.clone(),
                    amount: amt(self, *amount),
                }],
                None => vec![],
            },
            Template::Sacrifice { .. }
            | Template::SacrificeThatMany { .. }
            | Template::Discard { .. }
            | Template::MoveChosen { .. } => self
                .choice(t, cx, ev, bind, prevented)
                .into_iter()
                .collect(),
            Template::ExileTop { player, count } => vec![Event::ExileTop {
                player: pl(self, *player),
                count: amt(self, *count),
            }],
            Template::Mill { player, count } => vec![Event::Mill {
                player: pl(self, *player),
                count: amt(self, *count),
            }],
            Template::LookAtTopPutOneInHand { player, count } => {
                vec![Event::LookAtTopPutOneInHand {
                    player: pl(self, *player),
                    count: *count,
                }]
            }
            Template::WinGame { player } => vec![Event::WinGame {
                player: pl(self, *player),
            }],
            Template::LoseGame { player } => vec![Event::LoseGame {
                player: pl(self, *player),
            }],
            Template::SetLife { player, amount } => vec![Event::SetLife {
                player: pl(self, *player),
                amount: amt(self, *amount),
                source: eff.source,
            }],
            Template::MoveAll { player, zones, to } => vec![Event::MoveAll {
                player: pl(self, *player),
                zones: zones.clone(),
                to: *to,
            }],
            Template::RemoveAllDamage { object } => self
                .obj_expr(*object, eff, ev)
                .map(|o| Event::RemoveAllDamage { object: o })
                .into_iter()
                .collect(),
            Template::Destroy { object } => match self.obj_expr(*object, eff, ev) {
                Some(o) => {
                    let mut z =
                        ZoneChange::new(o, Zone::Battlefield, Zone::Graveyard, Cause::Destroy);
                    if let Event::ZoneChange(d) = ev {
                        if matches!(d.cause, Cause::Destroy | Cause::StateBasedDestroy) {
                            // What destroyed the replaced permanent destroys this one
                            // (umbra armor's ruling).
                            z.cause = d.cause;
                            z.produced_by = d.produced_by;
                        }
                    }
                    vec![Event::ZoneChange(z)]
                }
                None => vec![],
            },
            // Revealing moves nothing (CR 701.20b).
            Template::Reveal { .. } => vec![],
            Template::May { template } => {
                let mut out = self.instantiate(template, eff, cx, p, bind, prevented);
                for q in &mut out {
                    q.may = Some((cx.you, eff.source));
                }
                return out;
            }
            Template::ForEach { players, template } => {
                let ps: Vec<PlayerId> = self
                    .state
                    .apnap()
                    .into_iter()
                    .filter(|x| self.state.player(*x).is_some_and(|y| !y.left_game))
                    .filter(|x| *players == PlayersExpr::Each || *x != cx.you)
                    .collect();
                return ps
                    .into_iter()
                    .flat_map(|b| self.instantiate(template, eff, cx, p, Some(b), prevented))
                    .collect();
            }
        };
        out.into_iter().map(|e| p.child(e)).collect()
    }

    /// "this" in an instruction's filter means the effect's object; make it concrete.
    fn bind_this(&self, f: &ObjFilter, cx: Ctx) -> ObjFilter {
        let mut f = f.clone();
        if f.this {
            f.this = false;
            f.is = cx.this;
        }
        if f.other {
            f.other = false;
            if let Some(t) = cx.this {
                f.not_is.push(t);
            }
        }
        f
    }

    fn obj_expr(&self, e: ObjExpr, eff: &Effect, ev: &Event) -> Option<ObjectId> {
        match e {
            ObjExpr::Source => eff.source,
            ObjExpr::Is(o) => Some(o),
            ObjExpr::EventObject => event_objects(ev).first().copied(),
        }
    }

    fn recipient_expr(
        &mut self,
        e: RecipientExpr,
        cx: Ctx,
        ev: &Event,
        bind: Option<PlayerId>,
    ) -> Option<Target> {
        match e {
            RecipientExpr::Player(p) => Some(Target::Player(self.player_expr(p, cx, ev, bind))),
            RecipientExpr::Object(o) => match o {
                ObjExpr::Is(id) => Some(Target::Object(id)),
                ObjExpr::Source => cx.this.map(Target::Object),
                ObjExpr::EventObject => event_objects(ev).first().map(|x| Target::Object(*x)),
            },
            RecipientExpr::EventRecipient => match ev {
                Event::Damage { recipient, .. } => Some(*recipient),
                Event::PutCounters { target, .. } => Some(*target),
                _ => None,
            },
            RecipientExpr::ChooseAny => {
                let mut opts: Vec<OptionValue> = self
                    .state
                    .apnap()
                    .into_iter()
                    .filter(|p| self.state.player(*p).is_some_and(|x| !x.left_game))
                    .map(|p| OptionValue::Target(Target::Player(p)))
                    .collect();
                opts.extend(
                    self.state
                        .objects
                        .iter()
                        .filter(|o| o.zone == Zone::Battlefield)
                        .filter(|o| {
                            [CardType::Creature, CardType::Planeswalker, CardType::Battle]
                                .iter()
                                .any(|t| o.chars.has_type(*t))
                        })
                        .map(|o| OptionValue::Target(Target::Object(o.id))),
                );
                if opts.is_empty() {
                    return None;
                }
                let i = self.decide_one(
                    cx.you,
                    DecisionKind::ChooseTarget,
                    "614.1a",
                    describe(ev),
                    opts.clone(),
                );
                match &opts[i] {
                    OptionValue::Target(t) => Some(*t),
                    _ => None,
                }
            }
        }
    }

    // ------------------------------------------------------------ expansion

    /// The top `n` cards of a player's library, for an event that moves them.
    fn take_top(&mut self, p: PlayerId, n: u32) -> Vec<ObjectId> {
        let cards = self.library_top(p, n as usize);
        if let Some(f) = self.frames.last_mut() {
            f.taken.extend(&cards);
        }
        cards
    }

    fn library_top(&self, p: PlayerId, n: usize) -> Vec<ObjectId> {
        // Cards entering the battlefield from the library aren't included (CR 614.13b), nor
        // are those another event of the step already takes from it.
        let taken = self.frames.last().map(|f| &f.taken);
        self.state
            .player(p)
            .map(|pl| {
                pl.library
                    .iter()
                    .copied()
                    .filter(|c| !self.entering.contains(c))
                    .filter(|c| taken.is_none_or(|t| !t.contains(c)))
                    .take(n)
                    .collect()
            })
            .unwrap_or_default()
    }

    /// Expand an instruction (other than draws) into the events it consists of, all at the
    /// same time. They are the instruction's own events: an effect that already had its
    /// opportunity on it (or on the event it replaced) gets none on them (CR 614.5; Thought
    /// Reflection's "draw two cards instead" isn't doubled again).
    fn expand(&mut self, p: &Pending) -> Vec<Pending> {
        let ev = &p.ev;
        if let Some(c) = object_choice(ev) {
            let mut cands = self.choosable(c.player, c.zone, c.filter, None);
            if let (Some(_), Some(f)) = (c.count, self.frames.last()) {
                // Nor one that can't move (608.2d; Assault Suit's ruling: "you must
                // sacrifice one of them").
                cands.retain(|o| !f.picked.contains(o) && self.can_move(&c, *o));
            }
            let chosen = self.choose_objects(c.player, cands, c.count, ev);
            if let (Some(_), Some(f)) = (c.count, self.frames.last_mut()) {
                f.picked.extend(&chosen);
            }
            return chosen.into_iter().map(|o| p.child(c.moves(o))).collect();
        }
        let zc = |o: ObjectId, from: Zone, to: Zone, cause: Cause, by: PlayerId| {
            let mut z = ZoneChange::new(o, from, to, cause);
            z.by = Some(by);
            p.child(Event::ZoneChange(z))
        };
        match ev {
            Event::CreateTokens {
                controller,
                count,
                token,
                ..
            } => {
                // The tokens enter as they are created, after the effects modifying the
                // creation applied (CR 616.1g).
                let mut step = vec![];
                for _ in 0..*count {
                    let id = self.state.next_object_id();
                    self.state.objects.push(Object {
                        id,
                        owner: *controller,
                        controller: Some(*controller),
                        zone: Zone::Outside,
                        token: true,
                        chars: token.chars.clone(),
                        ..Default::default()
                    });
                    let mut z =
                        ZoneChange::new(id, Zone::Outside, Zone::Battlefield, Cause::TokenCreation);
                    z.by = Some(*controller);
                    z.enter.controller = Some(*controller);
                    z.enter.tapped = token.tapped;
                    z.enter.attacking = token.attacking;
                    z.enter.copy_of = token.copy_of;
                    step.push(p.child(Event::ZoneChange(z)));
                }
                step
            }
            Event::Mill { player, count } => {
                let cards = self.take_top(*player, *count);
                cards
                    .into_iter()
                    .map(|c| zc(c, Zone::Library, Zone::Graveyard, Cause::Mill, *player))
                    .collect()
            }
            Event::ExileTop { player, count } => {
                let cards = self.take_top(*player, *count);
                cards
                    .into_iter()
                    .map(|c| zc(c, Zone::Library, Zone::Exile, Cause::Effect, *player))
                    .collect()
            }
            Event::SetLife {
                player,
                amount,
                source,
            } => {
                // CR 119.5: the necessary amount of life is gained or lost "to end up with the
                // new total", all else that the step does to it counted (README reading 25).
                let change = i64::from(*amount).saturating_sub(self.life_so_far(*player));
                let n = u32::try_from(change.unsigned_abs()).unwrap_or(u32::MAX);
                let ev = match change {
                    0 => return vec![],
                    1.. => Event::GainLife {
                        player: *player,
                        amount: n,
                        source: *source,
                    },
                    _ => Event::LoseLife {
                        player: *player,
                        amount: n,
                        from_damage: false,
                    },
                };
                vec![p.child(ev)]
            }
            Event::MoveAll { player, zones, to } => self
                .state
                .objects
                .iter()
                .filter(|o| o.owner == *player && zones.contains(&o.zone) && o.zone != *to)
                .map(|o| zc(o.id, o.zone, *to, Cause::Effect, *player))
                .collect(),
            Event::LookAtTopPutOneInHand { player, count } => {
                let cards = self.take_top(*player, *count);
                if cards.is_empty() {
                    return vec![];
                }
                let i = if cards.len() == 1 {
                    0
                } else {
                    let opts = cards.iter().map(|c| OptionValue::Object(*c)).collect();
                    self.decide_one(
                        *player,
                        DecisionKind::ChooseObjects,
                        "608.2d",
                        describe(ev),
                        opts,
                    )
                };
                cards
                    .iter()
                    .enumerate()
                    .map(|(j, c)| {
                        zc(
                            *c,
                            Zone::Library,
                            if j == i { Zone::Hand } else { Zone::Graveyard },
                            Cause::Effect,
                            *player,
                        )
                    })
                    .collect()
            }
            _ => vec![],
        }
    }

    fn choose_objects(
        &mut self,
        p: PlayerId,
        cands: Vec<ObjectId>,
        count: Option<u32>,
        ev: &Event,
    ) -> Vec<ObjectId> {
        let n = match count {
            None => return cands,
            Some(n) => n as usize,
        };
        if cands.len() <= n {
            if cands.len() < n {
                // CR 609.3: as much as possible.
                self.out.ignored.push(Ignored {
                    event: ev.clone(),
                    reason: format!("only {} of {} possible (CR 609.3)", cands.len(), n),
                });
            }
            return cands;
        }
        let opts = cands.iter().map(|o| OptionValue::Object(*o)).collect();
        let idx = self.decide(
            p,
            DecisionKind::ChooseObjects,
            "608.2d",
            describe(ev),
            opts,
            n,
            n,
        );
        idx.into_iter().map(|i| cands[i]).collect()
    }

    // ------------------------------------------------------------ execution

    /// Counters an entering permanent can't get are left out (CR 614.17; 614.6: that
    /// part of the event is ignored).
    fn strip_blocked_counters(&mut self, ev: &mut Event) {
        let Event::ZoneChange(z) = ev else { return };
        if z.to != Zone::Battlefield || z.from == Zone::Battlefield {
            return;
        }
        let chars = self.entering_chars(z);
        let ctrl = self.would_be_controller(z);
        let mut blocked = vec![];
        for (k, n) in &z.enter.counters {
            let probe = Event::PutCounters {
                target: Target::Object(z.object),
                counter: k.clone(),
                amount: *n,
                by_effect: true,
                by: Some(self.enter_putter(z, k)),
                parts: vec![],
            };
            if self.probe_entered(z, &chars, ctrl, &probe) {
                blocked.push(k.clone());
            }
        }
        let before = ev.clone();
        let Event::ZoneChange(z) = ev else { return };
        for k in blocked {
            z.enter.set_parts(&k, &[]);
            self.out.ignored.push(Ignored {
                event: before.clone(),
                reason: format!("{k} counters can't be put on it (CR 614.17)"),
            });
        }
    }

    /// Carry out an event that happens; returns it as it happened (or `None` when it
    /// turned out impossible, CR 614.6).
    fn execute(&mut self, ev: Event) -> Option<Event> {
        let ignore = |s: &mut Self, ev: Event, why: &str| {
            s.out.ignored.push(Ignored {
                event: ev,
                reason: why.into(),
            });
            None
        };
        // What happens to a permanent that left as a cost of the step happens to it as it
        // left: the object it has become (CR 400.7) isn't affected.
        if let Event::PutCounters {
            target: Target::Object(object),
            ..
        }
        | Event::RemoveCounters {
            target: Target::Object(object),
            ..
        }
        | Event::MarkDamage { object, .. }
        | Event::Tap { object }
        | Event::Untap { object }
        | Event::TurnFaceDown { object }
        | Event::RemoveAllDamage { object }
        | Event::RemoveFromCombat { object } = &ev
        {
            if self.has_left(*object) {
                return Some(ev);
            }
        }
        match &ev {
            Event::ZoneChange(z) => {
                let Some(o) = self.state.obj(z.object) else {
                    return ignore(self, ev, "no such object");
                };
                if o.zone != z.from {
                    return ignore(self, ev, "object is no longer in that zone");
                }
                let z = z.clone();
                if z.to == Zone::Battlefield && z.from != Zone::Battlefield {
                    let chars = self.entering_chars(&z);
                    let holder = self.entering_holder(&z);
                    let ctrl = self.would_be_controller(&z);
                    let o = self.state.obj_mut(z.object).unwrap();
                    if o.zone == Zone::Stack
                        && (o.control_effect || !o.control_effects.is_empty())
                        && o.controller == Some(ctrl)
                    {
                        // An effect on a permanent spell goes on applying to the permanent, which
                        // the player who cast it controls by default (CR 110.2b, 400.7a).
                    } else {
                        forget_control(o);
                        o.default_controller = (ctrl != o.owner).then_some(ctrl);
                    }
                    o.zone = Zone::Battlefield;
                    o.controller = Some(ctrl);
                    o.tapped = z.enter.tapped;
                    o.counters = z.enter.counters.clone();
                    o.chars = chars;
                    o.abilities_from = holder.filter(|h| *h != z.object);
                    o.no_abilities = holder.is_none();
                    o.face_down = false;
                    o.face_up_chars = None;
                    o.copiable = None;
                    o.choices = z.enter.choices.clone();
                    o.in_combat = z.enter.attacking;
                    o.damage = 0;
                } else {
                    let o = self.state.obj_mut(z.object).unwrap();
                    if o.zone == Zone::Battlefield {
                        o.tapped = false;
                        o.damage = 0;
                        o.counters.clear();
                        o.in_combat = false;
                        o.abilities_from = None;
                        o.choices.clear();
                        o.no_abilities = false;
                        if std::mem::take(&mut o.face_down) {
                            // It's revealed (CR 708.9).
                            if let Some(c) = o.face_up_chars.take() {
                                o.chars = c;
                            }
                        }
                    }
                    o.zone = z.to;
                    forget_control(o);
                    o.controller = matches!(z.to, Zone::Stack).then_some(o.owner);
                    // A new object (CR 400.7), with only the counters it's put there with.
                    o.counters = z.with_counters.clone();
                    let owner = o.owner;
                    let id = o.id;
                    for pl in &mut self.state.players {
                        pl.library.retain(|c| *c != id);
                    }
                    if z.to == Zone::Library {
                        if let Some(pl) = self.state.player_mut(owner) {
                            pl.library.insert(0, id);
                        }
                    }
                }
                self.entering.retain(|x| *x != z.object);
                Some(Event::ZoneChange(z))
            }
            Event::Damage { recipient, .. } => {
                if !self.can_be_dealt_damage(*recipient) {
                    return ignore(self, ev, "damage can't be dealt to that (CR 120.1a)");
                }
                Some(ev)
            }
            Event::GainLife { player, amount, .. } => {
                let life = &mut self.state.player_mut(*player)?.life;
                *life = life.saturating_add(i64::from(*amount));
                Some(ev)
            }
            Event::LoseLife { player, amount, .. } | Event::PayLife { player, amount } => {
                let life = &mut self.state.player_mut(*player)?.life;
                *life = life.saturating_sub(i64::from(*amount));
                Some(ev)
            }
            Event::PutCounters {
                target,
                counter,
                amount,
                ..
            } => {
                let m = match target {
                    Target::Player(p) => &mut self.state.player_mut(*p)?.counters,
                    Target::Object(o) => &mut self.state.obj_mut(*o)?.counters,
                };
                let n = m.entry(counter.clone()).or_default();
                *n = n.saturating_add(*amount);
                Some(ev)
            }
            Event::RemoveCounters {
                target,
                counter,
                amount,
            } => {
                let m = match target {
                    Target::Player(p) => &mut self.state.player_mut(*p)?.counters,
                    Target::Object(o) => &mut self.state.obj_mut(*o)?.counters,
                };
                let e = m.entry(counter.clone()).or_default();
                *e = e.saturating_sub(*amount);
                Some(ev)
            }
            Event::MarkDamage { object, amount } => {
                let o = self.state.obj_mut(*object)?;
                o.damage = o.damage.saturating_add(*amount);
                Some(ev)
            }
            Event::Draw { player, .. } => {
                let pl = self.state.player_mut(*player)?;
                if pl.library.is_empty() {
                    // An attempt (CR 121.4): no card is drawn (121.1).
                    pl.drew_from_empty_library = true;
                    return Some(ev);
                }
                pl.cards_drawn_this_step = pl.cards_drawn_this_step.saturating_add(1);
                let c = pl.library.remove(0);
                if let Some(o) = self.state.obj_mut(c) {
                    o.zone = Zone::Hand;
                }
                Some(ev)
            }
            Event::Tap { object } => {
                self.state.obj_mut(*object)?.tapped = true;
                Some(ev)
            }
            Event::Untap { object } => {
                self.state.obj_mut(*object)?.tapped = false;
                Some(ev)
            }
            Event::TurnFaceDown { object } => {
                let o = self.state.obj_mut(*object)?;
                if o.zone != Zone::Battlefield || o.face_down {
                    return None; // CR 708.2b
                }
                o.face_down = true;
                o.face_up_chars = Some(std::mem::replace(&mut o.chars, Chars::face_down()));
                o.copiable = None;
                Some(ev)
            }
            Event::RemoveAllDamage { object } => {
                self.state.obj_mut(*object)?.damage = 0;
                Some(ev)
            }
            Event::RemoveFromCombat { object } => {
                self.state.obj_mut(*object)?.in_combat = false;
                Some(ev)
            }
            Event::BeginStep { step, .. } => {
                self.state.step = *step;
                for p in &mut self.state.players {
                    p.cards_drawn_this_step = 0;
                }
                Some(ev)
            }
            Event::BeginTurn { player } => {
                self.state.active_player = *player;
                Some(ev)
            }
            Event::WinGame { player } => {
                let pl = self.state.player_mut(*player)?;
                if pl.cant_win {
                    return ignore(self, ev, "that player can't win the game");
                }
                pl.won = true;
                self.game_over = true;
                Some(ev)
            }
            Event::LoseGame { player } => {
                // They leave the game once the step has happened (see `leave_game`).
                self.state.player_mut(*player)?.lost = true;
                Some(ev)
            }
            _ => Some(ev),
        }
    }

    /// Whether a restriction stops counters being put on an object as it enters, judged
    /// on the object as it would exist on the battlefield.
    fn probe_entered(&self, z: &ZoneChange, chars: &Chars, ctrl: PlayerId, probe: &Event) -> bool {
        let owner = self.state.obj(z.object).map_or(ctrl, |o| o.owner);
        let token = self.state.obj(z.object).is_some_and(|o| o.token);
        // Which restrictions exist, and their "this" and "you", are judged on the
        // entering event: a permanent's own "can't have counters put on it" applies to
        // the counters it enters with (Tatterkite's ruling; CR 614.12, 122.6).
        let entering = Event::ZoneChange(z.clone());
        for r in &self.restrictions {
            let Pattern::PutCounters { on, counter, .. } = &r.pattern else {
                continue;
            };
            let Some(this) = self.origin_active(&r.origin, r.source, &entering) else {
                continue;
            };
            let cx = Ctx {
                you: self.effect_you(r.controller, &r.origin, this, &entering),
                this,
            };
            let Event::PutCounters { counter: k, .. } = probe else {
                continue;
            };
            if counter.as_ref().is_some_and(|c| c != k) {
                continue;
            }
            let v = View {
                id: z.object,
                chars,
                controller: ctrl,
                owner,
                token,
                zone: Zone::Battlefield,
                cast: z.enter.cast,
                tapped: z.enter.tapped,
                counters: &z.enter.counters,
            };
            if on
                .object
                .as_ref()
                .is_some_and(|f| filter_matches(f, &v, cx))
            {
                return true;
            }
        }
        false
    }

    /// A player in the game, or a battle, creature or planeswalker on the battlefield
    /// (CR 120.1a).
    fn can_be_dealt_damage(&self, t: Target) -> bool {
        match t {
            Target::Player(p) => self.state.player(p).is_some_and(|x| !x.left_game),
            Target::Object(o) => self.known(o).is_some_and(|o| {
                o.zone == Zone::Battlefield
                    && [CardType::Creature, CardType::Planeswalker, CardType::Battle]
                        .iter()
                        .any(|t| o.chars.has_type(*t))
            }),
        }
    }

    /// A damage event of this step that will be dealt (no restriction stops it, its
    /// recipient can be dealt damage).
    fn damage_is_dealt(&self, ev: &Event) -> bool {
        match ev {
            Event::Damage { recipient, .. } => {
                self.restricted_by(ev).is_none() && self.can_be_dealt_damage(*recipient)
            }
            _ => false,
        }
    }

    /// The results of damage that is dealt (CR 120.3, 120.4c).
    fn damage_results(&self, group: &[Event]) -> Vec<Event> {
        let mut life_loss: BTreeMap<PlayerId, u32> = BTreeMap::new();
        // The counters of one kind put on one creature or player are one event, whoever
        // puts them, with a part for each player who does (README reading 6).
        let mut counters: BTreeMap<(Target, String), Vec<CounterPart>> = BTreeMap::new();
        let mut toxic: BTreeSet<(ObjectId, PlayerId)> = BTreeSet::new();
        let mut marked: BTreeMap<ObjectId, u32> = BTreeMap::new();
        let mut removed: BTreeMap<(Target, String), u32> = BTreeMap::new();
        let mut lifelink: BTreeMap<ObjectId, (PlayerId, u32)> = BTreeMap::new();
        for ev in group {
            let Event::Damage {
                source,
                recipient,
                amount,
                combat,
                ..
            } = ev
            else {
                continue;
            };
            let src = self.known(*source);
            let kw = |k: &str| src.is_some_and(|o| o.chars.has_keyword(k));
            // The source's controller puts the counters (CR 120.3b, 120.3d).
            let by = src.map(|o| o.controller_or_owner()).unwrap_or(0);
            let part = |amount: u32| CounterPart::new(by, amount);
            match recipient {
                Target::Player(p) => {
                    if kw("infect") {
                        let key = (*recipient, "poison".to_string());
                        counters.entry(key).or_default().push(part(*amount));
                    } else {
                        add_to(life_loss.entry(*p).or_default(), *amount);
                    }
                    // Combat damage by a creature with toxic (CR 120.3g, 702.164c), however
                    // many damage events a redirection made of it.
                    let n = src
                        .filter(|o| *combat && o.chars.has_type(CardType::Creature))
                        .map_or(0, |o| o.chars.toxic);
                    if n > 0 && toxic.insert((*source, *p)) {
                        let key = (*recipient, "poison".to_string());
                        counters.entry(key).or_default().push(part(n));
                    }
                }
                Target::Object(o) => {
                    let Some(obj) = self.known(*o) else {
                        continue;
                    };
                    if obj.chars.has_type(CardType::Planeswalker) {
                        add_to(
                            removed.entry((*recipient, "loyalty".into())).or_default(),
                            *amount,
                        );
                    }
                    if obj.chars.has_type(CardType::Battle) {
                        add_to(
                            removed.entry((*recipient, "defense".into())).or_default(),
                            *amount,
                        );
                    }
                    if obj.chars.has_type(CardType::Creature) {
                        if kw("wither") || kw("infect") {
                            let key = (*recipient, "-1/-1".to_string());
                            counters.entry(key).or_default().push(part(*amount));
                        } else {
                            add_to(marked.entry(*o).or_default(), *amount);
                        }
                    }
                }
            }
            if kw("lifelink") {
                let ctrl = src.map(|o| o.controller_or_owner()).unwrap_or(0);
                let e = lifelink.entry(*source).or_insert((ctrl, 0));
                add_to(&mut e.1, *amount);
            }
        }
        let mut out = vec![];
        for (p, n) in life_loss {
            out.push(Event::LoseLife {
                player: p,
                amount: n,
                from_damage: true,
            });
        }
        for ((t, k), parts) in counters {
            // Counters that are the result of damage (CR 120.3b, 120.3d) aren't put by an
            // effect (CR 614.16), whether the damage is combat damage or not: Selesnya Loft
            // Gardens' ruling (2012-06-01), "Any -1/-1 counters that are placed on a
            // creature because of wither or infect are also not doubled." (Until another
            // effect changes their number, README reading 5.)
            let mut ev = Event::PutCounters {
                target: t,
                counter: k,
                amount: 0,
                by_effect: false,
                by: None,
                parts: vec![],
            };
            ev.set_parts(&parts);
            out.push(ev);
        }
        for (o, n) in marked {
            out.push(Event::MarkDamage {
                object: o,
                amount: n,
            });
        }
        for ((t, k), n) in removed {
            out.push(Event::RemoveCounters {
                target: t,
                counter: k,
                amount: n,
            });
        }
        for (src, (p, n)) in lifelink {
            out.push(Event::GainLife {
                player: p,
                amount: n,
                source: Some(src),
            });
        }
        out
    }
}

/// An instruction to a player to choose objects and move them.
struct ObjectChoice<'e> {
    player: PlayerId,
    zone: Zone,
    filter: &'e ObjFilter,
    /// `None`: all of them.
    count: Option<u32>,
    to: Zone,
    cause: Cause,
}

impl ObjectChoice<'_> {
    fn moves(&self, o: ObjectId) -> Event {
        let mut z = ZoneChange::new(o, self.zone, self.to, self.cause);
        z.by = Some(self.player);
        Event::ZoneChange(z)
    }
}

fn object_choice(ev: &Event) -> Option<ObjectChoice<'_>> {
    let (player, zone, filter, count, to, cause) = match ev {
        Event::Sacrifice {
            player,
            filter,
            count,
        } => (
            player,
            Zone::Battlefield,
            filter,
            *count,
            Zone::Graveyard,
            Cause::Sacrifice,
        ),
        Event::Discard {
            player,
            filter,
            count,
        } => (
            player,
            Zone::Hand,
            filter,
            Some(*count),
            Zone::Graveyard,
            Cause::Discard,
        ),
        Event::MoveChosen {
            player,
            zone,
            filter,
            count,
            to,
        } => (player, *zone, filter, Some(*count), *to, Cause::Effect),
        _ => return None,
    };
    Some(ObjectChoice {
        player: *player,
        zone,
        filter,
        count,
        to,
        cause,
    })
}

/// The object has moved, or left the game: no control effect applies to it.
fn forget_control(o: &mut Object) {
    o.control_effect = false;
    o.control_effects.clear();
    o.default_controller = None;
}

/// A part of a cost: this many of these objects.
struct CostPart {
    count: usize,
    from: Vec<ObjectId>,
}

/// Whether every part can have its number of objects, none of them used for two.
fn all_fit(parts: &[CostPart]) -> bool {
    /// Finds one more object for `part`, another part giving one up for others if need be.
    fn place(
        part: usize,
        parts: &[CostPart],
        used: &mut BTreeMap<ObjectId, usize>,
        seen: &mut BTreeSet<ObjectId>,
    ) -> bool {
        for o in &parts[part].from {
            if !seen.insert(*o) {
                continue;
            }
            let free = match used.get(o).copied() {
                None => true,
                Some(other) => place(other, parts, used, seen),
            };
            if free {
                used.insert(*o, part);
                return true;
            }
        }
        false
    }
    let mut used = BTreeMap::new();
    parts.iter().enumerate().all(|(i, part)| {
        part.count <= part.from.len()
            && (0..part.count).all(|_| place(i, parts, &mut used, &mut BTreeSet::new()))
    })
}

/// Adds to a count, saturating: amounts come from the input and can be anything.
fn add_to(n: &mut u32, k: u32) {
    *n = n.saturating_add(k);
}

/// Whether a pattern watches a destruction as such ("would be destroyed", "would be
/// destroyed as the result of an effect"), not the zone change a destruction is (CR 616.1g).
fn on_destruction(p: &Pattern) -> bool {
    matches!(p, Pattern::ZoneChange { causes, to, .. }
        if to.is_empty()
            && !causes.is_empty()
            && causes
                .iter()
                .all(|c| matches!(c, Cause::Destroy | Cause::StateBasedDestroy)))
}

/// The loss of life a payment of life contains (CR 119.4; README reading 33): none if it is of
/// 0 life.
fn loss_in_payment(ev: &Event) -> Option<Event> {
    match *ev {
        Event::PayLife { player, amount } if amount > 0 => Some(Event::LoseLife {
            player,
            amount,
            from_damage: false,
        }),
        _ => None,
    }
}

/// Who loses how much life in this event, a payment included.
fn life_lost(ev: &Event) -> Option<(PlayerId, u32)> {
    match *ev {
        Event::LoseLife { player, amount, .. } => Some((player, amount)),
        Event::PayLife { player, amount } if amount > 0 => Some((player, amount)),
        _ => None,
    }
}

/// Have the player lose this much life instead. What replaces a payment is a loss of life, not
/// a payment of another amount (README reading 33).
fn set_life_lost(ev: &mut Event, n: u32) {
    if life_lost(ev).is_some_and(|(_, old)| old == n) {
        return;
    }
    if let Some(loss) = loss_in_payment(ev) {
        *ev = loss;
    }
    if let Event::LoseLife { amount, .. } = ev {
        *amount = n;
    }
}

/// What `modify_count` makes of counters several players put (README reading 6). `each`: the
/// effect asks who puts them, and changes each of the parts that `hits` marks. Otherwise it
/// changes the total of those parts once. What isn't a change of each part (a fixed number, or
/// what the parts lose by being rounded separately) is made in one of them, which `pick` chooses
/// among two or more. Of no counters it makes none: it is about "one or more".
fn change_parts(
    parts: &[CounterPart],
    hits: &[bool],
    each: bool,
    (multiply, divide, add): (u32, u32, i64),
    mut pick: impl FnMut(&[PlayerId]) -> usize,
) -> Vec<CounterPart> {
    let scale = |n: i128| n * i128::from(multiply) / i128::from(divide.max(1));
    let mut open: Vec<usize> = (0..parts.len()).filter(|i| hits[*i]).collect();
    let mut new: Vec<i128> = parts.iter().map(|p| i128::from(p.amount)).collect();
    let old: i128 = open.iter().map(|i| new[*i]).sum();
    if old == 0 {
        return parts.to_vec();
    }
    for i in &open {
        new[*i] = scale(new[*i]);
    }
    let scaled: i128 = open.iter().map(|i| new[*i]).sum();
    let whole = if each { scaled } else { scale(old) };
    let mut change = (whole + i128::from(add)).max(0) - scaled;
    while change != 0 {
        if change < 0 {
            open.retain(|i| new[*i] > 0);
        }
        let k = match open.len() {
            0 => break,
            1 => 0,
            _ => pick(&open.iter().map(|i| parts[*i].by).collect::<Vec<_>>()),
        };
        // A part can't lose more than it has: the rest is taken from another.
        let n = &mut new[open.remove(k)];
        *n += change;
        change = (*n).min(0);
        *n = (*n).max(0);
    }
    let part = |(p, n): (&CounterPart, i128)| CounterPart {
        amount: u32::try_from(n).unwrap_or(u32::MAX),
        ..*p
    };
    parts.iter().zip(new).map(part).collect()
}

/// The counters event one player's part would be if it were alone.
fn only_part(ev: &Event, part: CounterPart) -> Event {
    let mut one = ev.clone();
    one.set_parts(&[part]);
    one
}

/// Whether an effect asks who puts the counters ("if you would put", "if an opponent would
/// put"): it then applies to those players' parts, not to the whole event.
fn asks_who(p: &Pattern) -> bool {
    match p {
        Pattern::AnyOf { patterns } => patterns.iter().any(asks_who),
        Pattern::PutCounters { by, .. } => by.is_some_and(|r| r != PlayerRel::Any),
        _ => false,
    }
}

/// Cut a sequence before the first instruction after its first that sets a life total, and
/// return the rest.
fn split_at_set_life(seq: &mut Vec<Pending>) -> Vec<Pending> {
    let i = seq
        .iter()
        .skip(1)
        .position(|q| matches!(q.ev, Event::SetLife { .. }));
    i.map_or(vec![], |i| seq.split_off(i + 1))
}

/// Take the events that set a life total out of a list, each with the events after it of the
/// same sequence.
fn hold_set_life(evs: &mut Vec<Pending>) -> Vec<Vec<Pending>> {
    let mut held: Vec<Vec<Pending>> = vec![];
    for p in std::mem::take(evs) {
        let sequence = held
            .iter_mut()
            .find(|h| h.first().is_some_and(|f| f.lineage == p.lineage));
        match sequence {
            Some(h) => h.push(p),
            None if matches!(p.ev, Event::SetLife { .. }) => held.push(vec![p]),
            None => evs.push(p),
        }
    }
    held
}

/// What of a sequence that replaces an event is part of its step (CR 614.6): up to the
/// first draw. "If there are any parts of the original event that haven't been replaced,
/// those parts occur first, then the card draws happen one at a time" (121.7), and what
/// follows a draw follows it. So does an instruction that needs the game as the ones before
/// it left it (README reading 25).
fn split_steps(mut steps: Vec<Vec<Pending>>) -> Replacing {
    let mut damage = false;
    let draw = steps
        .iter()
        .enumerate()
        .position(|(i, s)| {
            let split = s.iter().any(|q| match q.ev {
                Event::Draw { .. } => true,
                Event::MoveAll { .. } => i > 0,
                Event::SetLife { .. } => damage,
                _ => false,
            });
            damage |= s.iter().any(|q| matches!(q.ev, Event::Damage { .. }));
            split
        })
        .unwrap_or(steps.len());
    let then = steps.split_off(draw);
    (steps.into_iter().flatten().collect(), then)
}

/// Whether [`Engine::change_damage`] is what applies this action to damage.
fn changes_damage(a: &Action) -> bool {
    match a {
        Action::MultiplyDamage { .. }
        | Action::AddDamage { .. }
        | Action::Prevent { .. }
        | Action::PreventEach { .. }
        | Action::Redirect { .. }
        | Action::MayRedirect { .. }
        | Action::RedirectNext { .. }
        | Action::ReplaceWith { .. }
        | Action::After { .. }
        | Action::Skip
        | Action::SkipThen { .. } => true,
        Action::All { actions } => actions.iter().all(changes_damage),
        _ => false,
    }
}

/// Whether applying this action once to two sources' damage, or to damage in two parts, may
/// come out otherwise than applying it to each: it changes the damage by a fixed amount or
/// a rounded one, or has something else happen. (A `prevent` effect's additional effect
/// counts all of the step's damage anyway, README reading 26.)
fn counts_applications(a: &Action) -> bool {
    match a {
        Action::AddDamage { .. }
        | Action::PreventEach { .. }
        | Action::Prevent {
            amount: PreventAmount::Up(_) | PreventAmount::HalfRoundedUp,
            ..
        }
        | Action::ReplaceWith { .. }
        | Action::After { .. } => true,
        Action::All { actions } => actions.iter().any(counts_applications),
        _ => false,
    }
}

/// Where an action has damage dealt instead.
fn redirects_to(a: &Action) -> Option<Target> {
    match a {
        Action::Redirect { to } | Action::MayRedirect { to } => Some(*to),
        Action::All { actions } => actions.iter().find_map(redirects_to),
        _ => None,
    }
}

fn recipient_of(ev: &Event) -> Option<Target> {
    match ev {
        Event::Damage { recipient, .. } => Some(*recipient),
        _ => None,
    }
}

fn set_damage(ev: &mut Event, n: u32) {
    if let Event::Damage { amount, .. } = ev {
        *amount = n;
    }
}

/// Events with no amount don't happen at all (CR 614.7a, 119.10).
fn is_nothing(ev: &Event) -> bool {
    matches!(
        ev,
        Event::Damage { amount: 0, .. }
            | Event::GainLife { amount: 0, .. }
            | Event::LoseLife { amount: 0, .. }
            | Event::PutCounters { amount: 0, .. }
            | Event::RemoveCounters { amount: 0, .. }
            | Event::MarkDamage { amount: 0, .. }
            | Event::CreateTokens { count: 0, .. }
            | Event::Draw { count: 0, .. }
    )
}

fn event_objects(ev: &Event) -> Vec<ObjectId> {
    match ev {
        Event::ZoneChange(z) => vec![z.object],
        Event::Damage {
            source, recipient, ..
        } => {
            let mut v = vec![];
            if let Target::Object(o) = recipient {
                v.push(*o);
            }
            v.push(*source);
            v
        }
        Event::PutCounters {
            target: Target::Object(o),
            ..
        }
        | Event::RemoveCounters {
            target: Target::Object(o),
            ..
        } => vec![*o],
        Event::MarkDamage { object, .. }
        | Event::Tap { object }
        | Event::Untap { object }
        | Event::TurnFaceDown { object }
        | Event::RemoveAllDamage { object }
        | Event::RemoveFromCombat { object } => vec![*object],
        _ => vec![],
    }
}

fn option_string(o: &OptionValue) -> String {
    match o {
        OptionValue::Color(c) => format!("{c:?}").to_lowercase(),
        OptionValue::Player(p) => format!("player {p}"),
        OptionValue::Label(l) => l.clone(),
        other => format!("{other:?}"),
    }
}

/// A short description of an event for decision records.
pub fn describe(ev: &Event) -> String {
    serde_json::to_string(ev).unwrap_or_default()
}
