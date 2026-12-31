//! The exact form of a scenario: a board as it stands in the middle of a game, and a
//! timeline that says for each moment (turn, step, player) what that player does, what is
//! refused them, what they answer and what is true then. Where the other form of
//! [`super::Scenario`] queues answers and lets a question take the one that fits, nothing here
//! is optional: every question with a choice has its answer in the timeline, in order, and
//! what the timeline says and the game never comes to is a failure. `exact.rs` plays it.
//!
//! Objects are named by [`Ref`]: a label stands for the very object it was given to, not for
//! what a card becomes in another zone (CR 400.7).

use super::Step;
use serde::{Deserialize, Serialize};

/// An object or a player.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum Ref {
    /// The object (or the player) with that label.
    Label(String),
    /// The Nth (from 1), as objects came to be, that exists of the objects whose card has a
    /// face with that name, in any zone.
    Named(String, u32),
    /// The Nth of those that no longer exist.
    Gone(String, u32),
    /// The topmost triggered ability on the stack from that source.
    TriggerOf(Box<Ref>),
    /// The topmost activated ability on the stack from that source.
    AbilityOf(Box<Ref>),
    /// The spell that card last became this turn.
    SpellOf(Box<Ref>),
    /// The Nth object on the stack, from the top (from 1).
    Stack(u32),
    /// The object with that id, the player of that seat: what the runner has already found.
    Id(u32),
    Seat(usize),
    /// What has no source (the monarch's ability), where what is put in order is named.
    NoSource,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Timeline {
    pub board: Board,
    pub entries: Vec<Entry>,
    /// Checked when everything in the timeline is done and its last step has ended.
    pub end: Vec<Fact>,
}

/// How the game stands as it's taken up: its players in turn order.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Board {
    pub players: Vec<Player>,
    pub active: usize,
    pub turn: u32,
    /// The whole of this step is played, its turn-based actions included.
    pub step: Option<Step>,
    pub monarch: Option<usize>,
    pub initiative: Option<usize>,
    pub rules: Rules,
    /// Spells on the stack, the bottom one first, with their owners.
    pub stack: Vec<(usize, Piece)>,
}

