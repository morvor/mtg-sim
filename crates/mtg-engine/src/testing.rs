//! Test harness for writing rules tests concisely.
//!
//! ```ignore
//! let mut t = TestGame::new(2);
//! let bear = t.battlefield(P1, "Grizzly Bears");
//! let bolt = t.hand(P0, "Lightning Bolt");
//! t.cast(P0, bolt).target(bear).go();
//! t.resolve();
//! assert!(t.in_graveyard(P1, "Grizzly Bears"));
//! ```
//!
//! Decisions are answered by a [`ScriptedAgent`] per player: queued answers are used in
//! order; when the queue is empty, a sensible default is used (pass priority, keep hand,
//! no attackers/blockers, engine defaults otherwise). Queued answers can be *matched* to
//! a kind of decision so that unrelated prompts in between don't consume them.

use crate::ability::*;
use crate::card::{card, CardDef};
use crate::decision::*;
use crate::game::*;
use crate::object::*;
use crate::turn::{Stage, Step, TurnState};
use crate::types::*;
use smol_str::SmolStr;
use std::collections::VecDeque;
use std::sync::{Arc, Mutex};

pub const P0: PlayerId = PlayerId(0);
pub const P1: PlayerId = PlayerId(1);
pub const P2: PlayerId = PlayerId(2);
pub const P3: PlayerId = PlayerId(3);

/// Which decisions a queued answer applies to.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DecisionKind {
    Any,
    Priority,
    Targets,
    Entities,
    /// An `Entities` answer naming cards before they move (see
    /// `TestGame::answer_choose_moved`).
    EntitiesMoved,
    YesNo,
    Option,
    Modes,
    X,
    Attackers,
    Blockers,
    Damage,
    Order,
    Number,
    Replacement,
    /// Which payment of a mana cost is made (`Decision::ChoosePayment`).
    Payment,
    Scry,
    Surveil,
    OptionalCost,
    Divide,
    Mulligan,
    Name,
}

fn kind_of(d: &Decision) -> DecisionKind {
    match d {
        Decision::Priority { .. } => DecisionKind::Priority,
        Decision::ChooseTargets { .. } => DecisionKind::Targets,
        Decision::ChooseEntities { .. } | Decision::PutOnBottom { .. } => DecisionKind::Entities,
        Decision::YesNo { .. } => DecisionKind::YesNo,
        Decision::ChooseOption { .. } | Decision::ChooseCastingMethod { .. } => {
            DecisionKind::Option
        }
        Decision::ChooseModes { .. } => DecisionKind::Modes,
        Decision::ChooseX { .. } => DecisionKind::X,
        Decision::DeclareAttackers { .. } => DecisionKind::Attackers,
        Decision::DeclareBlockers { .. } => DecisionKind::Blockers,
        Decision::AssignCombatDamage { .. } => DecisionKind::Damage,
        Decision::Order { .. } => DecisionKind::Order,
        Decision::ChooseNumber { .. } => DecisionKind::Number,
        Decision::ChooseReplacement { .. } => DecisionKind::Replacement,
        Decision::ChoosePayment { .. } => DecisionKind::Payment,
        Decision::Scry { .. } => DecisionKind::Scry,
        Decision::Surveil { .. } => DecisionKind::Surveil,
        Decision::OptionalCost { .. } => DecisionKind::OptionalCost,
        Decision::Divide { .. } => DecisionKind::Divide,
        Decision::Mulligan { .. } => DecisionKind::Mulligan,
        Decision::NameCard { .. } => DecisionKind::Name,
    }
}

#[derive(Default)]
pub struct Script {
    pub queues: Vec<VecDeque<(DecisionKind, Answer)>>,
    /// Log of all decisions asked (player, decision) for assertions.
    pub asked: Vec<(PlayerId, Decision)>,
    /// The decisions with one possible answer, which aren't asked: each with how many had been
    /// asked before it.
    pub only: Vec<(usize, PlayerId, Decision)>,
    /// For a number of decisions asked, how many of `only` there were when the test first
    /// looked at the log with that many (a mark for [`TestGame::offered_since`]).
    pub marks: std::collections::BTreeMap<usize, usize>,
}

