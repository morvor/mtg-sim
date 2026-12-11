//! The reference's own game model: just the parts of a game state that combat reads.
//!
//! Everything here is `serde`-serializable and is THE JSON input format of the crate
//! (see the README). Fields have defaults so states stay terse: a permanent needs only
//! `id`, `controller` and its types; a player needs only `id`.

use serde::{Deserialize, Serialize};

use crate::cost::Cost;

/// A player id (any number; players are seated in the order of [`State::players`]).
pub type PlayerId = u32;
/// A permanent id.
pub type ObjectId = u32;

/// Card types (CR 300.1, "tribal" is "kindred").
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CardType {
    Artifact,
    Battle,
    Creature,
    Enchantment,
    Kindred,
    Land,
    Planeswalker,
}

/// The five colors (CR 105.1).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Color {
    White,
    Blue,
    Black,
    Red,
    Green,
}

/// A player, or a permanent: what a creature attacks (CR 506.3) and what combat damage is
/// assigned to.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Target {
    Player(PlayerId),
    Permanent(ObjectId),
}

/// A set of players and/or permanents: what an attack requirement or restriction is about
/// ("attacks [that player] if able", "can't attack [you or planeswalkers you control]"), or
/// which recipients a damage effect applies to. Evaluated against the state; it never
/// depends on who is attacking (a harness writes "you", "its owner", "the chosen player" as
/// the player's id).
///
/// JSON: `"any"`, `"any_player"`, `{"player": 2}`, `{"players": [2, 3]}`,
/// `{"player_other_than": [2]}` (any player not listed), `{"permanent": 40}`,
/// `{"permanents": filter}` (permanents matching the filter, e.g. `{"all": [{"type":
/// "planeswalker"}, {"controlled_by": 2}]}`), `{"any_of": [targets, ...]}`, `{"not": targets}`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Targets {
    Any,
    AnyPlayer,
    Player(PlayerId),
    Players(Vec<PlayerId>),
    PlayerOtherThan(Vec<PlayerId>),
    Permanent(ObjectId),
    Permanents(Filter),
    AnyOf(Vec<Targets>),
    Not(Box<Targets>),
}

/// A small, serde-able expression over a permanent's characteristics, used by abilities
/// such as "can't be blocked except by [filter]", landwalk, protection, "bands with other".
///
/// JSON: `"any"`, `{"color": "black"}`, `"colorless"`, `{"type": "artifact"}`,
/// `{"subtype": "Wall"}`, `{"supertype": "Snow"}`, `{"name": "Wolves of the Hunt"}`,
/// `{"has": "flying"}` (has the ability whose JSON name is given), `{"power_at_least": 3}`,
/// `{"power_at_most": 2}`, `{"toughness_at_least": n}`, `{"toughness_at_most": n}`,
/// `{"power_greater_than": n}`, `{"controlled_by": 1}`, `"tapped"`,
/// `{"not": f}`, `{"all": [f, ...]}`, `{"any_of": [f, ...]}`, `{"ids": [10, 11]}` (exactly
/// these permanents: how a differential harness writes a filter it evaluated itself).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Filter {
    Any,
    Color(Color),
    Colorless,
    Type(CardType),
    Subtype(String),
    Supertype(String),
    Name(String),
    Has(String),
    PowerAtLeast(i64),
    PowerAtMost(i64),
    PowerGreaterThan(i64),
    ToughnessAtLeast(i64),
    ToughnessAtMost(i64),
    ControlledBy(PlayerId),
    Tapped,
    Not(Box<Filter>),
    All(Vec<Filter>),
    AnyOf(Vec<Filter>),
    /// Exactly the permanents with these ids.
    Ids(Vec<ObjectId>),
}

