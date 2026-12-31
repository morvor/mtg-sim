//! Decisions players make, and the [`Agent`] trait that makes them.
//!
//! The engine asks the relevant player's agent whenever the rules call for a choice.
//! Agents receive the full game state (hidden information included — agents that should
//! not cheat must restrict themselves).

use crate::game::Game;
use crate::object::CastMethod;
use crate::types::*;
use serde::{Deserialize, Serialize};

/// Things a player can do when they have priority (CR 117.1).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Action {
    Pass,
    PlayLand {
        card: ObjectId,
    },
    Cast {
        card: ObjectId,
        method: CastMethod,
    },
    /// Activate an activated ability (by ability uid) of a source.
    Activate {
        source: ObjectId,
        ability: u64,
    },
    Special(SpecialAction),
    Concede,
}

/// Special actions (CR 116).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum SpecialAction {
    /// Turn a face-down permanent face up (CR 116.2b, 702.37e).
    TurnFaceUp { obj: ObjectId },
    /// Exile a card with suspend from hand (CR 702.62a).
    Suspend { card: ObjectId },
    /// Foretell (CR 702.143a).
    Foretell { card: ObjectId },
    /// Plot (CR 702.170a).
    Plot { card: ObjectId },
    /// Put companion into hand (CR 702.139c).
    CompanionToHand { card: ObjectId },
    /// A special action granted by a static ability of `source` (CR 116.2d, 116.2e).
    Static { source: ObjectId, ability: u64 },
    /// A special action an effect allows (CR 116.2c), by offer id.
    Offer { id: u32 },
    /// Roll the planar die (CR 116.2i, 901.9).
    RollPlanarDie,
    /// End the turn with a split second / etc. Other special actions by name.
    Other { name: String, obj: Option<ObjectId> },
}

impl SpecialAction {
    /// The object the special action names, if any.
    pub fn object(&self) -> Option<ObjectId> {
        match self {
            SpecialAction::TurnFaceUp { obj: o }
            | SpecialAction::Suspend { card: o }
            | SpecialAction::Foretell { card: o }
            | SpecialAction::Plot { card: o }
            | SpecialAction::CompanionToHand { card: o }
            | SpecialAction::Static { source: o, .. } => Some(*o),
            SpecialAction::Other { obj, .. } => *obj,
            SpecialAction::Offer { .. } | SpecialAction::RollPlanarDie => None,
        }
    }
}