/// An agent that answers from a shared script.
pub struct ScriptedAgent {
    pub player: PlayerId,
    pub script: Arc<Mutex<Script>>,
}

impl Agent for ScriptedAgent {
    fn name(&self) -> &str {
        "scripted"
    }

    fn decide(&mut self, g: &Game, p: PlayerId, d: &Decision) -> Answer {
        if let Some(text) = crate::prompts::unreadable(d) {
            panic!("a question that doesn't tell {p} what they decide: {text:?} in {d:?}");
        }
        let mut s = self.script.lock().unwrap();
        s.asked.push((p, d.clone()));
        let k = kind_of(d);
        // The answers queued for this agent's player: a player controlling another player
        // makes that player's decisions (CR 724.5).
        let q = &mut s.queues[self.player.idx()];
        if let Some(i) = q.iter().position(|(kind, _)| {
            *kind == k
                || *kind == DecisionKind::Any
                || (*kind == DecisionKind::EntitiesMoved && k == DecisionKind::Entities)
        }) {
            let (kind, a) = q.remove(i).unwrap();
            // Opted in with `answer_choose_moved`: a card scripted before it moved (a new
            // object, CR 400.7) means the object it is now, when that is a candidate.
            // Other answers are passed on as written, so a stale id stays illegal.
            if let (
                DecisionKind::EntitiesMoved,
                Answer::Entities(es),
                Decision::ChooseEntities { candidates, .. },
            ) = (kind, &a, d)
            {
                let es = es
                    .iter()
                    .map(|e| match e {
                        Entity::Object(o)
                            if !candidates.contains(e)
                                && candidates.contains(&Entity::Object(g.current(*o))) =>
                        {
                            Entity::Object(g.current(*o))
                        }
                        e => *e,
                    })
                    .collect();
                return Answer::Entities(es);
            }
            return a;
        }
        match d {
            Decision::Priority { .. } => Answer::Action(Action::Pass),
            Decision::Mulligan { .. } => Answer::Bool(false),
            Decision::DeclareAttackers { .. } => Answer::Attackers(vec![]),
            Decision::DeclareBlockers { .. } => Answer::Blockers(vec![]),
            _ => Answer::Default,
        }
    }

    /// A scripted answer to it that is that one, or the default, is used up.
    fn only_choice(&mut self, g: &Game, p: PlayerId, d: &Decision) {
        let mut s = self.script.lock().unwrap();
        let before = s.asked.len();
        s.only.push((before, p, d.clone()));
        let k = kind_of(d);
        let q = &mut s.queues[self.player.idx()];
        let next = q.iter().position(|(kind, _)| {
            *kind == k || *kind == DecisionKind::EntitiesMoved && k == DecisionKind::Entities
        });
        let Some(i) = next else {
            return;
        };
        let now = |e: &Entity| match e {
            Entity::Object(o) if q[i].0 == DecisionKind::EntitiesMoved => {
                Entity::Object(g.current(*o))
            }
            e => *e,
        };
        let is_it = match (&q[i].1, d) {
            (Answer::Default, _) => true,
            (Answer::Entities(es), Decision::ChooseEntities { candidates, .. }) => {
                es.len() == candidates.len() && es.iter().all(|e| candidates.contains(&now(e)))
            }
            (Answer::Number(n), Decision::ChooseNumber { min, .. }) => n == min,
            (
                Answer::Numbers(v),
                Decision::Divide {
                    total, recipients, ..
                },
            ) => {
                v.len() == recipients.len()
                    && crate::decision::checked_sum(v) == Some(i64::from(*total))
            }
            _ => false,
        };
        if is_it {
            q.remove(i);
        }
    }
}

/// A game plus helpers for tests.
pub struct TestGame {
    pub g: Game,
    pub script: Arc<Mutex<Script>>,
}

/// With `MTG_LAYERS_SNAPSHOT` set, a test's final board goes to the layer-system
/// differential harness (`layers_export.rs`).
impl Drop for TestGame {
    fn drop(&mut self) {
        crate::layers_export::snapshot_test_game(&mut self.g);
        crate::combat_export::snapshot_test_game(&mut self.g);
        crate::costs_export::snapshot_test_game(&mut self.g);
        crate::stack_export::snapshot_test_game(&mut self.g);
    }
}