/// The abilities combat reads, with their parameters. Several instances of an ability may
/// be listed; the ones the CR calls cumulative (requirements, costs, "can block an
/// additional creature") count each instance, the others are redundant.
///
/// JSON: unit abilities are strings (`"flying"`), parameterized ones single-key objects
/// (`{"landwalk": {"subtype": "Island"}}`, `{"can_block_additional": 1}`).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Ability {
    // ---- evasion and other blocking restrictions on the attacker (CR 509.1b) ----
    /// 702.9
    Flying,
    /// 702.17
    Reach,
    /// 702.111: can't be blocked except by two or more creatures.
    Menace,
    /// 702.28
    Shadow,
    /// 702.31
    Horsemanship,
    /// 702.36
    Fear,
    /// 702.13
    Intimidate,
    /// 702.118
    Skulk,
    /// 702.14: can't be blocked while the defending player controls a land matching the
    /// filter (the filter is applied to the defending player's lands).
    Landwalk(Filter),
    /// 702.16: protection from the quality the filter describes (702.16f: can't be blocked
    /// by creatures matching it). `"any"` is protection from everything (702.16j);
    /// `{"controlled_by": p}` is protection from a player (702.16k).
    Protection(Filter),
    /// "This creature can't be blocked."
    CantBeBlocked,
    /// "This creature can't be blocked except by [filter]."
    CantBeBlockedExceptBy(Filter),
    /// "This creature can't be blocked by [filter]."
    CantBeBlockedBy(Filter),
    /// "This creature can't be blocked except by N or more creatures."
    MinBlockers(u32),
    /// "This creature can't be blocked by more than N creatures."
    MaxBlockers(u32),
    /// "This creature can't be blocked unless all creatures defending player controls block
    /// it." (Tromokratis)
    CantBeBlockedUnlessAllBlock,

    // ---- blocking requirements tied to the attacker (CR 509.1c) ----
    /// "This creature must be blocked if able." (one requirement: at least one creature
    /// blocks it)
    MustBeBlockedIfAble,
    /// "All creatures able to block this creature do so." (Lure: one requirement per
    /// potential blocker)
    AllAbleMustBlock,
    /// "This creature must be blocked by [a creature matching the filter / N or more
    /// creatures / exactly one creature] if able" (Slayer's Cleaver: `{"filter": {"subtype":
    /// "Eldrazi"}}`; Gorm the Great: `{"at_least": 2}`; Nacatl War-Pride: `{"at_most": 1}`):
    /// one requirement per instance, obeyed when the number of creatures declared to block it
    /// that match the filter is between `at_least` (default 1) and `at_most` (default no
    /// limit).
    MustBeBlockedBy {
        #[serde(default = "any_filter")]
        filter: Filter,
        #[serde(default = "one")]
        at_least: u32,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        at_most: Option<u32>,
    },

    // ---- abilities of the blocker ----
    /// "This creature can block an additional N creatures each combat." Cumulative.
    CanBlockAdditional(u32),
    /// "This creature can block any number of creatures."
    CanBlockAnyNumber,
    /// "This creature can block only creatures with [filter]."
    CanBlockOnly(Filter),
    /// "This creature can't block."
    CantBlock,
    /// "This creature can't block alone." (CR 506.5)
    CantBlockAlone,
    /// "This creature can block [attackers] as though they didn't have [ability]" (Aetherflame
    /// Wall, Aether Web: shadow; Street Savvy: `"landwalk"`, every landwalk): when this
    /// creature blocks a matching attacker, the attacker's instances of the ability are
    /// ignored by the blocking restrictions (509.1b). So if this creature has shadow itself it
    /// can't block a shadow creature (Aetherflame Wall ruling).
    CanBlockAsThoughLacking {
        ability: AbilityRef,
        #[serde(default = "any_filter")]
        attackers: Filter,
    },
    /// "This creature can block [attackers] as though it had [ability]" (Dragon Hunter: reach
    /// against Dragons; Heartwood Dryad, Wall of Diffusion: shadow against creatures with
    /// shadow): when this creature blocks a matching attacker, the blocking restrictions treat
    /// it as having the ability.
    CanBlockAsThoughHad {
        ability: Box<Ability>,
        #[serde(default = "any_filter")]
        attackers: Filter,
    },
    /// "This creature can block as though it were untapped." (Masako the Humorless gives it
    /// to tapped creatures its controller controls.)
    CanBlockAsThoughUntapped,
    /// "This creature blocks each combat if able." (one requirement per instance)
    BlocksEachCombatIfAble,
    /// "This creature blocks [that creature] this combat if able." (Crashing Boars,
    /// provoke)
    MustBlockIfAble(ObjectId),
    /// "This creature can't block unless its controller pays [cost]." (a cost, 509.1d; a
    /// number is generic mana)
    BlockCost(Cost),
    /// "This creature can't block [attackers matching the filter] unless you pay [cost]"
    /// (Hipparion: creatures with power 3 or greater, {1}): a cost for each such attacker it
    /// blocks.
    BlockCostAgainst {
        attackers: Filter,
        cost: Cost,
    },
    /// On an attacking creature: "can't be blocked unless defending player pays [cost] for
    /// each creature they control that's blocking it" (Awesome Presence): a cost for each
    /// creature declared to block it, paid by that creature's controller.
    BlockersPay(Cost),

    // ---- attacking ----
    /// 702.3
    Defender,
    /// "can attack as though it didn't have defender"
    CanAttackAsThoughNoDefender,
    /// "This creature can't attack."
    CantAttack,
    /// "This creature can't attack alone." (CR 506.5)
    CantAttackAlone,
    /// "This creature can only attack alone."
    CanOnlyAttackAlone,
    /// "If [a creature matching the filter, other than this one] attacks, this creature also
    /// attacks if able." (Ekundu Cyclops, "if a creature you control attacks": `{"controlled_by":
    /// its controller}`, so that under shared team turns a teammate's creature doesn't count).
    /// A requirement whose condition depends on the declaration itself (reading 24).
    AttacksIfAnotherAttacks(Filter),
    /// "This creature can't attack unless [at least N] other creature(s) [matching the
    /// filter] also attack" (Scarred Puma: a black or green creature; Okk: a creature with
    /// greater power, written `{"power_greater_than": Okk's power}`; Orcish Conscripts: at
    /// least two other creatures). `at_least` defaults to 1.
    CantAttackUnlessOthersAttack {
        #[serde(default = "any_filter")]
        filter: Filter,
        #[serde(default = "one")]
        at_least: u32,
    },
    /// "This creature can't block unless [at least N] other creature(s) [matching the
    /// filter] also block" (Okk, Orcish Conscripts).
    CantBlockUnlessOthersBlock {
        #[serde(default = "any_filter")]
        filter: Filter,
        #[serde(default = "one")]
        at_least: u32,
    },
    /// "This creature can't attack a player it has already attacked this turn." (Port Razer,
    /// Bloodthirster; reads `attacked_players_this_turn`)
    CantAttackPlayerAttackedThisTurn,
    /// "This creature can't attack [targets]" (Alexios: its owner; Vow of Duty: you or
    /// planeswalkers you control); "can attack only [X]" is `{"not": X}`; "can't attack
    /// unless defending player controls an Island" is the players without one (and their
    /// planeswalkers and the battles they protect).
    CantAttackTargets(Targets),
    /// "This creature attacks each combat if able." (one requirement per instance)
    AttacksEachCombatIfAble,
    /// "This creature attacks [that player / you / its owner / Gideon Jura] (each combat /
    /// this turn) if able" (Alluring Siren, Dulcet Sirens, Territorial Hellkite, the encore
    /// tokens, Gideon Jura's +2), and "attacks a player other than [X] if able" (Kardur,
    /// Doomscourge): one requirement per instance, obeyed only when the creature attacks one
    /// of the targets (508.1d). Attacking anything else obeys it no more than not attacking.
    AttacksIfAble(Targets),
    /// 702.10
    Haste,
    /// 702.20 (tapping on attack is outside the declaration's legality; recorded for the
    /// harness)
    Vigilance,
    /// "This creature can't attack unless its controller pays [cost]." (a cost, 508.1h: Hollow
    /// Warrior's tap, Leviathan's and Exalted Dragon's sacrifices, Brainwash's {3}; a number is
    /// generic mana)
    AttackCost(Cost),

    // ---- banding (702.22) ----
    Banding,
    /// "bands with other [quality]"
    BandsWithOther(Filter),

    // ---- combat damage ----
    /// 702.7
    FirstStrike,
    /// 702.4
    DoubleStrike,
    /// 702.19b
    Trample,
    /// 702.19c
    TrampleOverPlaneswalkers,
    /// 702.2
    Deathtouch,
    /// 702.15
    Lifelink,
    /// 702.90
    Infect,
    /// 702.80
    Wither,
    /// 702.164: toxic N (total toxic value is the sum)
    Toxic(u32),
    /// "assigns combat damage equal to its toughness rather than its power"
    AssignsDamageEqualToToughness,
    /// "assigns no combat damage this combat"
    AssignsNoCombatDamage,
    /// "You may have this creature assign its combat damage as though it weren't blocked."
    MayAssignAsThoughUnblocked,
    /// "[This creature] assigns its combat damage as though it weren't blocked" with no
    /// choice (Outmaneuver; Predatory Focus once its controller chose to use it): a blocked
    /// creature with it assigns its combat damage as an unblocked one would (to what it
    /// attacks, nothing if it attacks nothing), and its blockers still deal theirs.
    AssignsAsThoughUnblocked,
    /// "If this creature is unblocked, you may have it assign its combat damage to a creature
    /// defending player controls." (Cunning Giant): all of it, to one such creature.
    MayAssignToDefendingPlayersCreature,
}

