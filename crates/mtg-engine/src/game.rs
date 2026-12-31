//! The game state and core bookkeeping.

use crate::ability::*;
use crate::card::CardDef;
use crate::combat::CombatState;
use crate::decision::{Agent, Answer, Chance, Decision, PassiveAgent};
use crate::events::Event;
use crate::mana::ManaPool;
use crate::object::*;
use crate::turn::TurnState;
use crate::types::*;
use rand::{Rng, SeedableRng};
use rand_chacha::ChaCha8Rng;
use serde::{Deserialize, Serialize};
use smol_str::SmolStr;
use std::collections::{BTreeMap, BTreeSet};
use std::sync::{Arc, Mutex};

/// Game variants (CR 9xx) and multiplayer options (CR 8xx).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Variant {
    /// Two-player (or free-for-all multiplayer) constructed/limited Magic.
    Standard,
    /// CR 810.
    TwoHeadedGiant,
    /// CR 903.
    Commander,
    /// CR 901.
    Planechase,
    /// CR 904.
    Archenemy,
    /// CR 902.
    Vanguard,
    /// CR 809.
    Emperor,
    /// CR 806: players compete as individuals.
    FreeForAll,
    /// CR 807: Free-for-All for ten or more players, with several turns at once.
    GrandMelee,
    /// CR 808.
    TeamVsTeam,
    /// CR 811.
    AlternatingTeams,
}

/// The attack left and attack right options (CR 803).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum AttackSide {
    /// CR 803.1a: only the opponent seated immediately to a player's left.
    Left,
    /// CR 803.1b: only the opponent seated immediately to a player's right.
    Right,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct GameConfig {
    pub starting_life: i32,
    pub starting_hand_size: u32,
    pub variant: Variant,
    /// Multiplayer: range of influence (CR 801), `None` = unlimited.
    pub range_of_influence: Option<u32>,
    /// CR 802: attack multiple players.
    pub attack_multiple_players: bool,
    /// Teams by player index (CR 808, 810). Players with the same team id are teammates.
    pub teams: Option<Vec<u8>>,
    /// Starting player; `None` = random (CR 103.1).
    pub starting_player: Option<PlayerId>,
    /// Skip mulligans (keep opening hands).
    pub skip_mulligans: bool,
    /// Whether the starting player skips their first draw (CR 103.8a) — true for two
    /// player games.
    pub starting_player_skips_draw: Option<bool>,
    /// Commander: amount of combat damage from a single commander that loses the game.
    pub commander_damage_limit: u32,
    /// Commander: the Brawl option (CR 903.12).
    pub brawl: bool,
    /// Maximum number of turns before the game is declared a draw (simulation safety).
    pub max_turns: u32,
    /// Max decisions per game (safety valve for infinite loops).
    pub max_actions: u64,
    /// The most permanents on the battlefield before the game is declared a draw, for
    /// simulations (Horn of Gondor doubles its player's Humans every turn). `None`: no limit.
    #[serde(default)]
    pub max_permanents: Option<u32>,
    pub seed: u64,
    /// Planechase: play with a single communal planar deck (CR 901.15).
    #[serde(default)]
    pub single_planar_deck: bool,
    /// Limited play (CR 100.2b) rather than constructed play.
    #[serde(default)]
    pub limited: bool,
    /// The player who chooses who takes the first turn — in a match, the loser of the
    /// previous game (CR 103.1). `None` = determined at random.
    #[serde(default)]
    pub first_turn_chooser: Option<PlayerId>,
    /// Playing for ante, an optional variation (CR 407).
    #[serde(default)]
    pub ante: bool,
    /// The attack left or attack right option (CR 803).
    #[serde(default)]
    pub attack_side: Option<AttackSide>,
    /// The deploy creatures option (CR 804).
    #[serde(default)]
    pub deploy_creatures: bool,
    /// The shared team turns option (CR 805) in a team game other than Two-Headed Giant,
    /// which always uses it (CR 810.2).
    #[serde(default)]
    pub shared_team_turns: bool,
    /// Ranges of influence of individual players, overriding `range_of_influence`
    /// (CR 801.2a: different players may have different ranges of influence).
    #[serde(default)]
    pub player_ranges: Vec<(PlayerId, u32)>,
    /// The Planechase casual variant played along with another variant: Two-Headed Giant
    /// Planechase (CR 901.12) or Grand Melee Planechase (CR 901.14). (A game whose variant
    /// is `Variant::Planechase` is a Planechase game on its own, CR 901.2.)
    #[serde(default)]
    pub planechase: bool,
    /// The Archenemy Commander option (CR 904.13): a Commander game using the Archenemy
    /// rules.
    #[serde(default)]
    pub archenemy: bool,
    /// A stacked start, for simulations and tests: after the libraries are shuffled to
    /// start the game (CR 103.3), the cards with these names (per player, top first; each
    /// name finds one more card) are put on top of that player's library, so they're
    /// drawn in the opening hand.
    #[serde(default)]
    pub top_of_library: Vec<Vec<SmolStr>>,
    /// For property tests (see `properties.rs`): each player's randomness (library
    /// shuffles, random discards and reveals from their hand) comes from a stream of its
    /// own, seeded by the key at the player's seat, instead of the game's single stream
    /// drawn in seat order. Two games seating the same decks differently then shuffle each
    /// deck alike. `None` (the default) uses the game's stream for everything.
    #[serde(default)]
    pub player_rng_keys: Option<Vec<u64>>,
}

impl Default for GameConfig {
    fn default() -> Self {
        GameConfig {
            starting_life: 20,
            starting_hand_size: 7,
            variant: Variant::Standard,
            range_of_influence: None,
            attack_multiple_players: true,
            teams: None,
            starting_player: None,
            skip_mulligans: false,
            starting_player_skips_draw: None,
            commander_damage_limit: 21,
            brawl: false,
            max_turns: 200,
            max_actions: 200_000,
            max_permanents: None,
            seed: 0,
            single_planar_deck: false,
            limited: false,
            first_turn_chooser: None,
            ante: false,
            attack_side: None,
            deploy_creatures: false,
            shared_team_turns: false,
            player_ranges: vec![],
            planechase: false,
            archenemy: false,
            top_of_library: vec![],
            player_rng_keys: None,
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Player {
    pub id: PlayerId,
    pub name: String,
    pub life: i32,
    pub library: Vec<ObjectId>,
    pub hand: Vec<ObjectId>,
    pub graveyard: Vec<ObjectId>,
    pub sideboard: Vec<ObjectId>,
    pub mana_pool: ManaPool,
    /// Player counters: poison, energy, experience, rad, ticket (CR 122.1).
    pub counters: BTreeMap<CounterKind, u32>,
    pub lands_played_this_turn: u32,
    pub has_lost: bool,
    pub has_won: bool,
    /// Left the game (lost or conceded in multiplayer, CR 800.4).
    pub left_game: bool,
    /// Attempted to draw from an empty library since the last SBA check (CR 704.5b).
    pub drew_from_empty_library: bool,
    pub team: u8,
    pub mulligans: u32,
    /// Speed (CR 702.179).
    pub speed: Option<u32>,
    /// The number of turns this player has taken this game, including the current one
    /// (with shared team turns, each player on the active team takes the turn, CR 805.4).
    #[serde(default)]
    pub turns_taken: u32,
    pub speed_increased_this_turn: bool,
    /// Commander(s) owned by this player (the card objects' current ids are tracked by
    /// `is_commander` on objects).
    pub commander_names: Vec<SmolStr>,
    /// Combat damage dealt to this player by each commander (by commander name).
    pub commander_damage: BTreeMap<SmolStr, u32>,
    /// Times this player has cast each of their commanders from the command zone, by card
    /// name (CR 903.8; see `kw::partner::commander_key`).
    pub commander_casts: BTreeMap<SmolStr, u32>,
    /// Skip next N of the given step kind.
    pub skips: Vec<StepKind>,
    /// The Ring's level (CR 701.54), dungeons completed, etc.
    pub ring_level: u32,
    pub ring_bearer: Option<ObjectId>,
    pub dungeons_completed: u32,
    /// Names of the dungeons this player has completed, in order (CR 309.7).
    #[serde(default)]
    pub completed_dungeons: Vec<SmolStr>,
    /// Venture marker: (dungeon object, room index).
    pub venture: Option<(ObjectId, usize)>,
    pub initiative_count: u32,
    pub has_citys_blessing: bool,
    /// Max hand size after effects (computed). `None` = no maximum.
    pub max_hand_size: Option<i32>,
    /// Land plays allowed this turn (computed, CR 305.2).
    pub land_plays: u32,
    /// Player-level static effects currently applying (computed).
    pub mods: Vec<PlayerModification>,
    /// Number of times this player has "expended" (mana spent this turn) etc.
    pub mana_spent_this_turn: u32,
    /// Timestamps of the beginnings of this player's two most recent upkeep steps, oldest
    /// first ("since the beginning of your last upkeep", CR 702.30a).
    #[serde(default)]
    pub upkeeps_begun: Vec<Timestamp>,
}

impl Player {
    pub fn new(id: PlayerId, name: String, life: i32) -> Player {
        Player {
            id,
            name,
            life,
            library: vec![],
            hand: vec![],
            graveyard: vec![],
            sideboard: vec![],
            mana_pool: ManaPool::default(),
            counters: BTreeMap::new(),
            lands_played_this_turn: 0,
            has_lost: false,
            has_won: false,
            left_game: false,
            drew_from_empty_library: false,
            team: id.0,
            mulligans: 0,
            speed: None,
            turns_taken: 0,
            speed_increased_this_turn: false,
            commander_names: vec![],
            commander_damage: BTreeMap::new(),
            commander_casts: BTreeMap::new(),
            skips: vec![],
            ring_level: 0,
            ring_bearer: None,
            dungeons_completed: 0,
            completed_dungeons: vec![],
            venture: None,
            initiative_count: 0,
            has_citys_blessing: false,
            max_hand_size: Some(7),
            land_plays: 1,
            mods: vec![],
            mana_spent_this_turn: 0,
            upkeeps_begun: vec![],
        }
    }
    pub fn counter(&self, k: &str) -> u32 {
        self.counters.get(k).copied().unwrap_or(0)
    }
    pub fn poison(&self) -> u32 {
        self.counter(counters::POISON)
    }
    pub fn in_game(&self) -> bool {
        !self.left_game && !self.has_lost
    }
    pub fn has_mod(&self, f: impl Fn(&PlayerModification) -> bool) -> bool {
        self.mods.iter().any(f)
    }
}

/// What a resolved continuous effect applies to.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub enum Affected {
    /// A fixed set of objects, locked in when the effect began (CR 611.2c).
    Objects(Vec<ObjectId>),
    /// Objects matching a filter, evaluated continuously: an effect that isn't locked in
    /// (a static ability's that goes on after its source left, `kw/lingering_statics.rs`).
    Filter(Filter),
}

/// Special layer 1 effects.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub enum Layer1 {
    /// Become a copy of the given copiable values (CR 707), with exceptions applied on top.
    Copy {
        values: Box<Characteristics>,
        exceptions: Vec<Modification>,
    },
    /// Changes to copiable values made by an "as [this] enters" or "as [this] is turned
    /// face up" ability that sets power and toughness (CR 613.2a).
    Copiable(Vec<Modification>),
}

/// A continuous effect generated by a resolving spell or ability (CR 611.2).
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ContinuousEffect {
    pub id: u32,
    pub source: Option<ObjectId>,
    pub controller: PlayerId,
    pub timestamp: Timestamp,
    pub duration: Duration,
    pub affected: Affected,
    pub mods: Vec<Modification>,
    pub layer1: Option<Layer1>,
    /// Turn number the effect was created (for "until your next turn").
    pub created_turn: u32,
}

/// A rule-modifying effect from a resolved spell/ability (CR 613.11).
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct RuleEffect {
    pub id: u32,
    pub source: Option<ObjectId>,
    pub controller: PlayerId,
    pub timestamp: Timestamp,
    pub duration: Duration,
    pub restriction: Restriction,
    /// Objects the restriction was locked to, if the effect named specific objects.
    pub objects: Option<Vec<ObjectId>>,
}

/// A player-affecting effect from a resolved spell/ability (CR 613.10).
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct PlayerEffect {
    pub id: u32,
    pub players: Vec<PlayerId>,
    pub controller: PlayerId,
    pub timestamp: Timestamp,
    pub duration: Duration,
    pub source: Option<ObjectId>,
    pub effect: PlayerModification,
}

/// A replacement or prevention effect from a resolved spell/ability (shields,
/// regeneration, "the next time ... this turn").
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ReplacementInstance {
    pub id: u32,
    pub source: Option<ObjectId>,
    pub controller: PlayerId,
    pub timestamp: Timestamp,
    pub duration: Duration,
    pub def: ReplacementDef,
    /// Remaining uses (None = unlimited during duration).
    pub uses: Option<u32>,
    /// Objects this effect protects/affects, if locked.
    pub objects: Option<Vec<ObjectId>>,
    /// Remaining prevention amount for "prevent the next N damage" shields.
    pub remaining: Option<u32>,
}

/// A delayed triggered ability (CR 603.7).
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct DelayedTrigger {
    pub id: u32,
    pub source: Option<ObjectId>,
    pub controller: PlayerId,
    pub trigger: TriggerCond,
    pub body: Body,
    pub once: bool,
    /// Context captured when created (targets/vars from the creating ability).
    pub ctx: crate::resolve::SavedCtx,
    pub created_turn: u32,
    /// For "at the beginning of the next end step": don't fire in the step it was created in.
    pub created_step: Option<crate::turn::Step>,
    /// How many steps had begun this turn when it was created: an additional step of the
    /// same kind that begins later (CR 500.8) is "the next" one.
    #[serde(default)]
    pub created_steps: usize,
    /// A delayed trigger that can trigger more than once lasts "for the rest of the game"
    /// rather than for the turn (e.g. epic, CR 702.50a).
    #[serde(default)]
    pub for_rest_of_game: bool,
    /// The player who performs it, when another player performed the instruction that
    /// created it ("they draw a card at the beginning of the next end step"): "you" in
    /// its trigger condition and effect is that player, while `controller` controls it
    /// (CR 603.7d–e).
    #[serde(default)]
    pub performer: Option<PlayerId>,
}

/// A triggered ability waiting to be put on the stack (CR 603.3).
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct PendingTrigger {
    pub source: ObjectId,
    pub controller: PlayerId,
    pub ability: Ability,
    pub event: EventInfo,
    pub source_lki: Option<Box<Characteristics>>,
    /// For delayed triggers: the saved context.
    pub saved: Option<crate::resolve::SavedCtx>,
    /// Body override (delayed triggers carry their own body).
    pub body: Option<Body>,
    pub order: u64,
}

/// A permanent that entered the battlefield this turn (see
/// [`TurnHistory::permanents_entered`]).
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct EnteredPermanent {
    /// The player under whose control it entered.
    pub controller: PlayerId,
    pub id: ObjectId,
    /// Its characteristics and whether it was face down as it entered, recorded when the
    /// event of its entering is processed (until then, they're its current ones).
    #[serde(default)]
    pub as_entered: Option<(Arc<Characteristics>, bool)>,
}

/// One creature's attack as it was declared (CR 508.1, 608.2i): what it is about doesn't
/// change if someone takes the creature, or what it attacked, afterwards.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct DeclaredAttack {
    pub attacker: ObjectId,
    /// Who controlled it: the player who attacked with it (CR 508.3c-e, 508.6).
    pub by: PlayerId,
    /// The player or permanent it attacked.
    pub target: Entity,
    /// That player, or the controller of the planeswalker or protector of the battle.
    pub defender: PlayerId,
    /// It attacked a planeswalker (not a battle or a player).
    pub planeswalker: bool,
    /// Which combat phase of the turn it was declared in.
    pub combat: u32,
}