impl std::ops::Deref for TestGame {
    type Target = Game;
    fn deref(&self) -> &Game {
        &self.g
    }
}

impl std::ops::DerefMut for TestGame {
    fn deref_mut(&mut self) -> &mut Game {
        &mut self.g
    }
}

/// A card with no characteristics used to fill libraries so drawing doesn't lose.
pub fn filler_card() -> Arc<CardDef> {
    use std::sync::OnceLock;
    static F: OnceLock<Arc<CardDef>> = OnceLock::new();
    F.get_or_init(|| {
        Arc::new(CardDef::custom(Characteristics {
            name: SmolStr::new("Filler"),
            rules_text: Arc::from(""),
            ..Default::default()
        }))
    })
    .clone()
}

impl TestGame {
    /// A game with `n` players at 20 life, each with a 30-card library of fillers, in
    /// player 0's first precombat main phase with priority.
    pub fn new(n: usize) -> TestGame {
        Self::with_config(n, GameConfig::default())
    }

    pub fn with_config(n: usize, config: GameConfig) -> TestGame {
        let script = Arc::new(Mutex::new(Script {
            queues: vec![VecDeque::new(); n],
            asked: vec![],
            only: vec![],
            marks: Default::default(),
        }));
        let agents: Vec<Box<dyn Agent>> = (0..n)
            .map(|i| {
                Box::new(ScriptedAgent {
                    player: PlayerId(i as u8),
                    script: script.clone(),
                }) as Box<dyn Agent>
            })
            .collect();
        let decks: Vec<Vec<Arc<CardDef>>> = (0..n).map(|_| vec![filler_card(); 30]).collect();
        let mut g = Game::new(config, decks, agents);
        g.logging = true;
        g.turn.number = 1;
        g.turn.starting_player = P0;
        g.turn.active = P0;
        // It's P0's first turn.
        g.players[0].turns_taken = 1;
        let mut t = TestGame { g, script };
        t.set_step(P0, Step::PrecombatMain);
        t
    }

    /// Jumps to a step of `active`'s turn (no turn-based actions are performed for the
    /// step; the active player has priority).
    pub fn set_step(&mut self, active: PlayerId, step: Step) {
        let g = &mut self.g;
        // The combat being left ends (CR 511.3), unless this is a later step of it.
        let same_combat = step.is_combat()
            && step >= g.turn.step
            && g.combat
                .as_ref()
                .is_some_and(|c| c.attacking_player == Some(active));
        if g.combat.is_some() && !same_combat {
            crate::combat::end_combat(g);
        }
        g.turn.active = active;
        g.turn.step = step;
        g.turn.stage = Stage::Priority;
        g.turn.priority = Some(active);
        g.turn.passes = 0;
        let sched = TurnState::default_schedule();
        g.turn.schedule = match sched.iter().position(|s| *s == step) {
            Some(i) => sched[i + 1..].to_vec(),
            // The first-strike damage step isn't scheduled ahead: the combat damage step
            // follows it (CR 510.4).
            None if step == Step::FirstStrikeDamage => sched
                .into_iter()
                .skip_while(|s| *s != Step::CombatDamage)
                .collect(),
            None => vec![],
        };
        if step.is_main() {
            g.turn.main_phases = 1;
        } else if matches!(step, Step::Untap | Step::Upkeep | Step::Draw) {
            // No main phase has begun yet this turn.
            g.turn.main_phases = 0;
        }
        // The combat phases this turn has had so far (counted as `BeginningOfCombat`
        // begins): a step in or after the combat phase is in or after the first one, so
        // "the first combat phase of the turn" and an added combat phase count right.
        if step <= Step::PrecombatMain {
            g.turn.combat_phases = 0;
        } else {
            g.turn.combat_phases = g.turn.combat_phases.max(1);
        }
        if step.is_combat() && g.combat.is_none() {
            crate::combat::begin_combat(g);
        }
        if step == Step::FirstStrikeDamage {
            // A combat phase has one such step: the next one is the regular combat damage
            // step, whoever has first strike by then (CR 510.4).
            if let Some(c) = g.combat.as_mut() {
                c.first_strike_step = true;
            }
        }
        g.recompute();
    }