/// A choice the engine needs a player to make.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub enum Decision {
    /// The player has priority. Answer with `Answer::Action`.
    Priority { actions: Vec<Action> },
    /// Keep or mulligan (CR 103.5). Answer `Bool(true)` to mulligan.
    Mulligan { mulligans_taken: u32 },
    /// Choose `n` cards to put on the bottom (London mulligan). Answer `Entities`.
    PutOnBottom { cards: Vec<ObjectId>, n: u32 },
    /// Choose modes (CR 700.2). Answer `Indices`.
    ChooseModes {
        source: ObjectId,
        modes: Vec<String>,
        min: u32,
        max: u32,
        allow_repeat: bool,
        /// The modes that may be chosen (by index): the others have no legal targets, a
        /// cost that can't be paid with the rest of the spell's (CR 700.2h), or were chosen
        /// before ("choose one that hasn't been chosen", CR 700.2).
        #[serde(default)]
        available: Vec<usize>,
        /// For modes with pawprints (CR 700.2i): the most pawprints the chosen modes may
        /// have in total (a mode's pawprints are the `{P}` symbols that begin its text).
        #[serde(default)]
        pawprint_budget: Option<u32>,
        /// For modes with costs of their own (CR 700.2h), if some sets of the available ones
        /// couldn't be paid for together with the rest of the spell's cost: the sets that
        /// could (each in ascending order). `None`: any of them within `min` and `max`.
        #[serde(default)]
        combinations: Option<Vec<Vec<usize>>>,
    },
    /// Announce X (CR 107.3). Answer `Number`, from `min` to `max`: the text of the
    /// spell or ability may limit it ("X can't be 0", CR 107.3a).
    ChooseX {
        source: ObjectId,
        #[serde(default)]
        min: i64,
        max: i64,
    },
    /// Choose a casting method / alternative cost. Answer `Index`.
    ChooseCastingMethod {
        card: ObjectId,
        options: Vec<String>,
    },
    /// Pay an optional additional cost (kicker, buyback, ...). Answer `Bool` (or `Number`
    /// for multikicker: how many times). Asked only if it could be paid with the rest of
    /// the spell's total cost (CR 118.3); `max` is the most times a repeatable one could
    /// be, if there's a limit, and `min` the fewest times it must be paid for the spell to be
    /// one its controller can pay for ("costs {2} less to cast for each creature sacrificed
    /// this way"; 1 for one that isn't repeatable but must be paid). By default it's paid
    /// `min` times.
    OptionalCost {
        source: ObjectId,
        name: String,
        repeatable: bool,
        #[serde(default)]
        min: u32,
        #[serde(default)]
        max: Option<u32>,
    },
    /// Choose targets for one target slot. Answer `Entities`.
    ChooseTargets {
        source: ObjectId,
        text: String,
        candidates: Vec<Entity>,
        min: u32,
        max: u32,
    },
    /// Divide an amount among recipients (CR 601.2d). Answer `Numbers` (one per recipient,
    /// each at least `min_each`).
    Divide {
        source: ObjectId,
        total: u32,
        recipients: Vec<Entity>,
        min_each: u32,
    },
    /// Yes/no ("you may ..."). Answer `Bool`.
    YesNo {
        source: Option<ObjectId>,
        prompt: String,
    },
    /// Choose among entities (non-targeted choices, sacrifices, discards, ...). Answer `Entities`.
    ChooseEntities {
        source: Option<ObjectId>,
        prompt: String,
        candidates: Vec<Entity>,
        min: u32,
        max: u32,
    },
    /// Order items (triggers, cards going to the bottom, ...). Answer `Indices` (a permutation).
    Order { prompt: String, items: Vec<String> },
    /// Choose one option by index. Answer `Index`.
    ChooseOption {
        source: Option<ObjectId>,
        prompt: String,
        options: Vec<String>,
    },
    /// Choose a number in range. Answer `Number`.
    ChooseNumber {
        source: Option<ObjectId>,
        prompt: String,
        min: i64,
        max: i64,
    },
    /// Name a card (CR 201.3). Answer `Text`.
    NameCard {
        source: Option<ObjectId>,
        prompt: String,
    },
    /// Declare attackers (CR 508.1). Each option lists what that creature may attack.
    /// Answer `Attackers`.
    DeclareAttackers {
        options: Vec<(ObjectId, Vec<Entity>)>,
    },
    /// Declare blockers (CR 509.1). Each option lists attackers that creature may block.
    /// Answer `Blockers`.
    DeclareBlockers {
        options: Vec<(ObjectId, Vec<ObjectId>)>,
    },
    /// Assign combat damage for one creature (CR 510.1). `recipients` are the creatures it
    /// can assign to plus (for trample) the player/permanent it's attacking, plus (for
    /// trample over planeswalkers attacking a planeswalker, CR 702.19c) that
    /// planeswalker's controller. `lethal` gives the lethal damage for each creature
    /// recipient, followed in that last case by the damage the planeswalker must be
    /// assigned before its controller can be. Answer `Numbers`.
    ///
    /// `lethal_counting_later`, when other attackers assign their combat damage after this
    /// one in the step: like `lethal`, the damage each blocker (and the planeswalker) must
    /// be assigned before damage goes beyond it if those attackers assign all they can to
    /// it (CR 702.19b–c count damage being assigned during the same step). An answer that
    /// meets only these is checked with the total assignment (CR 510.1e): if the blockers
    /// don't all end up assigned lethal damage, every attacker's damage is assigned again,
    /// counting only damage already assigned.
    AssignCombatDamage {
        creature: ObjectId,
        amount: u32,
        recipients: Vec<Entity>,
        lethal: Vec<u32>,
        trample: bool,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        lethal_counting_later: Option<Vec<u32>>,
    },
    /// Scry (CR 701.22): split into top (in order) and bottom. Answer `Split(top, bottom)`.
    Scry { cards: Vec<ObjectId> },
    /// Surveil (CR 701.25): split into top (in order) and graveyard. Answer `Split(top, graveyard)`.
    Surveil { cards: Vec<ObjectId> },
    /// Choose which replacement/prevention effect to apply first (CR 616.1). Answer `Index`.
    ChooseReplacement { options: Vec<String> },
}