/// The options of a multiplayer game (CR 800–811).
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Rules {
    /// The active player's creatures may attack several players at once (CR 802).
    pub attack_multiple: bool,
    /// Creatures attack only the player to this side (CR 803).
    pub attack_side: Option<Side>,
    pub shared_team_turns: bool,
    pub shared_team_life: bool,
    pub deploy_creatures: bool,
    pub two_headed_giant: bool,
    pub alternating_teams: bool,
    pub brawl: bool,
    pub ante: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Side {
    Left,
    Right,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Player {
    pub name: String,
    pub life: i32,
    pub team: Option<u32>,
    pub range: Option<u32>,
    pub emperor: bool,
    pub counters: Vec<(String, u32)>,
    pub speed: Option<u32>,
    /// One letter for each mana (`WUBRGC`).
    pub mana: String,
    pub battlefield: Vec<Piece>,
    pub hand: Vec<Piece>,
    /// The bottom card first.
    pub graveyard: Vec<Piece>,
    /// The top card first.
    pub library: Vec<Piece>,
    pub exile: Vec<Piece>,
    pub command: Vec<Piece>,
    pub ante: Vec<Piece>,
    /// Planar and scheme decks, the top card first.
    pub decks: Vec<Piece>,
    /// The dungeons they may venture into, if that isn't any.
    pub dungeons: Option<Vec<String>>,
    /// What they own outside the game (CR 400.11).
    pub outside: Vec<Piece>,
}

/// A card (or a token that is a copy of it) with its state.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Piece {
    pub card: String,
    pub label: Option<String>,
    pub tapped: bool,
    /// Its controller has controlled it since their turn began (CR 302.6).
    pub ready: bool,
    pub damage: u32,
    pub counters: Vec<(String, u32)>,
    pub token: bool,
    pub controller: Option<usize>,
    /// The label (or player) it's attached to.
    pub attached: Option<String>,
    pub commander: bool,
    pub face: Option<String>,
    /// Face down, for this reason.
    pub face_down: Option<FaceDown>,
    pub protector: Option<usize>,
    pub suspected: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum FaceDown {
    Morph,
    Disguise,
    Manifest,
    Cloak,
}

/// Something at a moment: the player's next thing of that turn and step.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Entry {
    pub turn: u32,
    pub step: Step,
    pub player: usize,
    pub what: What,
    /// Of what the question is, or for which object.
    pub source: Option<Ref>,
    /// Whether an answer is to a question of a certain name, and to no other in the same words.
    #[serde(default)]
    pub named: bool,
    /// Whether it's what is left of an answer of which a question has used something.
    #[serde(default)]
    pub part: bool,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum What {
    Do(Move),
    /// The game doesn't let the player do this: it isn't among what they may do, or what they
    /// began is reversed (CR 734.1).
    Refuse(Move),
    Check(Fact),
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum Move {
    // With priority.
    Pass,
    Concede,
    PlayLand(Ref, Choices),
    Cast(Ref, Choices),
    /// The ability at that place among all the object's activated abilities, mana abilities
    /// included (from 0): the printed and given ones first, then those of keywords, last those
    /// of basic land types. Without a place, its only one.
    Activate(Ref, Option<usize>, Choices),
    /// The mana ability, by its place likewise.
    ManaAbility(Ref, Option<usize>, Choices),
    Special(Special, Option<Ref>, Choices),
    // Declarations.
    Attack(Vec<Ref>),
    /// What the attacker (the entry's source) attacks.
    AttackTarget(Ref),
    Block(Vec<(Ref, Vec<Ref>)>),
    AssignDamage(Vec<(Ref, u32)>),
    // Answers.
    /// How many targets there will be, each number for the target(s) of one name; the targets
    /// themselves are said after it where there's a choice.
    TargetCounts(Vec<(String, u32)>),
    Targets(Vec<(String, Vec<Ref>)>),
    Say(Topic, Said),
    /// Pays a cost offered, or not.
    Pay(bool, Choices),
}

/// Special actions (CR 116.2).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Special {
    TurnFaceUp,
    Foretell,
    Suspend,
    Plot,
    Unlock(Option<String>),
    RollPlanarDie,
    Companion,
    /// To end what an effect does, or stop what it will do (CR 116.2c).
    EndEffect,
    /// To ignore a static ability for the turn (CR 116.2d).
    Ignore,
    /// To discard the card, which itself allows it (CR 116.2e).
    Discard,
    /// Mana for life, as an effect allows.
    PayLifeForMana,
}

/// What goes with an action: what its player says as they take it.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Choices {
    /// The targets, where the action has them in one place.
    pub targets: Option<Vec<Ref>>,
    /// The targets by the names of the places they're for.
    pub slots: Vec<(String, Vec<Ref>)>,
    /// From 0.
    pub modes: Option<Vec<usize>>,
    pub x: Option<i64>,
    /// The sources activated for mana to pay for it, and no others; `None`: none are said, so
    /// it's paid for with the mana in the pool.
    pub mana: Option<Vec<Ref>>,
    /// The mana its mana abilities make, one group (`WUBRGC`) for each choice.
    pub yields: Vec<String>,
    /// The keyword whose cost is paid instead of the mana cost; the empty name: none.
    pub way: Option<String>,
    pub face: Option<String>,
    pub face_down: Option<bool>,
    /// The mana cost (`2GG`) paid where there's a choice of costs.
    pub cost: Option<String>,
    /// The order in which the parts of the cost are paid, by their places.
    pub cost_order: Option<Vec<usize>>,
}

/// What a question is about: a question takes only an answer about the same thing.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum Topic {
    /// Whether to do something optional.
    May,
    /// How often an optional additional cost is paid (kicker and the like).
    OptionalCost,
    Discard,
    Sacrifice,
    Search,
    /// A permanent, a card, a player ... of those a text describes.
    Choose,
    Proliferate,
    /// The cards to put on the bottom (or into a graveyard), then those left on top.
    Look,
    ManaSource,
    /// A further source, though the cost can be paid already.
    MoreMana,
    ManaType,
    Modes,
    X,
    Number,
    Word,
    Divide,
    CombatDamage,
    OrderTriggers,
    OrderObjects,
    Order,
    Coin,
    CallCoin,
    Die,
    Shuffle,
    Random,
    /// What to enter as a copy of.
    Copy,
    /// The player to attack.
    Defender,
    /// A word of a text and the one to replace it with.
    WordSwap,
    Vote,
    Commander,
    ReverseMana,
    CostOrder,
    /// Which effect replaces the event next (CR 616.1).
    Replacement,
    /// Which of several costs is paid.
    Cost,
    /// Which of several things an effect lets a player choose from happens.
    Option,
    /// How a symbol of a cost that can be paid in several ways is paid (CR 601.2b).
    Symbol,
    /// Which zones to search.
    Zones,
    /// How many counters come off what.
    Counters,
    /// Which of the players or objects an effect goes over it's done for.
    Members,
    /// The permission by which a card is played (CR 601.3).
    Permission,
    /// Which permanents and suspended cards get a time counter (1) or lose one (0) in time
    /// travel (CR 701.56a).
    Time,
    /// The bands of the attacking creatures (CR 702.22c).
    Bands,
    Other,
}