fn one() -> u32 {
    1
}

fn any_targets() -> Targets {
    Targets::Any
}

fn any_filter() -> Filter {
    Filter::Any
}

/// An ability, or every ability with a name: `"flying"`, `{"landwalk": {"subtype":
/// "Swamp"}}` (exactly that ability), or `"landwalk"` (every landwalk ability).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum AbilityRef {
    Exact(Box<Ability>),
    Name(String),
}

impl AbilityRef {
    /// Whether the ability is (one of) the ability(ies) referred to.
    pub fn matches(&self, a: &Ability) -> bool {
        match self {
            AbilityRef::Exact(x) => **x == *a,
            AbilityRef::Name(n) => a.name() == *n,
        }
    }
}

impl Ability {
    /// The ability's JSON name (`"flying"`, `"landwalk"`, ...), used by [`Filter::Has`].
    pub fn name(&self) -> String {
        match serde_json::to_value(self) {
            Ok(serde_json::Value::String(s)) => s,
            Ok(serde_json::Value::Object(m)) => m.keys().next().cloned().unwrap_or_default(),
            _ => String::new(),
        }
    }
}

/// A permanent on the battlefield, with the characteristics and status combat reads.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Permanent {
    pub id: ObjectId,
    pub controller: PlayerId,
    /// Informational.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub owner: Option<PlayerId>,
    /// Used by `{"name": ...}` filters (e.g. "bands with other Wolves of the Hunt").
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub name: String,
    #[serde(default)]
    pub types: Vec<CardType>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub subtypes: Vec<String>,
    /// "Basic", "Snow", "Legendary", ...
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub supertypes: Vec<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub colors: Vec<Color>,
    #[serde(default)]
    pub power: i64,
    #[serde(default)]
    pub toughness: i64,
    /// Loyalty (number of loyalty counters) of a planeswalker (306.5c).
    #[serde(default)]
    pub loyalty: i64,
    /// Defense (number of defense counters) of a battle (310.4c).
    #[serde(default)]
    pub defense: i64,
    /// Damage already marked on it (120.6).
    #[serde(default)]
    pub damage: i64,
    /// Whether it has been dealt damage by a source with deathtouch since state-based
    /// actions were last checked (702.2b); set by [`crate::damage::apply_step`].
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub deathtouch_damage: bool,
    #[serde(default)]
    pub tapped: bool,
    /// Whether it has been under its controller's control continuously since their most
    /// recent turn began (302.6). Defaults to true.
    #[serde(default = "yes")]
    pub controlled_since_turn_start: bool,
    /// A battle's protector (310.9).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub protector: Option<PlayerId>,
    #[serde(default)]
    pub abilities: Vec<Ability>,
    /// The players who goaded it (701.15). Each distinct player adds two requirements:
    /// "attacks each combat if able" and "attacks a player other than [that player] if
    /// able" (701.15b-c); a player listed twice counts once (701.15d).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub goaded_by: Vec<PlayerId>,
    /// The players it has attacked this turn, in earlier combats (for "can't attack a player
    /// it has already attacked this turn").
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub attacked_players_this_turn: Vec<PlayerId>,
    /// Its sector designation (702.158b: "alpha", "beta" or "gamma"), if any.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sector: Option<String>,
}