/// Facts about the current turn used by abilities that look back ("if a creature died
/// this turn", storm count, etc.).
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct TurnHistory {
    /// (caster, spell object id) in cast order.
    pub spells_cast: Vec<(PlayerId, ObjectId)>,
    pub creatures_died: Vec<ObjectId>,
    pub permanents_left: Vec<ObjectId>,
    /// Permanents that entered the battlefield this turn, with the player under whose
    /// control each one entered and what each was as it entered ("if two or more nonland
    /// permanents entered the battlefield under your control this turn", "if a face-down
    /// creature entered ..."). They may have changed or left since.
    #[serde(default)]
    pub permanents_entered: Vec<EnteredPermanent>,
    /// The colors of the spell most recently cast this turn, as it was put on the stack
    /// (CR 601.2a, `CastInfo::announced_colors`: "spells that share a color with the spell
    /// most recently cast this turn", Mana Maze's ruling).
    #[serde(default)]
    pub last_spell_colors: Option<crate::types::ColorSet>,
    pub cards_drawn: BTreeMap<PlayerId, u32>,
    /// The cards drawn this turn, in order, including those drawn because a replacement
    /// effect replaced a draw ("draw two cards instead").
    #[serde(default)]
    pub drawn: Vec<ObjectId>,
    /// Draws each player would have performed this turn, whether or not a replacement
    /// effect replaced them ("the first time you would draw a card each turn").
    #[serde(default)]
    pub draws_proposed: BTreeMap<PlayerId, u32>,
    /// The player whose draw is being performed or replaced, until a draw has taken its
    /// place: that one is the same draw for `draws_proposed`.
    #[serde(default)]
    pub draw_being_replaced: Option<PlayerId>,
    pub life_gained: BTreeMap<PlayerId, u32>,
    pub life_lost: BTreeMap<PlayerId, u32>,
    pub damage_dealt_to_players: BTreeMap<PlayerId, u32>,
    pub players_attacked: BTreeSet<PlayerId>,
    pub attackers: Vec<ObjectId>,
    /// The players who controlled a creature as it was declared as an attacker (CR 508.3d):
    /// with shared team turns, not always the one player whose turn it is.
    #[serde(default)]
    pub attacking_players: BTreeSet<PlayerId>,
    /// The creatures that attacked or could have during this turn's declare attackers steps:
    /// in each, those that could have joined the attack made, or any legal attack if none was
    /// ([`crate::ability::Filter::CouldAttackThisTurn`], `combat::who_could_attack`).
    #[serde(default)]
    pub could_attack: Vec<ObjectId>,
    /// (source, permanent) for each permanent tapped this turn to pay a cost of an
    /// activated ability of the source (CR 602.2b; "Merfolk tapped this turn to pay for
    /// its abilities").
    #[serde(default)]
    pub tapped_for_costs: Vec<(ObjectId, ObjectId)>,
    pub objects_dealt_damage: BTreeSet<ObjectId>,
    /// Objects dealt noncombat damage this turn. Recorded by `kw/noncombat_damage.rs`.
    #[serde(default)]
    pub objects_dealt_noncombat_damage: BTreeSet<ObjectId>,
    /// (source, object) pairs: objects dealt damage this turn and by what.
    pub damage_by_source: BTreeSet<(ObjectId, ObjectId)>,
    /// Sources that dealt damage this turn (each object once, CR 400.7), with the player
    /// who controlled each as it dealt damage ("three or more sources you controlled dealt
    /// damage this turn"). Recorded by `kw/solved.rs`.
    #[serde(default)]
    pub damage_sources: Vec<(ObjectId, PlayerId)>,
    pub lands_played: BTreeMap<PlayerId, u32>,
    pub tokens_created: BTreeMap<PlayerId, u32>,
    pub cards_left_graveyard: BTreeMap<PlayerId, u32>,
    pub sacrificed: Vec<(PlayerId, ObjectId)>,
    /// Activated abilities activated this turn: (player, source, ability uid), e.g. for
    /// "as long as you haven't activated an exhaust ability this turn" (CR 702.177b).
    #[serde(default)]
    pub activated: Vec<(PlayerId, ObjectId, u64)>,
    /// Activated abilities players began to activate this turn (CR 602.2), whether or not
    /// the activation is complete yet: "you haven't begun to activate an exhaust ability
    /// this turn" (CR 702.177b). An activation that's reversed is forgotten with the rest
    /// of it.
    #[serde(default)]
    pub activations_begun: Vec<(PlayerId, ObjectId, u64)>,
    pub crimes: BTreeMap<PlayerId, u32>,
    pub counters_put: u32,
    pub descended: BTreeMap<PlayerId, u32>,
    /// Mana each player spent this turn to cast spells (CR 700.14, "expend").
    pub spell_mana_spent: BTreeMap<PlayerId, u32>,
    /// Combat damage dealt to players this turn, with what its source was as it dealt
    /// the damage (e.g. for prowl, CR 702.76a). Recorded by `kw/prowl.rs`.
    #[serde(default)]
    pub combat_damage_to_players: Vec<crate::kw::prowl::CombatDamageRecord>,
    /// (source, player) pairs: players dealt damage this turn and by what ("target creature
    /// that dealt damage to you this turn"). Recorded by `kw/dealt_damage_to_you.rs`.
    #[serde(default)]
    pub damage_to_players_by_source: Vec<(ObjectId, PlayerId)>,
    /// Creatures tapped this turn to pay the cost of a Vehicle's crew ability, which
    /// "crewed" it (CR 702.122b–c). Recorded by `kw/crew.rs`.
    #[serde(default)]
    pub crewed: Vec<crate::kw::crew::CrewRecord>,
    /// The "once during each of your turns, you may cast ..." permissions used this turn:
    /// the object whose ability it is and which of its uses (Muldrotha's "a permanent spell
    /// of each permanent type": the type). Recorded as a card is played with one (see
    /// `permissions.rs`, `kw/once_each_turn_cast.rs`).
    #[serde(default)]
    pub once_permissions_used: Vec<(ObjectId, SmolStr)>,
    /// Cards players drew during their own draw steps: (player, draw step, card), the step
    /// being its index in `TurnState::step_log`, in the order drawn ("except the first one
    /// they draw in each of their draw steps", CR 504.1). Recorded by `draw_rules`.
    #[serde(default)]
    pub draw_step_draws: Vec<(PlayerId, usize, ObjectId)>,
    /// Cards revealed as they were drawn by "Reveal the first card you draw each turn" and
    /// "You may reveal the first card you draw each turn as you draw it" (Primitive
    /// Etchings, Inquisitor Eisenhorn), with each permanent whose ability revealed them:
    /// that permanent's "Whenever you reveal ... this way" triggers only for them.
    /// Recorded by `kw/reveal_first_draw.rs`.
    #[serde(default)]
    pub first_draws_revealed: Vec<(ObjectId, ObjectId)>,
    /// Permanents that regenerated this turn, once for each time (CR 701.19a: a
    /// regeneration shield was used to replace its destruction). Recorded by
    /// `replacement.rs`; read by `kw/paper_history.rs`.
    #[serde(default)]
    pub regenerated: Vec<ObjectId>,
    /// Each damage event of this turn's events with what its source was as it dealt the
    /// damage ("dealt combat damage by three or more Pirates this turn" counts a creature
    /// that was a Pirate then). Recorded as the event is processed; read by
    /// `kw/value_results.rs`.
    #[serde(default)]
    pub damage_as_dealt: Vec<crate::kw::value_results::DamageAsDealt>,
    /// Named actions players performed this turn, from [`Event::Custom`] events with a
    /// player ("surveil", "scry"): "as long as you've surveilled this turn". Recorded by
    /// `kw/grant_conditions.rs`.
    ///
    /// [`Event::Custom`]: crate::events::Event::Custom
    #[serde(default)]
    pub custom_actions: Vec<(PlayerId, SmolStr)>,
    /// Cards milled this turn (CR 701.17), as the objects they became, and cards
    /// discarded this turn with the player who discarded each ("a card in a graveyard
    /// that was milled this turn", "cards you cycled or discarded this turn"). Recorded
    /// by `kw/zone_moves.rs`.
    #[serde(default)]
    pub milled: Vec<ObjectId>,
    #[serde(default)]
    pub discarded: Vec<(PlayerId, ObjectId)>,
    /// Cards put into graveyards by surveilling this turn (CR 701.25a), as the objects
    /// they became ("cards in your graveyard you've surveilled this turn").
    #[serde(default)]
    pub surveilled: Vec<ObjectId>,
    /// Every (blocker, attacker) pair that existed this turn, with the attacker's
    /// controller at the time ("creatures that were blocked by target Wall this turn").
    /// Recorded by `kw/block_history.rs`.
    #[serde(default)]
    pub blocks: Vec<(ObjectId, ObjectId, PlayerId)>,
    /// The pairs of `blocks` whose blocker was put onto the battlefield blocking that
    /// attacker (and hasn't blocked it otherwise since): it's "blocking", but for effects
    /// it never "blocked" (CR 509.4). Recorded by `kw/block_history.rs`.
    #[serde(default)]
    pub entered_blocking: Vec<(ObjectId, ObjectId)>,
    /// The timestamp as the turn began: a permanent whose `control_since` is earlier has
    /// been controlled continuously by its controller since the beginning of the turn.
    #[serde(default)]
    pub began_at: Timestamp,
    /// Attacks declared this turn ("a player it has already attacked this turn", "each
    /// opponent who attacked you this turn"). Recorded by `kw/block_history.rs`.
    #[serde(default)]
    pub attacks: Vec<DeclaredAttack>,
    /// In `Game::last_turn_history`: there was a turn before the current one (not in a
    /// game's first turn, a restarted game's included).
    #[serde(default)]
    pub played: bool,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum GameResult {
    Win(Vec<PlayerId>),
    Draw,
}

/// A log line for debugging and replays.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct LogEntry {
    pub turn: u32,
    pub text: String,
}

