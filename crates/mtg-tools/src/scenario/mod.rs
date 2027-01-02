//! A neutral format for scripted games: a starting board, what each player does in which
//! step, the answers to the questions the game asks them, and what must be true at points
//! of the game. It knows nothing of where a scenario comes from: `xmage_tests` translates
//! XMage's tests into it, and any other source of scenarios can write it as JSON.
//! `run.rs` plays a scenario with the engine and compares every check.
//!
//! Cards, permanents and players are named in text ([`Name`]), as sources do. An answer
//! says what a player wants (`yes`, `these objects`, `3`); the runner matches it to the
//! question the engine asks, which needn't be the question the source's engine asks.

pub mod ask;
pub mod code;
pub mod eval;
pub mod mana;
pub mod run;
#[cfg(test)]
mod tests;
pub mod text;

use serde::{Deserialize, Serialize};

pub use mtg_engine::turn::Step;

/// A player, by seat (0 takes the first turn).
pub type Seat = u8;

/// The name of an object: a card name, `@label` for an object given that label as it was
/// placed, or `` for an object with no name (face down). A name may end in `[no copy]` or
/// `[only copy]`, and in `:N` for the Nth (from 0) with it.
pub type Name = String;

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Scenario {
    pub name: String,
    /// In turn order, the starting player first.
    pub seats: Vec<SeatSetup>,
    /// The zones' cards beyond what `Place` puts there: every library is `filler` cards.
    pub library: Filler,
    /// Libraries are shuffled as the game starts.
    pub shuffle: bool,
    /// Every question the game asks has an answer in the scenario. Otherwise players
    /// accept what they're offered and choose anything when no answer fits.
    pub strict: bool,
    #[serde(default)]
    pub table: Table,
    pub ops: Vec<Op>,
}

/// How a game of more than two players, or one of Commander, is set up.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Table {
    /// A Commander game: what is placed in the command zone is a commander (CR 903).
    pub commander: bool,
    /// Whom a player may attack (CR 802, 803).
    pub attack: Attack,
    /// The range of influence (CR 801), if it's limited.
    pub range: Option<u32>,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub enum Attack {
    /// Every opponent.
    #[default]
    Any,
    /// The opponent to the left.
    Left,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct SeatSetup {
    pub name: String,
    pub life: i32,
    /// The library, instead of the scenario's filler.
    #[serde(default)]
    pub library: Vec<Filler>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Filler {
    pub card: Name,
    pub count: u32,
}

/// What a scenario does, in order. Actions and answers are queued; `Run` plays them.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub enum Op {
    /// Before the first `Run`.
    Place(Placement),
    /// A card that isn't in the data, before anything is placed: `Place` finds it by name.
    Define(Custom),
    /// Empties a player's library before cards are placed in it.
    ClearLibrary {
        seat: Seat,
    },
    Life {
        seat: Seat,
        life: i32,
    },
    /// The player's answers also name the mana they pay with from their mana pool, by its
    /// type ("Red"), one at a time as they pay it.
    ByHand {
        seat: Seat,
    },
    /// It's day, or night, as the game begins.
    Day {
        is: bool,
    },
    /// Something `seat` does when they have priority (or declare) in that step.
    Do {
        seat: Seat,
        turn: u32,
        step: Step,
        act: Act,
    },
    Answer {
        seat: Seat,
        queue: Queue,
        say: Say,
    },
    /// Plays until that step has ended; with `Untap`, until that turn is about to begin.
    Run {
        turn: u32,
        step: Step,
    },
    /// Checked where the last `Run` stopped.
    Check(Check),
    /// Values of the game where the last `Run` stopped, and what is expected of them.
    Code(code::Code),
    /// Of what the scenario had the players do in the last `Run`, this is against the rules:
    /// the game must have refused it, once.
    Refused(Refused),
    /// Back to the beginning of the turn where the last `Run` stopped, or of the one that
    /// many turns before it.
    Rollback {
        turns: u32,
    },
}

/// What the game must refuse, and to whom (anyone, if it isn't said).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Refused {
    pub seat: Option<Seat>,
    pub what: Forbidden,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum Forbidden {
    /// One of the things below.
    Anything,
    /// An action, an attack or a block.
    Deed,
    /// Casting, playing or activating what begins so ("Cast Foo", "Play Foo", "{T}: Draw").
    Act(String),
    Attack(Name),
    /// A block of that attacker.
    Block(Name),
    /// Choosing that (anything, if it isn't said) as a target or for another choice.
    Choice(Option<Name>),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Where {
    Battlefield,
    Hand,
    Graveyard,
    /// On top, the last one placed topmost.
    Library,
    Exile,
    Command,
    /// A face-up plane card (CR 901), with an empty planar deck below it: the game is one of
    /// Planechase.
    Plane,
    /// Outside the game, where a companion is.
    Sideboard,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Placement {
    pub seat: Seat,
    pub zone: Where,
    pub card: Name,
    pub tapped: bool,
    pub label: Option<String>,
}

/// A card made up for a scenario.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Custom {
    pub name: Name,
    /// The type line; empty for a card with no type.
    pub types: String,
    /// The mana cost; empty for a card without one.
    pub cost: String,
    /// What it says, as cards do.
    pub text: String,
    /// Power and toughness.
    pub size: Option<(i32, i32)>,
}

/// Which of a player's answers a question takes first.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Queue {
    /// Targets not given with the action.
    Target,
    Mode,
    /// Everything else.
    Choice,
}

/// An answer.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum Say {
    Yes,
    No,
    Number(i64),
    /// These objects, players or options, by name or by how their text begins.
    Pick(Vec<Name>),
    /// This one, and that much of what is divided.
    PickAmount(Name, u32),
    /// No more ("up to").
    Stop,
    /// The result of the player's next coin flip (won or not).
    Coin(bool),
    /// The result of the player's next die roll.
    Die(u32),
}