    // ------------------------------------------------------------------
    // Creating cards
    // ------------------------------------------------------------------

    fn place(&mut self, p: PlayerId, def: Arc<CardDef>, zone: Zone) -> ObjectId {
        place_card(&mut self.g, p, def, zone)
    }

    /// Puts a real card directly onto the battlefield (no ETB triggers, not summoning sick).
    pub fn battlefield(&mut self, p: PlayerId, name: &str) -> ObjectId {
        self.place(p, card(name), Zone::Battlefield)
    }
    /// Puts a card onto the battlefield summoning sick.
    pub fn battlefield_sick(&mut self, p: PlayerId, name: &str) -> ObjectId {
        let id = self.battlefield(p, name);
        self.g.objects[id.0 as usize].summoning_sick = true;
        id
    }
    pub fn hand(&mut self, p: PlayerId, name: &str) -> ObjectId {
        self.place(p, card(name), Zone::Hand(p))
    }
    pub fn graveyard(&mut self, p: PlayerId, name: &str) -> ObjectId {
        self.place(p, card(name), Zone::Graveyard(p))
    }
    pub fn exile(&mut self, p: PlayerId, name: &str) -> ObjectId {
        self.place(p, card(name), Zone::Exile)
    }
    pub fn library_top(&mut self, p: PlayerId, name: &str) -> ObjectId {
        self.place(p, card(name), Zone::Library(p))
    }
    pub fn command(&mut self, p: PlayerId, name: &str) -> ObjectId {
        self.place(p, card(name), Zone::Command)
    }
    /// Places a card definition directly in a zone (on the battlefield: under `p`'s
    /// control, not summoning sick, with no ETB triggers), e.g. to rebuild a recorded state.
    pub fn place_def(&mut self, p: PlayerId, def: Arc<CardDef>, zone: Zone) -> ObjectId {
        self.place(p, def, zone)
    }
    /// Places a custom card definition.
    pub fn custom(&mut self, p: PlayerId, def: CardDef, zone: Zone) -> ObjectId {
        self.place(p, Arc::new(def), zone)
    }
    /// Puts a card onto the battlefield through a real zone change (ETB triggers and
    /// replacement effects apply).
    pub fn enter(&mut self, p: PlayerId, name: &str) -> ObjectId {
        let id = self.g.create_card_object(card(name), p, Zone::Nowhere);
        self.g
            .move_object_ev(crate::replacement::MoveEv {
                obj: id,
                to: Zone::Battlefield,
                pos: LibraryPosition::Top,
                cause: crate::events::MoveCause::Effect,
                by: Some(p),
                etb: crate::replacement::EtbInfo {
                    controller: Some(p),
                    ..Default::default()
                },
                source: None,
            })
            .expect("failed to enter the battlefield")
    }
    /// Adds basic lands (or any cards) to the battlefield for mana.
    pub fn lands(&mut self, p: PlayerId, name: &str, n: usize) -> Vec<ObjectId> {
        (0..n).map(|_| self.battlefield(p, name)).collect()
    }

    // ------------------------------------------------------------------
    // Scripting answers
    // ------------------------------------------------------------------