/// A player's answer to a [`Decision`].
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Answer {
    /// Let the engine choose a reasonable default.
    Default,
    Action(Action),
    Bool(bool),
    Index(usize),
    Indices(Vec<usize>),
    Number(i64),
    Numbers(Vec<i64>),
    Entities(Vec<Entity>),
    Text(String),
    Attackers(Vec<(ObjectId, Entity)>),
    Blockers(Vec<(ObjectId, ObjectId)>),
    Split(Vec<ObjectId>, Vec<ObjectId>),
}

impl Action {
    /// Whether every object the action names exists: an object id below `objects` (any
    /// object the game has had, in any zone, is a valid id to name). An action naming one
    /// that doesn't exist is no action: [`Game::ask`] replaces such an answer with
    /// [`Answer::Default`], and [`Game::perform_action`] refuses it.
    pub fn names_only_existing(&self, objects: usize) -> bool {
        let obj = |o: &ObjectId| (o.0 as usize) < objects;
        match self {
            Action::Pass | Action::Concede => true,
            Action::PlayLand { card } | Action::Cast { card, .. } => obj(card),
            Action::Activate { source, .. } => obj(source),
            Action::Special(s) => s.object().as_ref().is_none_or(obj),
        }
    }
}

/// The sum of the numbers of an answer (a division, a damage assignment), or `None` if it
/// would pass the largest 64-bit number. The numbers are the agent's: added up unchecked,
/// a malformed answer's made a debug build panic and a release build wrap around, so that
/// `[2⁶³−1, 2⁶³−1, 6]` added up to 4.
pub fn checked_sum(v: &[i64]) -> Option<i64> {
    v.iter().try_fold(0i64, |a, x| a.checked_add(*x))
}

impl Answer {
    /// This answer with each object it names replaced by what `f` gives for it (an answer to
    /// a priority decision is returned unchanged).
    pub(crate) fn with_objects(&self, f: impl Fn(ObjectId) -> ObjectId) -> Answer {
        let ent = |e: &Entity| match e {
            Entity::Object(o) => Entity::Object(f(*o)),
            Entity::Player(p) => Entity::Player(*p),
        };
        let all = |v: &[ObjectId]| v.iter().map(|o| f(*o)).collect();
        match self {
            Answer::Entities(v) => Answer::Entities(v.iter().map(ent).collect()),
            Answer::Attackers(v) => {
                Answer::Attackers(v.iter().map(|(a, t)| (f(*a), ent(t))).collect())
            }
            Answer::Blockers(v) => {
                Answer::Blockers(v.iter().map(|(b, a)| (f(*b), f(*a))).collect())
            }
            Answer::Split(a, b) => Answer::Split(all(a), all(b)),
            other => other.clone(),
        }
    }

    /// The objects the answer names (see [`Answer::with_objects`]).
    pub(crate) fn objects(&self) -> Vec<ObjectId> {
        let named = std::cell::RefCell::new(Vec::new());
        self.with_objects(|o| {
            named.borrow_mut().push(o);
            o
        });
        named.into_inner()
    }