/// The target of an action, as given with it.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum Target {
    Player(Seat),
    Name(Name),
    Amount(Name, u32),
    /// The spell's modes, by number (from 1).
    Mode(u32),
}

/// When an action waits for something to be on the stack.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum When {
    OnStack(String),
    CopyOnStack(String),
    NotOnStack(String),
    OnTopOfStack(String),
    ManaInPool(u32),
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub enum Act {
    PlayLand {
        card: Name,
    },
    /// `how` is a way of casting it ("Flashback", "using Morph").
    Cast {
        card: Name,
        how: Option<String>,
        targets: Vec<Target>,
        when: Option<When>,
    },
    /// An ability by how its text begins, of a source if it's named.
    Activate {
        source: Option<Name>,
        ability: String,
        mana: bool,
        targets: Vec<Target>,
        when: Option<When>,
    },
    /// Passes until the stack is empty (or, with `one`, once).
    WaitStack {
        one: bool,
    },
    AddCounters {
        name: Name,
        kind: String,
        n: u32,
    },
    Concede,
    Check(Check),
    Code(Vec<code::Code>),
    Attack {
        attacker: Name,
        defender: Option<Target>,
    },
    NoAttack,
    Block {
        blocker: Name,
        attacker: Name,
    },
    NoBlock,
    /// Back to the beginning of this turn, or of the one that many turns before it, and then
    /// to do first what follows. What was done and answered since isn't done again.
    Rollback {
        turns: u32,
        then: Vec<Later>,
    },
}

/// What a player does after a rollback.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Later {
    pub seat: Seat,
    pub turn: u32,
    pub step: Step,
    pub act: Act,
}

/// Which of the permanents with a name a check is about.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Among {
    /// At least one of them.
    Any,
    Every,
    /// The one that has been on the battlefield longest.
    First,
}