    pub fn answer(&mut self, p: PlayerId, kind: DecisionKind, a: Answer) -> &mut Self {
        self.script.lock().unwrap().queues[p.idx()].push_back((kind, a));
        self
    }
    pub fn answer_targets(&mut self, p: PlayerId, targets: &[Entity]) -> &mut Self {
        self.answer(p, DecisionKind::Targets, Answer::Entities(targets.to_vec()))
    }
    pub fn answer_yes(&mut self, p: PlayerId, yes: bool) -> &mut Self {
        self.answer(p, DecisionKind::YesNo, Answer::Bool(yes))
    }
    pub fn answer_choose(&mut self, p: PlayerId, entities: &[Entity]) -> &mut Self {
        self.answer(
            p,
            DecisionKind::Entities,
            Answer::Entities(entities.to_vec()),
        )
    }
    /// Like `answer_choose`, naming cards as they are now that the effect will have moved
    /// before the choice (cards exiled from a library, then chosen among): each is
    /// answered as the object it has become (CR 400.7) when that object is a candidate.
    pub fn answer_choose_moved(&mut self, p: PlayerId, entities: &[Entity]) -> &mut Self {
        self.answer(
            p,
            DecisionKind::EntitiesMoved,
            Answer::Entities(entities.to_vec()),
        )
    }
    pub fn clear_answers(&mut self) {
        for q in self.script.lock().unwrap().queues.iter_mut() {
            q.clear();
        }
    }
    /// Decisions asked so far.
    pub fn asked(&self) -> Vec<(PlayerId, Decision)> {
        let mut s = self.script.lock().unwrap();
        let (asked, only) = (s.asked.len(), s.only.len());
        s.marks.entry(asked).or_insert(only);
        s.asked.clone()
    }
    /// The choices players had so far: the decisions asked, and those with one possible answer,
    /// which the engine makes without asking (register `questions-only-for-a-choice`).
    pub fn offered(&self) -> Vec<(PlayerId, Decision)> {
        self.offered_from(0, 0)
    }
    /// [`Self::offered`], since the log of decisions asked was `from` long
    /// (`let from = t.asked().len();`).
    pub fn offered_since(&self, from: usize) -> Vec<(PlayerId, Decision)> {
        let only = self.script.lock().unwrap().marks.get(&from).copied();
        self.offered_from(from, only.unwrap_or(0))
    }
    fn offered_from(&self, from: usize, only: usize) -> Vec<(PlayerId, Decision)> {
        let s = self.script.lock().unwrap();
        let mut only = (s.only.iter().skip(only))
            .filter(|(at, ..)| *at >= from)
            .peekable();
        let mut all = Vec::new();
        for at in from..=s.asked.len() {
            while let Some((_, p, d)) = only.next_if(|(before, ..)| *before == at) {
                all.push((*p, d.clone()));
            }
            all.extend(s.asked.get(at).cloned());
        }
        all
    }

    // ------------------------------------------------------------------
    // Actions
    // ------------------------------------------------------------------