/// Shared handle to the agents making decisions. Cloning a [`Game`] shares the agents;
/// replace them with [`Game::set_agents`] before simulating on a clone.
#[derive(Clone)]
pub struct Agents(pub Arc<Mutex<Vec<Box<dyn Agent>>>>);

impl std::fmt::Debug for Agents {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Agents")
    }
}

/// Callbacks that see every event as [`Game::flush_events`] processes it, with the game
/// as it is then (before triggered abilities are detected for it), and each return to an
/// earlier state after an illegal action (CR 734.1), whose events never happened (those of
/// what the reversal keeps are seen after it). For
/// simulations and coverage tools: they don't change the game. Cloning a [`Game`] shares
/// the observer; clear it on a clone used to look ahead.
#[derive(Clone)]
pub struct EventObserver {
    pub on_event: Arc<dyn Fn(&Game, &Event) + Send + Sync>,
    pub on_rollback: Option<Arc<dyn Fn(&Game) + Send + Sync>>,
}

impl EventObserver {
    pub fn new(on_event: impl Fn(&Game, &Event) + Send + Sync + 'static) -> Self {
        EventObserver {
            on_event: Arc::new(on_event),
            on_rollback: None,
        }
    }

    pub fn with_rollback(mut self, f: impl Fn(&Game) + Send + Sync + 'static) -> Self {
        self.on_rollback = Some(Arc::new(f));
        self
    }
}

impl std::fmt::Debug for EventObserver {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "EventObserver")
    }
}

/// Active static abilities after layer computation, for fast rule queries.
#[derive(Clone, Debug, Default)]
pub struct ActiveStatics {
    /// (source, controller, timestamp, effect)
    pub restrictions: Vec<(ObjectId, PlayerId, Restriction)>,
    pub cost_modifiers: Vec<(ObjectId, PlayerId, CostModifier)>,
    pub replacements: Vec<(ObjectId, PlayerId, Timestamp, Ability, ReplacementDef)>,
    /// (source, controller, permission, the once-each-turn use it is, if it's one: see
    /// `kw/once_each_turn_cast.rs`; the ability's link, for "cards exiled with ~" of an
    /// ability a copy effect gave, CR 607.5, 707.7; the ability's uid, 0 for an effect's
    /// permission: which permission a spell was cast with, `permissions::PermissionUse`)
    pub play_permissions: Vec<(
        ObjectId,
        PlayerId,
        PlayPermission,
        Option<SmolStr>,
        u16,
        u64,
    )>,
    pub flash_permissions: Vec<(ObjectId, PlayerId, PlayerRel, Filter)>,
    pub customs: Vec<(ObjectId, PlayerId, SmolStr)>,
    /// The active rule-modifying effects ([`crate::ability::GameRule`]): static abilities'
    /// and resolved effects' (see `game_rules.rs`).
    pub rules: Vec<crate::game_rules::ActiveRule>,
    pub other: Vec<(ObjectId, PlayerId, StaticEffect)>,
    /// Timestamps of `other` entries (by index) that differ from their source's: a Room
    /// door's abilities, unlocked after it entered (`rooms::door_timestamp`).
    pub other_ts: std::collections::BTreeMap<usize, Timestamp>,
    /// Alternative costs other objects offer for the spells players cast ("You may pay
    /// {W}{U}{B}{R}{G} rather than pay the mana cost for spells you cast"), with the
    /// once-each-turn use each is: see `kw/offered_costs.rs`.
    pub offered_alt_costs: Vec<crate::kw::offered_costs::OfferedAltCost>,
}