fn yes() -> bool {
    true
}

impl Permanent {
    pub fn is(&self, t: CardType) -> bool {
        self.types.contains(&t)
    }
    pub fn is_creature(&self) -> bool {
        self.is(CardType::Creature)
    }
    /// Whether it has an ability matching the predicate.
    pub fn has(&self, f: impl Fn(&Ability) -> bool) -> bool {
        self.abilities.iter().any(f)
    }
    /// How many instances of abilities matching the predicate it has.
    pub fn count(&self, f: impl Fn(&Ability) -> bool) -> usize {
        self.abilities.iter().filter(|a| f(a)).count()
    }
    pub fn has_ability(&self, a: &Ability) -> bool {
        self.abilities.contains(a)
    }
    pub fn first_strike(&self) -> bool {
        self.has_ability(&Ability::FirstStrike)
    }
    pub fn double_strike(&self) -> bool {
        self.has_ability(&Ability::DoubleStrike)
    }
    pub fn trample(&self) -> bool {
        self.has_ability(&Ability::Trample)
    }
    pub fn trample_over_planeswalkers(&self) -> bool {
        self.has_ability(&Ability::TrampleOverPlaneswalkers)
    }
    pub fn deathtouch(&self) -> bool {
        self.has_ability(&Ability::Deathtouch)
    }
    pub fn banding(&self) -> bool {
        self.has_ability(&Ability::Banding)
    }
    /// Total toxic value (702.164b).
    pub fn toxic_total(&self) -> u32 {
        self.abilities
            .iter()
            .map(|a| match a {
                Ability::Toxic(n) => *n,
                _ => 0,
            })
            .sum()
    }
}