/// The content of an answer.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum Said {
    Yes,
    No,
    /// None of what is offered.
    Nothing,
    Number(i64),
    Pick(Vec<Ref>),
    /// Some go one way, the others the other.
    Split(Vec<Ref>, Vec<Ref>),
    Amounts(Vec<(Ref, u32)>),
    Groups(Vec<Vec<Ref>>),
    Word(String),
    Words(Vec<String>),
    Indices(Vec<usize>),
    /// The objects in order, all of them.
    Ordered(Vec<Ref>),
    /// The places (from 0) of what is chosen, or of all in their new order, in the list the
    /// question named gives in its own source: what is at a place is only known by its order.
    Places(String, Vec<usize>),
    /// Something the format has no words for. It says nothing as long as the game doesn't ask
    /// for it; a question only it could answer can't be played.
    Unread(String),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Place {
    Battlefield,
    Hand,
    Graveyard,
    Library,
    Exile,
    Command,
    Stack,
    Ante,
    /// A planar or scheme deck.
    Deck,
    Outside,
}

/// What is true.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum Fact {
    Life(usize, i32),
    /// How many objects with that name a player has there: those they control on the
    /// battlefield, their own elsewhere.
    Count(usize, Place, String, u32),
    Damage(Ref, u32),
    Tapped(Ref, bool),
    Counters(Ref, String, u32),
    PlayerCounters(usize, String, u32),
    /// `None`: it isn't a creature.
    PowerToughness(Ref, Option<(i32, i32)>),
    ManaValue(Ref, u32),
    /// All of them.
    Types(Ref, Vec<String>),
    Subtypes(Ref, Vec<String>),
    Supertypes(Ref, Vec<String>),
    Names(Ref, Vec<String>),
    /// `WUBRG`.
    Colors(Ref, String),
    /// How many instances of a keyword, named as the rules do.
    Keyword(Ref, String, u32),
    Controller(Ref, Option<usize>),
    Owner(Ref, usize),
    Attached(Ref, Option<Ref>),
    /// Exactly these attack, each this.
    Attackers(Vec<(Ref, Ref)>),
    /// What blocks an attacker; `None`: it's unblocked.
    Blockers(Ref, Option<Vec<Ref>>),
    Defenders(Vec<usize>),
    Monarch(Option<usize>),
    Initiative(Option<usize>),
    /// The top object first.
    Stack(Vec<Ref>),
    /// Everything a player has in a zone, in its order.
    Zone(usize, Place, Vec<Ref>),
    ManaPool(usize, String),
    Active(usize),
    Priority(Option<usize>),
    Step(Step),
    Speed(usize, Option<u32>),
    /// Day, night or neither.
    Day(Option<bool>),
    RingBearer(Ref, Option<usize>),
    Protector(Ref, Option<usize>),
    Designations(Ref, Vec<String>),
    /// All of a player's designations that last.
    PlayerDesignations(usize, Vec<String>),
    /// The game's result: who won, the team that did, or `None` for a draw; the outer `None`:
    /// it isn't over.
    Result(Option<Outcome>),
    /// Exactly what a player with priority may do.
    Offered(usize, Vec<Offer>),
    /// What the next question to the player allows, compared as it is asked. (What is checked
    /// after it is of a later time.)
    Question(Asked),
}

/// What a question lets a player choose.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Asked {
    /// Exactly these, and how many of them at least and at most, where that is said.
    Among {
        of: Vec<Ref>,
        least: Option<u32>,
        most: Option<u32>,
    },
    /// Which creatures may attack.
    Attackers(Vec<Ref>),
    /// Which creatures may block, and what each of them.
    Blockers(Vec<(Ref, Vec<Ref>)>),
    /// A number; `None`: without a greatest one.
    Number { least: i64, most: Option<i64> },
    /// Modes, from 0, and how many of them.
    Modes {
        of: Vec<usize>,
        least: u32,
        most: u32,
    },
    /// Whether to do something.
    YesNo,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Outcome {
    Won(usize),
    TeamWon(u32),
    Drawn,
}

/// Something a player may do with priority.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub struct Offer {
    pub what: String,
    pub object: Option<Ref>,
    /// Which of its faces (or doors), where it could be several.
    pub face: Option<String>,
    /// Which of its abilities, where it has several to offer.
    pub index: Option<usize>,
}