#[derive(Clone, Debug)]
pub struct Game {
    pub config: GameConfig,
    pub objects: Vec<GameObject>,
    pub players: Vec<Player>,
    pub battlefield: Vec<ObjectId>,
    /// Top of the stack is the last element.
    pub stack: Vec<ObjectId>,
    pub exile: Vec<ObjectId>,
    pub command: Vec<ObjectId>,
    pub ante: Vec<ObjectId>,
    pub turn: TurnState,
    pub combat: Option<CombatState>,
    pub effects: Vec<ContinuousEffect>,
    pub rule_effects: Vec<RuleEffect>,
    pub player_effects: Vec<PlayerEffect>,
    pub replacements: Vec<ReplacementInstance>,
    pub delayed_triggers: Vec<DelayedTrigger>,
    pub pending_triggers: Vec<PendingTrigger>,
    /// What happens when a regeneration shield is used ("When it regenerates this way,
    /// ..."): the shield's replacement effect id, the context of the effect that created
    /// it, and the instruction (see `Effect::Regenerate`).
    pub regeneration_riders: Vec<(u32, crate::eval::Ctx, Effect)>,
    pub statics: ActiveStatics,
    pub history: TurnHistory,
    /// The previous turn's history ("if no spells were cast last turn").
    pub last_turn_history: TurnHistory,
    pub result: Option<GameResult>,
    pub rng: ChaCha8Rng,
    /// Per-player streams when [`GameConfig::player_rng_keys`] is set (see
    /// [`Game::rng_for`]); empty otherwise.
    pub player_rngs: Vec<ChaCha8Rng>,
    pub agents: Agents,
    /// Events emitted since the last trigger check.
    pub events: Vec<Event>,
    /// All events this turn (for look-back queries).
    pub turn_events: Vec<Event>,
    /// While triggers are detected for an event: the events that follow it in the same
    /// batch of simultaneous events. They happened at the same time, so "this turn"
    /// queries made as the ability triggers count them (CR 603.4: an intervening "if" is
    /// checked immediately after the trigger event; Tunnel Ignus's ruling; CR 120.10:
    /// excess damage dealt along with the damage being looked at). Filled once per batch
    /// and emptied from the front as its events are processed.
    pub batch_ahead: std::collections::VecDeque<Event>,
    /// While triggers are detected for a batch of simultaneous events: the permanents
    /// immediately before that batch (the permanents now, less those that entered in it or
    /// in a later batch of the same flush, plus those that left, as they last existed).
    /// Abilities that look back in time check their intervening "if" against them as they
    /// trigger (CR 603.10, 603.4; `lookback-intervening-if-sees-the-board-before`).
    pub lookback_battlefield: Option<std::sync::Arc<Vec<ObjectId>>>,
    /// With `lookback_battlefield`: the permanents as they looked immediately before the
    /// batch (`LookbackSnapshot::appearance` of its first event that has one). The
    /// trigger-time check of an intervening "if" of an ability that looks back sees those
    /// that stayed as they were then (CR 603.10; `Game::eval_intervening`).
    pub lookback_appearance: Option<std::sync::Arc<Vec<crate::object::GameObject>>>,
    /// The events of the latest turns before this one, for "last turn", "during your last
    /// turn" and "since your last turn" (see `history_query.rs`).
    pub past_turns: Vec<crate::history_query::PastTurn>,
    /// Each player's state as this turn began (`turn_start.rs`).
    pub turn_start: crate::turn_start::TurnStart,
    /// The events of earlier turns kept for "this game" queries (`turn_start.rs`).
    pub game_events: Vec<Event>,
    /// While positive, the events of the instructions being performed form one batch
    /// (see [`Game::end_event_batch`]).
    pub batch_hold: u32,
    pub log: Vec<LogEntry>,
    pub logging: bool,
    pub next_timestamp: Timestamp,
    pub next_effect_id: u32,
    pub trigger_order: u64,
    pub actions_taken: u64,
    /// Characteristic recomputation needed.
    pub dirty: bool,
    /// Game-level designations.
    pub monarch: Option<PlayerId>,
    pub initiative: Option<PlayerId>,
    /// The game's turn order has been reversed an odd number of times ("Reverse the
    /// game's turn order."): play proceeds to the right instead of to the left
    /// (CR 101.4). Seats don't move (`seats.rs`).
    pub turn_order_reversed: bool,
    /// Day/night (CR 732): None = neither.
    pub day: Option<bool>,
    /// Number of spells the active player cast last turn, for day/night (with shared
    /// team turns, the most any player of the active team cast, CR 502.2a).
    pub spells_cast_last_turn_by_active: u32,
    /// Extra turns queued (CR 500.7): taken after the current turn, most recent first.
    pub extra_turns: Vec<PlayerId>,
    /// What happens as a queued extra turn begins ("at the beginning of that turn's end
    /// step, ..."), by its index in `extra_turns` (see `skip::queue_extra_turn`).
    pub extra_turn_actions: BTreeMap<usize, (PlayerId, Vec<(crate::eval::Ctx, Effect)>)>,
    /// Pending "the next time state-based actions are checked" flags etc.
    pub sba_flags: BTreeSet<SmolStr>,
    /// Count of state-based-action checks performed (for debugging/tests).
    pub sba_checks: u64,
    /// Planechase: planar die rolls this turn (CR 901.9).
    pub planar_die_rolls: u32,
    /// Replacement effects already applied to the event currently being replaced (for
    /// "instead" effects that generate nested events, CR 614.5).
    pub repl_context: Vec<Vec<crate::replacement::ReplKey>>,
    /// While the tokens one instruction creates for a player are being replaced: the choices
    /// made for the replacement effects on them ("you may create that many Clue tokens
    /// instead", Flitwing; Jinnie Fay, Esix), and in which order they're applied. Those tokens
    /// are one creation, which an effect modifies once (CR 614.5), so a choice holds for all
    /// of them: for each kind, though the pipeline replaces the kinds one by one
    /// (`Game::replace_later_token_kind`), and for the tokens another effect made of them.
    pub creation_choices: crate::replacement::CreationChoices,
    /// Effects to run after an event that a replacement modified with "and also ...".
    pub post_replacement_effects: Vec<(crate::eval::Ctx, Effect)>,
    /// The entries of `post_replacement_effects` below this index belong to an event still
    /// being modified (CR 614.6): the events caused meanwhile (by a replacement effect's
    /// "instead" instructions or "As this enters" choices) run only their own
    /// (`Game::rider_scope`).
    pub rider_floor: usize,
    /// While simultaneous damage events are being replaced: the additional instructions of
    /// the prevention effects applied to them, one per prevention effect (keyed as in
    /// `prevention::damage_prevented`), for all the damage it was applied to, whether or not
    /// it could be prevented (CR 615.5, 615.12a, 615.13).
    pub prevention_followups: Option<Vec<(u64, crate::eval::Ctx, Effect)>>,
    /// While simultaneous damage events are being replaced: how much damage each
    /// [`ReplacementAction::PreventPerSource`] effect (keyed as in
    /// `prevention::damage_prevented`) has prevented from each source so far, and how much
    /// each static [`ReplacementAction::PreventAndThen`] with a bound has prevented to each
    /// recipient so far.
    pub prevented_per_source: Vec<(u64, ObjectId, u32)>,
    /// While simultaneous damage events are being replaced: how the controller of each
    /// [`ReplacementAction::PreventPerSource`] effect divided X of a source's damage among
    /// its recipients, and how the controller of a shield applying to damage to several of
    /// its recipients divided what's left of it (`prevention::divide_shields`): (effect
    /// key, source, recipient, damage still to prevent or redirect).
    pub per_source_division: Vec<(u64, ObjectId, Entity, u32)>,
    /// While the losses and gains of life of one event are offered to the replacement
    /// effects: what its other parts do to life totals.
    pub event_life: crate::life_totals::EventLife,
    /// Link id (CR 607) used when recording exiled cards on the source.
    pub current_link: u16,
    /// State triggers that have triggered and haven't left the stack (CR 603.8).
    pub state_triggers_active: BTreeSet<(ObjectId, u64)>,
    /// Resolution contexts saved for stack objects (activated-ability costs, delayed triggers).
    pub saved_ctx: BTreeMap<ObjectId, crate::eval::Ctx>,
    /// "You may play/cast that card" permissions from resolved effects.
    pub play_grants: Vec<crate::casting::PlayGrant>,
    /// The permanent whose mana ability is resolving (for "tapped for mana" triggers).
    pub mana_ability_resolving: Option<ObjectId>,
    /// The spell or ability resolving, while its events are performed and the triggers
    /// they cause are detected ("whenever a spell or ability causes a player to shuffle
    /// their library": see `kw/trigger_events.rs`).
    pub resolving: Option<ObjectId>,
    /// The spell or ability whose cost is being paid, or the mana ability resolving, and
    /// which events it performed ([`Game::event_cause`]).
    pub performing: crate::event_causes::PerformState,
    /// Set while several players lose the game simultaneously, so the game's result is
    /// determined only once all of them have lost (CR 104.4a).
    pub losing_simultaneously: bool,
    /// Cards exiled before the game began by an ability of a card with a given name:
    /// (player who exiled it, that card's name, the exiled card) (CR 607.2n).
    pub named_exiles: Vec<(PlayerId, SmolStr, ObjectId)>,
    /// Hint of which mana types an automatic payment needs (for "any color" choices): those of
    /// the mana being made, of the activated mana ability's own (`PlannedMana::own`) and then
    /// of the triggered mana abilities.
    pub mana_hint: Option<Vec<crate::mana::ManaType>>,
    /// While a mana ability a payment planned resolves: what it planned for its mana.
    pub mana_planned: Option<crate::mana_abilities::PlannedMana>,
    /// The object whose cost an automatic mana payment is for: the mana abilities it
    /// activates don't sacrifice it to pay their own costs (a Food's own ability can't
    /// also be paid for by sacrificing that Food to Gilded Goose).
    pub mana_reserve: Option<ObjectId>,
    /// While an automatic mana payment activates one of its planned mana abilities: the
    /// objects that ability's cost may not sacrifice or exile, as the payment's later
    /// activations need them (their permanents, and what their own costs take; see
    /// `mana_abilities::pay_mana`).
    pub mana_keep: Vec<ObjectId>,
    /// Permanents tapped to pay part of the total cost of the spell being cast other than
    /// with mana (convoke, improvise, CR 702.51a, 702.126a), while the rest of that cost is
    /// paid. They're tapped as the total cost is paid, after mana abilities are activated
    /// (CR 601.2g–h), so a mana ability can't sacrifice, exile or return them first.
    pub paid_otherwise: Vec<ObjectId>,
    /// Commanders that moved to graveyard/exile since the last SBA check (CR 704.6d).
    pub commander_moved_since_last_sba: BTreeSet<ObjectId>,
    /// When a search's decision is answered with the default, find the first matches.
    pub search_finds_by_default: bool,
    /// One-shot effects waiting "until" an event to undo themselves (CR 610.3, 610.4).
    pub untils: Vec<crate::until::UntilEffect>,
    /// Effects waiting for a player's next turn or combat phase ("during target
    /// opponent's next turn, ...", see `next_turn.rs`).
    pub scheduled: Vec<crate::next_turn::Scheduled>,
    /// Continuous effects waiting for the next spell a player casts (CR 611.2f).
    pub next_spell_effects: Vec<crate::next_spell::NextSpellEffect>,
    /// Actions to take as the first thing in the next step that occurs, after a skip
    /// (CR 614.10b).
    pub step_start_actions: Vec<(crate::eval::Ctx, Effect)>,
    /// Objects entering the battlefield simultaneously right now: effects modifying how
    /// they enter can't choose them to change zones (CR 614.13a, 614.13b).
    pub entering: Vec<ObjectId>,
    /// While the replacement effects that would apply to a permanent entering the
    /// battlefield are looked for from where it is: its characteristics as it would exist
    /// on the battlefield, which "if [a permanent] would enter" effects check (CR 614.12;
    /// `Game::replace_rec`).
    pub(crate) entering_chars: Option<(ObjectId, Box<Characteristics>)>,
    /// While a process milling a library is about to repeat forever (CR 733.3,
    /// `kw/mill_until.rs`): a card's owner can't choose the replacement effect that puts it
    /// back into the library over one that puts it elsewhere.
    pub(crate) must_not_return_to_library: bool,
    /// Whether a card moved since this was last cleared whose owner could choose between
    /// those two kinds of effects.
    pub(crate) library_return_was_a_choice: bool,
    /// While a process that may repeat is performed (`repeat_process.rs`): the cards its
    /// current pass moves from libraries, and whether one of them must leave.
    pub(crate) process_pass: Option<Box<crate::repeat_process::Pass>>,
    /// While tokens are being created "attached to" an object or player: what they enter
    /// attached to (`Some(None)`: an undefined object or player), CR 303.4f–i, 301.5e.
    pub token_attach: Option<Option<Entity>>,
    /// While tokens are being created that "enter with" counters (incubate, CR 701.53a):
    /// the counters each of them enters with (CR 122.6).
    pub token_counters: Vec<(CounterKind, u32)>,
    /// While tokens are being created attacking ("tapped and attacking"; myriad's
    /// "attacking that player or a planeswalker they control", CR 702.116a): what each of
    /// them may attack, chosen by its controller separately for each token as it's
    /// created (CR 508.4), also for tokens an effect such as Parallel Lives adds. The
    /// first is the default. Empty otherwise.
    pub token_attack_options: Vec<Entity>,
    /// State kept by keyword actions (CR 701): see `kwa/`.
    pub kwa: crate::kwa::KwaState,
    /// State kept by keyword abilities' rules (CR 702): see `kw/keyword_state.rs`.
    pub kw_state: crate::kw::keyword_state::KeywordState,
    /// Continuous effects on permanent spells that keep applying to the permanents they
    /// become (CR 611.3d).
    pub carried_effects: Vec<u32>,
    /// Continuous effects of static abilities that gave a spell an ability that doesn't
    /// function on the battlefield ("Artifact spells you cast have convoke."): unlike the
    /// effects of resolved spells and abilities on it (CR 400.7a), they don't apply to the
    /// permanent the spell becomes (CR 400.7, 400.7b; see `next_spell`).
    pub stack_only_effects: Vec<u32>,
    /// The continuous effects that are stickers on objects (CR 123).
    pub stickers: Vec<u32>,
    /// Game-ending bookkeeping: draws for individual players, mandatory loops (CR 104).
    pub end: crate::game_end::EndState,
    /// Choices made so far by players choosing at the same time (CR 101.4).
    pub apnap_choices: Vec<crate::apnap::ApnapChoice>,
    /// What happened while starting the game (CR 103).
    pub start: crate::start::StartState,
    /// Special actions allowed by effects and effects being ignored (CR 116.2c, 116.2d).
    pub special: crate::special_actions::SpecialState,
    /// What the latest cost paid with [`Game::pay_cost`] paid (the cards a "you may pay
    /// {1} and discard a card" cost discarded, for "the discarded card").
    pub last_paid: Option<crate::casting::PaidCost>,
    /// What the instructions being performed tell about a question one of them asks, for
    /// its text only.
    pub(crate) asking: crate::prompts::Asking,
    /// Coins and dice (CR 705, 706).
    pub dice: crate::dice::DiceState,
    /// Zone bookkeeping: face-down exiled cards players may look at, revealed top cards
    /// of libraries (CR 401.5, 401.6, 406.3).
    pub zones: crate::zones::ZoneState,
    /// Cards currently revealed and for how long (CR 701.20).
    pub reveals: crate::reveal::RevealState,
    /// Library searches in progress (CR 701.23h).
    pub searches: crate::search_rules::SearchState,
    /// When permanents last transformed (CR 701.27g).
    pub transforms: crate::transform_rules::TransformState,
    /// Players controlling other players (CR 724).
    pub player_control: crate::player_control::PlayerControlState,
    /// Merged permanents that left the battlefield (CR 731.3).
    pub merges: crate::merge::MergeState,
    /// Subgames (CR 730).
    pub subgames: crate::subgame::SubgameState,
    /// Shortcuts and loops (CR 733).
    pub shortcuts: crate::shortcuts::ShortcutState,
    /// Modes chosen for modal abilities ("choose one that hasn't been chosen", CR 700.2).
    pub modal_history: crate::modal_history::ModalHistory,
    /// Multiplayer bookkeeping: ranges of influence, Grand Melee turn markers (CR 800–811).
    pub multiplayer: crate::multiplayer::MultiplayerState,
    pub planechase: crate::planechase::PlanarState,
    /// Players and objects abilities noted for their linked abilities (CR 607.1), and the
    /// linked-object store's records (see `linked_notes.rs`).
    pub linked_notes: crate::linked_notes::LinkedNotes,
    /// The links handed out to abilities resolving effects give (CR 607.5).
    pub fresh_links: crate::ability_grants::FreshLinks,
    /// The links objects acquired from continuously reevaluated effects (CR 607.5).
    pub acquired_links: crate::acquired_links::AcquiredLinks,
    /// Every event, for observers outside the engine (off unless enabled).
    pub event_feed: crate::event_feed::EventFeed,
    /// Watches every event as it's processed, with the game as it is then (see
    /// [`EventObserver`]; [`Game::event_feed`] keeps the events for later reading).
    pub observer: Option<EventObserver>,
    /// When queued events are checked for triggers (CR 603.2, 608.2c).
    pub timing: crate::trigger_timing::TriggerTiming,
    /// While an effect with play terms resolves ([`Effect::WithPlayTerms`]): the
    /// alternative cost spells cast as it resolves are cast for ("You may cast that card by
    /// paying {1} rather than paying its mana cost", CR 608.2g, 118.9). Set and restored
    /// around that effect only (see `permissions::with_resolution_terms`).
    pub resolution_alt_cost: Option<Cost>,
    /// Likewise, an additional cost those spells are cast with ("you may cast target
    /// instant or sorcery card from your graveyard by paying {R}{R} in addition to its
    /// other costs", CR 601.2b, 601.2f).
    pub resolution_extra_cost: Option<Cost>,
    /// Likewise, a reduction of the generic mana those spells cost ("you may cast the copy.
    /// That copy costs {2} less to cast", CR 601.2f).
    pub resolution_cost_reduction: u32,
    /// Bookkeeping about reversed illegal actions (CR 734.1, `reversal.rs`).
    pub reversals: crate::reversal::ReversalState,
}

