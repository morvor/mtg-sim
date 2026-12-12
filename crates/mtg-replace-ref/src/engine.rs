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
//!    (614.5).
//! 2. An effect either modifies the event (it stays in the loop) or replaces it with a
//!    *plan*: a sequence of steps of new events, which inherit the set of effects
//!    already applied (614.5) and are processed the same way.
//! 3. The results of the damage that will be dealt (120.3, 120.4c) are part of the same
//!    event: they go through the loop too, after the step's other events. The events
//!    that end the loop unreplaced happen together (one output group, zone changes
//!    last), then each plan runs, in APNAP order.

use crate::decision::*;
use crate::effect::*;
use crate::event::*;
use crate::model::*;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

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
    let mut e = Engine {
        state: input.state.clone(),
        effects: input.effects.clone(),
        restrictions: input.restrictions.clone(),
        policy: &input.policy,
        next_answer: 0,
        out: Outcome::default(),
        entering: vec![],
        chosen_for_enter: BTreeSet::new(),
        life_committed: BTreeMap::new(),
        game_over: false,
        thens: vec![],
        split_off: vec![],
    };
    for step in &input.steps {
        let pend = step.iter().map(|ev| Pending::new(ev.clone())).collect();
        e.run_batch(pend);
        e.chosen_for_enter.clear();
        e.life_committed.clear();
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
    /// Steps to run after this event (or whatever replaced it) happens.
    after: Vec<Vec<Pending>>,
    /// The life this "as enters" payment committed when it was chosen (CR 614.12b),
    /// released as the payment is made (or replaced).
    commits: Option<(PlayerId, i64)>,
}

impl Pending {
    fn new(ev: Event) -> Self {
        Pending {
            ev,
            applied: BTreeSet::new(),
            after: vec![],
            commits: None,
        }
    }
    fn child(&self, ev: Event) -> Self {
        Pending {
            ev,
            applied: self.applied.clone(),
            after: vec![],
            commits: None,
        }
    }
}

enum Resolution {
    /// The event happens (as modified), then the plan runs. The set: the effects that
    /// had their opportunity on it (CR 614.5), which an instruction's events inherit.
    Happens(Event, BTreeSet<EffectId>, Vec<Vec<Pending>>),
    /// The event doesn't happen; the plan runs instead.
    Replaced(Vec<Vec<Pending>>),
    /// An entering permanent's "as enters" moves of other objects (devour's sacrifices,
    /// CR 614.13): the moves, the permanent entering after them, and the plan after it.
    /// The moves of all the permanents of one step happen at the same time, then those
    /// permanents enter together (Thunder-Thrash Elder's ruling: "All creatures devoured
    /// this way are sacrificed at the same time.").
    EntryMoves(Vec<Pending>, Pending, Vec<Vec<Pending>>),
}

enum Applied {
    Continue,
    Plan(Vec<Vec<Pending>>),
    /// See [`Resolution::EntryMoves`].
    EntryMoves(Vec<Pending>, Pending),
    Gone,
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
    /// Objects already chosen to change zones by an "as enters" effect (614.13a).
    chosen_for_enter: BTreeSet<ObjectId>,
    /// Life committed to "as enters" payments not yet made (614.12b).
    life_committed: BTreeMap<PlayerId, i64>,
    /// A player won or lost: nothing more happens (CR 104.1).
    game_over: bool,
    /// The additional effects of prevention effects (CR 615.5) waiting for the rest of
    /// each step (innermost step last): one per effect and recipient, for all the damage
    /// it prevented to that recipient in the step (Undergrowth Champion's, Oathsworn
    /// Knight's and Phantom Tiger's rulings: damage from several sources at once, "its
    /// prevention effect will apply once to all that damage").
    thens: Vec<Vec<PendingThen>>,
    /// Events split off the event being resolved (the part of the damage a
    /// `redirect_next` leaves with its recipient), to join the step's queue.
    split_off: Vec<Pending>,
}

/// See [`Engine::thens`].
struct PendingThen {
    effect: Effect,
    cx: Ctx,
    recipient: Target,
    at: Pending,
    total: u32,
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