    /// Whether every object and player the answer names exists: an object id below
    /// `objects` (any object the game has had, in any zone, is a valid id to name) and a
    /// player id below `players`. An answer naming one that doesn't exist can't be any
    /// decision's answer; [`Game::ask`] replaces it with [`Answer::Default`].
    pub fn names_only_existing(&self, objects: usize, players: usize) -> bool {
        let obj = |o: &ObjectId| (o.0 as usize) < objects;
        let ent = |e: &Entity| match e {
            Entity::Object(o) => obj(o),
            Entity::Player(p) => p.idx() < players,
        };
        match self {
            Answer::Action(a) => a.names_only_existing(objects),
            Answer::Entities(v) => v.iter().all(ent),
            Answer::Attackers(v) => v.iter().all(|(a, t)| obj(a) && ent(t)),
            Answer::Blockers(v) => v.iter().all(|(b, a)| obj(b) && obj(a)),
            Answer::Split(a, b) => a.iter().chain(b).all(obj),
            Answer::Default
            | Answer::Bool(_)
            | Answer::Index(_)
            | Answer::Indices(_)
            | Answer::Number(_)
            | Answer::Numbers(_)
            | Answer::Text(_) => true,
        }
    }
}

/// Something no player decides, which happens to or for a player ([`Agent::chance`]).
#[derive(Clone, Debug)]
pub enum Chance {
    /// The order of a shuffled library or face-down pile (CR 701.24a), or of a graveyard
    /// reordered at random, all of it. Answer `Entities`, the top card first.
    Shuffle { cards: Vec<ObjectId> },
    /// The order in which cards are put on the bottom of a library "in a random order": all of
    /// them, the one that ends up at the very bottom first. Answer `Entities`.
    Bottom { cards: Vec<ObjectId> },
    /// The natural result of a die (CR 706.2). Answer `Number`.
    Die { sides: u32 },
    /// The face the planar die shows (CR 901.3a). Answer `Number`: 1 the Planeswalker symbol, 2
    /// chaos, up to 6 a blank ([`crate::planechase::face_for`]).
    PlanarDie,
    /// Whether a coin comes up heads (CR 705.1). Answer `Bool`.
    Coin,
    /// `n` of these are chosen at random. Answer `Entities`.
    Pick { from: Vec<Entity>, n: usize },
    /// One of these numbers is chosen at random; a mode, a pile or a kind of counter is the
    /// number of its place among all there are, the first 1. Answer `Number`.
    Number { from: Vec<i64> },
}

/// Something that makes decisions for a player.
pub trait Agent: Send {
    fn decide(&mut self, game: &Game, player: PlayerId, decision: &Decision) -> Answer;

    /// Whether this agent says how things left to chance turn out ([`Agent::chance`]): only
    /// then is it asked.
    fn scripts_chance(&self) -> bool {
        false
    }

    /// How something left to chance in the course of a game turns out ([`Chance`]), for the
    /// agents of scripted games ([`Agent::scripts_chance`]): a loaded die or a stacked shuffle.
    /// `None` leaves it to chance, as does an answer that can't be the outcome. What is random
    /// before a game begins (who goes first, the order of the decks in the command zone) isn't
    /// asked about, the libraries' order is.
    fn chance(&mut self, _game: &Game, _player: PlayerId, _event: &Chance) -> Option<Answer> {
        None
    }

    /// `decision` has one possible answer, so the engine made it for `player` and doesn't ask
    /// (register `questions-only-for-a-choice`).
    fn only_choice(&mut self, _game: &Game, _player: PlayerId, _decision: &Decision) {}

    fn name(&self) -> &str {
        "agent"
    }
}

/// An agent that always lets the engine choose defaults (passes priority, keeps hands,
/// declares no attackers or blockers, chooses first legal options).
#[derive(Clone, Default)]
pub struct PassiveAgent;

impl Agent for PassiveAgent {
    fn decide(&mut self, _game: &Game, _player: PlayerId, decision: &Decision) -> Answer {
        match decision {
            Decision::Priority { .. } => Answer::Action(Action::Pass),
            Decision::Mulligan { .. } => Answer::Bool(false),
            Decision::DeclareAttackers { .. } => Answer::Attackers(vec![]),
            Decision::DeclareBlockers { .. } => Answer::Blockers(vec![]),
            _ => Answer::Default,
        }
    }
    fn name(&self) -> &str {
        "passive"
    }
}