    /// Begins casting a spell; configure with `.target(..)` etc., then `.go()`.
    pub fn cast(&mut self, p: PlayerId, card: ObjectId) -> CastBuilder<'_> {
        CastBuilder {
            t: self,
            p,
            card,
            method: CastMethod::Normal,
        }
    }

    /// Casts a spell with the given targets (one per slot) and returns the spell's id.
    pub fn cast_with(
        &mut self,
        p: PlayerId,
        card: ObjectId,
        targets: &[Entity],
    ) -> Result<ObjectId, crate::casting::Illegal> {
        for t in targets {
            self.answer_targets(p, &[*t]);
        }
        self.g.turn.priority = Some(p);
        let r = self.g.cast_spell(p, card, CastMethod::Normal);
        self.g.flush_events();
        r
    }

    /// Activates the `index`th activated ability of `source`.
    pub fn activate(
        &mut self,
        p: PlayerId,
        source: ObjectId,
        index: usize,
        targets: &[Entity],
    ) -> Result<Option<ObjectId>, crate::casting::Illegal> {
        self.g.recompute();
        let uid = self
            .g
            .obj(source)
            .chars
            .abilities
            .iter()
            .filter(|a| matches!(a.kind, AbilityKind::Activated(_)))
            .nth(index)
            .map(|a| a.uid)
            .expect("no such activated ability");
        for t in targets {
            self.answer_targets(p, &[*t]);
        }
        self.g.turn.priority = Some(p);
        let r = self.g.activate_ability(p, source, uid);
        self.g.flush_events();
        r
    }

    /// Plays a land (from hand, or from wherever an effect allows) as the priority action
    /// a player takes: a special action, during which a new top card of a library isn't
    /// revealed (CR 116.2a, 401.5), followed by a check of its events for triggers.
    pub fn play_land(
        &mut self,
        p: PlayerId,
        card: ObjectId,
    ) -> Result<(), crate::casting::Illegal> {
        self.g.turn.priority = Some(p);
        self.g.perform_action(p, Action::PlayLand { card })
    }

    /// Checks SBAs and puts triggers on the stack (as happens before priority).
    pub fn settle(&mut self) {
        self.g.settle();
    }

    /// Resolves the top object of the stack (after settling SBAs and triggers).
    pub fn resolve(&mut self) {
        self.g.settle();
        self.g.resolve_top();
        self.g.settle();
    }

    /// Resolves everything on the stack (including triggers that get added).
    pub fn resolve_all(&mut self) {
        self.g.settle();
        let mut guard = 0;
        while !self.g.stack.is_empty() && guard < 200 {
            self.g.resolve_top();
            self.g.settle();
            guard += 1;
        }
    }

    /// Advances the game (both players passing by default) until the given step of the
    /// given player's turn begins and that player is about to receive priority: the step's
    /// turn-based actions are done (in the combat damage step, the damage is dealt), but
    /// state-based actions haven't been checked and triggered abilities aren't on the
    /// stack yet (CR 117.5). `settle()` (or `resolve`/`resolve_all`, which settle first)
    /// does that, so answers for those triggers can still be queued after this returns.
    pub fn advance_to(&mut self, active: PlayerId, step: Step) {
        let ok = self.g.run_until(10_000, |g| {
            g.turn.active == active
                && g.turn.step == step
                && g.turn.stage == Stage::Priority
                && g.turn.priority == Some(active)
        });
        assert!(ok, "did not reach {step:?} of {active}'s turn");
    }

    /// Advances to the next occurrence of `step` (in any turn), stopping where
    /// [`TestGame::advance_to`] does (before state-based actions and triggers).
    pub fn advance_to_step(&mut self, step: Step) {
        let ok = self.g.run_until(10_000, |g| {
            g.turn.step == step && g.turn.stage == Stage::Priority
        });
        assert!(ok, "did not reach {step:?}");
    }

    /// Runs combat from the current point: queues the attack declaration (and optional
    /// blocks by the defending player), then advances to the end of combat step.
    pub fn attack(&mut self, attackers: &[(ObjectId, Entity)], blocks: &[(ObjectId, ObjectId)]) {
        let ap = self.g.turn.active;
        self.answer(
            ap,
            DecisionKind::Attackers,
            Answer::Attackers(attackers.to_vec()),
        );
        if !blocks.is_empty() {
            let dp = self.g.obj(blocks[0].0).controller;
            self.answer(
                dp,
                DecisionKind::Blockers,
                Answer::Blockers(blocks.to_vec()),
            );
        }
        if !(self.g.turn.step.is_combat()) {
            self.advance_to(ap, Step::BeginningOfCombat);
        }
        self.advance_to(ap, Step::EndOfCombat);
    }

    // ------------------------------------------------------------------
    // Queries
    // ------------------------------------------------------------------

    pub fn life(&self, p: PlayerId) -> i32 {
        self.g.player(p).life
    }
    pub fn obj_now(&self, id: ObjectId) -> &GameObject {
        self.g.obj(self.g.current(id))
    }
    pub fn zone(&self, id: ObjectId) -> Zone {
        self.g.obj(self.g.current(id)).zone
    }
    pub fn on_battlefield(&self, id: ObjectId) -> bool {
        self.zone(id) == Zone::Battlefield
    }
    pub fn pt(&self, id: ObjectId) -> (i32, i32) {
        let o = self.obj_now(id);
        (o.power(), o.toughness())
    }
    pub fn named_on_battlefield(&self, name: &str) -> Vec<ObjectId> {
        self.g.find_in_zone(Zone::Battlefield, name)
    }
    pub fn in_graveyard(&self, p: PlayerId, name: &str) -> bool {
        !self.g.find_in_zone(Zone::Graveyard(p), name).is_empty()
    }
    pub fn in_hand(&self, p: PlayerId, name: &str) -> bool {
        !self.g.find_in_zone(Zone::Hand(p), name).is_empty()
    }
    pub fn in_exile(&self, name: &str) -> bool {
        !self.g.find_in_zone(Zone::Exile, name).is_empty()
    }
    pub fn hand_size(&self, p: PlayerId) -> usize {
        self.g.player(p).hand.len()
    }
    pub fn library_size(&self, p: PlayerId) -> usize {
        self.g.player(p).library.len()
    }
    pub fn graveyard_size(&self, p: PlayerId) -> usize {
        self.g.player(p).graveyard.len()
    }
    pub fn counters(&self, id: ObjectId, kind: &str) -> u32 {
        self.obj_now(id).counter(kind)
    }
    pub fn stack_len(&self) -> usize {
        self.g.stack.len()
    }
    pub fn has_lost(&self, p: PlayerId) -> bool {
        self.g.player(p).has_lost
    }
    pub fn dump_log(&self) -> String {
        self.g
            .log
            .iter()
            .map(|l| format!("[T{}] {}", l.turn, l.text))
            .collect::<Vec<_>>()
            .join("\n")
    }
}