impl Game {
    /// Creates a game with the given decks (one per player) and agents. Cards are put into
    /// libraries (not shuffled); call [`Game::start`] to shuffle, draw, and mulligan.
    pub fn new(
        config: GameConfig,
        decks: Vec<Vec<Arc<CardDef>>>,
        agents: Vec<Box<dyn Agent>>,
    ) -> Game {
        let n = decks.len();
        assert!(n >= 1, "a game needs at least one player");
        crate::replace_log::new_game();
        let mut agents = agents;
        while agents.len() < n {
            agents.push(Box::new(PassiveAgent));
        }
        let mut g = Game {
            rng: ChaCha8Rng::seed_from_u64(config.seed),
            player_rngs: config
                .player_rng_keys
                .iter()
                .flatten()
                .map(|k| ChaCha8Rng::seed_from_u64(*k))
                .collect(),
            players: (0..n)
                .map(|i| {
                    Player::new(
                        PlayerId(i as u8),
                        format!("Player {}", i + 1),
                        config.starting_life,
                    )
                })
                .collect(),
            config,
            objects: vec![],
            battlefield: vec![],
            stack: vec![],
            exile: vec![],
            command: vec![],
            ante: vec![],
            turn: TurnState::new(PlayerId(0)),
            combat: None,
            effects: vec![],
            rule_effects: vec![],
            player_effects: vec![],
            replacements: vec![],
            delayed_triggers: vec![],
            pending_triggers: vec![],
            regeneration_riders: vec![],
            statics: ActiveStatics::default(),
            history: TurnHistory::default(),
            last_turn_history: TurnHistory::default(),
            result: None,
            agents: Agents(Arc::new(Mutex::new(agents))),
            events: vec![],
            turn_events: vec![],
            batch_ahead: Default::default(),
            lookback_battlefield: None,
            lookback_appearance: None,
            past_turns: vec![],
            turn_start: Default::default(),
            game_events: vec![],
            batch_hold: 0,
            log: vec![],
            logging: false,
            next_timestamp: 1,
            next_effect_id: 1,
            trigger_order: 0,
            actions_taken: 0,
            dirty: true,
            monarch: None,
            initiative: None,
            turn_order_reversed: false,
            day: None,
            spells_cast_last_turn_by_active: 0,
            extra_turns: vec![],
            extra_turn_actions: BTreeMap::new(),
            sba_flags: BTreeSet::new(),
            sba_checks: 0,
            planar_die_rolls: 0,
            repl_context: vec![],
            creation_choices: Default::default(),
            post_replacement_effects: vec![],
            rider_floor: 0,
            prevention_followups: None,
            prevented_per_source: Vec::new(),
            per_source_division: Vec::new(),
            event_life: Default::default(),
            current_link: 0,
            state_triggers_active: BTreeSet::new(),
            saved_ctx: BTreeMap::new(),
            play_grants: vec![],
            mana_ability_resolving: None,
            resolving: None,
            performing: Default::default(),
            losing_simultaneously: false,
            named_exiles: vec![],
            mana_hint: None,
            mana_planned: None,
            mana_reserve: None,
            mana_keep: Vec::new(),
            paid_otherwise: Vec::new(),
            commander_moved_since_last_sba: BTreeSet::new(),
            search_finds_by_default: true,
            untils: vec![],
            scheduled: vec![],
            next_spell_effects: vec![],
            step_start_actions: vec![],
            entering: vec![],
            entering_chars: None,
            must_not_return_to_library: false,
            library_return_was_a_choice: false,
            process_pass: None,
            token_attach: None,
            token_counters: vec![],
            token_attack_options: vec![],
            kwa: Default::default(),
            kw_state: Default::default(),
            carried_effects: vec![],
            stack_only_effects: vec![],
            stickers: vec![],
            end: Default::default(),
            apnap_choices: vec![],
            start: Default::default(),
            special: Default::default(),
            last_paid: None,
            asking: Default::default(),
            dice: Default::default(),
            zones: Default::default(),
            reveals: Default::default(),
            searches: Default::default(),
            transforms: Default::default(),
            player_control: Default::default(),
            merges: Default::default(),
            subgames: Default::default(),
            shortcuts: Default::default(),
            modal_history: Default::default(),
            multiplayer: Default::default(),
            planechase: Default::default(),
            linked_notes: Default::default(),
            fresh_links: Default::default(),
            acquired_links: Default::default(),
            event_feed: Default::default(),
            observer: None,
            timing: Default::default(),
            resolution_alt_cost: None,
            resolution_extra_cost: None,
            resolution_cost_reduction: 0,
            reversals: Default::default(),
        };
        if let Some(teams) = g.config.teams.clone() {
            for (i, t) in teams.iter().enumerate() {
                if let Some(p) = g.players.get_mut(i) {
                    p.team = *t;
                }
            }
        }
        // CR 119.1: starting life totals (which depend on the variant and teams).
        crate::life_totals::set_starting_life_totals(&mut g);
        for (i, deck) in decks.into_iter().enumerate() {
            let pid = PlayerId(i as u8);
            for card in deck {
                // Nontraditional cards aren't part of the deck (CR 108.2a, 108.5).
                // Conspiracies can't be included in a deck; they start in the sideboard
                // (CR 315.3, 905.4).
                if card.front().chars.card_types.contains(CardType::Conspiracy) {
                    g.add_to_sideboard(pid, vec![card]);
                    continue;
                }
                if crate::variants::is_nontraditional(&card) {
                    let (zone, face_down) = crate::variants::nontraditional_start(&card, pid);
                    let id = g.create_card_object(card, pid, zone);
                    g.objects[id.0 as usize].face_down = face_down;
                    if let Some(list) = g.zone_list_mut(zone) {
                        list.push(id);
                    }
                    continue;
                }
                let id = g.create_card_object(card, pid, Zone::Library(pid));
                g.players[i].library.push(id);
            }
        }
        for i in 0..g.players.len() {
            crate::limited_basics::stock(&mut g, PlayerId(i as u8));
        }
        g.recompute();
        g
    }