    fn view(&self, id: ObjectId) -> Option<View<'_>> {
        let o = self.state.obj(id)?;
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
        let mut c = if let Some(src) = z.enter.copy_of.and_then(|s| self.state.obj(s)) {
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

    /// The player counters put on `t` belong with when the putter isn't given: the
    /// object's controller (its owner if it has none), or the player (README reading 16).
    fn holder_player(&self, t: Target) -> PlayerId {
        match t {
            Target::Player(p) => p,
            Target::Object(o) => self
                .state
                .obj(o)
                .map(|o| o.controller_or_owner())
                .unwrap_or(0),
        }
    }

    /// Whose "this permanent" abilities an object has.
    fn holder_of(&self, id: ObjectId) -> ObjectId {
        self.state
            .obj(id)
            .and_then(|o| o.abilities_from)
            .unwrap_or(id)
    }

    /// Whose abilities an entering object will have.
    fn entering_holder(&self, z: &ZoneChange) -> ObjectId {
        match z.enter.copy_of {
            Some(src) => self.holder_of(src),
            None => z.object,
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
        let obj_ctrl = |id: ObjectId| {
            self.state
                .obj(id)
                .map(|o| o.controller_or_owner())
                .unwrap_or(0)
        };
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
            | Event::MoveChosen { player, .. } => *player,
            Event::CreateTokens { controller, .. } => *controller,
            Event::MarkDamage { object, .. }
            | Event::Tap { object }
            | Event::Untap { object }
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
                if *self_only {
                    // As the object (or a copy of it) enters (CR 614.12).
                    if let Some(z) = ev.entering() {
                        if self.entering_holder(z) == src {
                            return Some(Some(z.object));
                        }
                    }
                    // Otherwise whatever has the ability, in a zone where it works.
                    let holders: Vec<ObjectId> = self
                        .state
                        .objects
                        .iter()
                        .filter(|o| {
                            zones.contains(&o.zone) && o.abilities_from.unwrap_or(o.id) == src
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
                    let o = self.state.obj(src)?;
                    (zones.contains(&o.zone) && !self.entering.contains(&src)).then_some(Some(src))
                }
            }
        }
    }

    fn effect_you(
        &self,
        eff_controller: PlayerId,
        origin: &Origin,
        this: Option<ObjectId>,
        ev: &Event,
    ) -> PlayerId {
        if let (
            Origin::Static {
                self_only: true, ..
            },
            Some(t),
        ) = (origin, this)
        {
            if let Some(z) = ev.entering().filter(|z| z.object == t) {
                return self.would_be_controller(z);
            }
            return self
                .state
                .obj(t)
                .map(|o| o.controller_or_owner())
                .unwrap_or(eff_controller);
        }
        eff_controller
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
                    ..
                },
            ) => {
                counter.as_ref().is_none_or(|c| c == k)
                    && (!effect_only || *by_effect)
                    && by_rel.is_none_or(|r| {
                        rel_matches(r, by.unwrap_or_else(|| self.holder_player(*target)), cx.you)
                    })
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
                        && by_rel.is_none_or(|r| rel_matches(r, self.enter_putter(z, k), cx.you))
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
            (Pattern::CreateTokens { controller }, Event::CreateTokens { controller: c, .. }) => {
                rel_matches(*controller, *c, cx.you)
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
    fn applicable(
        &self,
        ev: &Event,
        applied: &BTreeSet<EffectId>,
        used_this_step: &BTreeSet<EffectId>,
    ) -> Vec<(usize, Ctx)> {
        let mut out = vec![];
        for (i, e) in self.effects.iter().enumerate() {
            if applied.contains(&e.id) {
                continue;
            }
            let _ = used_this_step;
            if e.uses == Some(0) {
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
            if let (Action::LifeFloor { floor }, Event::LoseLife { player, amount, .. }) =
                (&e.action, ev)
            {
                // "Damage that would reduce your life total to less than N": only damage
                // that takes it from N or more to less. A life total already less than N
                // goes down as normal (Fortune Thief: "won't apply at all").
                let life = self.state.player(*player).map_or(0, |x| x.life);
                if life < *floor || life - i64::from(*amount) >= *floor {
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

    fn run_batch(&mut self, mut pend: Vec<Pending>) {
        if self.game_over {
            return;
        }
        let mut pushed: Vec<ObjectId> = pend
            .iter()
            .filter_map(|p| p.ev.entering().map(|z| z.object))
            .collect();
        self.entering.extend(&pushed);
        // An "as enters" payment being made now no longer counts as committed.
        for p in &pend {
            if let Some((pl, n)) = p.commits {
                if let Some(c) = self.life_committed.get_mut(&pl) {
                    *c -= n;
                }
            }
        }
        // Choices in APNAP order of the choosing player (CR 616.1, 101.4).
        pend.sort_by_key(|p| self.state.apnap_rank(self.affected_player(&p.ev)));

        let mut used = BTreeSet::new();
        let mut prevented: BTreeMap<EffectId, Prevented> = BTreeMap::new();
        self.thens.push(vec![]);
        let mut happens: Vec<Event> = vec![];
        let mut plans: Vec<Vec<Vec<Pending>>> = vec![];
        let mut entry_moves: Vec<(Vec<Pending>, Pending, Vec<Vec<Pending>>)> = vec![];
        let mut queue: std::collections::VecDeque<Pending> = pend.into();
        let mut results_added = false;
        loop {
            while let Some(p) = queue.pop_front() {
                let rest: Vec<&Pending> = queue.iter().collect();
                let rest_events: Vec<Event> = rest.iter().map(|p| p.ev.clone()).collect();
                let res = self.resolve(p, &rest_events, &mut used, &mut prevented);
                for q in std::mem::take(&mut self.split_off).into_iter().rev() {
                    queue.push_front(q);
                }
                match res {
                    Resolution::Happens(ev, applied, plan) => {
                        if ev.is_instruction() {
                            if let Some(r) = self.restricted_by(&ev) {
                                self.out.ignored.push(Ignored {
                                    event: ev,
                                    reason: format!("can't happen (restriction {r}, CR 614.17)"),
                                });
                                continue;
                            }
                            let mut expansion = self.expand(&ev, &applied);
                            if expansion.len() == 1 && !matches!(ev, Event::Draw { .. }) {
                                // One simultaneous step (each player's sacrifice, the milled
                                // cards, the tokens): its events happen with the rest of this
                                // step, their choices in APNAP order (CR 101.4). Draws stay
                                // one at a time (121.2).
                                let evs = expansion.pop().unwrap_or_default();
                                for q in &evs {
                                    if let Some(z) = q.ev.entering() {
                                        self.entering.push(z.object);
                                        pushed.push(z.object);
                                    }
                                }
                                let mut all: Vec<Pending> = queue.drain(..).chain(evs).collect();
                                all.sort_by_key(|p| {
                                    self.state.apnap_rank(self.affected_player(&p.ev))
                                });
                                queue.extend(all);
                                if matches!(ev, Event::CreateTokens { .. }) {
                                    happens.push(ev);
                                }
                                if !plan.is_empty() {
                                    plans.push(plan);
                                }
                                continue;
                            }
                            expansion.extend(plan);
                            plans.push(expansion);
                        } else {
                            happens.push(ev);
                            if !plan.is_empty() {
                                plans.push(plan);
                            }
                        }
                    }
                    Resolution::Replaced(plan) => {
                        if !plan.is_empty() {
                            plans.push(plan);
                        }
                    }
                    Resolution::EntryMoves(moves, cont, after) => {
                        entry_moves.push((moves, cont, after));
                    }
                }
            }
            // The results of the damage dealt (CR 120.3, 120.4c) belong to the same
            // event: they are offered to the effects that exist now (Ali from Cairo
            // destroyed at the same time still applies) and happen with the damage.
            if results_added {
                break;
            }
            results_added = true;
            let dealt: Vec<Event> = happens
                .iter()
                .filter(|e| self.damage_is_dealt(e))
                .cloned()
                .collect();
            let mut results: Vec<Pending> = self
                .damage_results(&dealt)
                .into_iter()
                .map(Pending::new)
                .collect();
            if results.is_empty() {
                break;
            }
            results.sort_by_key(|p| self.state.apnap_rank(self.affected_player(&p.ev)));
            queue.extend(results);
        }
        // "The next time ..." effects are used up (CR 615.8: by everything they applied
        // to in this step).
        for id in &used {
            if let Some(e) = self.effects.iter_mut().find(|e| e.id == *id) {
                if let Some(u) = e.uses.as_mut() {
                    *u = u.saturating_sub(1);
                }
            }
        }
        self.out
            .prevented
            .extend(prevented.into_values().filter(|p| p.amount > 0));
        // The prevention effects' additional effects, right after the step (CR 615.5),
        // each once for what it prevented to each recipient.
        for t in self.thens.pop().unwrap_or_default() {
            let (Action::Prevent { then, .. } | Action::PreventEach { then, .. }) =
                &t.effect.action
            else {
                continue;
            };
            let steps: Vec<Vec<Pending>> = then
                .iter()
                .map(|tm| self.instantiate(tm, &t.effect, t.cx, &t.at, None, Some(t.total)))
                .collect();
            if !steps.is_empty() {
                plans.push(steps);
            }
        }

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
        // damage is dealt that damage).
        ready.sort_by_key(|e| matches!(e, Event::ZoneChange(_)));
        let mut group = vec![];
        for ev in ready {
            if let Some(done) = self.execute(ev) {
                group.push(done);
            }
        }
        if !group.is_empty() {
            self.out.groups.push(group);
        }
        // The objects the step's entering permanents move as they enter (devour) move at
        // the same time, then those permanents enter together.
        if !entry_moves.is_empty() {
            let mut moves = vec![];
            let mut conts = vec![];
            let mut afters = vec![];
            for (m, c, a) in entry_moves {
                moves.extend(m);
                conts.push(c);
                afters.push(a);
            }
            self.run_batch(moves);
            self.run_batch(conts);
            for plan in afters {
                for step in plan {
                    if !step.is_empty() {
                        self.run_batch(step);
                    }
                }
            }
        }
        for plan in plans {
            for step in plan {
                if !step.is_empty() {
                    self.run_batch(step);
                }
            }
        }
        for id in pushed {
            if let Some(i) = self.entering.iter().position(|x| *x == id) {
                self.entering.remove(i);
            }
        }
    }

    fn resolve(
        &mut self,
        mut p: Pending,
        rest: &[Event],
        used: &mut BTreeSet<EffectId>,
        prevented: &mut BTreeMap<EffectId, Prevented>,
    ) -> Resolution {
        // A zone change of an object that isn't in that zone (any more) never happens:
        // replacement effects have nothing to replace (CR 614.7, 400.7).
        if let Event::ZoneChange(z) = &p.ev {
            if self.state.obj(z.object).is_none_or(|o| o.zone != z.from) {
                self.out.ignored.push(Ignored {
                    event: p.ev.clone(),
                    reason: "object is no longer in that zone (CR 400.7, 614.7)".into(),
                });
                return Resolution::Replaced(std::mem::take(&mut p.after));
            }
        }
        loop {
            if is_nothing(&p.ev) {
                // CR 614.7a, 119.10: no event to replace.
                return Resolution::Replaced(std::mem::take(&mut p.after));
            }
            let impossible = self.restricted_by(&p.ev).is_some();
            let mut cands = self.applicable(&p.ev, &p.applied, used);
            if impossible {
                // CR 614.17c: only self-replacement effects can modify it.
                cands.retain(|(i, _)| self.effects[*i].tier() == Tier::SelfReplacement);
            }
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
            if cands.is_empty() {
                let after = std::mem::take(&mut p.after);
                return Resolution::Happens(p.ev, p.applied, after);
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
            p.applied.insert(eff.id);
            let before = p.ev.clone();
            let riders = p.after.len();
            let result = self.apply(&eff, cx, &mut p, rest, prevented);
            // Whether it prevented or replaced anything: a prevention's additional effect
            // on damage it couldn't prevent doesn't count (CR 615.12).
            let changed = match result {
                Applied::Continue => {
                    p.ev != before || (!eff.is_prevention() && p.after.len() != riders)
                }
                Applied::Gone | Applied::Plan(_) | Applied::EntryMoves(..) => true,
            };
            // "The next time ..." is used up only by an event it changed: "If for any
            // reason the shield prevents no damage or replaces no damage, the shield isn't
            // used up" (CR 609.7b, 615.12, 614.9).
            if eff.uses.is_some() && changed {
                used.insert(eff.id);
            }
            let label = match (&result, eff.is_prevention()) {
                (Applied::Gone, true) => "prevented",
                (Applied::Gone, false) => "replaced",
                (Applied::Plan(_) | Applied::EntryMoves(..), _) => "replaced",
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
                Applied::Gone => return Resolution::Replaced(std::mem::take(&mut p.after)),
                Applied::Plan(mut plan) => {
                    plan.extend(std::mem::take(&mut p.after));
                    return Resolution::Replaced(plan);
                }
                Applied::EntryMoves(moves, cont) => {
                    return Resolution::EntryMoves(moves, cont, std::mem::take(&mut p.after));
                }
            }
        }
    }

    // ------------------------------------------------------------ applying

    fn apply(
        &mut self,
        eff: &Effect,
        cx: Ctx,
        p: &mut Pending,
        rest: &[Event],
        prevented: &mut BTreeMap<EffectId, Prevented>,
    ) -> Applied {
        let chooser_you = cx.you;
        match &eff.action {
            Action::ChangeDestination { to, counters } => {
                if let Event::ZoneChange(z) = &mut p.ev {
                    z.to = *to;
                    // Onto the battlefield, they're counters it enters with (CR 122.6).
                    let m = if *to == Zone::Battlefield {
                        &mut z.enter.counters
                    } else {
                        &mut z.with_counters
                    };
                    for (k, n) in counters {
                        let c = m.entry(k.clone()).or_default();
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
                Applied::Plan(plan)
            }
            Action::Before { events } => {
                let mut plan: Vec<Vec<Pending>> = events
                    .iter()
                    .map(|t| self.instantiate(t, eff, cx, p, None, None))
                    .collect();
                let cont = Pending {
                    ev: p.ev.clone(),
                    applied: p.applied.clone(),
                    after: vec![],
                    commits: None,
                };
                plan.push(vec![cont]);
                Applied::Plan(plan)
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
                let possible = cost.iter().all(|t| self.cost_possible(t, eff, cx, &p.ev));
                let mut doing = possible;
                if *optional && possible {
                    let i = self.decide_one(
                        chooser_you,
                        DecisionKind::Optional,
                        "614.1a",
                        describe(&p.ev),
                        vec![OptionValue::Yes, OptionValue::No],
                    );
                    doing = i == 0;
                }
                let mut plan: Vec<Vec<Pending>> = vec![];
                if doing || !*optional {
                    // A mandatory cost that can't be paid in full is still paid as far as
                    // possible (CR 609.3); "if you do" is then false.
                    for t in cost {
                        let step = self.instantiate(t, eff, cx, p, None, None);
                        plan.push(step);
                    }
                }
                let mut next = p.ev.clone();
                if !doing {
                    if let Event::ZoneChange(z) = &mut next {
                        z.to = *otherwise_to;
                    }
                }
                plan.push(vec![Pending {
                    ev: next,
                    applied: p.applied.clone(),
                    after: vec![],
                    commits: None,
                }]);
                Applied::Plan(plan)
            }
            Action::EnterTapped { tapped } => {
                if let Event::ZoneChange(z) = &mut p.ev {
                    z.enter.tapped = *tapped;
                }
                Applied::Continue
            }
            Action::EnterWithCounters { counter, amount } => {
                if let Event::ZoneChange(z) = &mut p.ev {
                    let n = z.enter.counters.entry(counter.clone()).or_default();
                    *n = n.saturating_add(*amount);
                }
                Applied::Continue
            }
            Action::EnterUnderYourControl => {
                if let Event::ZoneChange(z) = &mut p.ev {
                    z.enter.controller = Some(eff.controller);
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
                            && !(o.zone == Zone::Battlefield && self.entering.contains(&o.id))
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
                if let (OptionValue::Object(src), Event::ZoneChange(z)) = (&options[i], &mut p.ev) {
                    z.enter.copy_of = Some(*src);
                    z.enter.copy_add_types = add_types.clone();
                    z.enter.chars = None;
                    if *tapped {
                        // "Enter tapped as a copy": only when a copy is chosen (Vesuva).
                        z.enter.tapped = true;
                    }
                }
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
                let cands: Vec<ObjectId> = self
                    .state
                    .objects
                    .iter()
                    .filter(|o| {
                        o.zone == *from
                            && o.id != me
                            && !self.entering.contains(&o.id)
                            && !self.chosen_for_enter.contains(&o.id)
                    })
                    .filter(|o| filter_matches(filter, &self.view(o.id).unwrap(), cx))
                    .map(|o| o.id)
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
                self.chosen_for_enter.extend(&chosen);
                if let (Some((k, n)), Event::ZoneChange(z)) = (counters_each, &mut p.ev) {
                    let add = n.saturating_mul(chosen.len() as u32);
                    if add > 0 {
                        let c = z.enter.counters.entry(k.clone()).or_default();
                        *c = c.saturating_add(add);
                    }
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
                let cont = Pending {
                    ev: p.ev.clone(),
                    applied: p.applied.clone(),
                    after: vec![],
                    commits: None,
                };
                Applied::EntryMoves(moves, cont)
            }
            Action::EnterOptionalCost { cost } => {
                let possible = cost.iter().all(|t| self.cost_possible(t, eff, cx, &p.ev));
                let pay = possible && {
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
                let mut plan: Vec<Vec<Pending>> = vec![];
                for t in cost {
                    let mut step = self.instantiate(t, eff, cx, p, None, None);
                    if step.is_empty() {
                        continue; // revealing a card: nothing happens (CR 701.20b)
                    }
                    for q in &mut step {
                        if let Event::PayLife { player, amount } = q.ev {
                            // Committed until it's paid (CR 614.12b).
                            *self.life_committed.entry(player).or_default() += amount as i64;
                            q.commits = Some((player, amount as i64));
                        }
                    }
                    plan.push(step);
                }
                if plan.is_empty() {
                    // Nothing to do first: it enters with the step's other events (README
                    // reading 18).
                    return Applied::Continue;
                }
                plan.push(vec![Pending {
                    ev: p.ev.clone(),
                    applied: p.applied.clone(),
                    after: vec![],
                    commits: None,
                }]);
                Applied::Plan(plan)
            }
            Action::MultiplyDamage { factor } => {
                if let Event::Damage { amount, .. } = &mut p.ev {
                    *amount = amount.saturating_mul(*factor);
                }
                Applied::Continue
            }
            Action::AddDamage { amount: add } => {
                if let Event::Damage { amount, .. } = &mut p.ev {
                    *amount = amount.saturating_add(*add);
                }
                Applied::Continue
            }
            Action::Prevent { amount: how, then } | Action::PreventEach { amount: how, then } => {
                let each = matches!(eff.action, Action::PreventEach { .. });
                let Event::Damage {
                    amount,
                    preventable,
                    recipient,
                    ..
                } = p.ev.clone()
                else {
                    return Applied::Continue;
                };
                let n = if !preventable {
                    0 // CR 615.12: applied, prevents nothing, shields not reduced
                } else {
                    match how {
                        PreventAmount::All => amount,
                        PreventAmount::Up(k) => (*k).min(amount),
                        PreventAmount::HalfRoundedUp => amount.div_ceil(2),
                        PreventAmount::Shield => {
                            self.shield_amount(eff, cx, &p.ev, amount, rest, true)
                        }
                    }
                };
                if let Some(e) = self.effects.iter_mut().find(|e| e.id == eff.id) {
                    if matches!(how, PreventAmount::Shield) {
                        e.shield = Some(e.shield.unwrap_or(0).saturating_sub(n));
                    }
                }
                let rec = prevented.entry(eff.id).or_insert(Prevented {
                    effect: eff.id,
                    amount: 0,
                    recipients: vec![],
                });
                rec.amount = rec.amount.saturating_add(n);
                if n > 0 && !rec.recipients.contains(&recipient) {
                    rec.recipients.push(recipient);
                }
                if let Event::Damage { amount, .. } = &mut p.ev {
                    *amount -= n;
                }
                // CR 615.5: the rest of the effect happens right after; once for all the
                // damage it prevents to this recipient at the same time (see `thens`).
                if !then.is_empty() && each {
                    let steps: Vec<Vec<Pending>> = then
                        .iter()
                        .map(|t| self.instantiate(t, eff, cx, p, None, Some(n)))
                        .collect();
                    p.after.extend(steps);
                } else if !then.is_empty() {
                    let waiting = self.thens.last_mut().and_then(|v| {
                        v.iter_mut()
                            .find(|x| x.effect.id == eff.id && x.recipient == recipient)
                    });
                    match waiting {
                        Some(x) => x.total = x.total.saturating_add(n),
                        None => match self.thens.last_mut() {
                            Some(v) => v.push(PendingThen {
                                effect: eff.clone(),
                                cx,
                                recipient,
                                at: p.clone(),
                                total: n,
                            }),
                            None => {
                                let steps: Vec<Vec<Pending>> = then
                                    .iter()
                                    .map(|t| self.instantiate(t, eff, cx, p, None, Some(n)))
                                    .collect();
                                p.after.extend(steps);
                            }
                        },
                    }
                }
                if amount - n == 0 && n > 0 {
                    Applied::Gone
                } else {
                    Applied::Continue
                }
            }
            Action::Redirect { to } => {
                let Event::Damage { recipient, .. } = p.ev.clone() else {
                    return Applied::Continue;
                };
                // CR 614.9: the effect does nothing if the new recipient can't be dealt
                // damage, or a player involved has left the game.
                let left = |t: Target| matches!(t, Target::Player(pl) if self.state.player(pl).is_none_or(|x| x.left_game));
                let ok = match *to {
                    Target::Player(_) => !left(*to),
                    Target::Object(o) => self.state.obj(o).is_some_and(|o| {
                        o.zone == Zone::Battlefield
                            && [CardType::Creature, CardType::Planeswalker, CardType::Battle]
                                .iter()
                                .any(|t| o.chars.has_type(*t))
                    }),
                } && !left(recipient);
                if ok {
                    if let Event::Damage { recipient, .. } = &mut p.ev {
                        *recipient = *to;
                    }
                }
                Applied::Continue
            }
            Action::RedirectNext { to } => {
                let Event::Damage {
                    recipient, amount, ..
                } = p.ev.clone()
                else {
                    return Applied::Continue;
                };
                // CR 614.9 (Harm's Way's ruling: "if that permanent or player can't be dealt
                // damage at the time ..., the damage can't be redirected"); the shield stays.
                let from_left = matches!(recipient, Target::Player(pl) if self.state.player(pl).is_none_or(|x| x.left_game));
                if !self.can_be_dealt_damage(*to) || from_left {
                    return Applied::Continue;
                }
                let n = self.shield_amount(eff, cx, &p.ev, amount, rest, false);
                if n == 0 {
                    return Applied::Continue;
                }
                if let Some(e) = self.effects.iter_mut().find(|e| e.id == eff.id) {
                    e.shield = Some(e.shield.unwrap_or(0).saturating_sub(n));
                }
                if n < amount {
                    // The rest of the damage stays with its recipient: an event of its own,
                    // of the same step, which this effect has had its opportunity on (614.5).
                    let mut rest_ev = p.ev.clone();
                    if let Event::Damage { amount: a, .. } = &mut rest_ev {
                        *a = amount - n;
                    }
                    self.split_off.push(p.child(rest_ev));
                }
                if let Event::Damage {
                    recipient, amount, ..
                } = &mut p.ev
                {
                    *recipient = *to;
                    *amount = n;
                }
                Applied::Continue
            }
            Action::LifeFloor { floor } => {
                if let Event::LoseLife { player, amount, .. } = &mut p.ev {
                    let life = self.state.player(*player).map_or(0, |x| x.life);
                    if life - (*amount as i64) < *floor {
                        *amount = (life - floor).max(0).min(*amount as i64) as u32;
                    }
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
                match &mut p.ev {
                    Event::PutCounters { amount, .. } => *amount = f(*amount),
                    Event::CreateTokens { count, .. } => *count = f(*count),
                    // "If you would gain life, you gain twice that much life instead."
                    Event::GainLife { amount, .. } | Event::LoseLife { amount, .. } => {
                        *amount = f(*amount)
                    }
                    Event::ZoneChange(z) => {
                        // The kinds the effect applies to: of its kind, put by its player
                        // (Vorinclex: "each of those kinds of counters").
                        let kinds: Vec<String> = z
                            .enter
                            .counters
                            .iter()
                            .filter(|(k, n)| {
                                **n > 0
                                    && kind.as_ref().is_none_or(|c| c == *k)
                                    && by_rel.is_none_or(|r| {
                                        rel_matches(r, self.enter_putter(z, k), cx.you)
                                    })
                            })
                            .map(|(k, _)| k.clone())
                            .collect();
                        for k in kinds {
                            if let Some(n) = z.enter.counters.get_mut(&k) {
                                *n = f(*n);
                            }
                        }
                        z.enter.counters.retain(|_, n| *n > 0);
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
                Applied::Plan(vec![step])
            }
            Action::All { actions } => {
                for a in actions {
                    let part = Effect {
                        action: a.clone(),
                        ..eff.clone()
                    };
                    match self.apply(&part, cx, p, rest, prevented) {
                        Applied::Continue => {}
                        other => return other,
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

    /// How much of a prevention shield to spend on this damage (CR 615.7), or of a
    /// "the next N damage ... is dealt to ... instead" effect's (`prevention` false).
    fn shield_amount(
        &mut self,
        eff: &Effect,
        cx: Ctx,
        ev: &Event,
        amount: u32,
        rest: &[Event],
        prevention: bool,
    ) -> u32 {
        let rem = self
            .effects
            .iter()
            .find(|e| e.id == eff.id)
            .and_then(|e| e.shield)
            .unwrap_or(0);
        let others: u32 = rest
            .iter()
            .filter(|r| match r {
                Event::Damage { preventable, .. } => *preventable || !prevention,
                _ => false,
            })
            .filter(|r| self.pattern_matches(&eff.pattern, r, cx))
            .map(|r| r.amount())
            .fold(0u32, u32::saturating_add);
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
        // A prevention shield: the player or the controller of the permanent (615.7). The
        // next N damage redirected: "You choose which 2 damage is redirected" (Harm's Way).
        let (chooser, rule) = if prevention {
            (self.affected_player(ev), "615.7")
        } else {
            (cx.you, "614.9")
        };
        let i = self.decide_one(
            chooser,
            DecisionKind::ShieldAmount,
            rule,
            describe(ev),
            opts,
        );
        hi - i as u32
    }

    fn cost_possible(&self, t: &Template, eff: &Effect, cx: Ctx, ev: &Event) -> bool {
        match t {
            Template::PayLife { player, amount } => {
                let p = self.player_expr(*player, cx, ev, None);
                let n = self.amount_expr(*amount, ev, None) as i64;
                let committed = self.life_committed.get(&p).copied().unwrap_or(0);
                n == 0
                    || self
                        .state
                        .player(p)
                        .is_some_and(|x| x.life - committed >= n) // CR 119.4, 614.12b
            }
            Template::Sacrifice {
                player,
                filter,
                count,
            } => {
                let p = self.player_expr(*player, cx, ev, None);
                count.is_none_or(|n| {
                    self.choosable(p, Zone::Battlefield, filter, cx.this).len() >= n as usize
                })
            }
            Template::Discard {
                player,
                filter,
                count,
            } => {
                let p = self.player_expr(*player, cx, ev, None);
                self.choosable(p, Zone::Hand, filter, cx.this).len() >= *count as usize
            }
            Template::MoveChosen {
                player,
                zone,
                filter,
                count,
                ..
            } => {
                let p = self.player_expr(*player, cx, ev, None);
                self.choosable(p, *zone, filter, cx.this).len() >= *count as usize
            }
            Template::Reveal {
                player,
                filter,
                behold,
            } => !self.revealable(*player, filter, *behold, cx, ev).is_empty(),
            _ => {
                let _ = eff;
                true
            }
        }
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
                    behold && o.controller_or_owner() == p && !self.entering.contains(&o.id)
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

    fn amount_expr(&self, a: AmountExpr, ev: &Event, prevented: Option<u32>) -> u32 {
        match a {
            AmountExpr::Fixed(n) => n,
            AmountExpr::EventAmount => prevented.unwrap_or_else(|| ev.amount()),
        }
    }

    /// Turn an effect's instruction into events (one simultaneous step).
    fn instantiate(
        &mut self,
        t: &Template,
        eff: &Effect,
        cx: Ctx,
        p: &Pending,
        bind: Option<PlayerId>,
        prevented: Option<u32>,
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
            Template::Sacrifice {
                player,
                filter,
                count,
            } => vec![Event::Sacrifice {
                player: pl(self, *player),
                filter: self.bind_this(filter, cx),
                count: *count,
            }],
            Template::Discard {
                player,
                filter,
                count,
            } => vec![Event::Discard {
                player: pl(self, *player),
                filter: self.bind_this(filter, cx),
                count: *count,
            }],
            Template::MoveChosen {
                player,
                zone,
                filter,
                count,
                to,
            } => {
                vec![Event::MoveChosen {
                    player: pl(self, *player),
                    zone: *zone,
                    filter: self.bind_this(filter, cx),
                    count: *count,
                    to: *to,
                }]
            }
            Template::ExileTop { player, count } => vec![Event::ExileTop {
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
            Template::SetLife { player, amount } => {
                // CR 119.5: the necessary amount of life is gained or lost.
                let who = pl(self, *player);
                let now = self.state.player(who).map_or(0, |x| x.life);
                let to = i64::from(amt(self, *amount));
                match to - now {
                    0 => vec![],
                    d if d > 0 => vec![Event::GainLife {
                        player: who,
                        amount: d as u32,
                        source: eff.source,
                    }],
                    d => vec![Event::LoseLife {
                        player: who,
                        amount: (-d) as u32,
                        from_damage: false,
                    }],
                }
            }
            Template::MoveAll { player, zones, to } => {
                let who = pl(self, *player);
                self.state
                    .objects
                    .iter()
                    .filter(|o| o.owner == who && zones.contains(&o.zone) && o.zone != *to)
                    .map(|o| {
                        let mut z = ZoneChange::new(o.id, o.zone, *to, Cause::Effect);
                        z.by = Some(who);
                        Event::ZoneChange(z)
                    })
                    .collect()
            }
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

    fn library_top(&self, p: PlayerId, n: usize) -> Vec<ObjectId> {
        // Cards entering the battlefield from the library aren't included (CR 614.13b).
        self.state
            .player(p)
            .map(|pl| {
                pl.library
                    .iter()
                    .copied()
                    .filter(|c| !self.entering.contains(c))
                    .take(n)
                    .collect()
            })
            .unwrap_or_default()
    }

    /// Expand an instruction into the steps of events it consists of. They are the
    /// instruction's own events: an effect that already had its opportunity on it (or
    /// on the event it replaced) gets none on them (CR 614.5; Thought Reflection's
    /// "draw two cards instead" isn't doubled again).
    fn expand(&mut self, ev: &Event, applied: &BTreeSet<EffectId>) -> Vec<Vec<Pending>> {
        let part = |ev: Event| Pending {
            ev,
            applied: applied.clone(),
            after: vec![],
            commits: None,
        };
        let zc = |o: ObjectId, from: Zone, to: Zone, cause: Cause, by: PlayerId| {
            let mut z = ZoneChange::new(o, from, to, cause);
            z.by = Some(by);
            part(Event::ZoneChange(z))
        };
        match ev {
            Event::Draw {
                player,
                count,
                produced_by,
            } => {
                // CR 121.2: one at a time.
                (0..*count)
                    .map(|_| {
                        vec![part(Event::Draw {
                            player: *player,
                            count: 1,
                            produced_by: *produced_by,
                        })]
                    })
                    .collect()
            }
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
                    step.push(part(Event::ZoneChange(z)));
                }
                vec![step]
            }
            Event::Mill { player, count } => {
                let cards = self.library_top(*player, *count as usize);
                vec![cards
                    .into_iter()
                    .map(|c| zc(c, Zone::Library, Zone::Graveyard, Cause::Mill, *player))
                    .collect()]
            }
            Event::ExileTop { player, count } => {
                let cards = self.library_top(*player, *count as usize);
                vec![cards
                    .into_iter()
                    .map(|c| zc(c, Zone::Library, Zone::Exile, Cause::Effect, *player))
                    .collect()]
            }
            Event::LookAtTopPutOneInHand { player, count } => {
                let cards = self.library_top(*player, *count as usize);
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
                let step = cards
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
                    .collect();
                vec![step]
            }
            Event::Sacrifice {
                player,
                filter,
                count,
            } => {
                let cands = self.choosable(*player, Zone::Battlefield, filter, None);
                let chosen = self.choose_objects(*player, cands, *count, ev);
                vec![chosen
                    .into_iter()
                    .map(|o| {
                        zc(
                            o,
                            Zone::Battlefield,
                            Zone::Graveyard,
                            Cause::Sacrifice,
                            *player,
                        )
                    })
                    .collect()]
            }
            Event::Discard {
                player,
                filter,
                count,
            } => {
                let cands = self.choosable(*player, Zone::Hand, filter, None);
                let chosen = self.choose_objects(*player, cands, Some(*count), ev);
                vec![chosen
                    .into_iter()
                    .map(|o| zc(o, Zone::Hand, Zone::Graveyard, Cause::Discard, *player))
                    .collect()]
            }
            Event::MoveChosen {
                player,
                zone,
                filter,
                count,
                to,
            } => {
                let cands = self.choosable(*player, *zone, filter, None);
                let chosen = self.choose_objects(*player, cands, Some(*count), ev);
                vec![chosen
                    .into_iter()
                    .map(|o| zc(o, *zone, *to, Cause::Effect, *player))
                    .collect()]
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
            };
            if self.probe_entered(z, &chars, ctrl, &probe) {
                blocked.push(k.clone());
            }
        }
        let before = ev.clone();
        let Event::ZoneChange(z) = ev else { return };
        for k in blocked {
            z.enter.counters.remove(&k);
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
                    o.zone = Zone::Battlefield;
                    o.controller = Some(ctrl);
                    o.tapped = z.enter.tapped;
                    o.counters = z.enter.counters.clone();
                    o.chars = chars;
                    o.abilities_from = (holder != z.object).then_some(holder);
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
                    }
                    o.zone = z.to;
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
                self.state.player_mut(*player)?.life += *amount as i64;
                Some(ev)
            }
            Event::LoseLife { player, amount, .. } | Event::PayLife { player, amount } => {
                self.state.player_mut(*player)?.life -= *amount as i64;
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
                pl.cards_drawn_this_step = pl.cards_drawn_this_step.saturating_add(1);
                if pl.library.is_empty() {
                    pl.drew_from_empty_library = true; // CR 121.4
                    return Some(ev);
                }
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
                self.state.player_mut(*player)?.lost = true;
                self.game_over = self
                    .state
                    .players
                    .iter()
                    .filter(|p| !p.lost && !p.left_game)
                    .count()
                    <= 1;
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
            Target::Object(o) => self.state.obj(o).is_some_and(|o| {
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
        let mut counters: BTreeMap<(Target, String, PlayerId), u32> = BTreeMap::new();
        let mut marked: BTreeMap<ObjectId, u32> = BTreeMap::new();
        let mut removed: BTreeMap<(Target, String), u32> = BTreeMap::new();
        let mut lifelink: BTreeMap<ObjectId, (PlayerId, u32)> = BTreeMap::new();
        for ev in group {
            let Event::Damage {
                source,
                recipient,
                amount,
                ..
            } = ev
            else {
                continue;
            };
            let src = self.state.obj(*source);
            let kw = |k: &str| src.is_some_and(|o| o.chars.has_keyword(k));
            // The source's controller puts the counters (CR 120.3b, 120.3d).
            let putter = src.map(|o| o.controller_or_owner()).unwrap_or(0);
            match recipient {
                Target::Player(p) => {
                    if kw("infect") {
                        let key = (*recipient, "poison".to_string(), putter);
                        add_to(counters.entry(key).or_default(), *amount);
                    } else {
                        add_to(life_loss.entry(*p).or_default(), *amount);
                    }
                }
                Target::Object(o) => {
                    let Some(obj) = self.state.obj(*o) else {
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
                            let key = (*recipient, "-1/-1".to_string(), putter);
                            add_to(counters.entry(key).or_default(), *amount);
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
        for ((t, k, by), n) in counters {
            // Counters that are the result of damage (CR 120.3b, 120.3d) aren't put by an
            // effect (CR 614.16), whether the damage is combat damage or not: Selesnya Loft
            // Gardens' ruling (2012-06-01), "Any -1/-1 counters that are placed on a
            // creature because of wither or infect are also not doubled."
            out.push(Event::PutCounters {
                target: t,
                counter: k,
                amount: n,
                by_effect: false,
                by: Some(by),
            });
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