/// A player.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Player {
    pub id: PlayerId,
    /// Players with the same team id are teammates (not opponents). `None`: on no team.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub team: Option<u32>,
    #[serde(default)]
    pub life: i64,
    #[serde(default)]
    pub poison: i64,
    /// Limited range of influence in seats (801.2); `None`: unlimited.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub range_of_influence: Option<u32>,
    /// Protections the player has (702.16e: damage from sources matching a filter is
    /// prevented; `"any"` is protection from everything, 702.16j).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub protection: Vec<Filter>,
}

/// A continuous effect from some other permanent that restricts or taxes attacks and
/// blocks. Every listed instance applies (costs are cumulative).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Effect {
    /// "No more than N creatures can attack each combat." (Silent Arbiter)
    MaxAttackers(u32),
    /// "No more than N creatures can block each combat." (Silent Arbiter)
    MaxBlockers(u32),
    /// "No more than N creatures can attack [player] each combat." (Crawlspace) Counts only
    /// creatures attacking that player, not their planeswalkers or battles.
    MaxAttackersAgainst { player: PlayerId, max: u32 },
    /// "No more than N creatures can attack [targets] each combat." (Tomik's planeswalkers:
    /// one effect per planeswalker; Mirri, Weatherlight Duelist and Judoon Enforcers: you).
    /// Counts the creatures attacking one of the targets.
    MaxAttackersAt { targets: Targets, max: u32 },
    /// "Creatures in each sector can be blocked this turn only by creatures in the same
    /// sector." (Space Beleren's +1, 702.158e): an attacker with a sector designation can be
    /// blocked only by creatures with the same one.
    BlockedOnlyWithinSector,
    /// "Prevent all combat damage that would be dealt [by sources matching the filter] [to
    /// targets]" (Fog: `{}`; Fog Bank: one by it and one to it; Holy Day). Both default to
    /// everything.
    PreventDamage {
        #[serde(default = "any_filter")]
        sources: Filter,
        #[serde(default = "any_targets")]
        to: Targets,
    },
    /// "If a source [matching the filter] would deal damage to [targets], prevent N of that
    /// damage" (615.10: Daunting Defender): N of each source's damage to each recipient.
    PreventSomeDamage {
        #[serde(default = "any_filter")]
        sources: Filter,
        #[serde(default = "any_targets")]
        to: Targets,
        amount: u32,
    },
    /// "Prevent the next N damage that would be dealt to [player or permanent] this turn"
    /// (615.7: a shield, used up as it prevents; [`crate::apply_step`] writes what's left).
    PreventionShield { to: Target, amount: u32 },
    /// "If a source [matching the filter] would deal damage to [targets], it deals [double /
    /// triple] that damage instead" (Furnace of Rath, Dictate of the Twin Gods: 2; Fiery
    /// Emancipation: 3, sources you control; Gratuitous Violence: creatures you control).
    MultiplyDamage {
        #[serde(default = "any_filter")]
        sources: Filter,
        #[serde(default = "any_targets")]
        to: Targets,
        factor: u32,
    },
    /// "If a source [matching the filter] would deal damage to [targets], it deals that much
    /// damage plus N instead" (Torbran: red sources you control, to an opponent or a
    /// permanent an opponent controls, 2).
    AddDamage {
        #[serde(default = "any_filter")]
        sources: Filter,
        #[serde(default = "any_targets")]
        to: Targets,
        amount: u32,
    },
    /// "Damage [from sources matching the filter] can't be prevented" (615.12: prevention
    /// effects don't prevent it and shields aren't used up).
    DamageCantBePrevented {
        #[serde(default = "any_filter")]
        sources: Filter,
    },
    /// "Creatures matching [filter] can't attack." (Ensnaring Bridge: power greater than N)
    CantAttack(Filter),
    /// "Creatures matching [filter] can't block."
    CantBlock(Filter),
    /// "Creatures with [ability] can be blocked as though they didn't have [ability]"
    /// (Quagmire: `{"landwalk": {"subtype": "Swamp"}}`; Staff of the Ages: `"landwalk"`),
    /// for every blocker matching `blockers` (Lord Magnus ruling: all blockers).
    BlockableAsThoughLacking {
        ability: AbilityRef,
        #[serde(default = "any_filter")]
        attackers: Filter,
        #[serde(default = "any_filter")]
        blockers: Filter,
    },
    /// "Rather than the attacking player, [player] assigns the combat damage of each creature
    /// attacking [player]. [They] can divide that creature's combat damage as [they] choose
    /// among any of the creatures blocking it." (Defensive Formation): the player makes every
    /// assignment choice for creatures attacking them, trample and "as though it weren't
    /// blocked" included (its ruling).
    AssignsAttackersDamage { player: PlayerId },
    /// "Creatures [matching filter] can't attack [targets]" (Form of the Dragon: creatures
    /// without flying can't attack you; Reverence; Chronomantic Escape: creatures can't
    /// attack you; Mystic Barrier: each player may attack only the nearest opponent in a
    /// direction and planeswalkers that opponent controls).
    CantAttackTarget { creatures: Filter, targets: Targets },
    /// "Creatures [matching filter] attack [targets] if able" (Taunt: creatures that player
    /// controls attack you; Gideon Jura: attack Gideon Jura; Kardur: attack a player other
    /// than you; "creatures attack each combat if able" with `"targets": "any"`). One
    /// requirement per matching creature an attacking player controls.
    AttackRequirement { creatures: Filter, targets: Targets },
    /// "If [a creature matching `if_attacks`] attacks, [creatures matching `creatures`] attack
    /// if able" (Viashino Bey: if it attacks, all creatures you control; War's Toll: if a
    /// creature an opponent controls attacks, all creatures that opponent controls). One
    /// requirement per matching creature an attacking player controls; a creature's own
    /// attack doesn't meet its condition.
    AttackRequirementIf {
        creatures: Filter,
        if_attacks: Filter,
    },
    /// "[Player] must attack [targets] with at least one creature each combat if able"
    /// (Trove of Temptation: you or a planeswalker you control; Seeker of Slaanesh: `"any"`).
    /// One requirement per instance while `player` is an attacking player, obeyed when any
    /// creature that player controls attacks one of the targets.
    PlayerMustAttack { player: PlayerId, targets: Targets },
    /// "Creatures [matching `creatures`] can't attack [player] (and, with `planeswalkers`,
    /// planeswalkers they control; or [targets]) unless their controller pays [amount] for
    /// each of those creatures." (Propaganda, Ghostly Prison, Archangel of Tithes, Norn's
    /// Annex's {W/P}, Sivitri's 2 life, Onakke Oathkeeper's planeswalkers only; with neither
    /// `player` nor `targets`, attacking anything: War Tax, Flooded Woodlands' "green
    /// creatures can't attack unless their controller sacrifices a land" for each.) A
    /// creature attacking a covered target pays it once.
    AttackCost {
        #[serde(default, skip_serializing_if = "Option::is_none")]
        player: Option<PlayerId>,
        #[serde(default)]
        planeswalkers: bool,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        targets: Option<Targets>,
        #[serde(default = "any_filter")]
        creatures: Filter,
        amount: Cost,
    },
    /// "Creatures [matching `blockers`] can't block [creatures matching `attackers`] unless
    /// their controller pays [amount] for each blocking creature they control." (attacking
    /// Archangel of Tithes, War Cadence; Heat Wave: nonblue creatures blocking creatures you
    /// control, 1 life). Each blocker that blocks at least one matching attacker pays it once.
    BlockCost {
        amount: Cost,
        #[serde(default = "any_filter")]
        blockers: Filter,
        #[serde(default = "any_filter")]
        attackers: Filter,
    },
}