    /// Returns to `snapshot`, a copy of the game taken before an action that turned out
    /// to be illegal (CR 734.1), keeping the agents and the library actions the attempt
    /// took, which can't be reversed (`reversal::keep_library_actions`).
    pub fn roll_back(&mut self, snapshot: Game) {
        let attempted = std::mem::replace(self, snapshot);
        self.agents = attempted.agents.clone();
        // Positions in the event feed don't go back: readers that saw the attempt's events
        // see what follows the reversal.
        self.event_feed.skip_to(attempted.event_feed.len());
        self.tell_rolled_back();
        crate::reversal::keep_library_actions(self, &attempted);
    }

    /// Tells the observer that the game is back in an earlier state: what it sees from now on
    /// (what a reversal keeps, performed again, included) follows that state.
    pub(crate) fn tell_rolled_back(&self) {
        if let Some(f) = self.observer.as_ref().and_then(|o| o.on_rollback.clone()) {
            f(self);
        }
    }

    /// Replaces the agents (e.g. on a cloned game used for search).
    pub fn set_agents(&mut self, agents: Vec<Box<dyn Agent>>) {
        self.agents = Agents(Arc::new(Mutex::new(agents)));
    }

    pub fn set_agent(&mut self, p: PlayerId, agent: Box<dyn Agent>) {
        self.agents.0.lock().unwrap()[p.idx()] = agent;
    }

    // ------------------------------------------------------------------
    // Basic accessors
    // ------------------------------------------------------------------

    pub fn obj(&self, id: ObjectId) -> &GameObject {
        &self.objects[id.0 as usize]
    }

    pub fn obj_mut(&mut self, id: ObjectId) -> &mut GameObject {
        self.dirty = true;
        &mut self.objects[id.0 as usize]
    }

    pub fn try_obj(&self, id: ObjectId) -> Option<&GameObject> {
        self.objects.get(id.0 as usize)
    }

    pub fn player(&self, p: PlayerId) -> &Player {
        &self.players[p.idx()]
    }

    pub fn player_mut(&mut self, p: PlayerId) -> &mut Player {
        &mut self.players[p.idx()]
    }

    pub fn player_ids(&self) -> Vec<PlayerId> {
        self.players.iter().map(|p| p.id).collect()
    }

    /// Players still in the game, in turn order starting from the active player
    /// (APNAP order, CR 101.4).
    pub fn apnap(&self) -> Vec<PlayerId> {
        let n = self.players.len();
        (0..n)
            .map(|i| self.seat_in_turn_order(self.turn.active, i))
            .filter(|p| self.player(*p).in_game())
            .collect()
    }

    pub fn players_in_game(&self) -> Vec<PlayerId> {
        self.players
            .iter()
            .filter(|p| p.in_game())
            .map(|p| p.id)
            .collect()
    }

    /// The active player, with shared team turns the first of them only: to ask whether it's a
    /// player's turn, use [`Game::is_active_player`] (CR 805.4a).
    pub fn active_player(&self) -> PlayerId {
        self.turn.active
    }

    /// Opponents of a player (CR 102.3): in team games, players not on their team. In
    /// APNAP order (CR 101.4), so that what's done for each opponent in turn, or a default
    /// choice among them, doesn't depend on where the players sit.
    pub fn opponents(&self, p: PlayerId) -> Vec<PlayerId> {
        let team = self.player(p).team;
        self.apnap()
            .into_iter()
            .filter(|q| self.player(*q).team != team)
            .collect()
    }

    pub fn are_opponents(&self, a: PlayerId, b: PlayerId) -> bool {
        self.player(a).team != self.player(b).team
    }

    pub fn teammates(&self, p: PlayerId) -> Vec<PlayerId> {
        let team = self.player(p).team;
        self.players
            .iter()
            .filter(|q| q.in_game() && q.team == team && q.id != p)
            .map(|q| q.id)
            .collect()
    }

    /// The player `k` seats after `from` in turn order, counting every seat (players who
    /// left the game included): to the left, or to the right once the game's turn order
    /// has been reversed (CR 101.4).
    pub fn seat_in_turn_order(&self, from: PlayerId, k: usize) -> PlayerId {
        let n = self.players.len().max(1);
        let k = k % n;
        let i = if self.turn_order_reversed {
            (from.idx() + n - k) % n
        } else {
            (from.idx() + k) % n
        };
        PlayerId(i as u8)
    }

    /// Next player in turn order who is still in the game.
    pub fn next_player(&self, p: PlayerId) -> PlayerId {
        let n = self.players.len();
        for i in 1..=n {
            let q = self.seat_in_turn_order(p, i);
            if self.player(q).in_game() {
                return q;
            }
        }
        p
    }

    pub fn is_over(&self) -> bool {
        self.result.is_some()
    }

    pub fn new_timestamp(&mut self) -> Timestamp {
        let t = self.next_timestamp;
        self.next_timestamp += 1;
        t
    }

    pub fn new_effect_id(&mut self) -> u32 {
        let t = self.next_effect_id;
        self.next_effect_id += 1;
        t
    }

    /// The ids of objects currently in a zone (ordered for ordered zones; for libraries,
    /// the last element is the top card).
    pub fn zone_objects(&self, zone: Zone) -> Vec<ObjectId> {
        match zone {
            Zone::Library(p) => self.player(p).library.clone(),
            Zone::Hand(p) => self.player(p).hand.clone(),
            Zone::Graveyard(p) => self.player(p).graveyard.clone(),
            Zone::Battlefield => self.battlefield.clone(),
            Zone::Stack => self.stack.clone(),
            Zone::Exile => self.exile.clone(),
            Zone::Command => self.command.clone(),
            Zone::Ante => self.ante.clone(),
            Zone::Outside(p) => self.player(p).sideboard.clone(),
            Zone::Nowhere => vec![],
        }
    }

    pub(crate) fn zone_list_mut(&mut self, zone: Zone) -> Option<&mut Vec<ObjectId>> {
        Some(match zone {
            Zone::Library(p) => &mut self.players[p.idx()].library,
            Zone::Hand(p) => &mut self.players[p.idx()].hand,
            Zone::Graveyard(p) => &mut self.players[p.idx()].graveyard,
            Zone::Battlefield => &mut self.battlefield,
            Zone::Stack => &mut self.stack,
            Zone::Exile => &mut self.exile,
            Zone::Command => &mut self.command,
            Zone::Ante => &mut self.ante,
            Zone::Outside(p) => &mut self.players[p.idx()].sideboard,
            Zone::Nowhere => return None,
        })
    }