/// Builder for casting a spell in tests.
pub struct CastBuilder<'a> {
    t: &'a mut TestGame,
    p: PlayerId,
    card: ObjectId,
    method: CastMethod,
}

impl<'a> CastBuilder<'a> {
    pub fn target(self, e: impl Into<Entity>) -> Self {
        let p = self.p;
        self.t.answer_targets(p, &[e.into()]);
        self
    }
    pub fn targets(self, es: &[Entity]) -> Self {
        let p = self.p;
        self.t.answer_targets(p, es);
        self
    }
    pub fn x(self, x: i64) -> Self {
        let p = self.p;
        self.t.answer(p, DecisionKind::X, Answer::Number(x));
        self
    }
    pub fn modes(self, modes: &[usize]) -> Self {
        let p = self.p;
        self.t
            .answer(p, DecisionKind::Modes, Answer::Indices(modes.to_vec()));
        self
    }
    pub fn kicked(self, yes: bool) -> Self {
        let p = self.p;
        self.t
            .answer(p, DecisionKind::OptionalCost, Answer::Bool(yes));
        self
    }
    pub fn method(mut self, m: CastMethod) -> Self {
        self.method = m;
        self
    }
    /// Casts the spell. Panics if casting is illegal.
    pub fn go(self) -> ObjectId {
        self.try_go().expect("casting failed")
    }
    pub fn try_go(self) -> Result<ObjectId, crate::casting::Illegal> {
        self.t.g.turn.priority = Some(self.p);
        let r = self.t.g.cast_spell(self.p, self.card, self.method);
        self.t.g.flush_events();
        r
    }
}

/// Puts a card directly into a zone, as [`TestGame`]'s placements do: owned by `p` (and on
/// the battlefield controlled by `p`, not summoning sick, with no ability triggering, a
/// planeswalker or battle with its starting loyalty or defense counters), with nothing
/// moving it there. Used to build test positions and the property checks' starting
/// boards.
pub fn place_card(g: &mut Game, p: PlayerId, def: Arc<CardDef>, zone: Zone) -> ObjectId {
    let id = g.create_card_object(def, p, zone);
    match zone {
        Zone::Library(q) => g.players[q.idx()].library.push(id),
        Zone::Hand(q) => g.players[q.idx()].hand.push(id),
        Zone::Graveyard(q) => g.players[q.idx()].graveyard.push(id),
        Zone::Battlefield => {
            g.battlefield.push(id);
            let o = &mut g.objects[id.0 as usize];
            o.controller = p;
            o.base_controller = p;
            o.summoning_sick = false;
        }
        Zone::Exile => g.exile.push(id),
        Zone::Command => g.command.push(id),
        Zone::Ante => g.ante.push(id),
        Zone::Outside(q) => g.players[q.idx()].sideboard.push(id),
        _ => {}
    }
    g.recompute();
    if zone == Zone::Battlefield {
        // Planeswalkers/battles/sagas get their starting counters.
        let o = g.obj(id).clone();
        if o.is(CardType::Planeswalker) {
            if let Some(l) = o.chars.loyalty {
                g.objects[id.0 as usize]
                    .counters
                    .insert(counters::LOYALTY.into(), l.max(0) as u32);
            }
        }
        if o.is(CardType::Battle) {
            if let Some(d) = o.chars.defense {
                g.objects[id.0 as usize]
                    .counters
                    .insert(counters::DEFENSE.into(), d.max(0) as u32);
            }
        }
        g.recompute();
    }
    id
}
