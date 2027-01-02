//! What a scenario works out from the game as it is at some point, where a count or a state
//! with a name of its own ([`super::Check`]) doesn't say it: values looked up in the game
//! ([`Expr`]), and steps over them ([`Code`]): keep this, for each of those, expect that. A
//! value kept is there for what comes later in the scenario, so a check can compare the game
//! with what it was. `eval.rs` works them out. Nothing here changes the game.

use super::{Check, Name, Seat};
use serde::{Deserialize, Serialize};

/// A value: a number, a truth, a text, a player, an object, an ability, nothing, or a list.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum Expr {
    Nothing,
    Int(i64),
    Bool(bool),
    Text(String),
    Seat(Seat),
    List(Vec<Expr>),
    /// What [`Code::Keep`] kept under that name, or the thing a loop is at.
    Var(String),
    /// The permanent with that name (of that player) that came last; `name:N` if there are
    /// more than N. There has to be one.
    Permanent(Name, Option<Box<Expr>>),
    Game(Of),
    /// What the scenario calls so.
    Labelled(String),
    Of(Box<Expr>, Attr),
    Not(Box<Expr>),
    /// The second isn't looked at unless it matters.
    And(Box<Expr>, Box<Expr>),
    Or(Box<Expr>, Box<Expr>),
    If(Box<Expr>, Box<Expr>, Box<Expr>),
    Compare(Cmp, Box<Expr>, Box<Expr>),
    /// `+`, `-`, `*`, `/` or `%` of two numbers.
    Math(char, Box<Expr>, Box<Expr>),
    /// The texts of these, one after another.
    Joined(Vec<Expr>),
    /// `by` of each of a list (or of a player's, an object's... list), the one it's about
    /// being `var`.
    Each {
        of: Box<Expr>,
        var: String,
        how: How,
        by: Box<Expr>,
    },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Cmp {
    /// The same number, text or thing (an object is the same wherever it went); lists with
    /// the same in the same order.
    Same,
    /// Lists with the same in any order.
    SameSet,
    Less,
    AtMost,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum How {
    /// What `by` makes of each.
    Map,
    /// The lists `by` makes of each, one after another.
    Flat,
    /// Those for which `by` is so.
    Filter,
    Any,
    All,
}

/// The game itself.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Of {
    /// The permanents, but for phased-out ones, in the order they came.
    Battlefield,
    Exile,
    Command,
    /// The attacking creatures, in the order they were declared.
    Attackers,
    Blocking,
    /// From the top.
    Stack,
    Players,
    /// Every card there is, wherever it is.
    Cards,
    Turn,
    /// Whether the turn is an extra one.
    ExtraTurn,
    /// The step, as scenarios name it.
    Step,
    Active,
    Monarch,
    /// The player with the initiative.
    Initiative,
    /// True as day, false as night, nothing as neither.
    Day,
    /// The game is over.
    Over,
    /// It's over and nobody won.
    Draw,
}

/// What can be said of something.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum Attr {
    // Objects.
    /// (Of a face-down card in exile, the one its owner knows.)
    Name,
    /// 0 if it has none.
    Power,
    Toughness,
    BasePower,
    BaseToughness,
    Damage,
    ManaValue,
    /// An object's mana cost, as a text ("{2}{R}"; nothing without one).
    ManaCost,
    /// Card types, as words.
    Types,
    Supertypes,
    Subtypes,
    /// It has that card type or supertype.
    Is(String),
    /// It has that subtype.
    Subtype(String),
    /// Its colors, letters in the order `WUBRG`.
    Colors,
    /// It has each of these colors (`C`: none).
    Color(String),
    Controller,
    Owner,
    Tapped,
    FaceDown,
    Token,
    /// A copy of something, by what it is or by its characteristics.
    Copy,
    /// A spell on the stack.
    Spell,
    /// An object that is a permanent now.
    Permanent,
    AttachedTo,
    Attachments,
    /// Where the card is now: `battlefield`, `hand`, `graveyard`, `library`, `exile`,
    /// `stack`, `command` or `outside`.
    Zone,
    /// `renowned`, `suspected`, `saddled`, `prepared`, `monstrous`, `solved`, `exerted`,
    /// `transformed` (its back face is up).
    Marked(String),
    /// The players who goad it.
    Goaders,
    Attacking,
    Blocking,
    /// It has a keyword, or an ability whose text begins so (see [`Check::Keyword`]).
    Has(String),
    /// Its abilities of a kind (see [`Check::Abilities`]), or with no word all of them.
    Abilities(String),
    /// It has no abilities at all.
    Plain,
    /// The player, planeswalker or battle it's attacking.
    Defender,
    /// An attacking creature that became blocked.
    Blocked,
    /// The creatures blocking it.
    Blockers,
    /// It may block that attacking creature (CR 509.1b).
    MayBlock(Box<Expr>),
    /// The player who protects a battle.
    Protector,
    /// A Class's level.
    Level,
    /// The creature it's paired with (soulbond).
    Paired,
    /// The name of the room of a dungeon its owner's venture marker is in.
    Room,

    // Abilities.
    /// An ability of that kind (see [`Check::Abilities`]).
    OfKind(String),
    /// Its text is (`=`), begins with (`^`) or has in it (`~`) this.
    Reads(char, String),
    /// The targets of a spell or ability, in order.
    Targets,

    // Objects and players.
    /// How many counters of that kind.
    Counters(String),
    AllCounters,

    // Players.
    Life,
    Hand,
    /// From the top.
    Library,
    Graveyard,
    /// Mana of that type in the pool, or all of it.
    Mana(Option<char>),
    LandsPlayed,
    /// Who makes their decisions: they themselves, or the player who controls them.
    ControlledBy,
    Speed,
    InGame,
    Lost,
    Won,
    Left,
    RingBearer,
    /// How often the Ring tempted them, up to 4.
    RingLevel,
    TopRevealed,
    /// The most cards they keep at the end of their turn.
    HandLimit,
    /// The player's range of influence takes in that one (CR 801.2).
    Reaches(Box<Expr>),

    // Lists and texts.
    Size,
    /// The one with that index, from 0.
    At(Box<Expr>),
    /// The first, or nothing.
    First,
    /// That's in it.
    Contains(Box<Expr>),
    Begins(Box<Expr>),
    /// The numbers of a list together.
    Sum,
    /// Without those that were there before.
    Distinct,
    /// What they say, in alphabetical order.
    Sorted,
    /// As a text.
    Shown,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub enum Code {
    Keep(String, Expr),
    /// It's so; otherwise the scenario fails, with what this is about.
    Expect(Expr, String),
    Check(Check),
    Fail(String),
    If(Expr, Vec<Code>, Vec<Code>),
    Each {
        of: Expr,
        var: String,
        body: Vec<Code>,
    },
    /// As long as it's so: `body`, then `step` (after [`Code::Continue`] too).
    While {
        so: Expr,
        body: Vec<Code>,
        step: Vec<Code>,
    },
    Break,
    Continue,
    /// Steps of which [`Code::Leave`] skips the rest.
    Scope(Vec<Code>),
    Leave,
    /// It becomes day (or night).
    Day(bool),
}

impl Expr {
    pub fn of(self, a: Attr) -> Expr {
        Expr::Of(Box::new(self), a)
    }

    pub fn same(self, other: Expr) -> Expr {
        Expr::Compare(Cmp::Same, Box::new(self), Box::new(other))
    }

    pub fn negated(self) -> Expr {
        match self {
            Expr::Not(x) => *x,
            Expr::Bool(b) => Expr::Bool(!b),
            x => Expr::Not(Box::new(x)),
        }
    }
}