/// Multiplayer options that change who attacks whom (CR 506.2, 802, 805).
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GameOptions {
    /// 802: every opponent is a defending player.
    #[serde(default)]
    pub attack_multiple_players: bool,
    /// 805: the active team attacks the other team(s) as a group (Two-Headed Giant).
    #[serde(default)]
    pub shared_team_turns: bool,
    /// 803.1a: the active player can attack only the opponent seated immediately to their
    /// left (the next player in seat order), or nobody if that player is a teammate. Grand
    /// Melee (807.2b) uses it with a range of influence of 1.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub attack_left: bool,
    /// 803.1b: likewise to the right (the previous player in seat order).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub attack_right: bool,
    /// 809.3c (Emperor): a player can attack only an opponent seated immediately next to them
    /// (and that opponent's planeswalkers and the battles they protect).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub attack_adjacent_only: bool,
    /// 506.2a / 507.1: the defending player chosen at the beginning of combat. Needed in a
    /// multiplayer game without any option above.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub defending_player: Option<PlayerId>,
}

/// The game state combat reads.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct State {
    pub active_player: PlayerId,
    /// In seat order (turn order); used for APNAP order and range of influence.
    pub players: Vec<Player>,
    #[serde(default)]
    pub permanents: Vec<Permanent>,
    #[serde(default)]
    pub effects: Vec<Effect>,
    #[serde(default)]
    pub options: GameOptions,
}

impl State {
    pub fn permanent(&self, id: ObjectId) -> Option<&Permanent> {
        self.permanents.iter().find(|p| p.id == id)
    }
    pub fn permanent_mut(&mut self, id: ObjectId) -> Option<&mut Permanent> {
        self.permanents.iter_mut().find(|p| p.id == id)
    }
    pub fn player(&self, id: PlayerId) -> Option<&Player> {
        self.players.iter().find(|p| p.id == id)
    }
    pub fn player_mut(&mut self, id: PlayerId) -> Option<&mut Player> {
        self.players.iter_mut().find(|p| p.id == id)
    }
    /// Parses a state from JSON.
    pub fn from_json(s: &str) -> Result<State, serde_json::Error> {
        serde_json::from_str(s)
    }
}