/// What a check compares, with the number or state expected.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub enum Check {
    /// The mana a player could have with the mana abilities they can activate: each of these
    /// ("{C}{G}{Any}"), and how many ways there are to have as much as possible, if that's
    /// said: no others, if it's as many as are listed.
    ManaToHave {
        seat: Seat,
        options: Vec<String>,
        size: Option<u32>,
    },
    Life(Seat, i32),
    PlayerCounters {
        seat: Seat,
        kind: String,
        n: u32,
    },
    /// Permanents with that name (every one, without a name) a player controls.
    Permanents {
        seat: Seat,
        name: Option<Name>,
        n: u32,
    },
    Tokens {
        seat: Seat,
        name: Name,
        n: u32,
    },
    /// Permanents with that name that are tapped, or that are untapped.
    Tapped {
        seat: Option<Seat>,
        name: Name,
        tapped: bool,
        n: u32,
    },
    /// Every permanent with that name is tapped, or untapped (there's at least one).
    AllTapped {
        name: Name,
        tapped: bool,
    },
    Hand {
        seat: Seat,
        name: Option<Name>,
        n: u32,
    },
    Graveyard {
        seat: Seat,
        name: Option<Name>,
        n: u32,
    },
    Library {
        seat: Seat,
        name: Option<Name>,
        n: u32,
    },
    Exile {
        owner: Option<Seat>,
        name: Option<Name>,
        n: u32,
    },
    CommandZone {
        seat: Seat,
        name: Option<Name>,
        n: u32,
    },
    Emblems {
        seat: Seat,
        n: u32,
    },
    /// Permanents with that name have this power and toughness (0/0: or none, as what isn't a
    /// creature has, CR 208.3).
    PowerToughness {
        seat: Seat,
        name: Name,
        power: i32,
        toughness: i32,
        among: Among,
        base: bool,
    },
    Damage {
        seat: Seat,
        name: Name,
        n: u32,
    },
    /// Counters on the first permanent with that name.
    Counters {
        seat: Option<Seat>,
        name: Name,
        kind: String,
        n: u32,
    },
    ExiledCounters {
        name: Name,
        kind: String,
        n: u32,
    },
    /// The last of the `of` permanents with that name (without `of`, the first of however
    /// many) has, or lacks, a keyword, or with a text in quotation marks, an ability whose
    /// text begins so (`"{T}: Add {G}`), or is so if that ends with a period.
    Keyword {
        seat: Seat,
        name: Name,
        keyword: String,
        has: bool,
        of: Option<u32>,
    },
    /// How many abilities of a kind (as `keyword`) the first permanent with that name has.
    Abilities {
        seat: Seat,
        name: Name,
        ability: String,
        n: u32,
    },
    Type {
        seat: Option<Seat>,
        name: Name,
        ty: String,
        has: bool,
    },
    Subtype {
        seat: Option<Seat>,
        name: Name,
        subtype: String,
        has: bool,
    },
    /// Every one of these colors (`WUBRG`), or none of them.
    Color {
        seat: Seat,
        name: Name,
        colors: String,
        has: bool,
    },
    Attached {
        seat: Seat,
        attachment: Name,
        to: Name,
        is: bool,
    },
    Attacking {
        name: Name,
        is: bool,
    },
    /// Exactly these creatures of the player are attacking.
    Attackers {
        seat: Seat,
        names: Vec<Name>,
    },
    /// Exactly these creatures of the player are blocking.
    Blockers {
        seat: Seat,
        names: Vec<Name>,
    },
    Stack(u32),
    OnStack {
        text: String,
        n: u32,
    },
    /// Mana of a type (`W`, ..., `C`) in the pool.
    Mana {
        seat: Seat,
        ty: char,
        n: u32,
    },
    /// The player could cast or activate something whose text begins so.
    Playable {
        seat: Seat,
        text: String,
        is: bool,
    },
    MayAttack {
        seat: Seat,
        name: Name,
        defender: Seat,
        is: bool,
    },
    InGame {
        seat: Seat,
        is: bool,
    },
    Won {
        seat: Seat,
        is: bool,
    },
    Lost {
        seat: Seat,
        is: bool,
    },
    Active(Seat),
    Turn(u32),
    Monarch(Option<Seat>),
    ZoneOf {
        label: Name,
        zone: Where,
        is: bool,
    },
}