    /// Battlefield permanents that are phased in (phased-out permanents are treated as
    /// though they don't exist, CR 702.26b).
    pub fn permanents(&self) -> impl Iterator<Item = &GameObject> + '_ {
        self.battlefield
            .iter()
            .map(|id| self.obj(*id))
            .filter(|o| !o.phased_out)
    }

    pub fn permanent_ids(&self) -> Vec<ObjectId> {
        self.permanents().map(|o| o.id).collect()
    }

    pub fn creatures(&self) -> Vec<ObjectId> {
        self.permanents()
            .filter(|o| o.is_creature())
            .map(|o| o.id)
            .collect()
    }

    pub fn permanents_controlled_by(&self, p: PlayerId) -> Vec<ObjectId> {
        self.permanents()
            .filter(|o| o.controller == p)
            .map(|o| o.id)
            .collect()
    }

    /// Top card of a player's library.
    pub fn library_top(&self, p: PlayerId) -> Option<ObjectId> {
        self.player(p).library.last().copied()
    }

    /// Current incarnation of an object that may have changed zones (follows `next`).
    pub fn current(&self, mut id: ObjectId) -> ObjectId {
        while let Some(n) = self.obj(id).next {
            id = n;
        }
        id
    }

    /// Whether `permanent` is what the spell `spell` became as it resolved, for what goes on
    /// from the one to the other (CR 400.7a, 400.7c, 400.7d). What the card becomes after
    /// that is another object (CR 400.7), and so is the permanent of a card that was
    /// countered or returned to its owner's hand and then cast again.
    pub fn is_permanent_of(&self, permanent: ObjectId, spell: ObjectId) -> bool {
        let (p, s) = (self.obj(permanent), self.obj(spell));
        s.zone == Zone::Stack
            && s.next == Some(permanent)
            && p.zone == Zone::Battlefield
            && p.cast.is_some()
    }

    /// Whether the object is still the same object in the given zone (CR 400.7).
    pub fn is_in_zone(&self, id: ObjectId, zone: Zone) -> bool {
        let o = self.obj(id);
        o.zone == zone && o.next.is_none()
    }

    /// Finds objects by name in a zone.
    pub fn find_in_zone(&self, zone: Zone, name: &str) -> Vec<ObjectId> {
        self.zone_objects(zone)
            .into_iter()
            .filter(|id| self.obj(*id).chars.name.eq_ignore_ascii_case(name))
            .collect()
    }

    // ------------------------------------------------------------------
    // Object creation
    // ------------------------------------------------------------------

    pub(crate) fn push_object(&mut self, mut obj: GameObject) -> ObjectId {
        let id = ObjectId(self.objects.len() as u32);
        obj.id = id;
        obj.timestamp = self.new_timestamp();
        obj.control_since = obj.timestamp;
        obj.entered_turn = self.turn.number;
        self.objects.push(obj);
        self.dirty = true;
        id
    }

    /// Creates a card object in a zone (does not add it to the zone list).
    pub fn create_card_object(
        &mut self,
        card: Arc<CardDef>,
        owner: PlayerId,
        zone: Zone,
    ) -> ObjectId {
        let base = card.characteristics(FaceState::Front);
        let mut obj = GameObject::new(ObjectId(0), ObjKind::Card, owner, zone, base);
        obj.card = Some(card);
        self.push_object(obj)
    }

    /// Creates a new object that is the next incarnation of `old` in `zone` (CR 400.7).
    pub(crate) fn create_incarnation(&mut self, old: ObjectId, zone: Zone) -> ObjectId {
        let o = self.obj(old).clone();
        let mut n = GameObject::new(ObjectId(0), o.kind, o.owner, zone, o.base.clone());
        n.card = o.card.clone();
        n.face = match o.face {
            // Cards return to their front face when they leave the battlefield/stack
            // (CR 712.11, 709.4), except that some effects put cards into zones transformed.
            FaceState::Half(_)
            | FaceState::Fused
            | FaceState::Flipped
            | FaceState::Back
            | FaceState::Melded => FaceState::Front,
            f => f,
        };
        if let Some(card) = &n.card {
            n.base = card.characteristics(n.face);
            // Until characteristics are next computed (never, for most cards in a
            // library): the card's own (e.g. a transformed card's front face, CR 712.6a).
            n.chars = n.base.clone();
            n.copiable = n.base.clone();
        }
        n.is_commander = o.is_commander;
        // CR 607.2p: a choice made before the game began follows the card.
        if let Some(c) = o.linked_choices.get(&crate::ability::PREGAME_LINK) {
            n.linked_choices
                .insert(crate::ability::PREGAME_LINK, c.clone());
        }
        n.prev = Some(old);
        let id = self.push_object(n);
        self.objects[old.0 as usize].next = Some(id);
        crate::stickers::follow(self, old, id, zone);
        crate::rooms::entering(self, old, id, zone);
        crate::merge::incarnation(self, old, id);
        crate::rule_statics::counters_remain::follow(self, old, id, zone);
        id
    }

    /// Creates a token object on the battlefield directly (no replacement effects).
    /// Most code should use [`Game::create_tokens`] instead.
    pub(crate) fn create_token_object(
        &mut self,
        chars: Characteristics,
        owner: PlayerId,
    ) -> ObjectId {
        let obj = GameObject::new(ObjectId(0), ObjKind::Token, owner, Zone::Nowhere, chars);
        self.push_object(obj)
    }

    // ------------------------------------------------------------------
    // Decisions
    // ------------------------------------------------------------------

    /// Asks a player's agent to make a decision.
    pub fn ask(&mut self, player: PlayerId, decision: Decision) -> Answer {
        if self.dirty {
            self.recompute();
        }
        crate::game_end::note_decision(self, &decision);
        self.actions_taken += 1;
        self.note_forced_decision(&decision);
        // CR 800.4g, 800.4h: another player makes a choice a player who left would make.
        let player = crate::multiplayer::substitute_chooser(self, player, &decision);
        // CR 724.5: the decisions of a player controlled by another player are made by
        // that other player.
        let decider = crate::player_control::decider(self, player);
        let decision = if decider != player {
            crate::player_control::for_controller(self, decision)
        } else {
            decision
        };
        // Every caller validates the answer against the decision's options, by looking at
        // the objects it names: one naming objects or players that don't exist is replaced
        // here, so that none has to check for that.
        let checked = |g: &Game, answer: Answer| {
            if answer.names_only_existing(g.objects.len(), g.players.len()) {
                answer
            } else {
                Answer::Default
            }
        };
        // A mana ability a reversal keeps, performed again: the decision was made when it was
        // first activated (CR 734.1).
        if let Some(answer) = crate::kept_mana_abilities::decided_before(self, player) {
            let answer = checked(self, answer);
            crate::kept_mana_abilities::decided(self, player, &answer);
            return answer;
        }
        let decision = crate::prompts::named(self, decider, decision);
        let agents = self.agents.clone();
        let mut guard = agents
            .0
            .lock()
            .expect("agent mutex poisoned (re-entrant ask?)");
        let answer = guard[decider.idx()].decide(self, player, &decision);
        drop(guard);
        let answer = checked(self, answer);
        crate::replace_log::decision(player, &decision, &answer);
        let answer = if decider != player {
            crate::player_control::check_answer(answer)
        } else {
            answer
        };
        crate::kept_mana_abilities::decided(self, player, &answer);
        answer
    }

    /// Tells a player's agent of a decision with one possible answer, which isn't asked
    /// ([`Agent::only_choice`]).
    pub(crate) fn only_choice(&mut self, player: PlayerId, decision: Decision) {
        if self.dirty {
            self.recompute();
        }
        let player = crate::multiplayer::substitute_chooser(self, player, &decision);
        let decider = crate::player_control::decider(self, player);
        let agents = self.agents.clone();
        if let Ok(mut guard) = agents.0.lock() {
            guard[decider.idx()].only_choice(self, player, &decision);
        };
    }

    /// Asks a yes/no question; `Default` answers `default`.
    pub fn ask_yes_no(
        &mut self,
        player: PlayerId,
        source: Option<ObjectId>,
        prompt: &str,
        default: bool,
    ) -> bool {
        let question = (source, prompt);
        let b = match crate::followup_loops::open_answers(self, player, question, 2).as_deref() {
            // CR 733.3: the other answer would keep a loop going.
            Some([only]) => *only == 1,
            _ => {
                let decision = Decision::YesNo {
                    source,
                    prompt: prompt.to_string(),
                };
                let b = match self.ask(player, decision) {
                    Answer::Bool(b) => b,
                    _ => default,
                };
                crate::replace_log::resolved_answer(Answer::Bool(b));
                b
            }
        };
        crate::followup_loops::chose(self, player, question, 2, usize::from(b));
        b
    }

    /// Asks a player to choose between `min` and `max` entities from `candidates`.
    /// Invalid or default answers choose the first `min` candidates. A player who must choose
    /// all of them has no choice, and isn't asked (register `questions-only-for-a-choice`):
    /// they're returned as `candidates` lists them. Where the order of the answer matters,
    /// use [`Self::ask_objects_in_order`].
    pub fn ask_entities(
        &mut self,
        player: PlayerId,
        source: Option<ObjectId>,
        prompt: &str,
        candidates: Vec<Entity>,
        min: u32,
        max: u32,
    ) -> Vec<Entity> {
        self.ask_entities_together(player, source, prompt, candidates, min, (max, max))
    }

    /// [`Self::ask_entities`] of entities that must go together, of which at most `most` can
    /// (`target_groups::most_together`): that many are offered. An answer of more, up to
    /// `max`, is returned as it is, for the caller to keep what goes together of it
    /// (`target_groups::fit_together`; register `together-choice-completed-by-the-player`).
    pub fn ask_entities_together(
        &mut self,
        player: PlayerId,
        source: Option<ObjectId>,
        prompt: &str,
        candidates: Vec<Entity>,
        min: u32,
        (most, max): (u32, u32),
    ) -> Vec<Entity> {
        let max = max.min(candidates.len() as u32);
        let most = most.min(max);
        let min = min.min(most);
        if candidates.is_empty() || most == 0 {
            return vec![];
        }
        if min as usize == candidates.len() {
            let decision = Decision::ChooseEntities {
                source,
                prompt: prompt.to_string(),
                candidates: candidates.clone(),
                min,
                max: most,
            };
            self.only_choice(player, decision);
            return candidates;
        }
        self.ask_which_entities(player, source, prompt, candidates, min, (most, max))
    }

    /// The question of [`Self::ask_entities_together`], asked whatever the candidates are.
    fn ask_which_entities(
        &mut self,
        player: PlayerId,
        source: Option<ObjectId>,
        prompt: &str,
        candidates: Vec<Entity>,
        min: u32,
        (most, max): (u32, u32),
    ) -> Vec<Entity> {
        let ans = self.ask(
            player,
            Decision::ChooseEntities {
                source,
                prompt: prompt.to_string(),
                candidates: candidates.clone(),
                min,
                max: most,
            },
        );
        if let Answer::Entities(v) = ans {
            let mut seen = BTreeSet::new();
            let ok = v.len() as u32 >= min
                && v.len() as u32 <= max
                && v.iter().all(|e| candidates.contains(e) && seen.insert(*e));
            if ok {
                return v;
            }
        }
        candidates.into_iter().take(min as usize).collect()
    }

    pub fn ask_objects(
        &mut self,
        player: PlayerId,
        source: Option<ObjectId>,
        prompt: &str,
        candidates: Vec<ObjectId>,
        min: u32,
        max: u32,
    ) -> Vec<ObjectId> {
        self.ask_objects_together(player, source, prompt, candidates, min, (max, max))
    }

    /// [`Self::ask_objects`] where the order the player names them in matters (what's done
    /// with them is done one after another): with two or more, that's a choice even when all of
    /// them must be chosen.
    pub fn ask_objects_in_order(
        &mut self,
        player: PlayerId,
        source: Option<ObjectId>,
        prompt: &str,
        candidates: Vec<ObjectId>,
        min: u32,
        max: u32,
    ) -> Vec<ObjectId> {
        let max = max.min(candidates.len() as u32);
        let min = min.min(max);
        if max < 2 || candidates.len() < 2 {
            return self.ask_objects(player, source, prompt, candidates, min, max);
        }
        let c = candidates.into_iter().map(Entity::Object).collect();
        self.ask_which_entities(player, source, prompt, c, min, (max, max))
            .into_iter()
            .filter_map(Entity::object)
            .collect()
    }

    /// [`Self::ask_entities_together`] of objects.
    pub fn ask_objects_together(
        &mut self,
        player: PlayerId,
        source: Option<ObjectId>,
        prompt: &str,
        candidates: Vec<ObjectId>,
        min: u32,
        most_and_max: (u32, u32),
    ) -> Vec<ObjectId> {
        let c = candidates.into_iter().map(Entity::Object).collect();
        self.ask_entities_together(player, source, prompt, c, min, most_and_max)
            .into_iter()
            .filter_map(Entity::object)
            .collect()
    }

    pub fn ask_option(
        &mut self,
        player: PlayerId,
        source: Option<ObjectId>,
        prompt: &str,
        options: Vec<String>,
    ) -> usize {
        self.ask_option_or(player, source, prompt, options, 0)
    }

    /// [`Self::ask_option`] with the option `default` as the default.
    pub(crate) fn ask_option_or(
        &mut self,
        player: PlayerId,
        source: Option<ObjectId>,
        prompt: &str,
        options: Vec<String>,
        default: usize,
    ) -> usize {
        if options.len() <= 1 {
            return 0;
        }
        let n = options.len();
        match self.ask(
            player,
            Decision::ChooseOption {
                source,
                prompt: prompt.to_string(),
                options,
            },
        ) {
            Answer::Index(i) if i < n => i,
            _ => default,
        }
    }

    pub fn ask_number(
        &mut self,
        player: PlayerId,
        source: Option<ObjectId>,
        prompt: &str,
        min: i64,
        max: i64,
    ) -> i64 {
        // One possible number is no choice (register `questions-only-for-a-choice`).
        if max <= min {
            let decision = Decision::ChooseNumber {
                source,
                prompt: prompt.to_string(),
                min,
                max: min,
            };
            self.only_choice(player, decision);
            return min;
        }
        match self.ask(
            player,
            Decision::ChooseNumber {
                source,
                prompt: prompt.to_string(),
                min,
                max,
            },
        ) {
            Answer::Number(n) if n >= min && n <= max => n,
            _ => min,
        }
    }

    /// Asks a player to divide `total` among `recipients`, at least `min_each` to each (CR
    /// 601.2d); how much each gets. With only one way to divide it (one recipient, or just
    /// enough for each) they aren't asked (register `questions-only-for-a-choice`). The default is
    /// as even as possible, the rest going to the first ones (register `default-division`).
    pub(crate) fn ask_division(
        &mut self,
        player: PlayerId,
        source: ObjectId,
        total: u32,
        recipients: &[Entity],
        min_each: u32,
    ) -> Vec<u32> {
        let n = recipients.len() as u32;
        let even = (0..n)
            .map(|i| total / n + u32::from(i < total % n))
            .collect();
        let decision = Decision::Divide {
            source,
            total,
            recipients: recipients.to_vec(),
            min_each,
        };
        if n < 2 || u64::from(total) <= u64::from(n) * u64::from(min_each) {
            self.only_choice(player, decision);
            return even;
        }
        match self.ask(player, decision) {
            Answer::Numbers(v)
                if v.len() == recipients.len()
                    && v.iter().all(|x| *x >= i64::from(min_each))
                    && crate::decision::checked_sum(&v) == Some(i64::from(total)) =>
            {
                v.into_iter().map(|x| x as u32).collect()
            }
            _ => even,
        }
    }

    /// Orders items; returns a permutation of indices.
    pub fn ask_order(&mut self, player: PlayerId, prompt: &str, items: Vec<String>) -> Vec<usize> {
        let n = items.len();
        if n <= 1 {
            return (0..n).collect();
        }
        if let Answer::Indices(v) = self.ask(
            player,
            Decision::Order {
                prompt: prompt.to_string(),
                items,
            },
        ) {
            let mut sorted = v.clone();
            sorted.sort_unstable();
            if sorted == (0..n).collect::<Vec<_>>() {
                return v;
            }
        }
        (0..n).collect()
    }

    // ------------------------------------------------------------------
    // Randomness
    // ------------------------------------------------------------------

    /// The randomness for something player `p` does (shuffling their library, a random
    /// card of their hand): their own stream when the game has per-player streams
    /// ([`GameConfig::player_rng_keys`]), otherwise the game's.
    pub fn rng_for(&mut self, p: PlayerId) -> &mut ChaCha8Rng {
        match self.player_rngs.get_mut(p.idx()) {
            Some(r) => r,
            None => &mut self.rng,
        }
    }

    pub fn shuffle_library(&mut self, p: PlayerId) {
        self.shuffle_library_by(p, p);
    }

    /// `by` shuffles `p`'s library: its owner, or the player an instruction has shuffle an
    /// object into its owner's library ("Shuffle Green Sun's Zenith into its owner's
    /// library", performed by its controller: [`Event::ShuffledByAnother`]).
    pub fn shuffle_library_by(&mut self, p: PlayerId, by: PlayerId) {
        self.randomize_library(p);
        if by == p {
            self.emit(Event::Shuffled { player: p });
        } else {
            self.emit(Event::ShuffledByAnother { library: p, by });
        }
    }

    /// Puts `p`'s library in a random order, as a shuffle does ([`Self::shuffle_library_by`]
    /// reports the shuffle).
    pub(crate) fn randomize_library(&mut self, p: PlayerId) {
        use rand::seq::SliceRandom;
        // CR 701.20d: revealed cards that are reordered stop being revealed and become new
        // objects (a revealed top card included: it's revealed anew, CR 401.6). Which are
        // revealed is taken before the shuffle moves them.
        let revealed = crate::reveal::revealed_library_cards(self, p);
        let mut lib = std::mem::take(&mut self.players[p.idx()].library);
        lib.shuffle(self.rng_for(p));
        self.players[p.idx()].library = lib;
        self.stack_library(p);
        crate::reveal::reordered(self, p, &revealed);
        crate::zones::library_shuffled(self, p);
        // CR 701.23h: a search of this library is over.
        crate::search_rules::library_shuffled(self, p);
        // "For as long as that card remains on top of your library" ends.
        crate::cast_rules::library_shuffled(self, p);
    }

    /// Puts `p`'s shuffled library in the order the agent of a scripted game says.
    fn stack_library(&mut self, p: PlayerId) {
        if !self.chance_is_scripted(p) {
            return;
        }
        let cards = self.players[p.idx()].library.clone();
        if let Some(mut order) = self.loaded_order(p, |cards| Chance::Shuffle { cards }, &cards) {
            order.reverse();
            self.players[p.idx()].library = order;
        }
    }

    /// Whether `p`'s agent says how things left to chance turn out. (Not while an agent
    /// decides: what happens in the copies of the game it tries things in is no part of the
    /// scripted game.)
    fn chance_is_scripted(&self, p: PlayerId) -> bool {
        let agents = self.agents.0.try_lock();
        agents.is_ok_and(|a| a.get(p.idx()).is_some_and(|a| a.scripts_chance()))
    }

    /// The order of `cards` the agent of a scripted game says, if it names each of them once.
    pub(crate) fn loaded_order(
        &mut self,
        p: PlayerId,
        event: impl FnOnce(Vec<ObjectId>) -> Chance,
        cards: &[ObjectId],
    ) -> Option<Vec<ObjectId>> {
        if !self.chance_is_scripted(p) {
            return None;
        }
        let Some(Answer::Entities(v)) = self.loaded_chance(p, event(cards.to_vec())) else {
            return None;
        };
        let order: Vec<ObjectId> = v.iter().filter_map(|e| e.object()).collect();
        let sorted = |v: &[ObjectId]| {
            let mut v = v.to_vec();
            v.sort_unstable();
            v
        };
        (sorted(&order) == sorted(cards)).then_some(order)
    }

    /// How a scripted game's agent says something left to chance turns out
    /// ([`crate::decision::Agent::chance`]).
    pub(crate) fn loaded_chance(&mut self, p: PlayerId, event: Chance) -> Option<Answer> {
        if !self.chance_is_scripted(p) {
            return None;
        }
        if self.dirty {
            self.recompute();
        }
        let agents = self.agents.clone();
        let mut guard = agents.0.lock().ok()?;
        let answer = guard.get_mut(p.idx())?.chance(self, p, &event)?;
        let exists = answer.names_only_existing(self.objects.len(), self.players.len());
        exists.then_some(answer)
    }

    /// `picked`, chosen at random among `from` for `p`, or what the agent of a scripted game
    /// says is.
    pub(crate) fn picked_at_random(
        &mut self,
        p: PlayerId,
        from: &[Entity],
        picked: Vec<Entity>,
    ) -> Vec<Entity> {
        let n = picked.len();
        // (All there are, in some order, or some of them.)
        if n == 0 || from.len() < 2 || !self.chance_is_scripted(p) {
            return picked;
        }
        let within = |v: &[Entity]| {
            let distinct = (1..v.len()).all(|i| !v[..i].contains(&v[i]));
            v.len() == n && distinct && v.iter().all(|e| from.contains(e))
        };
        let event = Chance::Pick {
            from: from.to_vec(),
            n,
        };
        match self.loaded_chance(p, event) {
            Some(Answer::Entities(v)) if within(&v) => v,
            _ => picked,
        }
    }

    /// `drawn`, one of the numbers `from` chosen at random for `p`, or the one the agent of a
    /// scripted game says is.
    pub(crate) fn number_at_random(&mut self, p: PlayerId, from: &[i64], drawn: i64) -> i64 {
        if from.len() < 2 {
            return drawn;
        }
        let event = Chance::Number {
            from: from.to_vec(),
        };
        match self.loaded_chance(p, event) {
            Some(Answer::Number(n)) if from.contains(&n) => n,
            _ => drawn,
        }
    }

    /// [`Self::picked_at_random`] of objects.
    pub(crate) fn objects_picked_at_random(
        &mut self,
        p: PlayerId,
        from: &[ObjectId],
        picked: Vec<ObjectId>,
    ) -> Vec<ObjectId> {
        let entities = |v: &[ObjectId]| v.iter().map(|o| Entity::Object(*o)).collect::<Vec<_>>();
        let (from, picked) = (entities(from), entities(&picked));
        let v = self.picked_at_random(p, &from, picked);
        v.iter().filter_map(|e| e.object()).collect()
    }

    pub fn random_range(&mut self, lo: u32, hi_inclusive: u32) -> u32 {
        self.rng.gen_range(lo..=hi_inclusive)
    }

    // ------------------------------------------------------------------
    // Logging and events
    // ------------------------------------------------------------------

    pub fn log(&mut self, text: impl FnOnce(&Game) -> String) {
        if self.logging {
            let t = text(self);
            self.log.push(LogEntry {
                turn: self.turn.number,
                text: t,
            });
        }
    }

    pub fn emit(&mut self, e: Event) {
        self.events.push(e);
    }

    /// Describes an object for logs.
    pub fn describe(&self, id: ObjectId) -> String {
        let o = self.obj(id);
        if o.face_down {
            format!("face-down {}", id)
        } else {
            format!("{} {}", o.chars.name, id)
        }
    }

    // ------------------------------------------------------------------
    // Game end (CR 104)
    // ------------------------------------------------------------------

    /// Makes a player lose the game (CR 104.3), subject to "can't lose" effects and
    /// replacement effects (applied by the caller in SBA processing).
    pub fn player_loses(&mut self, p: PlayerId) {
        if self.player(p).has_lost || self.result.is_some() {
            return;
        }
        self.log(|_g| format!("{p} loses the game"));
        self.players[p.idx()].has_lost = true;
        self.emit(Event::PlayerLost { player: p });
        // CR 603.10f: abilities that trigger when a player loses the game look back in
        // time, before the player's objects leave the game (CR 800.4a).
        self.flush_events();
        // Players losing at the same time leave together, once all have lost.
        if self.losing_simultaneously {
            self.end.leaving.push(p);
        } else {
            self.after_player_leaves(p);
        }
        self.on_player_lost(p);
        if !self.losing_simultaneously {
            self.finish_leaving();
            self.check_game_over();
        }
    }

    /// An effect says that a player wins the game (CR 104.2b); see [`Game::players_win`].
    pub fn player_wins(&mut self, p: PlayerId) {
        self.players_win(&[p]);
    }

    /// Handles a player leaving a multiplayer game (CR 800.4a).
    pub(crate) fn after_player_leaves(&mut self, p: PlayerId) {
        crate::multiplayer::departed::note(self, &[p]);
        self.players[p.idx()].left_game = true;
        // CR 708.9: their face-down permanents and spells are revealed.
        crate::facedown::reveal_all(self, Some(p));
        if self.players_in_game().len() <= 1 {
            return;
        }
        crate::multiplayer::remove_player_objects(self, p);
    }

    /// Ends the game if only one team (or no player) is left (CR 104.2a, 104.4a).
    pub fn check_game_over(&mut self) {
        let over = self.result.is_some();
        self.decide_game_over();
        if !over && self.result.is_some() {
            // CR 708.9: at the end of the game, face-down objects are revealed.
            crate::facedown::reveal_all(self, None);
            // CR 407.2: the winner becomes the owner of the cards in the ante.
            crate::ante::game_ended(self);
        }
    }

    /// Forces a draw (CR 104.4).
    pub fn draw_game(&mut self) {
        if self.result.is_none() {
            self.result = Some(GameResult::Draw);
        }
    }
}
