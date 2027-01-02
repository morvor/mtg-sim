//! The ability language: a data representation of everything card text can say.
//!
//! Oracle text is compiled into these structures by [`crate::oracle`], and the engine
//! interprets them. The main pieces:
//!
//! * [`AbilityDef`] — one ability of an object: spell, activated, triggered, static,
//!   or keyword (CR 113).
//! * [`Effect`] — what a spell or ability does when it resolves (CR 609, 610).
//! * [`Sel`] — selects players/objects an effect acts on (targets, "each creature", …).
//! * [`Filter`] — predicates over objects ("nontoken creature you control").
//! * [`Value`] — numbers, possibly computed from the game ("the number of Elves you control").
//! * [`Condition`] — booleans over the game ("if you control an artifact").
//! * [`Cost`] — costs to cast/activate (CR 118).
//! * [`TriggerCond`] — trigger events (CR 603).
//! * [`StaticEffect`] — continuous effects, restrictions, replacement effects (CR 604, 611, 614).

use crate::keywords::{Keyword, KeywordKind};
use crate::mana::{ManaCost, ManaRestriction, ManaType};
use crate::types::{CardType, Color, ColorSet, CounterKind, PlayerId, Subtype, Supertype};
use serde::{Deserialize, Serialize};
use smol_str::SmolStr;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Arc;

static NEXT_ABILITY_UID: AtomicU64 = AtomicU64::new(1);

/// Allocates a process-unique id for an ability definition. Ability identity matters
/// for "activate only once each turn", linked abilities (CR 607), and for removing
/// specific abilities.
pub fn next_ability_uid() -> u64 {
    NEXT_ABILITY_UID.fetch_add(1, Ordering::Relaxed)
}

std::thread_local! {
    /// While set, an [`AbilityDef`]'s debug output leaves out its uid (see
    /// [`without_ability_uids`]).
    static UIDS_HIDDEN: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

/// Runs `f` with every [`AbilityDef`] formatted by `{:?}` without its uid (`uid: _`),
/// however deeply it's nested (a granted ability, the abilities of a token an effect
/// creates, a copy effect's copiable values). For text that must depend only on the game:
/// the uids come from a counter shared by the whole process, so two runs of one game (or a
/// game and its clone played on) give the abilities created during the game other uids
/// (see `Game::loop_fingerprint`).
pub fn without_ability_uids<R>(f: impl FnOnce() -> R) -> R {
    struct Restore(bool);
    impl Drop for Restore {
        fn drop(&mut self) {
            UIDS_HIDDEN.with(|h| h.set(self.0));
        }
    }
    let _restore = Restore(UIDS_HIDDEN.with(|h| h.replace(true)));
    f()
}

/// One ability (CR 113).
#[derive(Clone, Serialize, Deserialize)]
pub struct AbilityDef {
    pub uid: u64,
    pub kind: AbilityKind,
    /// Oracle text this ability was compiled from (for display/debugging).
    pub text: String,
    /// For abilities linked by CR 607: abilities on the same object with the same
    /// non-zero `link` share data (e.g. "exiled with this").
    pub link: u16,
    /// The part of its card it's in, if a permanent can be without that part
    /// ([`crate::card_parts`]).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub part: Option<CardPart>,
}

/// A part of a card that a permanent can be without ([`crate::card_parts`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum CardPart {
    /// The left (0) or right (1) half of a card with a shared type line (CR 709.5).
    Half(u8),
    /// The top half of a flip card: its normal characteristics (CR 710.1a).
    Unflipped,
    /// The bottom half of a flip card: its alternative characteristics (CR 710.1b).
    Flipped,
}

/// As derived, except that the uid is left out inside [`without_ability_uids`].
impl std::fmt::Debug for AbilityDef {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let AbilityDef {
            uid,
            kind,
            text,
            link,
            part,
        } = self;
        let mut d = f.debug_struct("AbilityDef");
        if UIDS_HIDDEN.with(|h| h.get()) {
            d.field("uid", &format_args!("_"));
        } else {
            d.field("uid", uid);
        }
        d.field("kind", kind)
            .field("text", text)
            .field("link", link)
            .field("part", part)
            .finish()
    }
}

impl AbilityDef {
    pub fn new(kind: AbilityKind, text: impl Into<String>) -> Arc<AbilityDef> {
        AbilityDef::with_link(kind, text, 0)
    }
    pub fn with_link(kind: AbilityKind, text: impl Into<String>, link: u16) -> Arc<AbilityDef> {
        Arc::new(AbilityDef {
            uid: next_ability_uid(),
            kind,
            text: text.into(),
            link,
            part: None,
        })
    }
    pub fn keyword(&self) -> Option<&Keyword> {
        match &self.kind {
            AbilityKind::Keyword(k) => Some(k),
            _ => None,
        }
    }
    pub fn is_mana_ability(&self) -> bool {
        match &self.kind {
            AbilityKind::Activated(a) => a.is_mana_ability,
            AbilityKind::Triggered(t) => t.is_mana_ability,
            _ => false,
        }
    }
    /// Whether this is a mana ability for "with a mana ability" (CR 605.1a-b): an
    /// activated mana ability, or a triggered one (recognized from its trigger and body,
    /// since the compiled flag may only be set when it triggers).
    pub fn counts_as_mana_ability(&self) -> bool {
        match &self.kind {
            AbilityKind::Triggered(t) => {
                t.is_mana_ability || is_triggered_mana_ability(&t.trigger, &t.body)
            }
            _ => self.is_mana_ability(),
        }
    }
}

pub type Ability = Arc<AbilityDef>;

#[derive(Clone, Debug, Serialize, Deserialize)]
pub enum AbilityKind {
    /// The effect text of an instant or sorcery (CR 113.3a).
    Spell(SpellAbility),
    Activated(ActivatedAbility),
    Triggered(TriggeredAbility),
    Static(StaticAbility),
    Keyword(Keyword),
    /// Text the compiler could not understand. Its presence marks a card as only
    /// partially supported; it has no game effect.
    Unsupported(String),
}

/// What gets put on the stack: targets + effect, or a set of modes (CR 700.2).
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Body {
    pub targets: Vec<TargetSpec>,
    pub effect: Effect,
    pub modal: Option<Modal>,
}

impl Body {
    pub fn simple(targets: Vec<TargetSpec>, effect: Effect) -> Body {
        Body {
            targets,
            effect,
            modal: None,
        }
    }
    pub fn effect(effect: Effect) -> Body {
        Body {
            targets: vec![],
            effect,
            modal: None,
        }
    }
}

/// Modal spells and abilities (CR 700.2).
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Modal {
    pub min: Value,
    pub max: Value,
    /// "You may choose the same mode more than once" (CR 700.2d).
    pub allow_repeat: bool,
    pub modes: Vec<Mode>,
    /// Escalate / spree / "choose one that hasn't been chosen" bookkeeping is handled by
    /// the engine based on these flags.
    pub per_mode_cost: bool,
    /// Modes chosen by an opponent (CR 700.2e) or at random.
    pub chooser: ModeChooser,
    /// "Each mode must target a different player": no player is the target of two of
    /// the chosen modes (see `mode_players.rs`).
    #[serde(default)]
    pub different_players: bool,
    /// "You may choose two": the controller chooses that many modes or none (a triggered
    /// ability with no mode chosen is removed from the stack, CR 700.2b).
    #[serde(default)]
    pub optional: bool,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub enum ModeChooser {
    #[default]
    Controller,
    Opponent,
    Random,
    /// "choose one at random. If [condition], you choose one instead." (Typhoid Mary,
    /// Fractured): at random unless the condition holds as the modes are chosen (CR
    /// 700.2b), in which case the controller chooses.
    RandomUnless(Box<Condition>),
    /// The controller chooses modes whose total number of pawprint symbols is at most this
    /// many ("Choose up to five {P} worth of modes", CR 107.18, 700.2i).
    Pawprints(u32),
    /// The controller chooses among the modes that haven't been chosen before for this
    /// object's ability ("choose one that hasn't been chosen"), or that haven't been chosen
    /// this turn: see `modal_history`.
    Unchosen {
        this_turn: bool,
    },
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Mode {
    pub text: String,
    pub targets: Vec<TargetSpec>,
    pub effect: Effect,
    /// Spree / tiered additional cost for choosing this mode.
    pub cost: Option<Cost>,
}

impl Mode {
    /// The number of pawprint symbols ({P}) listed for this mode (CR 107.18, 700.2i):
    /// they indicate the mode and aren't a cost.
    pub fn pawprints(&self) -> u32 {
        let head = self.text.split('—').next().unwrap_or("");
        head.matches("{P}").count() as u32
    }
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct SpellAbility {
    pub body: Body,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ActivatedAbility {
    pub cost: Cost,
    pub body: Body,
    pub timing: ActivationTiming,
    /// Mana abilities (CR 605) don't use the stack.
    pub is_mana_ability: bool,
    /// Loyalty abilities (CR 606).
    pub is_loyalty: bool,
    /// "Activate only once each turn" and similar.
    pub max_per_turn: Option<u32>,
    /// Extra condition ("Activate only if you control an artifact").
    pub condition: Option<Condition>,
    /// Zone the ability functions from (battlefield by default; hand for cycling etc.).
    pub zone: FunctionZone,
    /// "Any player may activate this ability."
    pub any_player: bool,
    /// "Only your opponents may activate this ability" (CR 602.2): an opponent of the
    /// source's controller may activate it, and its controller can't.
    #[serde(default)]
    pub only_opponents: bool,
    /// "Only the controller of the enchanted creature may activate this ability." (CR
    /// 602.2): the players who may activate it (relative to the source and its
    /// controller), instead of its controller.
    #[serde(default)]
    pub activator: Option<PlayerFilter>,
    /// "Activate only once": how many times the ability may be activated over the
    /// object's existence (CR 400.7: a new object can activate it again).
    #[serde(default)]
    pub max_total: Option<u32>,
    /// "This ability costs {1} less to activate for each ...": changes to this ability's
    /// own total cost (CR 602.2b, 601.2f; see `activation_costs.rs`).
    #[serde(default)]
    pub own_cost_changes: Vec<OwnCostChange>,
    /// "This ability can't be copied." (Gogo, Master of Mimicry): an instruction that
    /// functions while the ability is on the stack (CR 113.6g, 707.10).
    #[serde(default)]
    pub cant_be_copied: bool,
    /// Mana types that may be spent as though they were mana of any color to activate
    /// this ability (empty: any), an activation instruction an effect gave it with the
    /// ability (CR 113.10a, 609.4b; see [`GainedTerms`]).
    #[serde(default)]
    pub spend_as_any_color: Option<Vec<crate::mana::ManaType>>,
    /// "Activate no more times each turn than the number of snow Swamps you control."
    /// (Withering Wisps; CR 602.5b): a limit per turn given by a value, evaluated each time
    /// a player attempts to activate the ability (its rulings).
    #[serde(default)]
    pub max_per_turn_value: Option<Value>,
}

/// A change an activated ability makes to its own total cost, applying while its condition
/// holds ("This ability costs {2} less to activate if you control a legendary creature").
/// Values and conditions are evaluated with the ability's targets once they're chosen.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct OwnCostChange {
    pub change: CostChange,
    pub condition: Option<Condition>,
}

impl ActivatedAbility {
    pub fn new(cost: Cost, body: Body) -> Self {
        ActivatedAbility {
            cost,
            body,
            timing: ActivationTiming::Instant,
            is_mana_ability: false,
            is_loyalty: false,
            max_per_turn: None,
            condition: None,
            zone: FunctionZone::Battlefield,
            any_player: false,
            only_opponents: false,
            activator: None,
            max_total: None,
            own_cost_changes: Vec::new(),
            cant_be_copied: false,
            spend_as_any_color: None,
            max_per_turn_value: None,
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum ActivationTiming {
    #[default]
    Instant,
    /// "Activate only as a sorcery" (CR 602.5d).
    Sorcery,
    /// "Activate only during your upkeep" etc.
    YourUpkeep,
    /// "Activate only during combat".
    Combat,
    /// "Activate only before blockers are declared" (CR 506.8).
    BeforeBlockers,
    YourTurn,
    OpponentsTurn,
    /// Other combat timing windows: "Activate only before attackers are declared",
    /// "only during combat after blockers are declared", ... (CR 506.8, 506.8g).
    CombatWindow(CombatTiming),
    /// "Activate only as an instant" (CR 602.5e): only while the player has priority and
    /// no spell or ability is being cast, activated or paid for, so a mana ability with it
    /// can't be activated in the middle of a payment (as CR 605.3a would otherwise allow).
    AsInstant,
}

/// Where an ability functions (CR 113.6).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum FunctionZone {
    #[default]
    Battlefield,
    Hand,
    Graveyard,
    Exile,
    Library,
    Stack,
    Command,
    /// Functions in every zone (e.g. characteristic-defining abilities, CR 604.3).
    Anywhere,
    /// Functions in its owner's graveyard and in exile ("Return ~ from your graveyard or
    /// from exile to the battlefield", CR 113.6m).
    GraveyardOrExile,
    /// Functions on the battlefield and in the command zone ("This ability triggers only if ~
    /// is in the command zone or on the battlefield", CR 113.6b).
    BattlefieldOrCommand,
    /// Functions everywhere except the given zone, even outside the game (an ability that
    /// states which zones it doesn't function in, CR 113.6c).
    AnywhereExcept(ZoneKind),
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct TriggeredAbility {
    pub trigger: TriggerCond,
    /// Intervening "if" clause (CR 603.4): checked on trigger and on resolution.
    pub intervening_if: Option<Condition>,
    pub body: Body,
    /// "This ability triggers only once each turn."
    pub once_per_turn: bool,
    /// Triggered mana abilities (CR 605.1b) resolve immediately.
    pub is_mana_ability: bool,
    pub zone: FunctionZone,
    /// "This ability can't be countered." — an instruction that functions while the
    /// ability is on the stack (CR 603.1a).
    #[serde(default)]
    pub cant_be_countered: bool,
    /// "[...] Do this only once each turn.": the ability triggers only if its source's
    /// controller hasn't taken the optional action this turn (CR 603.2h).
    #[serde(default)]
    pub do_once_per_turn: bool,
    /// "This ability triggers only once." / "This ability triggers only twice each turn."
    /// (see `trigger_limits.rs`).
    #[serde(default)]
    pub limit: Option<TriggerLimit>,
}

/// How many times a triggered ability may trigger ([`TriggeredAbility::limit`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum TriggerLimit {
    /// "This ability triggers only once.": once for as long as its source is the same
    /// object (CR 400.7; Acrobatic Cheerleader's rulings).
    Once,
    /// "This ability triggers only twice each turn.": that many times each turn.
    PerTurn(u32),
}

/// Whether a triggered ability with this trigger and body is a mana ability (CR 605.1b):
/// it triggers from resolving a mana ability ("is tapped for mana") or from mana being added
/// to a mana pool, has no targets, and could add mana.
pub fn is_triggered_mana_ability(trigger: &TriggerCond, body: &Body) -> bool {
    fn from_mana_ability(t: &TriggerCond) -> bool {
        match t {
            TriggerCond::TappedForMana { .. } | TriggerCond::TappedForManaOfType { .. } => true,
            // "Whenever a land's ability causes you to add one or more mana of the chosen
            // color" (Caged Sun): triggers from mana being added to a player's mana pool.
            TriggerCond::Custom(n) if crate::kw::mana_ability_added::is_mana_ability_trigger(n) => {
                true
            }
            TriggerCond::ThisTurn(t)
            | TriggerCond::UntilYourNextTurn(t)
            | TriggerCond::ForRestOfGame(t)
            | TriggerCond::ThisCombat(t)
            | TriggerCond::ForAsLongAs(t, _)
            | TriggerCond::Where { trigger: t, .. } => from_mana_ability(t),
            _ => false,
        }
    }
    // CR 605.1b: unlike an activated mana ability (CR 605.1a), a triggered mana ability
    // may also move cards to or from a library ("add {G} and draw a card").
    fn could_add_mana(e: &Effect) -> bool {
        match e {
            Effect::AddMana { .. } => true,
            Effect::Seq(v) => v.iter().any(could_add_mana),
            Effect::Repeat { effect, .. } => could_add_mana(effect),
            Effect::ChooseOne { options, .. } => options.iter().all(|(_, e)| could_add_mana(e)),
            // "its controller may add an additional {U}" (Snowfall): optional mana, or
            // mana depending on a condition ("If that Island is snow, ... instead").
            Effect::May { effect, .. } => could_add_mana(effect),
            Effect::PersistentMana(effect) | Effect::CombatMana(effect) => could_add_mana(effect),
            Effect::If {
                then, otherwise, ..
            } => could_add_mana(then) || could_add_mana(otherwise),
            _ => false,
        }
    }
    from_mana_ability(trigger)
        && body.targets.is_empty()
        && body.modal.is_none()
        && could_add_mana(&body.effect)
}

impl TriggeredAbility {
    pub fn new(trigger: TriggerCond, body: Body) -> Self {
        TriggeredAbility {
            trigger,
            intervening_if: None,
            body,
            once_per_turn: false,
            is_mana_ability: false,
            zone: FunctionZone::Battlefield,
            cant_be_countered: false,
            do_once_per_turn: false,
            limit: None,
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct StaticAbility {
    /// "As long as ..." condition.
    pub condition: Option<Condition>,
    pub effect: StaticEffect,
    pub zone: FunctionZone,
    /// Characteristic-defining abilities apply first within their layer and in all zones
    /// (CR 604.3, 613.3).
    pub is_cda: bool,
    /// "[Spells] you cast gain [ability] as you cast them" (Zinnia, Valley's Voice;
    /// Ashling, the Limitless): a one-shot effect applied as the spell is put on the stack
    /// (CR 610.5, 601.2a), which the spell keeps even if this ability stops applying
    /// while it's cast. "[Spells] you cast have [ability]" (false) is a continuous effect
    /// that applies only while its source still applies to the spell (CR 611.3a-b).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub as_cast: bool,
    /// "If ~ leaves the battlefield, this effect continues until end of turn" (Titania's
    /// Song): as the source leaves the battlefield, its continuous effect goes on for this
    /// long for the objects it was affecting (see `kw/lingering_statics.rs`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub lingers: Option<Duration>,
}

impl StaticAbility {
    pub fn new(effect: StaticEffect) -> Self {
        StaticAbility {
            condition: None,
            effect,
            zone: FunctionZone::Battlefield,
            is_cda: false,
            as_cast: false,
            lingers: None,
        }
    }
}

// ---------------------------------------------------------------------------
// Costs (CR 118)
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Cost {
    pub mana: Option<ManaCost>,
    pub parts: Vec<CostPart>,
}

impl Cost {
    pub fn free() -> Cost {
        Cost::default()
    }
    pub fn mana(m: ManaCost) -> Cost {
        Cost {
            mana: Some(m),
            parts: vec![],
        }
    }
    pub fn tap() -> Cost {
        Cost {
            mana: None,
            parts: vec![CostPart::Tap],
        }
    }
    pub fn with(mut self, p: CostPart) -> Cost {
        self.parts.push(p);
        self
    }
    pub fn has_tap(&self) -> bool {
        self.parts.iter().any(|p| matches!(p, CostPart::Tap))
    }
    /// Whether the cost includes the untap symbol {Q} (CR 107.6).
    pub fn has_untap(&self) -> bool {
        self.parts.iter().any(|p| matches!(p, CostPart::Untap))
    }
    pub fn is_free(&self) -> bool {
        self.mana.as_ref().is_none_or(|m| m.is_zero()) && self.parts.is_empty()
    }
    pub fn loyalty(&self) -> Option<i32> {
        self.parts.iter().find_map(|p| {
            if let CostPart::Loyalty(n) = p {
                Some(*n)
            } else {
                None
            }
        })
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub enum CostPart {
    /// {T}
    Tap,
    /// {Q}
    Untap,
    PayLife(Value),
    /// Loyalty cost: +N or −N loyalty counters (CR 606).
    Loyalty(i32),
    SacrificeSelf,
    Sacrifice {
        filter: Filter,
        count: Value,
    },
    DiscardSelf,
    Discard {
        filter: Filter,
        count: Value,
        random: bool,
    },
    DiscardHand,
    ExileSelf,
    /// Exile cards from a zone (e.g. "Exile a card from your graveyard").
    Exile {
        filter: Filter,
        zone: ZoneKind,
        count: Value,
    },
    ReturnToHand {
        filter: Filter,
        count: Value,
    },
    ReturnSelfToHand,
    RemoveCounters {
        kind: CounterKind,
        count: Value,
    },
    /// "Remove X +1/+1 counters from among creatures you control" etc.
    RemoveCountersFromAmong {
        kind: Option<CounterKind>,
        filter: Filter,
        count: Value,
    },
    AddCounters {
        kind: CounterKind,
        count: Value,
    },
    /// "Tap an untapped creature you control".
    TapUntapped {
        filter: Filter,
        count: Value,
    },
    /// "Tap any number of [untapped creatures you control] with total power N or greater"
    /// (crew, CR 702.122a). `keyword` is the ability the creatures are tapped for: effects
    /// may change which creatures can be tapped for it and how much power they count
    /// ("can't crew Vehicles", "crews Vehicles as though its power were 2 greater"; see
    /// `kw/crew.rs`).
    TapTotalPower {
        filter: Filter,
        power: Value,
        keyword: KeywordKind,
    },
    UntapTapped {
        filter: Filter,
        count: Value,
    },
    PayEnergy(Value),
    PayPlayerCounters {
        kind: CounterKind,
        count: Value,
    },
    Mill(Value),
    RevealFromHand {
        filter: Filter,
        count: Value,
    },
    /// "Reveal ~ from your hand": the card with the ability, which functions in its
    /// owner's hand (CR 113.6, 701.20a).
    RevealSelf,
    /// "Remove X counters from an artifact or creature you control": counters (of `kind`,
    /// or of any kinds) all from one permanent the player chooses (CR 118.3).
    RemoveCountersFromOne {
        kind: Option<CounterKind>,
        filter: Filter,
        count: Value,
    },
    ExertSelf,
    /// "Collect evidence N" (CR 701.59).
    CollectEvidence(u32),
    /// "collect evidence X, where X is the total mana value of the permanents ~ targets"
    /// (Urgent Necropsy): N determined after targets are chosen, before costs are paid
    /// (CR 601.2c, 601.2f; its ruling).
    CollectEvidenceOf(Value),
    /// Forage (CR 701.61): exile three cards from your graveyard or sacrifice a Food.
    Forage,
    /// Put a card from hand on top/bottom of library etc.
    PutFromHandOnLibrary {
        filter: Filter,
        count: Value,
        top: bool,
    },
    /// Arbitrary effect performed as a cost (e.g. "Blight 1").
    Effect(Box<Effect>),
    /// "pay its mana cost": the mana cost of the selected object, with X as 0 unless the
    /// object is a spell on the stack (CR 107.3h).
    PayManaCostOf(Box<Sel>),
    /// "pay its mana cost reduced by {2}" (Flash): that mana cost with its generic mana
    /// reduced by the amount (CR 118.7d: a reduction of generic mana reduces only the
    /// generic part).
    PayManaCostOfLess(Box<Sel>, u32),
    /// "[cost] for each [thing]": the cost repeated a number of times determined as it's
    /// paid, with any choices made separately for each repetition, paid all at once or not
    /// at all (cumulative upkeep, CR 702.24a).
    Repeated {
        cost: Box<Cost>,
        times: Value,
    },
    /// "Discard a card or pay {2}": one of these costs, which the player chooses as the
    /// cost is paid among those they can pay (CR 118.3, 601.2h; a ward cost, CR 702.21a).
    OneOf(Vec<Cost>),
    /// "Exile one or more other artifacts you control with total mana value X": `part`
    /// (an exile or sacrifice part, its count ignored) paid with as many objects as the
    /// player chooses as it's paid, at least `min`, together having the relationships its
    /// filter requires (`Filter::Together`; see `cost_sets.rs`).
    AnyNumberOf {
        part: Box<CostPart>,
        min: u32,
    },
    /// "Exile a creature card from your graveyard and pay its mana cost": `part` (exiling
    /// one card) and then the mana cost of the card it exiled, as that card last existed
    /// (X is 0, CR 107.3h; nothing reduces it: it isn't a spell being cast). Only a card
    /// whose mana cost could be paid may be chosen (see `cost_sets.rs`).
    AndPayItsManaCost(Box<CostPart>),
    /// "{X}, where X is [value]" in a cost that isn't a spell's or ability's own (an attack
    /// tax, an alternative cost an effect offers): X generic mana, X defined by the text
    /// (CR 107.3c) and determined as the total cost is (CR 508.1h, 601.2f). The cost still
    /// contains {X}: mana that may be spent only on such costs may pay it (CR 106.6; see
    /// `defined_x_costs.rs`).
    DefinedX(Value),
    /// Between two parts that are one instruction: "Sacrifice a Swamp and a Forest", "Exile ~
    /// and two other cards named ~ from your graveyard". What it does to all of them happens
    /// at the same time (CR 118.1, 608.2f), where a cost's other parts are paid one after
    /// another (CR 601.2h; see `cost_order::instructions`). It costs nothing itself.
    And,
}

// ---------------------------------------------------------------------------
// Zones
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub enum ZoneKind {
    Library,
    Hand,
    Battlefield,
    Graveyard,
    Stack,
    Exile,
    Command,
    Ante,
    /// Outside the game (sideboard, CR 400.11).
    Outside,
}

/// A search (CR 701.23): "[who] search(es) [whose] [zones] for [parts][, reveal
/// them][, put them DESTS][, then shuffle]".
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct SearchSpec {
    /// The searching player(s) ("each opponent may search": a variable).
    pub who: PlayerRef,
    /// Whose zones are searched, evaluated for each searcher (`Iterated` = their own).
    pub whose: PlayerRef,
    /// The zones searched (library, graveyard, hand).
    pub zones: Vec<ZoneKind>,
    /// "and/or": the searcher chooses which of the zones to search.
    pub zones_optional: bool,
    /// The cards searched for: each part is found separately ("a Forest card and a
    /// Plains card"); a card is found for at most one part.
    pub parts: Vec<SearchPart>,
    /// "with different names" (CR 201.2).
    pub distinct_names: bool,
    /// The searcher may decline to search ("you may search").
    pub optional: bool,
    pub reveal: bool,
    /// Where the found cards go, in order: each takes its count of the found cards (as
    /// many as possible), the last (count `None`) the rest. Empty: they stay where they
    /// are (a later instruction refers to them).
    pub dests: Vec<SearchDest>,
    pub shuffle: SearchShuffle,
    /// The count is how many times the instruction to search is given ("For each player who
    /// ..., search your library for a card"), which is one search (CR 701.23h): given no
    /// times, nobody searches, though "then shuffle" shuffles the library all the same. (A
    /// search for "up to X" cards is made even if X is 0.)
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub for_each: bool,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct SearchPart {
    pub filter: Filter,
    pub count: Value,
    /// "up to N", "any number of": the searcher may find fewer.
    pub up_to: bool,
    /// "all cards with that name": every matching card in a public zone is found.
    #[serde(default)]
    pub all: bool,
    /// "exactly N": the searcher finds N cards or none, and none if N can't be found
    /// together (register `exactly-n-cards-are-n-or-none`).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub exactly: bool,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct SearchDest {
    /// How many of the found cards go here (`None`: the rest).
    pub count: Option<Value>,
    pub to: Destination,
    /// "put it into your hand or graveyard", "onto the battlefield or into your hand":
    /// other places the searcher may put these cards instead, chosen as they're put.
    #[serde(default)]
    pub or: Vec<Destination>,
    /// A separate instruction: the cards of the destinations before it are put there first
    /// ("Put one of them onto the battlefield .... Put two of them ...", CR 608.2c). The
    /// others move at the same time ("put one onto the battlefield tapped and the other into
    /// your hand").
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub then: bool,
}

/// When a searched library is shuffled.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum SearchShuffle {
    #[default]
    No,
    /// After the found cards are put where they go ("then shuffle"); "if you search your
    /// library this way, shuffle" is the same: only searched libraries are shuffled.
    After,
    /// "Then shuffle and put that card on top" (CR 701.24b): the library is shuffled
    /// except the found cards, which are then put in their position in it.
    Before,
}

/// Where an effect puts an object.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Destination {
    pub zone: ZoneKind,
    /// For libraries: position from top (0 = top). `None` = bottom when `bottom` is true.
    pub position: LibraryPosition,
    /// Battlefield: enters tapped.
    pub tapped: bool,
    /// Battlefield: under whose control (default: the player the effect has put it there,
    /// its controller, CR 110.2a).
    pub controller: Option<PlayerRef>,
    /// Exile face down.
    pub face_down: bool,
    /// Battlefield: enters attacking.
    pub attacking: bool,
    /// Battlefield: enters transformed (back face up).
    pub transformed: bool,
    /// Battlefield: enters flipped (CR 110.5b): "return it to the battlefield flipped"
    /// (Homura, Human Ascendant). A flip card has its alternative characteristics from the
    /// start (CR 710.2); any other card (the card of a copy of Homura) has its normal ones
    /// and the flipped status (register `put-onto-the-battlefield-flipped-any-card`).
    #[serde(default)]
    pub flipped: bool,
    /// Counters it enters with.
    pub with_counters: Vec<(CounterKind, Value)>,
    /// "With the noted number and kind of counters on it": each object enters with the
    /// counters the ability noted for it (`Effect::Custom` of `kw/noted_counters.rs`,
    /// CR 607.2e), as part of the move (CR 122.6).
    #[serde(default)]
    pub noted_counters: bool,
    /// Battlefield: "that permanent is [characteristic]" — a continuous effect of the
    /// resolving spell or ability that applies as it enters (CR 611.2e).
    #[serde(default)]
    pub with_mods: Vec<Modification>,
    /// "If it's a creature, it's ...": `with_mods` only for a permanent that matches this as
    /// it enters (Lim-Dûl the Necromancer).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub with_mods_if: Option<Filter>,
    /// Battlefield: "put onto the battlefield attached to [object or player]" (CR 301.5e,
    /// 303.4f–i).
    #[serde(default)]
    pub attached_to: Option<Sel>,
    /// Library: a choice between positions ("your choice of the top or bottom of its
    /// owner's library"), made by the controller of the effect as the object moves; empty
    /// for the single `position`.
    #[serde(default)]
    pub position_choice: Vec<LibraryPosition>,
    /// Library: "in any order" — the player the text instructs to put the cards there
    /// arranges those put into the same position at the same time, whoever owns them
    /// (Misinformation's ruling; the card's instruction overrides CR 401.4's owner, CR
    /// 101.1). `None`: their owner arranges them (CR 401.4).
    #[serde(default)]
    pub arranged_by: Option<PlayerRef>,
    /// Library, shuffled in by a replacement effect: the text names the library's owner as
    /// the player who shuffles it ("their owners shuffle them into their libraries
    /// instead"), rather than leave it to the effect's controller ("shuffle it into its
    /// owner's library instead"; register `shuffle-instead-shuffled-by-the-owner`).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub owner_shuffles: bool,
}

impl Destination {
    pub fn zone(zone: ZoneKind) -> Destination {
        Destination {
            zone,
            position: LibraryPosition::Top,
            tapped: false,
            controller: None,
            face_down: false,
            attacking: false,
            transformed: false,
            flipped: false,
            with_counters: vec![],
            noted_counters: false,
            with_mods: vec![],
            with_mods_if: None,
            attached_to: None,
            position_choice: vec![],
            arranged_by: None,
            owner_shuffles: false,
        }
    }
    pub fn battlefield() -> Destination {
        Destination::zone(ZoneKind::Battlefield)
    }
    pub fn under_your_control(mut self) -> Destination {
        self.controller = Some(PlayerRef::You);
        self
    }
    pub fn tapped(mut self) -> Destination {
        self.tapped = true;
        self
    }
    pub fn library_top() -> Destination {
        Destination::zone(ZoneKind::Library)
    }
    pub fn library_bottom() -> Destination {
        let mut d = Destination::zone(ZoneKind::Library);
        d.position = LibraryPosition::Bottom;
        d
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum LibraryPosition {
    Top,
    Bottom,
    /// On the bottom, several cards in a random order (a single card: the bottom).
    BottomRandom,
    /// Nth from the top (0-based).
    FromTop(u32),
    /// Shuffle into.
    Shuffled,
}

// ---------------------------------------------------------------------------
// Targets (CR 115)
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct TargetSpec {
    pub what: TargetKind,
    /// The fewest targets that must be chosen. Like `max`, it's evaluated as targets are
    /// chosen, after X and the number of times the spell is kicked are announced
    /// (CR 601.2b, 601.2c): "X target creatures" has exactly X targets (`min` and `max`
    /// both X), never more than `max`.
    pub min: Value,
    pub max: Value,
    /// Each target in this slot must be different from targets in these other slots
    /// ("another target creature").
    pub distinct_from: Vec<u8>,
    /// "Divide N damage among any number of targets" (CR 601.2d).
    pub divide: Option<Value>,
    /// With `divide`: "distribute up to N counters": the amount divided is chosen too,
    /// from the number of targets up to N.
    #[serde(default)]
    pub divide_up_to: bool,
    /// Targets chosen by an opponent (CR 601.7).
    pub chosen_by_opponent: bool,
    /// Human-readable description ("target creature you control").
    pub text: String,
    /// The target is required only if this condition holds as targets are chosen, e.g.
    /// only if a kicker cost was paid (CR 601.2c).
    #[serde(default)]
    pub condition: Option<Condition>,
    /// A requirement on the targets chosen for this instance of the word "target" taken
    /// together ("two target cards from a single graveyard", "two target creatures that
    /// share a creature type"); see `target_groups.rs`.
    #[serde(default)]
    pub together: Option<TargetGroup>,
    /// A relationship the targets of this instance of the word "target" must have with
    /// those of an earlier one, slot `.0` ("move a counter from target creature onto
    /// another target creature with the same controller"); see `target_groups.rs`.
    #[serde(default)]
    pub related_to: Option<(u8, TargetGroup)>,
    /// "For each opponent, ... up to one target creature that player controls": this
    /// instance of the word "target" is chosen once for each player in the game this
    /// filter matches, `min` to `max` targets for each, where the object filter's
    /// `PlayerRel::Iterated` is that player. With a `min` of 0 ("up to one") a player
    /// with no legal choice gets no target; a required target that one of those players
    /// can't get leaves the spell or ability without its required targets (CR 601.2c,
    /// 603.3d). On resolution each target must still match for the player it was chosen
    /// for. See `per_player_targets.rs`.
    #[serde(default)]
    pub per_player: Option<PlayerFilter>,
    /// "target ... chosen at random": nobody chooses; the targets are chosen at random
    /// among the legal ones as the spell or ability is put on the stack (see
    /// `patterns::choice_grammar_random`).
    #[serde(default)]
    pub random: bool,
    /// "target ... of their choice": another player chooses this target (the player the
    /// phrase names, e.g. the player whose upkeep it is), not the controller (CR 601.2c).
    #[serde(default)]
    pub chosen_by: Option<PlayerRef>,
}

/// A relationship the targets of one instance of the word "target" must have with each
/// other, both as they're chosen (CR 601.2c) and as the spell or ability resolves
/// (CR 608.2b).
#[derive(Clone, Debug, Serialize, Deserialize)]
pub enum TargetGroup {
    /// All have the same owner: cards "from a single graveyard", or "two target cards
    /// from an opponent's graveyard" (one opponent's graveyard).
    SameOwner,
    /// All are controlled by the same player ("two target creatures a single player
    /// controls").
    SameController,
    /// There's a creature type all of them have.
    ShareCreatureType,
    /// There's a card type all of them have.
    ShareCardType,
    /// There's one of these card types all of them have ("another target permanent that
    /// shares one of those types with it", the types the first target was described by).
    ShareCardTypeAmong(Vec<CardType>),
    /// There's a permanent type (artifact, battle, creature, enchantment, land,
    /// planeswalker) all of them have.
    SharePermanentType,
    /// There's a land type all of them have ("two basic land cards that share a land
    /// type", CR 205.3i).
    ShareLandType,
    /// No two of them have a creature type in common ("that share no creature types").
    ShareNoCreatureType,
    /// No two of them are controlled by the same player ("with different controllers",
    /// "up to two target artifacts controlled by different players").
    DifferentControllers,
    /// No two of them have the same name ("with different names", CR 201.2).
    DifferentNames,
    /// No two of them have the same mana value ("with different mana values").
    DifferentManaValues,
    /// No two of them have the same power ("with different powers").
    DifferentPowers,
    /// All have the same toughness ("with equal toughness").
    EqualToughness,
    /// Each stands for a different card type it has ("for each card type, ... a card of
    /// that type"): an object with several card types counts as any one of them.
    OnePerCardType,
    /// Their total of a value is at most the value ("with total mana value 6 or less",
    /// "with total mana value X or less", "with total power 10 or less").
    TotalAtMost(TotalStat, Box<Value>),
    /// All have a name in common ("two nonland cards with the same name", CR 201.2a).
    SameName,
    /// There's a color all of them have ("two cards from your hand that share a color",
    /// CR 105.2).
    ShareColor,
    /// Their total of a value is at least the value ("with total mana value 8 or
    /// greater", "with total power 10 or greater"). Unlike the other relationships, a part
    /// of such a group needn't have it.
    TotalAtLeast(TotalStat, Box<Value>),
    /// There are at least this many card types among them ("with four or more card types
    /// among them", CR 205.2a). A part of such a group needn't have it.
    CardTypesAmong(Box<Value>),
    /// There are at least this many mana symbols of the color among their mana costs
    /// ("with fifteen or more black mana symbols among their mana costs": hybrid and
    /// Phyrexian symbols of the color count, CR 107.4a, 107.4e). A part of such a group
    /// needn't have it.
    ManaSymbolsAmong(Color, Box<Value>),
    /// Their total of a value is exactly the value ("one or more other artifacts you
    /// control with total mana value X", X announced for the cost, CR 107.3a).
    TotalExactly(TotalStat, Box<Value>),
}

/// A step of a dig: cards looked at, revealed, milled or exiled from the top of a library
/// ([`vars::DUG`]), then chosen among and distributed ("You may put a creature card and/or
/// a land card from among them into your hand. Put the rest into your graveyard.").
#[derive(Clone, Debug, Serialize, Deserialize)]
pub enum DigStep {
    /// "[Chooser] [may] put/reveal [count] [filter] from among [from] [destination]":
    /// cards of `from` still where they were are chosen and put `to` (left where they are
    /// when `to` is the "in place" library position `FromTop(0)`). The chosen cards are
    /// stored in [`vars::DUG_CHOSEN`]; the objects they became in `vars::IT`.
    Take {
        from: Sel,
        chooser: PlayerRef,
        filter: Filter,
        /// An "and/or" list of descriptions ("a creature card and/or a land card"): each
        /// card chosen stands for a different one of them (`filter` is any of them).
        each_of: Vec<Filter>,
        /// How many; `None`: all the matching cards, without a choice.
        count: Option<Value>,
        up_to: bool,
        /// Not all of an "and/or" list have to be chosen, but at least one ("Choose a creature
        /// card and/or a land card from among them").
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        one_or_more: bool,
        /// Chosen at random ("a random creature card from among them").
        random: bool,
        /// The chosen cards are revealed (CR 701.20a).
        reveal: bool,
        to: Destination,
    },
    /// "Put the rest [destination]": the cards of `from` still where they were.
    Rest { from: Sel, to: Destination },
    /// "Reveal (exile) cards from the top of [player]'s library until [they] reveal
    /// (exile) [count] [filter] cards" (CR 701.20a): the revealed cards are stored in
    /// [`vars::DUG`], those matching in [`vars::DUG_FOUND`] and `vars::IT`.
    Until {
        who: PlayerRef,
        filter: Filter,
        count: Value,
        exile: bool,
        /// "until they have exiled cards with total mana value 4 or greater": the cards
        /// matching `filter` are counted by this stat (a running total) instead of one
        /// each.
        #[serde(default)]
        total: Option<TotalStat>,
        /// "until an artifact card or X cards are revealed, whichever comes first": at most
        /// this many cards are revealed.
        #[serde(default)]
        cap: Option<Value>,
    },
}

/// What [`TargetGroup::TotalAtMost`] adds up.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum TotalStat {
    ManaValue,
    Power,
    Toughness,
    /// Power plus toughness.
    PowerAndToughness,
}

impl TargetSpec {
    pub fn one(what: TargetKind, text: impl Into<String>) -> TargetSpec {
        TargetSpec {
            what,
            min: Value::Const(1),
            max: Value::Const(1),
            distinct_from: vec![],
            divide: None,
            divide_up_to: false,
            chosen_by_opponent: false,
            text: text.into(),
            condition: None,
            together: None,
            related_to: None,
            per_player: None,
            random: false,
            chosen_by: None,
        }
    }
    pub fn up_to(n: i32, what: TargetKind, text: impl Into<String>) -> TargetSpec {
        TargetSpec {
            min: Value::Const(0),
            max: Value::Const(n),
            ..TargetSpec::one(what, text)
        }
    }
    pub fn object(filter: Filter, text: impl Into<String>) -> TargetSpec {
        TargetSpec::one(TargetKind::Object(filter), text)
    }
    pub fn player(filter: PlayerFilter, text: impl Into<String>) -> TargetSpec {
        TargetSpec::one(TargetKind::Player(filter), text)
    }
    pub fn any_target() -> TargetSpec {
        TargetSpec::one(TargetKind::AnyTarget, "any target")
    }
    /// `min` when it's a fixed number (most target phrases: "target", "up to two").
    pub fn fixed_min(&self) -> Option<i32> {
        match self.min {
            Value::Const(n) => Some(n),
            _ => None,
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub enum TargetKind {
    /// A permanent, card, or spell matching the filter (the filter should include its
    /// zone; the default zone for objects is the battlefield).
    Object(Filter),
    Player(PlayerFilter),
    /// "any target": creature, player, planeswalker, or battle (CR 115.4).
    AnyTarget,
    /// Object or player: `(object filter, player filter)`.
    ObjectOrPlayer(Filter, PlayerFilter),
    /// A spell on the stack.
    Spell(Filter),
    /// An activated or triggered ability on the stack.
    Ability(Filter),
    /// A spell or ability on the stack.
    SpellOrAbility(Filter),
}

// ---------------------------------------------------------------------------
// Selections, players, filters
// ---------------------------------------------------------------------------

/// A variable slot used to remember objects/players/numbers during resolution
/// ("exile target creature. Its controller creates a token" — "its" refers to the
/// exiled creature's last known information).
pub type Var = u16;

/// Well-known variables.
/// The link shared by a pregame choice and the characteristic-defining ability that refers
/// to it (CR 607.2p). Choices made for it are kept as the card changes zones.
pub const PREGAME_LINK: u16 = 0x7fff;

pub mod vars {
    use super::Var;
    /// Objects affected by the most recent effect ("it", "those cards", "the exiled card").
    pub const IT: Var = 0;
    /// Objects created by the most recent effect (tokens).
    pub const CREATED: Var = 1;
    /// Cards drawn/revealed/looked at.
    pub const REVEALED: Var = 2;
    /// Objects dealt damage by the most recent damage effect ("a creature dealt damage
    /// this way").
    pub const DAMAGED: Var = 3;
    /// Permanents sacrificed to pay the cost of the resolving spell or ability, or by an
    /// earlier instruction of it ("the sacrificed creature", last known information).
    pub const SACRIFICED: Var = 9;
    /// Those of the permanents the next [`super::Effect::Destroy`] destroys that can't be
    /// regenerated, if that isn't all or none of them ("Destroy all lands or all creatures.
    /// Creatures destroyed this way can't be regenerated.", CR 701.19c).
    pub const NOT_REGENERATED: Var = USER + 3350;
    /// Permanents the most recent tap instruction tapped ("the number of creatures tapped
    /// this way"): not those that were already tapped.
    pub const TAPPED: Var = USER + 3066;
    /// The attacking creature "for each of those creatures, its controller may pay ..."
    /// is about (`oracle/patterns/combat_procedures.rs`).
    pub const EACH_ATTACKER: Var = USER + 60100;
    /// The player or planeswalker chosen by [`super::Effect::ChooseAttackedBy`].
    pub const CHOSEN_ATTACKED: Var = USER + 60101;
    /// The amount of mana the latest [`super::Effect::LoseUnspentMana`] took ("the amount of
    /// mana that player lost this way"; a number).
    pub const MANA_LOST: Var = USER + 60102;
    /// Permanents the most recent "turn ... face down" instruction turned face down: not
    /// those that already were face down or couldn't be (CR 708.2b, 712.13).
    pub const TURNED_FACE_DOWN: Var = USER + 7088;
    /// First user-defined variable.
    pub const USER: Var = 10;
    /// The cards the most recent dig looked at, revealed, milled or exiled from the top
    /// of a library ("from among them", "the rest", see [`super::DigStep`]).
    pub const DUG: Var = USER + 9201;
    /// The cards a "reveal cards until you reveal N [kind] cards" found ("those land
    /// cards", [`super::DigStep::Until`]).
    pub const DUG_FOUND: Var = USER + 9202;
    /// The cards the most recent [`super::DigStep::Take`] chose, before they moved ("the
    /// revealed cards", "the chosen cards").
    pub const DUG_CHOSEN: Var = USER + 9203;
    /// The cards of [`DUG`] the dig's selections took so far (cards rearranged within a
    /// library stay the same objects, so they're told apart from "the rest" this way).
    pub const DUG_TAKEN: Var = USER + 9204;
    /// The object a static ability's continuous effect is being applied to, while its
    /// values are evaluated ("each creature you control gets +1/+1 for each +1/+1 counter
    /// on it"), or a resolving effect's values are determined for (distinct from
    /// [`SACRIFICED`], which the same effect may use).
    pub const AFFECTED: Var = 8;
    /// The excess damage dealt by the most recent damage effect ("the excess damage dealt
    /// this way", CR 120.10), as a number.
    pub const EXCESS: Var = 7;
    /// The object a [`Filter::ValueCmp`] is testing, or that a [`Value::Extreme`] is
    /// measuring, while its values are evaluated ("with toughness greater than its power",
    /// "the greatest power among creatures you control"; see `relational.rs`).
    pub const TESTED: Var = 6;
    /// Permanents the most recent phase-out instruction phased out, directly or
    /// indirectly (CR 702.26g): "each creature that phased out this way".
    pub const PHASED_OUT: Var = USER + 12_100;
    /// Players dealt damage by the most recent damage effect ("if a player is dealt
    /// damage this way", "the number of opponents dealt damage this way").
    pub const DAMAGED_PLAYERS: Var = USER + 14_000;
    /// Objects the most recent "becomes"/"gets" instruction (`Effect::Modify`) applied to
    /// ("each artifact that became a creature this way").
    pub const MODIFIED: Var = USER + 14_020;
    /// The object a [`Value::OfChosen`] had the controller choose ("the mana value of a
    /// commander you own on the battlefield or in the command zone"): the first of 16
    /// stores, one for each such value of an ability, by position
    /// (`chosen_object_value::number_and_hoist`).
    pub const CHOSEN_FOR_VALUE: Var = USER + 14_040;
    /// The creatures that fought during this resolution ("a creature that fought this way"):
    /// none if a creature told to fight couldn't (CR 701.14b).
    pub const FOUGHT: Var = USER + 14_600;
}

/// Selects players and/or objects.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub enum Sel {
    /// Nothing.
    None,
    /// The source object of the ability (the permanent itself, "this creature").
    This,
    /// All legal targets chosen in target slot N.
    Target(u8),
    /// All targets across all slots.
    AllTargets,
    /// Objects/players stored in a variable.
    Var(Var),
    /// The object the triggering event was about ("that creature", "it"). For zone
    /// changes, the object in its new zone.
    TriggerObject,
    /// Last known information of the triggering object (e.g. "its power" in a dies trigger).
    TriggerLki,
    /// The other object involved in the trigger (e.g. the blocker, or the damage source).
    TriggerOtherObject,
    /// The objects of the batch of events that triggered a "one or more" ability
    /// ("Whenever one or more creatures you control attack, they gain indestructible until
    /// end of turn.", CR 603.2c).
    TriggerObjects,
    /// The player from the triggering event ("that player").
    TriggerPlayer,
    /// The permanent or player this object is attached to ("enchanted creature").
    AttachedTo,
    /// The permanents that were attached to the selected objects as those last existed
    /// on the battlefield, each as it last existed then if it has since left (CR 608.2h):
    /// "each Aura you controlled that was attached to it" after it died.
    AttachedAsItLeft(Box<Sel>),
    /// The permanents or players the selected objects are attached to ("the permanent
    /// target Aura is attached to").
    HostOf(Box<Sel>),
    /// Objects attached to the source ("equipment attached to it").
    AttachedToThis,
    /// All objects matching the filter.
    All(Filter),
    /// Players.
    Players(PlayerRef),
    /// Objects chosen at random during resolution ("a card at random from your
    /// graveyard", "a creature an opponent controls chosen at random"): nobody chooses;
    /// each object matching the filter is equally likely (CR 701.9b's random discard
    /// works the same way). Stored in `store` like [`Sel::Choose`].
    AtRandom {
        filter: Filter,
        count: Value,
        store: Option<Var>,
    },
    /// Objects chosen during resolution (not targeted): a player chooses.
    Choose {
        chooser: PlayerRef,
        filter: Filter,
        count: Value,
        up_to: bool,
        store: Option<Var>,
    },
    /// Cards linked to this object by CR 607 ("the exiled cards", "cards exiled with this").
    Linked,
    /// Objects linked to the ability of the object that created this token or put this
    /// permanent onto the battlefield (CR 607.1d): "the card exiled with [that object]".
    CreatorLinked,
    /// Cards the controller exiled before the game began with abilities of cards with this
    /// name ("a card you exiled with cards named [name]", CR 607.2n).
    ExiledWithCardsNamed(SmolStr),
    /// The spell this ability resolves for (for "copy that spell").
    TriggerSpell,
    /// The objects the triggering spell targeted as the ability triggered, those the trigger
    /// condition speaks of ("whenever you cast a spell that targets only a single creature,
    /// create a token that's a copy of that creature", "... that targets one or more creatures,
    /// those creatures gain flying"), each as it last existed if it has since left its zone
    /// (CR 608.2h, 608.2k).
    TriggerSpellTargets,
    /// Union of selections.
    Union(Vec<Sel>),
    /// The top card of a player's graveyard.
    TopOfGraveyard(PlayerRef),
    /// The top N cards of each of the players' libraries ("the top two cards of your
    /// library"), top first.
    TopOfLibrary(PlayerRef, Value),
    /// The bottom N cards of each of the players' libraries ("the bottom card of your
    /// library", CR 401.2), bottom first.
    BottomOfLibrary(PlayerRef, Value),
    /// The objects the linked abilities of the source noted ([`Effect::NoteLinked`],
    /// CR 607.1, 607.2e): "the last chosen card" (Koh, the Face Stealer). An object that
    /// has since changed zones is a new object the note doesn't find (CR 400.7).
    LinkedNoted,
    /// "the card with the noted name" (Magar of the Magic Strings): the card a "note the
    /// name of [card] and put it onto the battlefield" instruction noted, that became the
    /// source, as it last existed where it was noted (CR 707.14; `linked_notes.rs`,
    /// [`crate::linked_notes::NOTED_CARDS`]).
    NotedCard,
    /// The objects the linked abilities of the source noted, as they last existed, even if
    /// they have since changed zones (last known information, CR 608.2h): "~'s power and
    /// toughness are each equal to the number of Forests sacrificed as it entered" (Wood
    /// Elemental; see `oracle::patterns::paper_statics`).
    LinkedNotedLastKnown,
    /// The selected objects that match the filter, each judged as it is now or, if it has
    /// left the zone it was in, as it last existed there (CR 608.2h): "the creatures you
    /// controlled that were destroyed this way", "the creature cards sacrificed this
    /// way".
    Matching(Box<Sel>, Filter),
    /// The selected objects as they last existed before the zone change that made them
    /// new objects (CR 400.7, 608.2h): "the permanent exiled this way" is judged as the
    /// permanent it was, "the spells countered this way" as the spells.
    Before(Box<Sel>),
    /// The objects this turn's events matching the trigger condition were about (each
    /// once), as they were then: "spells you've cast this turn", "permanents you've
    /// sacrificed this turn", "creatures you controlled that dealt combat damage to a
    /// player this turn" (see `kw/value_results.rs`).
    ThisTurn(Box<TriggerCond>),
    /// The objects the events matching the trigger condition during another stretch of the
    /// game were about ("~ and at least two other creatures attacked this combat"), like
    /// [`Sel::ThisTurn`] (see `history_query.rs`).
    EventsDuring(HistoryWindow, Box<TriggerCond>),
    /// The last of the selected objects, in the order the selection gives them (the order
    /// of the events for [`Sel::ThisTurn`]): "the last card you drew this turn" (Jandor's
    /// Ring), "the last red instant or sorcery spell that dealt damage to you this turn"
    /// (Suffocation). Nothing if the selection is empty.
    Last(Box<Sel>),
    /// The cards spliced onto the selected spells as they were cast (CR 702.47a, 702.47c):
    /// "each card with the same name as a card spliced onto that spell" (Minamo's
    /// Meddling). Read from this turn's events (`splice.rs` reports each card spliced and
    /// the spell; a spell is on the stack only within one turn); the cards are revealed,
    /// so they're found wherever they are.
    SplicedOnto(Box<Sel>),
}

/// Where an [`Effect::InTurnOrder`] instruction starts.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum TurnOrderStart {
    /// "starting with you".
    You,
    /// "starting with the next opponent in turn order".
    NextOpponent,
}

/// A direction around the table (CR 101.4: the next player in turn order is usually the
/// one seated to the left; CR 103.1: turn order proceeds clockwise). See `seats.rs`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum SeatSide {
    /// To the left: the direction of turn order.
    #[default]
    Left,
    /// To the right.
    Right,
    /// The direction last chosen for the source ("choose left or right", stored as its
    /// chosen word); undefined if none was chosen.
    Chosen,
}

/// The counter kind standing for the kind chosen by [`Effect::ChooseCounterKind`].
pub const CHOSEN_COUNTER_KIND: &str = "chosen-kind";
/// The counter kind of a [`ReplacementAction::EnterWithCounters`] that stands for each kind
/// of counter on the replacement effect's source ("For each kind of counter on ~, each
/// other Dinosaur you control enters with a counter of that kind on it").
pub const EACH_KIND_ON_SOURCE: &str = "each-kind-on-source";
/// The counter kind of an [`Effect::EnterWithCounters`] of a copy effect
/// ([`Effect::EnterCopyExtra`]) that stands for each kind of counter on the copied
/// permanent, as many of each as it has ("the same number and kinds of counters the copied
/// permanent has on it").
pub const EACH_KIND_ON_COPIED: &str = "each-kind-on-copied";

/// Refers to one or more players.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub enum PlayerRef {
    /// A specific player (locked in at resolution).
    Player(PlayerId),
    /// The controller of the resolving spell/ability, or of the source for statics.
    You,
    /// Each opponent.
    EachOpponent,
    /// Each player.
    EachPlayer,
    /// Each other player (multiplayer-aware "each other player").
    EachOtherPlayer,
    /// Players chosen as targets in slot N.
    Target(u8),
    /// Controller of the object(s) selected.
    ControllerOf(Box<Sel>),
    /// The controller the triggering object (`Sel::TriggerObject`) or the event's other
    /// object (`Sel::TriggerOtherObject`) had as the ability triggered: "that player" /
    /// "that opponent" whose antecedent is the trigger condition's "an opponent"
    /// ("Whenever a creature an opponent controls enters, that player loses 1 life";
    /// "Whenever a source an opponent controls deals damage to you, that player
    /// sacrifices a permanent"), the same player even if the object changes control
    /// before the ability resolves (`that-opponent-fixed-as-it-triggers`). Object-based
    /// wordings ("its controller", "that creature's controller") are `ControllerOf`, read
    /// as the ability resolves (CR 608.2h). Without a recorded controller, as
    /// `ControllerOf`.
    ControllerAsTriggered(Box<Sel>),
    /// Owner of the object(s) selected.
    OwnerOf(Box<Sel>),
    /// The player from the triggering event.
    TriggerPlayer,
    /// The players of the batch of events that triggered a "one or more" ability, each
    /// once (CR 603.2c): "the number of opponents dealt damage this way", "each of those
    /// opponents".
    TriggerPlayers,
    /// The player who put the triggering object onto the battlefield (CR 110.2a: the
    /// player whose spell, ability or action put it there, who may not be its controller):
    /// "Whenever a player puts a Swamp onto the battlefield, ~ deals 3 damage to that
    /// player" (Thelon's Chant). The triggering player if no such player is recorded.
    TriggerMover,
    /// The active player.
    ActivePlayer,
    /// "The attacking player": the active player (CR 506.2). With shared team turns, one
    /// specific attacking player: for an ability of a blocking creature, or one that refers
    /// to a blocking creature, the controller of the attacking creature that blocking
    /// creature is blocking; otherwise (or if that leaves several) the one the ability's
    /// controller chooses (CR 805.10c). See `teams::attacking_player_candidates`.
    AttackingPlayer,
    /// The defending player (CR 508.5).
    DefendingPlayer,
    /// A player chosen during resolution by the controller.
    ChosenPlayer(Var),
    /// Players stored in a variable.
    Var(Var),
    /// Each player matching a filter.
    Each(PlayerFilter),
    /// The owner of the source object.
    Owner,
    /// "that player" in the context of a "for each player" loop.
    Iterated,
    /// The trigger grammar's mark that a trigger condition names no single player ("that
    /// player" and "they" in the body have no antecedent): several events with different
    /// players ("Whenever a source an opponent controls deals damage to you or a permanent
    /// you control"), or an event with none. Only a parser's working value: a compiled
    /// ability containing it isn't understood (`oracle_hardening_referents::has_no_referent`)
    /// and stays unsupported. It names no player.
    NoSinglePlayer,
    /// The opponent chosen by "choose an opponent".
    ChosenOpponent,
    /// The monarch / initiative holder etc.
    Monarch,
    /// The players the linked abilities of the source noted, or that such an ability
    /// still on the stack targets ([`Effect::NoteLinked`], CR 607.1): "When ~ enters,
    /// target player loses 6 life. When ~ leaves the battlefield, that player gains 6
    /// life." (Laquatus's Champion).
    LinkedNoted,
    /// "the player to your left/right", "the next player in the chosen direction"
    /// (`opponent: false`: whoever sits there, teammate or not), "the opponent to your
    /// left" (`opponent: true`: the nearest opponent in that direction). See `seats.rs`.
    Seat {
        of: Box<PlayerRef>,
        side: SeatSide,
        opponent: bool,
    },
}

/// Player predicates, used in targets and filters.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub enum PlayerFilter {
    Any,
    /// Exactly this player.
    Is(PlayerId),
    You,
    Opponent,
    NotYou,
    /// The controller of the source (same as You for most purposes).
    Controller,
    /// A player who was dealt damage this turn, etc.
    DealtDamageThisTurn,
    /// Life comparisons.
    Life(Cmp, Box<Value>),
    /// Hand size comparisons.
    HandSize(Cmp, Box<Value>),
    /// Graveyard size comparisons ("an opponent has eight or more cards in their
    /// graveyard"), counting cards only (CR 108.2b).
    GraveyardSize(Cmp, Box<Value>),
    /// The monarch.
    Monarch,
    /// Controls a number of permanents matching the filter ("controls an Island",
    /// "controls fewer creatures than you").
    Controls(Box<Filter>, Cmp, Box<Value>),
    /// Has a number of counters of a kind ("is poisoned": one or more poison counters,
    /// CR 122.1f).
    Counters(SmolStr, Cmp, Box<Value>),
    /// The defending player.
    Defending,
    /// The active player.
    Active,
    /// A player who attacked with creatures this turn ("target player who attacked this
    /// turn"): only the active player declares attackers (CR 508.1).
    AttackedThisTurn,
    /// A player who cast a spell this turn ("each opponent who cast a spell this turn").
    CastSpellThisTurn,
    /// A player with one or more poison counters (CR 122.1f).
    Poisoned,
    /// CR 508.6: a player who is attacking (controls a creature attacking) a player
    /// matching `other`, or with `past` has attacked one (declared one or more creatures
    /// as attackers attacking them this turn); with `planeswalkers`, attacking a
    /// planeswalker that player controls counts too. With `attacking: false`, the other
    /// way around: a player being attacked (or who was attacked) by a player matching
    /// `other` ("players being attacked", "a player you're attacking"). With `this_combat`,
    /// `past` looks back only at the attackers declared in the current combat phase
    /// ("whenever an opponent attacks, if they attacked you").
    AttackRelation {
        attacking: bool,
        other: Box<PlayerFilter>,
        past: bool,
        planeswalkers: bool,
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        this_combat: bool,
    },
    /// The player who has the initiative (CR 726).
    HasInitiative,
    /// A player who has max speed: their speed is 4 (CR 702.179e).
    MaxSpeed,
    /// In the vote the ability triggered on ("whenever players finish voting", CR
    /// 701.38): a player who voted for a choice you voted for (`true`), or for a choice
    /// you didn't vote for (`false`); a player with several votes can be both (Erestor of
    /// the Council's ruling). See `kwa::vote::voted_like`.
    VotedLikeYou(bool),
    /// A player who chose this word for the source ("players who chose war", "each
    /// opponent who chose silence"): that player's own choice among the source's
    /// per-player choices (CR 607.2d; see `choices::player_choice_matches`).
    Chose(SmolStr),
    /// A player whose chosen number for the source compares so with the value ("each
    /// player with the highest number", "each player who didn't choose the lowest
    /// number"; see `choices.rs`).
    ChoseNumber(Cmp, Box<Value>),
    /// One of the players chosen for the source by "choose two players" ("one of the
    /// chosen players").
    ChosenPlayers,
    /// A player whose life total is less than half their own starting life total (CR
    /// 119.1; "that player has less than half their starting life total").
    LessThanHalfStartingLife,
    /// A player the card they would draw now would be the first one they draw in this
    /// draw step: it's one of their draw steps and they haven't drawn a card in it yet
    /// (CR 504.1, 121.2) — "except the first one they draw in each of their draw steps"
    /// is `Not` this. See `draw_rules::next_draw_is_first_in_draw_step`.
    FirstDrawInDrawStep,
    /// A player a game-history condition is true of ("target player who lost life this
    /// turn", "each player who tapped a land for mana this turn"): the condition evaluated
    /// with the player as the iterated player (`PlayerRel::Iterated`,
    /// `PlayerRef::Iterated`; see `oracle/patterns/history_filters_4.rs`).
    History(Box<Condition>),
    /// A player whose life total compares so with half their own starting life total ("a
    /// player's life total is less than or equal to half their starting life total"):
    /// twice the life total against the starting life total, no rounding (CR 119.1).
    HalfStartingLife(Cmp),
    /// One of the players a reference resolves to ("enchanted player").
    Ref(Box<PlayerRef>),
    /// A requirement on a target player checked only as the target is chosen ("target
    /// opponent who has more life than you do as you activate this ability"): it isn't
    /// checked again as the ability resolves (see `target_rules::relaxed_on_resolution`).
    AsChosen(Box<PlayerFilter>),
    /// An opponent of one of the players a reference resolves to ("target player who ...
    /// is their opponent", CR 102.3).
    OpponentOf(Box<PlayerRef>),
    And(Vec<PlayerFilter>),
    Or(Vec<PlayerFilter>),
    Not(Box<PlayerFilter>),
}

/// Comparison operators for filters and conditions.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Cmp {
    Eq,
    Ne,
    Lt,
    Le,
    Gt,
    Ge,
}

impl Cmp {
    pub fn eval(self, a: i64, b: i64) -> bool {
        match self {
            Cmp::Eq => a == b,
            Cmp::Ne => a != b,
            Cmp::Lt => a < b,
            Cmp::Le => a <= b,
            Cmp::Gt => a > b,
            Cmp::Ge => a >= b,
        }
    }
}

/// Relationship of a player to the source's controller.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum PlayerRel {
    You,
    Opponent,
    Any,
    NotYou,
    /// The player chosen as target in slot N (for "creature target player controls").
    Target(u8),
    /// The player chosen as target in slot N, or the controller of the permanent chosen
    /// there ("each creature that player or that planeswalker's controller controls").
    TargetOrController(u8),
    /// The triggering player.
    TriggerPlayer,
    /// The defending player.
    Defending,
    /// The active player.
    Active,
    /// A teammate (multiplayer team variants).
    Teammate,
    /// The iterated player in "for each player".
    Iterated,
    /// The player or opponent chosen for the source ("the chosen player", CR 607.2d).
    Chosen,
    /// The players stored in a variable: "that player" captured when a delayed triggered
    /// ability was created ("at the beginning of that player's next end step", CR 603.7c).
    Var(Var),
    /// One player, fixed as the effect that granted the ability was created ("gains "At
    /// the beginning of that player's upkeep, ..."", Takklemaggot; `granted_captures.rs`).
    Player(PlayerId),
}

/// The four kinds of stickers (CR 123.1).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum StickerType {
    Name,
    Ability,
    PowerToughness,
    Art,
}

/// What a spell or ability on the stack targets (CR 115.9).
#[derive(Clone, Debug, Serialize, Deserialize)]
pub enum TargetsFilter {
    /// "with [N] target(s)": the number of times objects or players were chosen as its
    /// targets, not how many are still legal (CR 115.9a).
    Count(u32),
    /// "that targets [object or player]": some current target matches (CR 115.9b).
    Targets {
        objects: Option<Filter>,
        players: Option<PlayerFilter>,
    },
    /// "that targets only [object or player]": exactly one different object or player was
    /// chosen as its target(s), and it matches (CR 115.9c).
    Only {
        objects: Option<Filter>,
        players: Option<PlayerFilter>,
    },
}

/// A special action granted by a static ability (CR 116.2d, 116.2e) or by an effect
/// (CR 116.2c).
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct SpecialActionDef {
    /// Who may take it (relative to the source's controller).
    pub who: PlayerFilter,
    /// What taking it costs.
    pub cost: Cost,
    pub action: SpecialActionEffect,
    /// "Any time you could activate a mana ability" (CR 605.3a): besides any time the
    /// player has priority, it can be taken while a mana payment is being made — as a
    /// spell is cast or an ability activated, or when an effect asks for one — so mana it
    /// adds helps pay (see `mana_abilities::mana_sources`).
    #[serde(default)]
    pub mana_timing: bool,
}

/// What a special action does.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub enum SpecialActionEffect {
    /// An effect, carried out immediately without using the stack.
    Effect(Effect),
    /// "For that player to ignore this effect until end of turn" (CR 116.2d): the source's
    /// other static abilities don't apply to that player (or to objects they control)
    /// until end of turn.
    IgnoreSourceEffects,
    /// "[delayed instruction] unless [that player] pays {2} before that step" (CR 116.2c):
    /// stops the delayed triggered ability the effect offering it created just before
    /// (Glass Asp); it can be taken only while that ability hasn't triggered.
    StopDelayedTrigger,
}

/// How an effect changes the targets of a spell or ability (CR 115.7).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum TargetChange {
    /// "Change the target(s)": each target to another legal target, or none (CR 115.7a).
    All,
    /// "Change a target": only one of them (CR 115.7b).
    One,
    /// "Change any targets": any number of them (CR 115.7c).
    Any,
    /// "Choose new targets": any number may be left unchanged (CR 115.7d).
    ChooseNew,
}

/// Object predicates (CR 608.2j: filters check only the stated characteristics).
#[derive(Clone, Debug, Serialize, Deserialize)]
pub enum Filter {
    Any,
    And(Vec<Filter>),
    Or(Vec<Filter>),
    Not(Box<Filter>),
    Type(CardType),
    Supertype(Supertype),
    Subtype(Subtype),
    /// Has at least one of the listed colors.
    Color(Color),
    /// Has exactly these colors.
    ExactColors(ColorSet),
    Colorless,
    Multicolored,
    Monocolored,
    /// Is a permanent (on the battlefield).
    Permanent,
    /// "permanent card" — a card with a permanent type (CR 110.4b).
    PermanentCard,
    /// A spell on the stack.
    Spell,
    /// A spell on the stack, described by a static ability that affects spells
    /// continuously ("Instant and sorcery spells you control have lifelink", CR 611.3a):
    /// it applies to whichever spells match while they're on the stack, including one
    /// whose control changed. (A static ability granting abilities to `Spell`s, "spells
    /// you cast have ...", grants them as they're cast and while it still applies to the
    /// spell, CR 611.3a-b; "... gain ... as you cast them" is a one-shot grant, CR 610.5;
    /// see `next_spell::is_cast_grant` and `StaticAbility::as_cast`.)
    SpellOnStack,
    /// Nonland permanents / cards etc. are expressed with Not(Type(Land)).
    Token,
    /// A card (not a token, not a copy of a card on the stack).
    Card,
    /// A copy (of a spell or card).
    Copy,
    ControlledBy(PlayerRel),
    OwnedBy(PlayerRel),
    /// Controlled by a player matching the filter, relative to the source ("attacking
    /// creatures whose controller controls fewer creatures than you").
    ControllerMatches(Box<PlayerFilter>),
    /// Controlled by one of the players a reference resolves to ("creatures that player
    /// controls", "lands they control"); outside the battlefield and stack, owned.
    ControlledByPlayer(Box<PlayerRef>),
    /// Owned by one of the players a reference resolves to ("cards in their graveyard").
    OwnedByPlayer(Box<PlayerRef>),
    /// Attached to one of the selected objects or players ("Equipment attached to it",
    /// "Curses attached to them").
    AttachedToAnyOf(Box<Sel>),
    /// In the given zone. Filters without a zone apply to the battlefield (for permanents)
    /// or the stack (for spells).
    InZone(ZoneKind),
    Tapped,
    Untapped,
    Attacking,
    Blocking,
    Blocked,
    Unblocked,
    /// "attacking you", "attacking your opponents": attacking that player, not a
    /// planeswalker they control or a battle they protect (CR 506.2, 508.1b).
    AttackingPlayer(PlayerRel),
    /// "creatures banded with ~": the other attacking creatures in the band of one of the
    /// selected creatures (CR 702.22).
    BandedWith(Box<Sel>),
    /// "attacking a battle", "attacking a planeswalker": attacking a permanent that
    /// matches the filter (CR 506.2, 508.1b).
    AttackingObject(Box<Filter>),
    /// "attacking its owner" (with `permanents`, "attacking its owner or a permanent its
    /// owner controls"): attacking the player who owns it, or a planeswalker or battle
    /// that player controls (CR 506.2, 508.1b).
    AttackingOwner {
        permanents: bool,
    },
    /// "creature blocking it", "creature blocked by it" relative to the source.
    BlockingSource,
    BlockedBySource,
    /// "creature blocking it" where "it" isn't the source: blocking one of the selected
    /// creatures.
    BlockingAnyOf(Box<Sel>),
    /// Its controller has controlled it continuously since the beginning of the turn
    /// ("non-Wall creature the active player has controlled continuously since the
    /// beginning of the turn"; for the active player, CR 302.6's condition).
    ControlledSinceTurnBegan,
    /// A block relation to the selected objects, now or in this combat's or this turn's
    /// block history ("creatures blocking or blocked by target creature", "creatures
    /// that were blocked by that creature this combat", "creatures it was blocking that
    /// had become blocked by only that creature this combat", "creatures that were
    /// blocked by target Wall this turn"; CR 509.1g-h, 506.4).
    BlockRelation {
        rel: BlockRel,
        other: Box<Sel>,
        when: BlockWhen,
    },
    /// A target of one of the selected spells or abilities ("those creatures" after
    /// "whenever you cast a spell that targets one or more creatures"), as last known
    /// if the spell has left the stack.
    TargetOf(Box<Sel>),
    /// "attacking alone" / "blocking alone" (CR 506.5).
    AttackingAlone,
    BlockingAlone,
    /// "attacking a player alone" (CR 506.6).
    AttackingPlayerAlone,
    /// Had to attack in the current combat (CR 506.7).
    HadToAttack,
    Power(Cmp, Box<Value>),
    Toughness(Cmp, Box<Value>),
    /// Its power compared with its base power ("with power greater than its base power",
    /// CR 208.4b).
    PowerVsBase(Cmp),
    ManaValue(Cmp, Box<Value>),
    /// Loyalty/defense comparisons.
    Loyalty(Cmp, Box<Value>),
    Named(SmolStr),
    /// Has the same name as an object in the selection.
    SameNameAs(Box<Sel>),
    /// "with a different name than [objects]": has at least one name and no name in
    /// common with any of the selected objects, even if some of them have no name
    /// (CR 201.2c).
    DifferentNameFrom(Box<Sel>),
    /// "with a name originally printed in the [set] expansion" (CR 206.3): the name is on
    /// the list the Comprehensive Rules give for that set code (CR 206.3a-c).
    NameOriginallyPrintedIn(SmolStr),
    /// Shares a creature type / card type / color with a selection.
    SharesCreatureType(Box<Sel>),
    SharesCardType(Box<Sel>),
    SharesColor(Box<Sel>),
    /// Has the same mana value as one of the selected objects ("protection from each mana
    /// value among artifacts you control", CR 202.3, 702.16a).
    SharesManaValue(Box<Sel>),
    /// Could produce a type of mana one of the selected objects could produce, using any
    /// of their mana abilities (CR 106.7): "lands that player controls that could produce
    /// any type of mana that land could produce" (Mana Web).
    CouldProduceManaTypeOf(Box<Sel>),
    /// Has an ability with exactly this (normalized) text: "If it doesn't have \"At the
    /// beginning of your upkeep, destroy ~ unless you pay {1} for each music counter on
    /// it,\" it gains that ability." (Musician). Abilities with the same words are the same
    /// ability for this purpose, wherever they came from (its rulings: a creature gains it
    /// only once however many Musicians target it).
    HasAbilityText(SmolStr),
    HasKeyword(KeywordKind),
    HasCounter(Option<CounterKind>),
    /// The number of counters of a kind (of all kinds: None) on it compared with a value
    /// ("with three or more +1/+1 counters on it", "with exactly one tide counter on it").
    CounterCount(Option<CounterKind>, Cmp, Box<Value>),
    /// Has at least one ability (for "creature with no abilities" use Not).
    HasAbilities,
    /// The source object itself.
    Source,
    /// "another", "other": not the source.
    Other,
    /// A member of the selection.
    In(Box<Sel>),
    /// One of these specific objects, fixed when an effect was created (e.g. "a source of
    /// your choice", CR 609.7a). A chosen permanent spell also matches the permanent it
    /// becomes.
    Objects(Vec<crate::types::ObjectId>),
    /// The object the source is attached to ("enchanted creature").
    AttachedToSource,
    /// Attached to one of the selected permanents or players ("Auras attached to target
    /// permanent").
    AttachedTo(Box<Sel>),
    /// An object each of the selected objects could legally be attached to right now
    /// ("another permanent it can enchant", CR 301.5c, 303.4).
    CanBeAttachedBy(Box<Sel>),
    /// An object (an Aura or Equipment card, say) that could legally be attached to each
    /// of the selected objects or players right now ("an Aura card that could enchant that
    /// creature", CR 303.4a, 301.5c): the reverse of [`Filter::CanBeAttachedBy`].
    CouldAttachTo(Box<Sel>),
    /// Attached to something ("equipped", "enchanted").
    Attached,
    /// Has an Aura/Equipment attached ("enchanted creature" in "each enchanted creature").
    Enchanted,
    Equipped,
    /// Entered the battlefield this turn.
    EnteredThisTurn,
    /// Was dealt damage this turn.
    DealtDamageThisTurn,
    /// "historic": artifact, legendary, or Saga (CR 700.6).
    Historic,
    /// Face-down.
    FaceDown,
    /// Has a mana cost with {X}.
    HasX,
    /// Has a Phyrexian mana symbol in its mana cost ("a spell with {H} in its mana cost",
    /// CR 107.4g: {H} means any of the fifteen Phyrexian mana symbols).
    HasPhyrexianMana,
    /// Is a commander (CR 903.3).
    Commander,
    /// Modified: has counters, or is equipped/enchanted by a permanent its controller controls (CR 700.9).
    Modified,
    /// Power greater than its base power etc. can be added as needed.
    /// "creature card with mana value less than or equal to X" etc. use ManaValue.
    /// Cards in a graveyard that were put there from the battlefield this turn.
    DiedThisTurn,
    /// Attacked this turn.
    AttackedThisTurn,
    /// "tapped this turn to pay for its abilities" (Vodalian War Machine): tapped this
    /// turn to pay a cost of an activated ability of one of the selected objects (CR
    /// 602.2b; recorded as the cost is paid, `TurnHistory::tapped_for_costs`).
    TappedToPayForAbilitiesOf(Box<Sel>),
    /// Could have been declared as an attacker during this turn's declare attackers step
    /// (any of them), with the attackers that were declared if there were any: "creatures
    /// that couldn't attack" are the others (Season of the Witch; recorded as attackers are
    /// declared, `combat.rs`).
    CouldAttackThisTurn,
    /// Was declared as an attacker in the current combat (CR 508.1): "creatures that
    /// player controls that didn't attack" as attackers are declared.
    AttackedThisCombat,
    /// "of the chosen color": has the color chosen for the source (CR 607.2d). Matches
    /// nothing while no color is chosen (CR 607.5a).
    ChosenColor,
    /// "of the chosen type": has the creature type, land type, or card type chosen for
    /// the source.
    ChosenType,
    /// "with the chosen name": has the card name chosen for the source.
    ChosenName,
    /// "of the chosen card type": has the card type chosen for the source.
    ChosenCardType,
    /// Has the prepared designation (CR 723.3a).
    Prepared,
    /// A spell or ability on the stack with at least one target that is an object matching
    /// the filter ("a spell that targets ~", "a spell that targets a creature you control").
    Targets(Box<Filter>),
    /// Has a sticker on it ("stickered", CR 123.4), or a sticker of the given kind ("with a
    /// name sticker on it").
    HasSticker(Option<StickerType>),
    /// A spell or ability on the stack described by its targets: "with a single target",
    /// "that targets you", "that targets only [something]" (CR 115.9).
    StackTargets(Box<TargetsFilter>),
    /// A spell that was cast from the given zone ("a spell from exile", "from your graveyard").
    CastFrom(ZoneKind),
    /// A spell cast by the given player ("spells you cast"): not a copy, and not one cast by
    /// another player that changed control (Cunning Nightbonder's rulings).
    CastBy(PlayerRel),
    /// A spell for which the named optional additional cost was paid ("a kicked spell":
    /// `"kicked"`, see `kw/kicker.rs`).
    CastWithCost(SmolStr),
    /// Was dealt damage this turn by an object in the selection ("a creature dealt damage
    /// by ~ this turn").
    DealtDamageThisTurnBy(Box<Sel>),
    /// An object a game-history condition is true of ("a creature that fought this turn",
    /// "a card in a graveyard that was put there from a library this turn", "a creature
    /// that entered since your last turn ended"): the condition evaluated with the object
    /// as [`vars::TESTED`], which its trigger conditions name as
    /// `Filter::In(Sel::Var(TESTED))` (see `oracle/patterns/history_filters_4.rs`).
    History(Box<Condition>),
    /// A requirement on a target object checked only as the target is chosen, not again
    /// as the spell or ability resolves (CR 608.2b; see
    /// `target_rules::relaxed_on_resolution`): Veteran's Voice's "target creature other
    /// than the creature tapped this way", where the creature to be tapped is the enchanted
    /// creature as the target is chosen (CR 601.2c, before costs are paid, 601.2h).
    AsChosen(Box<Filter>),
    /// Is a basic land type, e.g. "nonbasic land" = Land and Not(Supertype(Basic)).
    /// Of the color chosen by the source's linked ability ("the chosen color",
    /// CR 607.2d). Matches nothing if no such choice was made (CR 607.5a).
    LinkedChosenColor,
    /// Of the creature type chosen by the source's linked ability.
    LinkedChosenCreatureType,
    /// With a mana value of the quality ("odd" or "even") chosen by the source's linked
    /// ability (CR 607.2f).
    ManaValueOfChosenQuality,
    /// An ability on the stack whose source (as it last existed, CR 113.7a) matches the
    /// filter: "activated or triggered ability ... from an artifact source".
    AbilityFrom(Box<Filter>),
    /// A value of the object compared with another value: the object is in
    /// [`vars::TESTED`] while both are evaluated ("with toughness greater than its power",
    /// "with total power and toughness 5 or less", "with the greatest mana value among
    /// creatures you control"; see `relational.rs`).
    ValueCmp(Box<Value>, Cmp, Box<Value>),
    /// A requirement on the objects chosen together for one selection ("up to four cards
    /// with different names", "any number of creature cards with total mana value 6 or
    /// less", "sacrifice three artifact tokens with different names"). Every object
    /// matches it on its own; whatever chooses the objects (target slots, searches,
    /// choices, costs) checks the group (see `relational.rs`,
    /// `target_groups::choose_together`).
    Together(TargetGroup),
    /// Custom predicates implemented in code, by name.
    Custom(SmolStr),
}

impl Filter {
    pub fn creature() -> Filter {
        Filter::Type(CardType::Creature)
    }
    pub fn and(v: Vec<Filter>) -> Filter {
        let mut out = Vec::new();
        for f in v {
            match f {
                Filter::Any => {}
                Filter::And(inner) => out.extend(inner),
                other => out.push(other),
            }
        }
        match out.len() {
            0 => Filter::Any,
            1 => out.pop().unwrap(),
            _ => Filter::And(out),
        }
    }
    pub fn not(f: Filter) -> Filter {
        Filter::Not(Box::new(f))
    }
    pub fn you_control(self) -> Filter {
        Filter::and(vec![self, Filter::ControlledBy(PlayerRel::You)])
    }
    pub fn opp_controls(self) -> Filter {
        Filter::and(vec![self, Filter::ControlledBy(PlayerRel::Opponent)])
    }
    pub fn in_zone(self, z: ZoneKind) -> Filter {
        Filter::and(vec![self, Filter::InZone(z)])
    }
    pub fn other(self) -> Filter {
        Filter::and(vec![self, Filter::Other])
    }
    /// This description of a source of damage, saying of each part that names a card type or
    /// subtype that it's a permanent ("a creature", "a red creature or spell"), which it means
    /// unless it says "card", "spell" or a zone, or is about objects already chosen (CR 109.2).
    /// (A description that says "source", CR 109.2c, is to be used as it is.)
    pub fn said_of_permanents(&self) -> Filter {
        let says_which = |f: &Filter| {
            f.zone().is_some()
                || matches!(
                    f,
                    Filter::Card | Filter::PermanentCard | Filter::In(_) | Filter::Objects(_)
                )
        };
        match self {
            Filter::Type(t) if t.is_permanent_type() => {
                Filter::and(vec![Filter::Permanent, self.clone()])
            }
            Filter::Subtype(_) => Filter::and(vec![Filter::Permanent, self.clone()]),
            Filter::And(v) if !v.iter().any(says_which) => {
                Filter::and(v.iter().map(Filter::said_of_permanents).collect())
            }
            Filter::Or(v) => Filter::Or(v.iter().map(Filter::said_of_permanents).collect()),
            _ => self.clone(),
        }
    }
    /// The zone this filter restricts to, if any.
    pub fn zone(&self) -> Option<ZoneKind> {
        match self {
            Filter::InZone(z) => Some(*z),
            Filter::Spell | Filter::SpellOnStack => Some(ZoneKind::Stack),
            Filter::Permanent => Some(ZoneKind::Battlefield),
            Filter::And(v) => v.iter().find_map(|f| f.zone()),
            _ => None,
        }
    }
}

// ---------------------------------------------------------------------------
// Values and conditions
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, Serialize, Deserialize)]
pub enum Value {
    Const(i32),
    /// The value of X chosen for the spell/ability (CR 107.3).
    X,
    /// Number of objects matching the filter.
    Count(Filter),
    /// Number of entities in a selection.
    CountSel(Box<Sel>),
    /// Number of players matching.
    CountPlayers(PlayerFilter),
    PowerOf(Box<Sel>),
    ToughnessOf(Box<Sel>),
    ManaValueOf(Box<Sel>),
    LoyaltyOf(Box<Sel>),
    CountersOn(Box<Sel>, Option<CounterKind>),
    PlayerCounters(PlayerRef, CounterKind),
    LifeTotal(PlayerRef),
    StartingLife,
    /// A player's state as the turn began ("that player's life total as the turn began",
    /// "the number of untapped lands they controlled at the beginning of this turn", 1 if
    /// they were the monarch), recorded as each turn begins (`turn_start.rs`); the sum
    /// for several players.
    AsTurnBegan(TurnStartStat, PlayerRef),
    HandSize(PlayerRef),
    LibrarySize(PlayerRef),
    GraveyardSize(PlayerRef),
    /// Number of cards in a player's graveyard matching filter.
    CardsInGraveyard(PlayerRef, Filter),
    /// "that much" — the amount from the triggering event (damage, life, counters).
    EventAmount,
    /// Result of the previous effect in a sequence (damage dealt, cards milled, ...).
    Prev,
    /// Numeric variable.
    Var(Var),
    /// A player's own running total kept with [`Effect::AddToPlayerTally`] ("the amount of
    /// life they paid this way", "for each card they revealed this way"); 0 if none.
    PlayerTally {
        var: Var,
        who: Box<PlayerRef>,
    },
    /// Devotion to colors (CR 700.5).
    Devotion(ColorSet),
    /// Number of basic land types among lands you control (domain).
    Domain,
    /// Number of spells cast this turn before this one (storm, CR 702.40).
    StormCount,
    /// Number of cards drawn this turn by a player.
    CardsDrawnThisTurn(PlayerRef),
    /// Life gained this turn by a player.
    LifeGainedThisTurn(PlayerRef),
    /// Life lost this turn by a player.
    LifeLostThisTurn(PlayerRef),
    /// Number of creatures that died this turn.
    CreaturesDiedThisTurn,
    /// Number of permanents that entered the battlefield under the player's control this
    /// turn matching the filter as they entered, whether or not they're still there or
    /// have changed since ("two or more nonland permanents entered the battlefield under
    /// your control this turn").
    PermanentsEnteredThisTurn(PlayerRef, Filter),
    /// Number of spells the player cast this turn matching the filter as they were on the
    /// stack, whether or not they're still there ("you've cast four or more instant and
    /// sorcery spells this turn"). Copies of spells weren't cast.
    SpellsCastThisTurn(PlayerRef, Filter),
    /// Total mana value of the spells the player has cast this turn that match the filter
    /// (each as it last existed on the stack); copies weren't cast (CR 707.10).
    SpellsCastThisTurnManaValue(PlayerRef, Filter),
    /// Number of times this ability has resolved this turn.
    TimesResolvedThisTurn,
    /// Number of distinct card types among cards in graveyards etc.
    CardTypesAmong(Filter),
    /// Number of different color pairs (CR 105.5) among matching objects that are
    /// exactly two colors.
    ColorPairsAmong(Filter),
    /// "the number of colors among [objects]": how many of the five colors at least one
    /// matching object is (CR 105.2; colorless isn't a color, CR 105.2c).
    ColorsAmong(Filter),
    /// The source permanent's class level (CR 717.2d: a permanent without a level is
    /// treated as level 1).
    ClassLevel,
    /// The value of X of another object ("put X +1/+1 counters on it" for "a spell with
    /// {X} in its mana cost"): the value used by that object (CR 107.3e).
    XOf(Box<Sel>),
    /// Greatest power among objects matching.
    GreatestPower(Filter),
    GreatestManaValue(Filter),
    /// "its base power" (CR 208.4b): the base power of the first selected object.
    BasePowerOf(Box<Sel>),
    /// "the number of differently named [objects]": the most objects matching the filter
    /// that have different names (CR 201.2b). Objects with no name don't count.
    DistinctNames(Filter),
    /// "[N or more objects] with the same name (as one another)": the most matching
    /// objects that all have one name in common (CR 201.2a; an object with all names of
    /// nonlegendary creature cards has each of them, CR 612.7). Objects with no name don't
    /// count.
    LargestSameNameGroup(Filter),
    /// "the number of different mana values among [objects]": how many distinct mana
    /// values the matching objects have (CR 202.3; a land card's is 0, X is 0 off the
    /// stack, CR 202.3e).
    ManaValuesAmong(Filter),
    /// Number of different mana types spent to cast this spell (converge etc.).
    ColorsSpent,
    /// Amount of mana spent to cast this spell.
    ManaSpent,
    /// The number the player chose ("choose a number").
    Chosen,
    /// Kicker count.
    TimesKicked,
    /// Speed (CR 702.179).
    Speed(PlayerRef),
    /// The number of turns the player has taken this game, including the current turn if
    /// it's theirs ("your first, second, or third turn of the game"; not the number of
    /// turns the game has had, as players may take extra turns).
    TurnsTaken(PlayerRef),
    /// "the greatest power among creatures you control", "the total mana value of
    /// artifacts you control", "the number of +1/+1 counters among creatures you control":
    /// a characteristic of each selected object, combined (0 when nothing is selected).
    Aggregate(AggOp, Stat, Box<Sel>),
    /// "the number of card types among cards in your graveyard", "the number of different
    /// mana values among ...", "the number of colors that spell is": how many different
    /// values of something the selected objects have between them.
    DistinctAmong(Among, Box<Sel>),
    /// "the highest life total among all players", "the greatest number of creatures a
    /// player controls", "the total number of rad counters among players": the value
    /// evaluated for each matching player (as `PlayerRef::Iterated`), combined.
    OverPlayers(AggOp, PlayerFilter, Box<Value>),
    Sum(Vec<Value>),
    Diff(Box<Value>, Box<Value>),
    Mul(Box<Value>, Box<Value>),
    /// Integer division, rounded up or down.
    Div(Box<Value>, i32, bool),
    /// The first value divided evenly by the second, rounded down; 0 when the second is 0
    /// or less ("X damage divided evenly, rounded down, among any number of targets").
    DivBy(Box<Value>, Box<Value>),
    Min(Box<Value>, Box<Value>),
    Max(Box<Value>, Box<Value>),
    /// The first value raised to the power of the second ("2ˣ", Mathemagics); a negative
    /// exponent counts as 0. The result is capped at [`POW_CAP`] (interpretation
    /// `power-value-capped`).
    Pow(Box<Value>, Box<Value>),
    /// The first value if the condition holds, otherwise the second ("choose one. If you
    /// control a commander as you cast this spell, you may choose both instead").
    If(Box<Condition>, Box<Value>, Box<Value>),
    /// The greatest (`true`) or least value among the selected objects, each measured with
    /// the object in [`vars::TESTED`] ("the greatest power among creatures you control",
    /// "the lowest mana value among nonland permanents"); 0 if there are none.
    Extreme(Box<Value>, Box<Sel>, bool),
    /// "The [characteristic] of a [object]" naming one object picked from several ("the
    /// mana value of a commander you own on the battlefield or in the command zone",
    /// Stinging Study): as the effect resolves, its controller chooses one of the objects
    /// matching `filter` (CR 608.2d; with two commanders, CR 702.124e), and the value is
    /// `of` measured with that object in [`vars::TESTED`]. The choice is made by the
    /// instruction that defines X ([`Effect::StoreValue`], [`Effect::SetX`]), or by one
    /// the compiler puts before an instruction that holds the value, before the value is
    /// evaluated (`crate::chosen_object_value`), and kept in `store`, one for each value
    /// of the ability; evaluated before it is made, the value is that of the first
    /// candidate (policy `default-first-listed-choice`), and 0 with no candidate.
    OfChosen {
        filter: Filter,
        of: Box<Value>,
        store: Var,
    },
    /// "the number of creatures that died under your control this turn", "the number of
    /// cards your opponents have drawn this turn", "for each opponent who lost life this
    /// turn", "for each 2 life your opponents have lost this turn": this turn's events a
    /// triggered ability with this trigger condition (with the same source and
    /// controller) would trigger on, whether or not anything triggered (CR 603.1b),
    /// tallied (see `kw/value_results.rs`).
    EventsThisTurn(Box<TriggerCond>, Tally),
    /// Like [`Value::EventsThisTurn`], over the events of another stretch of the game: "if
    /// an opponent lost life last turn", "if it attacked during your last turn", "if you
    /// haven't been dealt combat damage since your last turn" (see `history_query.rs`).
    EventsDuring(HistoryWindow, Box<TriggerCond>, Tally),
    /// Custom computed values implemented in code.
    Custom(SmolStr),
}

/// The greatest value [`Value::Pow`] evaluates to (2¹⁶): more than any number of cards,
/// counters or life an exponential instruction can meaningfully count (interpretation
/// `power-value-capped`).
pub const POW_CAP: i64 = 1 << 16;

/// A stretch of the game whose events a history condition looks at (besides "this turn",
/// [`Value::EventsThisTurn`]).
#[derive(Clone, Debug, Serialize, Deserialize)]
pub enum HistoryWindow {
    /// "this combat": since the latest combat phase of this turn began (CR 506.1).
    ThisCombat,
    /// "last turn": the turn before this one.
    LastTurn,
    /// "during [player's] last turn": the latest turn the player took before this one
    /// (CR 500.1).
    PlayersLastTurn(PlayerRef),
    /// "since [player's] last turn": everything after the latest turn the player took
    /// before this one, including this turn so far.
    SinceLastTurn(PlayerRef),
    /// "since [player's] last upkeep": from the latest upkeep of the player's before this
    /// one, including this turn so far.
    SinceLastUpkeep(PlayerRef),
    /// "during [player's] last combat": the latest combat phase of the player's turns
    /// before the current one (an earlier combat phase of this turn, or the last combat
    /// phase of the latest of their earlier turns that had one, CR 500.8, 506.1).
    PlayersLastCombat(PlayerRef),
    /// "this game": the events of the whole game kept for such queries (spells cast,
    /// cards cycled, damage dealt; `turn_start::kept_for_game`).
    ThisGame,
    /// "this turn" in "if it's the first time [the trigger event] this turn" (Botanical
    /// Brawler, Captain America, Living Legend): this turn's events up to the one the
    /// ability triggered on, and those simultaneous with it (`EventInfo::turn_events_seen`).
    /// The condition is about the trigger event, so what happens later doesn't change it
    /// as the ability resolves (CR 603.4; interpretation
    /// `first-time-is-about-the-trigger-event`). Without a trigger event (or as the ability
    /// triggers), this turn's events so far, as [`Value::EventsThisTurn`] counts them.
    ThisTurnUntilTriggered,
}

/// What [`Value::AsTurnBegan`] reads of a player's state as the turn began.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum TurnStartStat {
    Life,
    HandSize,
    /// 1 if the player was the monarch (CR 726), else 0.
    Monarch,
    UntappedLands,
}

/// How [`Value::EventsThisTurn`] tallies the events it finds.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Tally {
    /// How many objects (or players) the events were about: one per creature that died,
    /// card drawn, spell cast.
    Events,
    /// The total of their amounts (life lost, damage dealt, counters put).
    Amount,
    /// How many different players they were about ("for each opponent who lost life this
    /// turn").
    Players,
}

/// How [`Value::Aggregate`] and [`Value::OverPlayers`] combine their values.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum AggOp {
    /// "the greatest", "the highest".
    Max,
    /// "the least", "the lowest".
    Min,
    /// "the total" (CR 607.3: several answers are summed).
    Sum,
}

/// A number each object has, for [`Value::Aggregate`].
#[derive(Clone, Debug, Serialize, Deserialize)]
pub enum Stat {
    Power,
    Toughness,
    /// "power and/or toughness": the greater of the two.
    PowerOrToughness,
    ManaValue,
    /// Counters of a kind (all kinds when `None`).
    Counters(Option<CounterKind>),
    /// Mana symbols of a color in its mana cost (hybrid symbols of the color count, CR
    /// 107.4e).
    ManaSymbols(crate::types::Color),
    /// Colored mana symbols in its mana cost, of any color (each hybrid symbol once, CR
    /// 107.4e; Phyrexian symbols are colored).
    ColoredManaSymbols,
}

/// What [`Value::DistinctAmong`] counts the different values of.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Among {
    CardTypes,
    /// Card types that are permanent types (CR 110.4a).
    PermanentTypes,
    CreatureTypes,
    /// Planeswalker types (CR 205.3j) of planeswalkers.
    PlaneswalkerTypes,
    /// Plains, Island, Swamp, Mountain, Forest (CR 205.3i).
    BasicLandTypes,
    Colors,
    /// The colors all of them have (CR 105.2): "as long as they all share a color" is one
    /// or more, "unless either one is a color the other isn't" is as many as the colors
    /// among them. None share a color when there are none.
    SharedColors,
    ManaValues,
    /// Mana costs as printed symbol sequences (CR 202.1); no mana cost doesn't count.
    ManaCosts,
    Powers,
    Names,
    /// Kinds of counters (CR 122.1).
    CounterKinds,
    /// "the greatest number of [objects] that have a creature type in common": the size
    /// of the largest group sharing one creature type.
    LargestCreatureTypeGroup,
}

impl Value {
    pub fn c(n: i32) -> Value {
        Value::Const(n)
    }
    pub fn as_const(&self) -> Option<i32> {
        if let Value::Const(n) = self {
            Some(*n)
        } else {
            None
        }
    }
}

impl Default for Value {
    fn default() -> Self {
        Value::Const(0)
    }
}

impl From<i32> for Value {
    fn from(n: i32) -> Self {
        Value::Const(n)
    }
}

impl Condition {
    /// "It's an opponent's turn", "during an opponent's turn". Where teammates take turns of
    /// their own, a teammate's turn is neither the controller's nor an opponent's (CR 102.3).
    pub fn opponents_turn() -> Condition {
        Condition::PlayerMatches(PlayerRef::ActivePlayer, PlayerFilter::Opponent)
    }

    /// Whether this is [`Condition::opponents_turn`].
    pub fn is_opponents_turn(&self) -> bool {
        matches!(
            self,
            Condition::PlayerMatches(PlayerRef::ActivePlayer, PlayerFilter::Opponent)
        )
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub enum Condition {
    Always,
    Never,
    Not(Box<Condition>),
    And(Vec<Condition>),
    Or(Vec<Condition>),
    /// Compare two values.
    Compare(Value, Cmp, Value),
    /// At least one object matches ("if you control an artifact").
    Exists(Filter),
    /// The selection is non-empty.
    SelNonEmpty(Sel),
    /// All objects in the selection match the filter ("if it's a creature").
    SelMatches(Sel, Filter),
    /// A player matches.
    PlayerMatches(PlayerRef, PlayerFilter),
    /// It's the controller's turn.
    YourTurn,
    /// It's not the controller's turn. (Not "an opponent's turn", see
    /// [`Condition::opponents_turn`].)
    NotYourTurn,
    /// The spell was kicked / a particular additional or alternative cost was paid.
    CostPaid(SmolStr),
    /// The spell was cast, by whoever ("if it was cast"; "if you cast it" is this in
    /// [`Condition::ByYou`]).
    WasCast,
    /// "If you cast it [from your hand]": this is true of how the spell was cast, and it's
    /// the controller of this ability who cast it, not one who only gained control of the
    /// spell (Aethersnatch; CR 601.2a, 608.3a).
    ByYou(Box<Condition>),
    /// The previous "you may" / optional cost in this resolution was taken ("if you do").
    PrevHappened,
    /// "You put a card onto the battlefield / into your hand this way", about the previous
    /// instruction, which put cards into that zone: whether a card got there, not whether
    /// the player started to put it (`PrevHappened`; register
    /// `put-a-card-this-way-asks-where-it-went`).
    PutThisWay(ZoneKind),
    /// The previous "you may" in this resolution was taken, whether or not what it offered
    /// then happened: the choice to apply a "you may [do this] instead" self-replacement
    /// (CR 614.1a, 614.15) is final, so the replaced instruction is done only when the
    /// player declines. (`PrevHappened` records what was done: "you may return it to the
    /// battlefield instead" with an Aura nothing can be enchanted by leaves it where it
    /// is, CR 303.4g, Emeria Shepherd's ruling; "you may sacrifice a creature. If you do"
    /// needs the sacrifice.)
    PrevChosen,
    /// The previous effect affected at least one object/did something ("if a creature died this way").
    PrevAffectedAny,
    /// The spell/ability was cast from the given zone.
    CastFrom(ZoneKind),
    /// Whether all of these trigger conditions have occurred this turn, regardless of
    /// whether any ability triggered on them (CR 603.1b).
    AllTriggerConditionsThisTurn(Vec<TriggerCond>),
    /// The word chosen by the linked ability is this one (anchor words, CR 607.2m).
    ChosenWord(String),
    /// Game-state predicates about the current turn.
    Phase(PhaseCond),
    /// You have the city's blessing (CR 702.131).
    CitysBlessing,
    /// You are the monarch.
    IsMonarch,
    /// You have the initiative.
    HasInitiative,
    /// It's day / night (CR 732).
    IsDay,
    IsNight,
    /// Source has max speed etc.
    MaxSpeed,
    /// "only before/after [a point in the combat phase]" timing windows (CR 506.8).
    CombatTiming(CombatTiming),
    /// This word (e.g. an anchor word, CR 614.12c) was chosen for the source.
    Chose(SmolStr),
    /// This ability's source is tapped/untapped/attacking… via SelMatches(This, …).
    /// Custom conditions implemented in code.
    Custom(SmolStr),
}

/// A point in the combat phase referred to by timing restrictions (CR 506.8).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum CombatPoint {
    /// "combat" / "the combat phase".
    Combat,
    /// "attackers are declared" (the declare attackers step, CR 506.8a).
    AttackersDeclared,
    /// "blockers are declared" (the declare blockers step, CR 506.8b).
    BlockersDeclared,
    /// "the combat damage step".
    CombatDamageStep,
    /// "the end of combat step".
    EndOfCombatStep,
}

/// "Cast/activate only [before/after] [point]", optionally "during combat" (CR 506.8).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct CombatTiming {
    pub point: CombatPoint,
    /// "after" rather than "before".
    pub after: bool,
    /// Also requires "during combat" (CR 506.8c): relative to the current combat phase
    /// rather than the first combat phase of the turn (CR 506.8d).
    pub during_combat: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum PhaseCond {
    Combat,
    MainPhase,
    Upkeep,
    DeclareAttackers,
    EndStep,
    /// The draw step (CR 504).
    DrawStep,
}

// ---------------------------------------------------------------------------
// Effects (CR 609–610)
// ---------------------------------------------------------------------------

/// How long a continuous effect from a resolving spell/ability lasts (CR 611.2).
#[derive(Clone, Debug, Serialize, Deserialize)]
pub enum Duration {
    /// "until end of turn" — ends in the cleanup step (CR 514.2).
    EndOfTurn,
    /// "until end of combat".
    EndOfCombat,
    /// "until your next turn".
    UntilYourNextTurn,
    /// "until the end of your next turn".
    UntilEndOfYourNextTurn,
    /// "for as long as [source] remains on the battlefield" / "for as long as you control".
    WhileSourceOnBattlefield,
    WhileYouControlSource,
    /// "until [source] leaves the battlefield": like [`Duration::WhileSourceOnBattlefield`],
    /// except that the source phasing out doesn't end it: phasing isn't leaving the
    /// battlefield (CR 702.26d), and only "for as long as" durations lose track of a
    /// phased-out permanent (CR 702.26f).
    UntilSourceLeavesBattlefield,
    /// "for as long as [object] remains tapped" etc.
    WhileCondition(Condition),
    /// Indefinitely (e.g. "gain control of target creature").
    Permanent,
    /// "until it becomes unattached": what attaching an Equipment with reconfigure to a
    /// creature does to it (CR 702.151b), ended as it becomes unattached (`kw/reconfigure.rs`).
    UntilUnattached,
    /// For as long as the affected objects are face down: characteristics an effect lists
    /// for a permanent it turns face down ("Turn target creature face down. It becomes a
    /// 2/2 Cyberman artifact creature.", CR 708.2a) stop applying once it's turned face up.
    WhileFaceDown,
    /// "for as long as it has a [kind] counter on it": for each affected object, until it
    /// has no counters of that kind (CR 611.2b: it doesn't apply again if it gets one
    /// later, and does nothing to an object that has none as the effect begins).
    WhileAffectedHasCounter(CounterKind),
    /// "this turn" for rule-modifying effects — same as EndOfTurn.
    ThisTurn,
    /// "[doesn't untap] during its controller's next untap step": for each affected
    /// object, until its controller's next untap step has passed (CR 502.3).
    ThroughNextUntapStep,
    /// "[doesn't untap] during its controller's next two untap steps" (Telekinesis): like
    /// [`Duration::ThroughNextUntapStep`], for this many of each affected object's
    /// controllers' untap steps (whoever controls it at each one, CR 502.3). Always 2 or more.
    ThroughNextUntapSteps(u32),
    /// "[doesn't untap] during your next untap step": until the next untap step of the
    /// effect's controller has passed; it applies only during that player's untap steps,
    /// so an affected permanent another player gains control of untaps as usual during
    /// that player's untap step (CR 502.3).
    ThroughYourNextUntapStep,
    /// "until your next upkeep", "until your next end step": until that step of the
    /// controller's turn next begins (CR 500.4).
    UntilYourNextStep(TriggerStep),
    /// "until end of combat on your next turn": until the first combat phase of the
    /// controller's next turn ends, or its postcombat main phase begins if it has none (see
    /// `next_turn::expire_end_of_combat_on_next_turn`).
    UntilEndOfCombatOnYourNextTurn,
    /// "until the next end step": until the next end step (of any turn) begins (CR 500.4).
    UntilNextStep(TriggerStep),
    /// "until its controller's next untap step": for each affected object, until that
    /// step of the turn of the player controlling it next begins (see
    /// `step_durations`).
    UntilItsControllersNextStep(TriggerStep),
    /// "until the end of your next upkeep": until that step of a later turn of the
    /// controller ends (see `step_durations`).
    UntilEndOfYourNextStep(TriggerStep),
    /// An [`Duration::UntilEndOfYourNextStep`] effect whose step has begun: it ends as the
    /// current step ends.
    UntilEndOfThisStep,
    /// "until a player planeswalks" (CR 901.11); with `away_from_plane`, "until a player
    /// planeswalks away from a plane" (planeswalking away from only a phenomenon doesn't
    /// end it).
    UntilPlaneswalk {
        away_from_plane: bool,
    },
    /// "until end of turn, or until any player rolls a 1, whichever comes first" (Drop
    /// Tower): it also ends as soon as any player's die roll has that result (CR 611.2b,
    /// 706.2; see `dice::roll_dice`).
    UntilEndOfTurnOrRoll(u32),
    /// "this turn and next turn" (Peace Talks): this turn and the next turn, whoever's it
    /// is (Peace Talks' rulings); it becomes [`Duration::EndOfTurn`] as the next turn
    /// begins (`turn.rs`).
    ThisTurnAndNextTurn,
    /// "until a player casts a creature spell" (Soul Sculptor): it ends as a player casts
    /// a spell matching the filter (as the spell becomes cast, CR 601.2i; see
    /// `until::end_until_spell_cast`). The filter is evaluated for the spell relative to the
    /// player casting it.
    UntilSpellCast(Filter),
}

/// Which part of a player's next turn an [`Effect::DuringNext`] effect applies during.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum NextTurnPart {
    /// "during [player]'s next turn": the whole turn.
    Turn,
    /// "during [player]'s next combat phase": the first combat phase of a turn of that
    /// player that begins after the effect is created.
    CombatPhase,
    /// "during that combat phase", "at the beginning of that combat": the additional combat
    /// phase the instruction before added to this turn (see `kw::added_combat_phases`).
    /// Nothing waits if it added none; the effect is dropped if that combat phase doesn't
    /// begin this turn.
    AddedCombatPhase,
    /// "during [player]'s next untap step, as [they] untap [their] permanents": performed
    /// once, during that player's next untap step, as their permanents untap (CR 502.3; no
    /// player gets priority then, CR 502.4, so it isn't a triggered ability): Undiscovered
    /// Paradise's rulings. See `next_turn::untap_step`.
    UntapStep,
}

/// A phase or step an effect adds to a turn (CR 500.8–500.10).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum TurnPart {
    /// An additional beginning phase (untap, upkeep, and draw steps).
    BeginningPhase,
    /// An additional combat phase.
    CombatPhase,
    /// An additional main phase (always a postcombat main phase, CR 505.1a).
    MainPhase,
    /// A single step. Added after a phase, it's the only step of a new phase of its kind:
    /// the phase's other steps are skipped (CR 500.10).
    Step(TriggerStep),
}

/// Layer-specific modifications of characteristics (CR 613).
#[derive(Clone, Debug, Serialize, Deserialize)]
pub enum Modification {
    // Layer 2
    SetController(PlayerRef),
    // Layer 3
    /// Replace one color word or basic land type with another in the text (CR 612).
    ChangeText {
        from: SmolStr,
        to: SmolStr,
    },
    /// Sets the name (CR 612.8): the object loses its other names.
    SetName(SmolStr),
    /// "Exchange the text boxes of [two objects]" (CR 612.5). As the effect is created,
    /// it becomes a [`Modification::SetText`] for each object with the other's rules text.
    ExchangeText,
    /// Replaces the object's rules text (CR 612.5).
    SetText {
        abilities: Vec<Ability>,
        text: SmolStr,
    },
    /// Has the full text of the selected card (CR 612.6): its name, mana cost, color
    /// indicator, type line, rules text, and power and toughness.
    FullTextOf(Box<Sel>),
    /// Adds rules text following the object's own, without changing its own text (a
    /// splice ability, CR 612.10, 702.47c).
    AddText {
        abilities: Vec<Ability>,
        text: SmolStr,
    },
    /// "Has all names of nonlegendary creature cards in addition to its name" (CR 612.7).
    AllCreatureNames,
    /// A name sticker: adds `word` to the object's name after `position` words (CR 123.6,
    /// 612.9).
    NameSticker {
        word: SmolStr,
        position: u32,
    },
    /// "It has no mana cost": an exception of a copy effect, which becomes part of the
    /// copy's copiable values (CR 707.9b), e.g. the token an embalm or eternalize ability
    /// creates (CR 702.128a, 702.129a).
    NoManaCost,
    // Layer 4
    AddTypes(Vec<CardType>),
    RemoveTypes(Vec<CardType>),
    AddSupertypes(Vec<Supertype>),
    RemoveSupertypes(Vec<Supertype>),
    AddSubtypes(Vec<Subtype>),
    RemoveSubtypes(Vec<Subtype>),
    /// "is an Equipment" without "in addition to its other types": these subtypes replace
    /// the object's other subtypes of the same sets (artifact types, creature types, ...),
    /// and its card types and its subtypes of other sets stay (CR 205.1a).
    SetSubtypes(Vec<Subtype>),
    /// Set card types (removes others) but keep supertypes unless listed.
    SetTypes {
        types: Vec<CardType>,
        subtypes: Vec<Subtype>,
    },
    /// "is every creature type" (changeling, CR 702.73).
    AllCreatureTypes,
    RemoveAllCreatureTypes,
    /// "has the creature types of [object]" (Duplicant): its creature types are replaced
    /// by those the selected object has now (every creature type if it has them all).
    CreatureTypesOf(Box<Sel>),
    /// Lands become a basic land type, losing other land types (CR 305.7).
    SetBasicLandType(Vec<Subtype>),
    /// "is the chosen type in addition to its other types": adds the creature type or
    /// land type chosen for the effect's source (CR 607.2d). Does nothing while no type
    /// is chosen (CR 607.5a).
    AddChosenType,
    /// "Enchanted land is the chosen type": like [`Modification::SetBasicLandType`] with
    /// the basic land type chosen for the effect's source (CR 305.7).
    SetChosenBasicLandType,
    // Layer 5
    SetColors(ColorSet),
    /// "[This] is the chosen color": the color chosen by the linked ability (CR 607.2p).
    /// Does nothing while no color is chosen (CR 607.5a).
    SetLinkedChosenColor,
    AddColors(ColorSet),
    /// "becomes the color of your choice": the color chosen for the effect's source
    /// (fixed when a resolving effect is created).
    SetChosenColor,
    /// "becomes the color or colors of your choice": the colors chosen for the effect's
    /// source (fixed when a resolving effect is created).
    SetChosenColors,
    /// "are the chosen color in addition to their other colors": adds the color chosen
    /// for the effect's source (CR 607.2d). Does nothing while no color is chosen.
    AddChosenColor,
    // Layer 6
    AddAbility(Ability),
    /// "... becomes a copy of [object], except it has this ability" (CR 707.9a): the
    /// ability whose resolution creates the effect. Replaced by an [`AddAbility`] of that
    /// ability as the effect is created (see `Game::fix_mods`); on its own it adds nothing.
    ///
    /// [`AddAbility`]: Modification::AddAbility
    AddThisAbility,
    AddKeyword(Keyword),
    /// Adds a keyword whose variable is defined by the effect ("~ has bushido X, where X
    /// is ..."): X is reevaluated each time characteristics are computed (CR 702.1b). It
    /// becomes the keyword's N, and the value of {X} in its cost.
    AddKeywordX(Keyword, Value),
    /// Adds a keyword whose cost is the object's mana cost reduced by {N} generic mana
    /// ("Each creature spell you cast has emerge. The emerge cost is equal to its mana
    /// cost.", "... has foretell. Its foretell cost is equal to its mana cost reduced by
    /// {2}."; CR 702.119a, 702.143a, 702.94a): computed for each object it applies to.
    AddKeywordOwnCost(Keyword, u32),
    /// Adds each keyword of these kinds, with all its variants and variables, that an
    /// object matching the filter has ("... has flying. The same is true for first strike,
    /// landwalk, protection, ...", CR 702.1c).
    AddKeywordsOf {
        kinds: Vec<KeywordKind>,
        from: Filter,
    },
    /// "has all activated abilities of [objects]", "gains all activated and triggered
    /// abilities of target creature" (CR 113.10, 613.1f): the abilities of the selected
    /// objects of the selected kinds, as those objects' characteristics stand when this
    /// applies (an object's own abilities and those it has gained in earlier layer-6
    /// effects, CR 613.8). Keyword abilities that stand for only abilities of those kinds
    /// come along ("Some keywords are activated abilities"). The gained abilities refer to
    /// the object that has them (CR 201.5b) and linked abilities gained together stay
    /// linked only to each other (CR 607.5). A resolving effect fixes which abilities as
    /// it's created (CR 608.2h; see `Game::fix_mods`). See `ability_grants.rs`.
    AddAbilitiesOf {
        from: Box<Sel>,
        which: AbilitySelection,
        /// Activation instructions the effect gives the gained abilities ("You may spend
        /// mana as though it were mana of any color to activate those abilities", "You
        /// may activate each of those abilities only once each turn"): they become part
        /// of each gained ability (CR 113.10a, 602.5c).
        #[serde(default)]
        terms: GainedTerms,
    },
    RemoveKeyword(KeywordKind),
    /// Loses one particular keyword ability: the instances of that kind with the same
    /// parameter text (Animate Dead: "it loses \"enchant creature card in a graveyard\"").
    LoseKeyword(Keyword),
    /// Loses the keyword abilities of a kind with a quality: those whose quality is
    /// `quality` ("loses islandwalk", "loses protection from red": each landwalk and each
    /// protection ability is a separate ability, CR 702.14, 702.16g), or, with `None`,
    /// every one that has a quality ("loses all \"bands with other\" abilities" leaves plain
    /// banding, CR 702.22b).
    LoseKeywordWithQuality {
        kind: KeywordKind,
        quality: Option<Filter>,
    },
    RemoveAllAbilities,
    /// "can't have or gain [ability]".
    CantHaveKeyword(KeywordKind),
    // Layer 7
    /// 7a: characteristic-defining P/T.
    CdaPT(Option<Value>, Option<Value>),
    /// 7b: set base power/toughness.
    SetPT(Option<Value>, Option<Value>),
    /// 7c: +N/+N.
    ModifyPT(Value, Value),
    /// 7d: switch.
    SwitchPT,
    /// Behavior implemented in code, applied in `layer`: see
    /// `KeywordRules::custom_modification` (e.g. a hand-written card's "has the creature
    /// types of the last creature card exiled with it").
    Custom {
        name: SmolStr,
        layer: Layer,
    },
    /// A static ability's copy effect: "Enchanted creature is a copy of the chosen
    /// creature" (CR 707.2, 613.2a): the affected objects have the copiable values of the
    /// selected object, locked in as the effect first begins to apply (later changes to
    /// that object's copiable values, or its leaving the battlefield, don't change them).
    /// Applied in layer 1 with the copy effects (see `static_copy.rs`).
    CopyOf(Box<Sel>),
    /// "All instances of color words in the text of [objects] are changed to the chosen
    /// color word" (CR 612.2): every other color word becomes the color word the effect's
    /// source chose ("As ~ enters, choose a color word."); with none chosen, nothing
    /// changes.
    ColorWordsToChosen,
    /// A copy exception: "except it doesn't copy that creature's color" (CR 707.9b, 707.9c):
    /// the object retains the color it has without the copy effect, its own as modified by
    /// the copy effects applied before it in layer 1a (CR 613.2a, 613.7), worked out again
    /// whenever its characteristics are (`Game::apply_copy_values`), so an earlier copy
    /// effect that ends stops coloring it. The copied object's color-defining abilities and
    /// color indicator aren't copied (CR 707.9d). On its own (outside a copy effect's
    /// exceptions) it changes nothing.
    KeepsOwnColor,
}

impl Modification {
    /// The layer (1–7) and sublayer ordinal this modification applies in.
    pub fn layer(&self) -> Layer {
        use Modification::*;
        match self {
            SetController(_) => Layer::L2Control,
            ChangeText { .. }
            | SetName(_)
            | ExchangeText
            | SetText { .. }
            | FullTextOf(_)
            | AddText { .. }
            | AllCreatureNames
            | NameSticker { .. }
            | ColorWordsToChosen
            | NoManaCost => Layer::L3Text,
            AddTypes(_)
            | RemoveTypes(_)
            | AddSupertypes(_)
            | RemoveSupertypes(_)
            | AddSubtypes(_)
            | RemoveSubtypes(_)
            | SetSubtypes(_)
            | SetTypes { .. }
            | AllCreatureTypes
            | RemoveAllCreatureTypes
            | CreatureTypesOf(_)
            | SetBasicLandType(_)
            | AddChosenType
            | SetChosenBasicLandType => Layer::L4Type,
            SetColors(_) | AddColors(_) | SetLinkedChosenColor | SetChosenColor
            | SetChosenColors | AddChosenColor | KeepsOwnColor => Layer::L5Color,
            AddAbility(_)
            | AddThisAbility
            | AddKeyword(_)
            | AddKeywordX(..)
            | AddKeywordOwnCost(..)
            | AddKeywordsOf { .. }
            | AddAbilitiesOf { .. }
            | RemoveKeyword(_)
            | LoseKeyword(_)
            | LoseKeywordWithQuality { .. }
            | RemoveAllAbilities
            | CantHaveKeyword(_) => Layer::L6Ability,
            CdaPT(..) => Layer::L7aCda,
            SetPT(..) => Layer::L7bSet,
            ModifyPT(..) => Layer::L7cModify,
            SwitchPT => Layer::L7dSwitch,
            Custom { layer, .. } => *layer,
            CopyOf(_) => Layer::L1aCopy,
        }
    }
}

/// Layers and sublayers in application order (CR 613.1–613.4).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum Layer {
    L1aCopy,
    L1bFaceDown,
    L2Control,
    L3Text,
    L4Type,
    L5Color,
    L6Ability,
    L7aCda,
    L7bSet,
    L7cModify,
    L7dSwitch,
}

impl Layer {
    pub const ALL: [Layer; 11] = [
        Layer::L1aCopy,
        Layer::L1bFaceDown,
        Layer::L2Control,
        Layer::L3Text,
        Layer::L4Type,
        Layer::L5Color,
        Layer::L6Ability,
        Layer::L7aCda,
        Layer::L7bSet,
        Layer::L7cModify,
        Layer::L7dSwitch,
    ];
}

/// Description of a token to create (CR 111).
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct TokenSpec {
    pub name: SmolStr,
    pub colors: ColorSet,
    pub supertypes: Vec<Supertype>,
    pub card_types: Vec<CardType>,
    pub subtypes: Vec<Subtype>,
    pub power: Option<i32>,
    pub toughness: Option<i32>,
    pub abilities: Vec<Ability>,
    /// Name of a Scryfall token card to copy characteristics from, when available.
    pub scryfall_name: Option<SmolStr>,
    /// Power and toughness given by values ("an X/X ... token, where X is ..."): each is
    /// determined once, as the token is created, and becomes part of the token's
    /// copiable values in place of `power`/`toughness` (CR 111.3, 107.3, 608.2h).
    #[serde(default)]
    pub pt_values: Option<Box<(Value, Value)>>,
}

/// What mana an effect adds (CR 106).
#[derive(Clone, Debug, Serialize, Deserialize)]
pub enum ManaProduction {
    /// Fixed mana, e.g. {G} or {C}{C}.
    Fixed(Vec<ManaType>),
    /// The mana the source's linked ability last noted ([`Effect::NoteManaSpent`],
    /// CR 607.2e): "one mana of ~'s last noted type" (`amount` false), "~'s last noted
    /// type and amount of mana" (`amount` true). No note: no mana (CR 607.5a).
    Noted { amount: bool },
    /// N mana of any one color (chosen).
    AnyOneColor(Value),
    /// N mana in any combination of colors.
    AnyCombination(Value),
    /// Mana of `.0` different colors, `.1` of each ("two mana of different colors": (2, 1);
    /// "two mana of any one color and two mana of any other color": (2, 2)).
    DistinctColors(u32, u32),
    /// N mana in any combination of the listed types ("three mana in any combination of
    /// {R} and/or {G}"): each mana is one of them, chosen separately.
    CombinationOf(Vec<ManaType>, Value),
    /// One mana of one of the listed types (chosen).
    OneOf(Vec<ManaType>),
    /// One mana of any type that a permanent matching the filter could produce
    /// (CR 106.7), e.g. "any type that a land you control could produce".
    CouldProduce(Filter),
    /// One mana of any *color* that a permanent matching the filter could produce
    /// (CR 106.7), e.g. "any color that a land an opponent controls could produce".
    CouldProduceColor(Filter),
    /// N mana of one type that a permanent matching the filter could produce (CR 106.7):
    /// "Add one mana of any type that a land you control could produce. If ~ has a +1/+1
    /// counter on it, add three mana of that type instead." (Incubation Druid).
    CouldProduceAmount(Filter, Value),
    /// N mana of the chosen color (stored on the source, e.g. "the chosen color").
    ChosenColor(Value),
    /// One mana of one of the listed types or of the color chosen for the source
    /// ("Add {R} or one mana of the chosen color").
    OneOfOrChosenColor(Vec<ManaType>),
    /// N mana of a fixed type.
    Amount(ManaType, Value),
    /// Mana of any color among the colors of the selected objects (commander identity etc.).
    AnyColorAmong(Filter),
    /// One mana of each color among the matching objects ("For each color among
    /// permanents you control, add one mana of that color", CR 105.4, 106.1).
    EachColorAmong(Filter),
    /// One mana of any type the permanent tapped for mana produced (from the triggering
    /// event, "one mana of any type that land produced").
    AnyTypeProduced,
    /// Mana represented by the symbols of the selected object's mana cost ("add mana equal
    /// to enchanted permanent's mana cost", CR 106.8–106.11).
    ManaCostOf(Sel),
    /// One mana for each colored mana symbol in the selected object's mana cost, of that
    /// symbol's color ("For each colored mana symbol in the milled card's mana cost, add one
    /// mana of that color", Charmed Pendant): one of either color for a hybrid symbol.
    ColoredSymbolsOf(Sel),
    /// N mana in any combination of the selected object's colors, each chosen separately
    /// ("add three mana in any combination of its colors", Omnath, Locus of All; CR 105.2,
    /// 106.1). No mana if it's colorless (CR 106.5).
    CombinationOfColorsOf(Sel, Value),
    /// Doubles the amount of each type of unspent mana the player has (CR 701.10f;
    /// Doubling Cube). The new mana has no restrictions (CR 106.6 example).
    DoubleUnspent,
    /// One mana of any type the triggering mana ability produced ("add one mana of any
    /// type that land produced", CR 106.12a).
    TypeProduced,
    /// One mana of any color in the controller's commander's color identity (CR 903.4,
    /// 702.124c: the combined identities of their commanders). Undefined without a
    /// commander, so no mana is added (CR 903.4f).
    CommanderIdentity,
    /// One mana of any color chosen as the controller drafted cards with the source's name
    /// ("one mana of any color chosen as you drafted cards named Paliano, the High City",
    /// CR 905.2b). No mana if no colors were chosen (its rulings).
    DraftChosenColors,
    /// "Choose a color. Add an amount of mana of that color equal to your devotion to that
    /// color." (Nykthos, Shrine to Nyx; CR 700.5): the color is chosen as the ability
    /// resolves, then the amount is the controller's devotion to it.
    DevotionToChosenColor,
}

/// Replacement effect definitions (CR 614–616).
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ReplacementDef {
    pub event: ReplacementEvent,
    pub action: ReplacementAction,
    /// Self-replacement effects apply first (CR 614.15): those of a resolving spell or
    /// ability, replacing its own effects. A static ability's effect isn't one ("As ~ enters
    /// / is turned face up / transforms, ...", CR 614.1c, 614.1e). Nor are the exceptions and
    /// extra instructions of "enter as a copy ..., except ..." (`EnterCopyExceptions`,
    /// `EnterCopyExtra`), which only complete the copy effect of the same ability: they're
    /// applied right before it (CR 616.1c, `replacement::is_copy_rider`).
    pub self_replacement: bool,
    /// Optional replacement ("you may").
    pub optional: bool,
}

/// Which events a replacement effect watches (relative to its source).
#[derive(Clone, Debug, Serialize, Deserialize)]
pub enum ReplacementEvent {
    /// An object matching the filter would enter the battlefield (CR 614.1c–d).
    EntersBattlefield(Filter),
    /// An object would be put into a zone from another zone.
    ZoneChange {
        filter: Filter,
        from: Option<ZoneKind>,
        to: Option<ZoneKind>,
    },
    /// A permanent matching would die (battlefield → graveyard).
    Dies(Filter),
    /// A player matching would draw a card.
    Draw(PlayerFilter),
    /// A player matching would draw `min` or more cards (an effect that refers to the
    /// number of cards drawn, CR 121.2a, 616.1g).
    DrawCards { who: PlayerFilter, min: u32 },
    /// Damage would be dealt. `source`/`target` filter the damage event.
    Damage {
        source: Filter,
        to_players: Option<PlayerFilter>,
        to_objects: Option<Filter>,
        combat_only: bool,
    },
    /// Noncombat damage would be dealt (CR 120.2b): "prevent all noncombat damage that
    /// would be dealt to ...", "if a source would deal noncombat damage to ...". The
    /// fields filter the damage event as in [`ReplacementEvent::Damage`].
    NoncombatDamage {
        source: Filter,
        to_players: Option<PlayerFilter>,
        to_objects: Option<Filter>,
    },
    /// A player would gain life.
    GainLife(PlayerFilter),
    /// A player would lose life.
    LoseLife(PlayerFilter),
    /// A player's life total would be reduced to `to` or less, whether by damage or
    /// otherwise ("If your life total would be reduced to 0 or less, instead ...", Enduring
    /// Angel). The life the same damage event gains counts (CR 120.4d).
    LifeReducedTo { who: PlayerFilter, to: i32 },
    /// A player would lose life as the result of being dealt damage (CR 120.3a): "damage
    /// that would reduce your life total to less than 1 ..." changes the result of the
    /// damage, not the damage itself.
    LifeLossFromDamage(PlayerFilter),
    /// Counters would be put on an object/player.
    PutCounters {
        on_objects: Option<Filter>,
        on_players: Option<PlayerFilter>,
        kind: Option<CounterKind>,
    },
    /// A player matching `by` would put counters (of `kind`) on a permanent ("If you would
    /// put one or more counters on a permanent", CR 122.6a).
    PutCountersBy {
        by: PlayerRel,
        kind: Option<CounterKind>,
    },
    /// Counters (of `kind`) would be put on an object matching `on_objects` or a player
    /// matching `on_players`, by a player matching `by` if given (CR 122.6, 122.6a: "If you
    /// would put one or more counters on a permanent you control"), and, if `effect_only`,
    /// by an effect (CR 609.1: "If an effect would put one or more counters on a permanent
    /// you control" doesn't apply to counters put as the cost of a spell or an activated
    /// ability, as the result of damage, or by a turn-based action, unless another replacement
    /// effect has changed how many are put, CR 614.16; see [`crate::events::CounterOrigin`]).
    PutCountersMatching {
        on_objects: Option<Filter>,
        on_players: Option<PlayerFilter>,
        kind: Option<CounterKind>,
        by: Option<PlayerRel>,
        effect_only: bool,
    },
    /// One or more tokens would be created under a player's control, whoever creates them.
    CreateTokens(PlayerFilter),
    /// An effect would create one or more tokens under a player's control ("If an effect
    /// would create one or more tokens under your control", Doubling Season): not tokens
    /// created as the cost of a spell or an activated ability, unless another replacement
    /// effect has changed the event (CR 614.16).
    CreateTokensByEffect(PlayerFilter),
    /// One or more tokens with the characteristics described by `tokens` would be created
    /// under a player's control ("If one or more creature tokens would be created ...").
    /// The tokens' characteristics are those they're created with, before any continuous
    /// effects apply to them (CR 701.7b; see `create_rules.rs`).
    CreateTokensMatching { who: PlayerFilter, tokens: Filter },
    /// A player matching `who` would create one or more tokens matching `tokens` ("If you
    /// would create one or more tokens", "If you would create a Food token"), under
    /// whoever's control: an effect that has them created under another player's control
    /// (Crafty Cutpurse) doesn't change who creates, and so owns, them (CR 111.2; register
    /// `who-creates-a-token-that-enters-under-another-players-control`).
    TokensCreatedBy { who: PlayerFilter, tokens: Filter },
    /// A permanent would be destroyed.
    Destroy(Filter),
    /// Would lose the game.
    LoseGame(PlayerFilter),
    /// A step/phase would begin for a player ("skip your draw step").
    SkipStep { step: StepKind, whose: PlayerRel },
    /// A permanent is tapped for mana: a mana ability of it with {T} in its cost is resolving
    /// and produces mana (CR 106.12b). `who` is the player who activated it ("if you tap a
    /// permanent for mana, it produces twice as much of that mana instead"), who doesn't have
    /// to be its controller (Piracy).
    ProduceMana { who: PlayerRel, filter: Filter },
    /// A permanent would untap during its controller's untap step.
    UntapDuringUntapStep(Filter),
    /// A spell matching `what` would be countered by a spell or ability whose controller
    /// matches `by` ("If a spell or ability you control would counter a spell", CR 701.6,
    /// 614.1a; see `counter_replacement.rs`). Countering by a game rule (CR 608.2b) isn't
    /// affected.
    Countered { what: Filter, by: PlayerFilter },
    /// A player matching would copy a spell one or more times (CR 707.10): with
    /// [`ReplacementAction::Add`], "instead copy it that many times plus N" (Twinning
    /// Staff); the additional copies may have new targets. Applied once to each copy
    /// event by `copy.rs`.
    CopySpell(PlayerFilter),
    /// A spell or ability that targets an object matching the filter would cause a source
    /// to deal damage to that object (Silhouette: "If a spell or ability that targets that
    /// creature would cause a source to deal damage to that creature this turn, prevent
    /// that damage."): the resolving spell or ability targets it (CR 115.1, 615).
    DamageCausedByTargeting(Filter),
    /// Discard.
    Discard(PlayerFilter, Filter),
    /// Mill.
    Mill(PlayerFilter),
    /// "If you would search your library".
    Search(PlayerFilter),
    /// "As [this permanent] is turned face up, ..." (CR 614.1e): performed with
    /// [`ReplacementAction::AsEnters`] as the permanent turns face up.
    TurnedFaceUp,
    /// "As [this permanent] transforms into [this face], ..." (CR 701.27i): performed with
    /// [`ReplacementAction::AsEnters`] while the permanent transforms into the face that
    /// has it, not afterward.
    Transforms,
    /// The event matches `event` and the condition holds as it would happen, evaluated
    /// with the event as the triggering event ("if a source would deal 3 or more damage
    /// to ...", "if an opponent would lose life during your turn", "if damage would be
    /// dealt to ~ while it has a +1/+1 counter on it"): `Value::EventAmount` is the
    /// event's amount, `Sel::TriggerObject` / `PlayerRef::TriggerPlayer` what it would
    /// happen to, `Sel::TriggerOtherObject` the source of damage (CR 614.1a).
    Where {
        event: Box<ReplacementEvent>,
        cond: Condition,
    },
    /// A spell or ability controlled by a player matching `by` would cause a player
    /// matching `who` to discard a card matching `filter` (CR 701.9): "If a spell or
    /// ability an opponent controls causes you to discard ~, ...". A discard to pay a cost
    /// isn't caused by a spell's or ability's effect.
    DiscardCausedBy {
        who: PlayerFilter,
        filter: Filter,
        by: PlayerRel,
    },
    /// A player matching `who` would perform a keyword action (CR 701), with the object
    /// matching `objects` for an action an object performs ("if a creature you control
    /// would explore"): "If you would proliferate, proliferate twice instead.", "If an
    /// opponent would mill one or more cards, they mill that many cards plus four
    /// instead." (CR 614.1a, 701.17d).
    Action {
        kind: ReplaceableAction,
        who: PlayerFilter,
        objects: Option<Filter>,
    },
}

/// Keyword actions that replacement effects can modify (see
/// [`ReplacementEvent::Action`]). The amount of the event is the number of cards milled
/// or scried, or the N of "connives N"; 1 for the others.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum ReplaceableAction {
    Mill,
    Scry,
    Proliferate,
    Explore,
    Connive,
    Learn,
    /// Planeswalking (CR 701.31).
    Planeswalk,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum StepKind {
    Untap,
    Upkeep,
    Draw,
    Main,
    Combat,
    End,
    Turn,
}

/// A change to the mana a permanent is tapped for ([`ReplacementAction::ManaChange`]).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ManaChange {
    /// It applies only when the permanent is tapped for at least this much mana ("is
    /// tapped for two or more mana"); 0 for any.
    pub min_amount: u32,
    /// The mana that changes: all of it (`None`), or only mana of these types ("instead of
    /// white mana"; "instead of any other color": the colored mana).
    pub only: Option<Vec<crate::mana::ManaType>>,
    /// What that mana becomes.
    pub to: ManaChangeTo,
    /// "instead of any other type and amount": the permanent produces this many mana in
    /// place of all it would produce. `None`: each changed mana stays one mana.
    pub amount: Option<u32>,
}

/// What [`ManaChange`] turns the mana into.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum ManaChangeTo {
    Type(crate::mana::ManaType),
    /// "mana of a color of your choice": the player tapping the permanent chooses a color
    /// each time it applies.
    ColorOfChoice,
    /// "mana of the chosen color" (Hall of Gemstone): the color chosen for the source,
    /// locked in as the effect is created (`prevention::lock_def`); no change without one
    /// (CR 607.5a).
    ChosenColor,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub enum ReplacementAction {
    /// Enters tapped (CR 614.1c).
    EnterTapped,
    /// "[Permanents] enter untapped": undoes "enters tapped" replacement effects applied
    /// before it (the affected player chooses the order, CR 616.1), and an instruction
    /// putting it onto the battlefield tapped (Spelunking's rulings).
    EnterUntapped,
    /// "Instead it enters tapped and attacking" (CR 508.4): its controller chooses what it's
    /// attacking as it enters, unless what puts it onto the battlefield says what.
    EnterAttacking,
    /// Enters with counters.
    EnterWithCounters(CounterKind, Value),
    /// "As this enters, ..." — the effect is performed while the replacement applies,
    /// before the permanent enters (CR 614.1c, 614.12a). Choices ([`Effect::Choose`]) are
    /// stored on the entering object and carried onto the permanent; the entry-modifying
    /// effects [`Effect::EnterTapped`] and [`Effect::EnterWithCounters`] change how it
    /// enters. Conditional ETB replacements ("enters tapped unless ...") are expressed as
    /// `AsEnters(If { .. })`.
    AsEnters(Box<Effect>),
    /// Enters as a copy of (chosen) object (CR 707.9). `tapped`: "enter tapped as a copy
    /// of": it enters tapped only if it copies something (Vesuva's rulings).
    EnterAsCopy {
        filter: Filter,
        optional: bool,
        tapped: bool,
    },
    /// Enters under another player's control.
    EnterUnderControl(PlayerRef),
    /// Put into a different zone instead ("exile it instead").
    MoveInstead(Destination),
    /// The moving card is revealed, then put into a different zone instead ("you may
    /// reveal that card and put it on top of your library instead of putting it anywhere
    /// else", CR 701.20a, 614.1a). It's still the same event (a card discarded is still
    /// discarded).
    RevealAndMoveInstead(Destination),
    /// Nothing happens (skip, prevention of the entire event).
    Prevent,
    /// Prevent N damage (a shield that is used up).
    PreventAmount(Value),
    /// "prevent X of that damage" for damage a source would deal to several recipients at
    /// once (Cover of Winter: "If a creature would deal combat damage to you and/or one or
    /// more creatures you control"): X of all the damage each source deals at the same time,
    /// shared among its recipients (Cover of Winter's rulings), rather than X for each.
    PreventPerSource(Value),
    /// Multiply the amount (double damage, double tokens, double counters) ×N.
    Multiply(i32),
    /// Add N to the amount.
    Add(Value),
    /// "those tokens plus [N] [token] are created instead" (CR 614.1a): the token creation
    /// event also creates `count` of these tokens under the same player's control
    /// (`Value::EventAmount` is how many tokens the event creates, "that many").
    PlusTokens { spec: TokenSpec, count: Value },
    /// "that many [token] are created instead" (CR 614.1a, Divine Visitation): the tokens
    /// the event creates have these characteristics instead of their own; everything else
    /// the creating effect specifies (tapped, attacking) still applies.
    TokensInstead { spec: TokenSpec },
    /// "If you would create a Clue, Food, or Treasure token, instead create one of each"
    /// (`each`: that many of each of `specs`, Academy Manufactor), "you may instead create
    /// that many 2/2 green Cat creature tokens with haste or that many 3/1 green Dog
    /// creature tokens with vigilance" (the replacement's controller chooses one of
    /// `specs`, Jinnie Fay) (CR 614.1a): as [`ReplacementAction::TokensInstead`], the
    /// tokens' characteristics are replaced; how the effect creates them still applies.
    TokensInsteadOf { specs: Vec<TokenSpec>, each: bool },
    /// "instead create that many tokens that are copies of enchanted permanent" (Moonlit
    /// Meditation; `of`), "instead choose a creature other than ~ and create that many
    /// tokens that are copies of that creature" (Esix, Fractal Bloom; the replacement's
    /// controller chooses an object matching `choose`) (CR 614.1a, 707.2): the tokens are
    /// copies of that object instead. Nothing is replaced if there's nothing to copy.
    TokenCopiesInstead {
        of: Option<Sel>,
        choose: Option<Filter>,
    },
    /// Subtract N from the amount.
    Subtract(Value),
    /// Redirect damage to the selection.
    Redirect(Sel),
    /// Redirect the next N damage to the selection: a redirection shield that is used up
    /// ("the next 1 damage that would be dealt to ~ this turn is dealt to target creature
    /// you control instead", CR 614.9). Damage beyond what's left of the shield is dealt
    /// to the original recipient.
    RedirectNext(Sel, Value),
    /// Do something else entirely instead.
    Instead(Box<Effect>),
    /// Perform the original event and then an additional effect.
    Also(Box<Effect>),
    /// Perform an additional effect, as the replacement applies, and then the original
    /// event: "instead that damage is dealt, but all other damage already dealt to him is
    /// healed" (what's marked on him then, not what's dealt at the same time, CR 510.2).
    AlsoFirst(Box<Effect>),
    /// Regeneration shield (CR 701.19).
    Regenerate,
    /// Prevent N (or all, when `None`) of the damage, then perform an additional effect
    /// right afterward that can refer to the amount prevented as the event amount
    /// (CR 615.5): "prevent that damage. You gain life equal to the damage prevented this
    /// way."
    PreventAndThen(Option<Value>, Box<Effect>),
    /// Enters transformed, with its back face up (CR 616.1d, 712.11).
    EnterTransformed,
    /// "... reduces it to N instead": a life loss that would bring the player's life total
    /// below N brings it to N. A player who already has less than N life loses life
    /// normally.
    LifeFloor(Value),
    /// "[A permanent tapped for mana] produces [type] instead of any other type"
    /// (CR 106.12b): each mana it would produce is of that type; the amount is unchanged.
    ManaTypeInstead(crate::mana::ManaType),
    /// Other changes to the mana a permanent tapped for mana produces (CR 106.12b; see
    /// `mana_change.rs`): "If a land is tapped for two or more mana, it produces {C}
    /// instead of any other type and amount.", "it produces mana of a color of your choice
    /// instead of any other type", "it produces colorless mana instead of white mana".
    ManaChange(ManaChange),
    /// Prevent part of each damage event (CR 615.1a), evaluated for that event
    /// (`Value::EventAmount` is the damage): "prevent half that damage, rounded up",
    /// "prevent all but 1 of that damage", "you may prevent X of that damage, where X is
    /// ...". Unlike [`ReplacementAction::PreventAmount`] in a one-shot effect, it isn't a
    /// shield that is used up.
    PreventPortion(Value),
    /// The action, and then an instruction performed right after the modified event, with
    /// the object the event was about as "it" (`vars::IT`): "exile it instead. When you
    /// do, create a 2/2 green Wolf creature token" (a reflexive triggered ability each time
    /// the effect applies, CR 603.12, 614.6), "exile it instead. Return it to the
    /// battlefield ... at the beginning of the next end step" (a delayed triggered
    /// ability for each object, CR 603.7).
    Then(Box<ReplacementAction>, Box<Effect>),
}

/// Rule-modifying effects (CR 613.11): restrictions and requirements.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub enum Restriction {
    CantAttack(Filter),
    CantBlock(Filter),
    /// "can't attack or block".
    CantAttackOrBlock(Filter),
    /// "can't attack you" (`planeswalkers`: "or planeswalkers you control"; `battles`:
    /// battles the player protects), and "can't attack unless defending player ..."
    /// (the player it would attack, CR 508.5).
    CantAttackPlayer {
        attackers: Filter,
        defender: PlayerFilter,
        planeswalkers: bool,
        battles: bool,
    },
    /// "can't attack [you or] a permanent you control" (Immortal Obligation, with
    /// [`Restriction::CantAttackPlayer`] for the player), "can't attack Jaces you control":
    /// no planeswalker or battle matching `what`.
    CantAttackPermanents {
        attackers: Filter,
        what: Filter,
    },
    /// "is goaded" as a static ability: goaded by the source's controller for as long as
    /// the effect applies (CR 701.15b).
    Goaded(Filter),
    /// "assigns combat damage equal to its toughness rather than its power" (modifies
    /// CR 510.1a).
    DamageByToughness(Filter),
    /// "assigns no combat damage (this turn)": the creature assigns no combat damage
    /// (CR 510.1a).
    AssignsNoCombatDamage(Filter),
    /// "attacks each combat if able".
    MustAttack(Filter),
    /// "[attackers] attack [defender] (this turn / each combat) if able": a requirement
    /// that each such creature attacks that player (CR 508.1d), e.g. encore's tokens
    /// (CR 702.141a).
    MustAttackPlayer {
        attackers: Filter,
        defender: PlayerFilter,
    },
    /// "[attackers] attack ~ (this turn) if able" (Gideon Jura): a requirement that each
    /// such creature attacks each permanent matching `target` — a planeswalker or battle —
    /// if able (CR 508.1d).
    MustAttackObject {
        attackers: Filter,
        target: Filter,
    },
    /// "blocks each combat if able".
    MustBlock(Filter),
    /// "must be blocked if able" / lure.
    MustBeBlocked(Filter),
    /// Evasion: "can't be blocked" (or except by filter).
    CantBeBlocked(Filter),
    CantBeBlockedBy {
        attacker: Filter,
        blocker: Filter,
    },
    /// "can't be blocked except by two or more creatures" (menace-like).
    MinBlockers {
        attacker: Filter,
        n: u32,
    },
    /// "can't be blocked by more than one creature".
    MaxBlockedBy {
        attacker: Filter,
        n: u32,
    },
    /// "can block an additional creature each combat" / "any number".
    ExtraBlocks {
        blocker: Filter,
        n: Option<u32>,
    },
    /// "can block only creatures with flying".
    CanBlockOnly {
        blocker: Filter,
        attackers: Filter,
    },
    /// "can attack as though it didn't have defender" (overrides CR 702.3b).
    AttackDespiteDefender(Filter),
    /// "~ can attack players who attacked you during their last turn as though it didn't
    /// have defender" (Weathered Sentinels; overrides CR 702.3b for some players): it can
    /// attack a player for whom `players` holds, evaluated with that player as the
    /// iterated player ([`PlayerRef::Iterated`]); not planeswalkers or battles.
    AttackPlayersDespiteDefender {
        attackers: Filter,
        players: Box<Condition>,
    },
    /// "[attackers] can attack as though they had haste" (CR 302.6, 508.1a with 609.4):
    /// they may attack though their controller hasn't controlled them continuously since
    /// their most recent turn began. With `defender`, only those players and planeswalkers
    /// they control ("can attack your opponents and planeswalkers your opponents control
    /// as though those creatures had haste"). See `as_though::may_attack_as_though_haste`.
    AttackAsThoughHaste {
        attackers: Filter,
        defender: Option<PlayerFilter>,
    },
    /// "[blockers] can block as though they were untapped" (CR 509.1a with 609.4).
    BlockAsThoughUntapped(Filter),
    /// "can't attack alone" / "can't block alone" (CR 506.5, 508.1c).
    CantAttackAlone(Filter),
    CantBlockAlone(Filter),
    /// "Until end of turn, ~ can be the target of spells and abilities controlled by
    /// target player as though it didn't have shroud." (Autumn Willow; CR 702.18, 609.4):
    /// spells and abilities controlled by the `by` players may target the objects as though
    /// they didn't have `keyword` (shroud or hexproof).
    TargetableAsThoughNo {
        what: Filter,
        by: PlayerFilter,
        keyword: crate::keywords::KeywordKind,
    },
    /// "~ can't attack unless at least two other creatures attack" (Orcish Conscripts):
    /// the numeric form of "alone", checked on the whole declaration (CR 508.1c). `n` is
    /// at least 1.
    CantAttackUnlessOthersAttack {
        what: Filter,
        n: u32,
    },
    /// "~ can't block unless at least two other creatures block" (CR 509.1b).
    CantBlockUnlessOthersBlock {
        what: Filter,
        n: u32,
    },
    /// "No more than N creatures can attack/block each combat" (CR 508.1c, 509.1b).
    MaxAttackers(u32),
    MaxBlockers(u32),
    /// "All creatures able to block [filter] do so" (a blocking requirement for each
    /// creature able to block it, CR 509.1c).
    MustBeBlockedByAll(Filter),
    /// "[blocker] blocks [attacker] this combat if able" (provoke, CR 702.39a): a
    /// requirement that each such creature blocks each such attacker (CR 509.1c).
    MustBlockAttacker {
        blocker: Filter,
        attacker: Filter,
    },
    /// "Each player may attack only the nearest opponent in the [chosen] direction and
    /// planeswalkers controlled by that opponent" (CR 508.1c): no other player, none of
    /// their planeswalkers, and no battle. Only declared attackers are restricted (CR
    /// 508.4c). See `seats.rs`.
    AttackOnlyNearestOpponent {
        side: SeatSide,
    },
    /// "[attackers] can't attack [defender] (or planeswalkers they control) unless their
    /// controller pays [cost] for each ..." (CR 508.1d, 508.1h).
    AttackCost {
        attackers: Filter,
        defender: PlayerFilter,
        planeswalkers: bool,
        cost: Cost,
    },
    /// "[blockers] can't block unless their controller pays [cost] for each blocking
    /// creature" (CR 509.1c, 509.1d).
    BlockCost {
        blockers: Filter,
        cost: Cost,
    },
    CantBeTargeted {
        what: Filter,
        by: TargetRestriction,
    },
    PlayerCantBeTargeted {
        who: PlayerFilter,
        by: TargetRestriction,
    },
    /// "can't cast spells" (matching filter).
    CantCast {
        who: PlayerFilter,
        what: Filter,
    },
    /// "can't activate abilities" of matching sources (non-mana unless specified).
    CantActivate {
        who: PlayerFilter,
        sources: Filter,
        include_mana: bool,
    },
    /// "can't be countered".
    CantBeCountered(Filter),
    /// "[spells] can't be copied" (CR 113.6g, 707.10): "This spell can't be copied." on an
    /// instant or sorcery, functioning on the stack. See `rule_statics::cant_be_copied`.
    CantBeCopied(Filter),
    /// "[objects] can't enter the battlefield" (CR 608.3e). Handled exactly like
    /// [`Restriction::CantEnter`] (CR 614.17d).
    CantEnterBattlefield(Filter),
    /// "doesn't untap during its controller's untap step".
    DoesntUntap(Filter),
    /// "[Permanents] don't untap during [a player]'s untap step": the permanents matching
    /// `what`, whoever controls them, don't untap during the untap step of a player
    /// matching `who` (CR 502.3) — "Creatures don't untap during target player's next
    /// untap step" (Blinding Beam) covers creatures other players control that would
    /// untap then (Seedborn Muse), as its ruling says.
    DoesntUntapDuringUntapStepOf {
        who: PlayerFilter,
        what: Filter,
    },
    /// "[Players] can't untap more than [n] [objects] during their untap steps"
    /// (modifies CR 502.3).
    MaxUntaps {
        who: PlayerFilter,
        what: Filter,
        n: u32,
    },
    /// "Untap [permanents you control] during each other player's untap step": they untap
    /// along with the active player's permanents (CR 502.3).
    UntapDuringOthersUntapSteps(Filter),
    /// "can't gain life".
    CantGainLife(PlayerFilter),
    /// "can't lose life".
    CantLoseLife(PlayerFilter),
    /// "can't lose the game" / "can't win the game".
    CantLoseGame(PlayerFilter),
    CantWinGame(PlayerFilter),
    /// "can't draw more than one card each turn" etc.
    MaxDrawsPerTurn(PlayerFilter, u32),
    /// "can't cast more than one spell each turn".
    MaxSpellsPerTurn(PlayerFilter, u32),
    /// "Each player can't cast more than one noncreature spell each turn.", "Each player
    /// who has cast a nonartifact spell this turn can't cast additional nonartifact
    /// spells.": a player who has cast `n` spells matching `what` this turn can't cast
    /// another one (counting spells cast before the effect began, CR 601.3).
    MaxSpellsOfKindPerTurn {
        who: PlayerFilter,
        what: Filter,
        n: u32,
    },
    /// "can't be sacrificed".
    CantBeSacrificed(Filter),
    /// "Players can't pay life [or sacrifice (permanents)] to cast spells or activate
    /// abilities [that aren't mana abilities]" (Karn's Sylex, Yasharn, Angel of
    /// Jubilation; CR 118.3, 119.4): the players `who` describes can't pay life (with
    /// `life`) nor sacrifice permanents matching `sacrifice` to pay the costs of casting
    /// spells or activating abilities (with `mana_abilities`, mana abilities too). Costs
    /// paid as a spell or ability resolves aren't affected. See `rule_statics::payment`.
    CantPayToCastOrActivate {
        who: PlayerFilter,
        life: bool,
        sacrifice: Option<Filter>,
        mana_abilities: bool,
    },
    /// "Spells and abilities your opponents control can't cause you to sacrifice
    /// permanents" (Sigarda, Host of Herons), "Triggered abilities you control can't cause
    /// you to sacrifice or exile creature tokens you control" (The Master, Multiplied):
    /// the spells and abilities `by` describes can't make their controller's opponent (or
    /// controller) sacrifice permanents matching `what` (CR 701.21), nor, with `exile`,
    /// exile them. See `rule_statics::sacrifice_causes`.
    CantCauseSacrifice {
        what: Filter,
        by: SacrificeCauses,
        exile: bool,
    },
    /// "[objects] can't be regenerated [this turn]": regeneration shields and effects
    /// don't apply when they're destroyed (CR 701.19c).
    CantBeRegenerated(Filter),
    /// "[objects] can't enter the battlefield" (CR 614.17d), checked against the object as
    /// it would exist on the battlefield.
    CantEnter(Filter),
    /// "[cards] in [zones] can't enter the battlefield" (Kunoros, Hound of Athreos;
    /// Grafdigger's Cage): checked against the card as it exists in that zone, before it
    /// would move (so a noncreature card entering as a copy of a creature isn't stopped).
    CantEnterFrom {
        what: Filter,
        zones: Vec<ZoneKind>,
    },
    /// "can't be the target of spells or abilities your opponents control" is CantBeTargeted.
    /// "damage can't be prevented".
    DamageCantBePrevented,
    /// "Damage [sources matching the filter] would deal can't be prevented" (CR 615.12).
    SourceDamageCantBePrevented(Filter),
    /// "Damage that would be dealt to that creature this turn can't be prevented or dealt
    /// instead to another permanent or player." (Whippoorwill): damage to objects matching
    /// the filter can't be prevented (CR 615.12) nor redirected (CR 614.9).
    DamageToCantBePreventedOrRedirected(Filter),
    /// "If ~ would deal damage to a creature, that damage can't be prevented or dealt
    /// instead to another permanent or player." (Lava Burst): damage from `source` to
    /// objects matching `to` can't be prevented nor redirected.
    SourceDamageToCantBePreventedOrRedirected {
        source: Filter,
        to: Filter,
    },
    /// "Combat damage [that would be dealt by sources matching the filter] can't be
    /// prevented" (CR 615.12): only combat damage (CR 120.2a).
    CombatDamageCantBePrevented(Filter),
    /// "can't transform".
    CantTransform(Filter),
    /// "[permanents] can't be turned face up" (CR 708.7): not by a special action
    /// (morph, disguise, a manifested or cloaked creature's mana cost, CR 702.37e,
    /// 702.168d, 701.40b, 701.58b) nor by an effect. See `rule_statics::face_up`.
    CantTurnFaceUp(Filter),
    /// "can't search libraries".
    CantSearch(PlayerFilter),
    /// Cast spells only at sorcery speed etc.
    SorcerySpeedOnly(PlayerFilter),
    /// "can't play lands".
    CantPlayLands(PlayerFilter),
    /// "can't play lands [with a quality]": land cards matching the filter (judged by the
    /// characteristics of the face played) can't be played by those players.
    CantPlayLandCards {
        who: PlayerFilter,
        what: Filter,
    },
    /// "While [a player] is choosing targets as part of casting a spell or activating an
    /// ability, that player must choose at least one [object] if able" (CR 601.2c).
    MustTarget {
        chooser: PlayerFilter,
        what: Filter,
    },
    /// "[objects] can't become untapped / phase in / be turned face up / be equipped /
    /// be enchanted by other Auras / become suspected": an action the rules would
    /// otherwise allow doesn't happen to them (see `prohibitions.rs`).
    CantBe {
        what: Filter,
        action: ObjectAction,
    },
    /// "can only attack alone" (CR 506.5): it can attack only if no other creatures
    /// attack.
    AttackOnlyAlone(Filter),
    /// "No more than N creatures can attack you each combat" (`player`), "... can attack
    /// ~ each combat" (`object`): a limit on the creatures attacking that player or
    /// planeswalker (CR 508.1c).
    MaxAttackersAgainst {
        player: Option<PlayerFilter>,
        object: Option<Filter>,
        n: u32,
    },
    /// "[attacker] must be blocked by [a Dalek] if able": a requirement that a creature
    /// matching `blocker` blocks it (CR 509.1c).
    MustBeBlockedBy {
        attacker: Filter,
        blocker: Filter,
    },
    /// "[attacker] must be blocked by two or more creatures if able" (`min` 2), "... by
    /// exactly one creature if able" (`min` 1, `max` 1): a requirement on how many
    /// creatures block it (CR 509.1c).
    BlockerCountRequirement {
        attacker: Filter,
        min: u32,
        max: Option<u32>,
    },
    /// "If a creature you control attacks, ~ also attacks if able", "If ~ attacks, all
    /// creatures you control attack if able": each creature matching `attackers` attacks
    /// if able if another creature matching `triggers` attacks (with `same_controller`,
    /// one its controller controls) (CR 508.1d).
    AttackTogether {
        attackers: Filter,
        triggers: Filter,
        same_controller: bool,
    },
    /// "[creatures] attack a player other than [players] if able" (the second requirement
    /// of goad, CR 701.15b, without goading).
    MustAttackOtherThan {
        attackers: Filter,
        players: PlayerFilter,
    },
    /// "[players] can't block with more than one creature (this combat)" (CR 509.1b).
    MaxBlockersOf {
        who: PlayerFilter,
        n: u32,
    },
    /// "For each creature you control, you may have that creature assign its combat damage
    /// as though it weren't blocked" (`may`: its controller chooses for each creature just
    /// before it assigns combat damage), "X target blocked creatures assign their combat
    /// damage this turn as though they weren't blocked" (no choice): a rule, not an ability
    /// the creatures have (CR 510.1c; see `kw::assign_as_though_unblocked`).
    AssignAsThoughUnblocked {
        what: Filter,
        may: bool,
    },
    /// "~ can block an additional creature each combat for each Equipment attached to ~":
    /// a number of additional blocks counted as blockers are declared (CR 509.1a).
    ExtraBlocksCounted {
        blocker: Filter,
        n: Value,
    },
    /// "~ can't attack unless a black or green creature also attacks" (CR 508.1c): each
    /// such creature can attack only if another creature matching `companion` (relative
    /// to the source) attacks too (Scarred Puma ruling: "other than itself").
    AttackOnlyWith {
        attackers: Filter,
        companion: Filter,
    },
    /// "~ can't block unless a creature with greater power also blocks" (CR 509.1b).
    BlockOnlyWith {
        blockers: Filter,
        companion: Filter,
    },
    /// "~ can't block creatures with power 2 or greater unless you pay {1}", "Nonblue
    /// creatures can't block creatures you control unless their controller pays 1 life for
    /// each blocking creature they control", "Enchanted creature can't be blocked unless
    /// defending player pays {1} for each creature they control that's blocking it": each
    /// creature matching `blockers` that blocks a creature matching `attackers` costs its
    /// controller `cost` (once per blocking creature; CR 509.1c-d).
    BlockCostAgainst {
        blockers: Filter,
        attackers: Filter,
        cost: Cost,
    },
    /// "Each opponent must attack [you or a planeswalker you control] with at least one
    /// creature each combat if able": a requirement on the attacking player's declaration
    /// as a whole (CR 508.1d): at least one of their creatures attacks (with `defender`,
    /// attacks that player, or with `planeswalkers` a planeswalker they control).
    PlayerMustAttack {
        players: PlayerFilter,
        defender: Option<PlayerFilter>,
        planeswalkers: bool,
    },
    /// "~ can't be blocked unless all creatures defending player controls block it": it
    /// can't be blocked except by at least `n` creatures (menace-like, CR 509.1b).
    MinBlockersCounted {
        attacker: Filter,
        n: Value,
    },
    /// "~ can block Dragons as though it had reach", "can block creatures with landwalk
    /// abilities as though they didn't have those abilities", "can block creatures with
    /// shadow as though they didn't have shadow" (CR 509.1b with 609.4): the evasion
    /// ability `evasion` of attackers matching `attackers` doesn't stop it from blocking
    /// them.
    BlockIgnoringEvasion {
        blocker: Filter,
        attackers: Filter,
        evasion: crate::keywords::KeywordKind,
    },
    /// "~ can't attack a player it has already attacked this turn" (CR 508.1c, 508.6).
    CantAttackPlayerAgain(Filter),
    /// "can't block creatures with power greater than this"...
    Custom(SmolStr),
}

/// How an object relates to others in combat ([`Filter::BlockRelation`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum BlockRel {
    /// It blocks (or blocked) one of them.
    Blocking,
    /// It's (or was) blocked by one of them.
    BlockedBy,
    /// Either.
    BlockingOrBlockedBy,
    /// An attacking creature that has become blocked only by them: blocked by one of them
    /// and by no other creature (in the history the relation looks at).
    BlockedOnlyBy,
}

/// When a [`Filter::BlockRelation`] holds.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum BlockWhen {
    /// Now (current blocks).
    Now,
    /// At some point in the current combat, even if a creature was removed from combat
    /// or left the battlefield since.
    ThisCombat,
    /// At some point this turn.
    ThisTurn,
}

/// The land plays of "You may play any number of lands on each of your turns." (Fastbond;
/// CR 305.2): unbounded, as [`StaticEffect::AdditionalLandPlays`]' count.
pub const ANY_NUMBER_OF_LANDS: u32 = u32::MAX;

/// Something that can't happen to an object ([`Restriction::CantBe`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum ObjectAction {
    /// "can't become untapped" (CR 701.26b: it doesn't untap, by any means).
    Untapped,
    /// "can't phase in" (CR 702.26).
    PhasedIn,
    /// "can't phase out" (CR 702.26).
    PhasedOut,
    /// "can't be equipped" (CR 301.5c).
    Equipped,
    /// "can't be enchanted by other Auras" (CR 303.4).
    EnchantedByOtherAuras,
    /// "can't become suspected" (CR 701.60).
    Suspected,
    /// "can't be enchanted" (CR 303.4): no Aura can become attached to it, and an Aura
    /// attached to it is attached illegally (CR 303.4c).
    Enchanted,
    /// "can't be enchanted. This effect doesn't remove Auras already attached to [them]"
    /// (Guardian Beast): no Aura can become attached to it; Auras already attached stay.
    NewlyEnchanted,
    /// "can't be beamed up" (CR 702.196b): it can't be returned to its owner's hand to pay
    /// a beam me up cost.
    BeamedUp,
    /// "other players can't gain control of [them]" (Guardian Beast): effects that would
    /// give a player other than the restriction's controller control of it don't (its
    /// rulings: sacrificing it isn't stopped).
    ControlGainedByOthers,
}

/// The spells and abilities a [`Restriction::CantCauseSacrifice`] is about, relative to
/// the controller of its source.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum SacrificeCauses {
    /// "Spells and abilities your opponents control".
    OpponentsSpellsAndAbilities,
    /// "Triggered abilities you control".
    YourTriggeredAbilities,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub enum TargetRestriction {
    /// Hexproof-like: by spells/abilities opponents control.
    Opponents,
    /// Shroud-like: by any spell or ability.
    Any,
    /// By sources matching the filter (protection-like).
    Sources(Filter),
    /// By spells and abilities the restriction's controller's opponents control whose
    /// sources match the filter ("black or red spells your opponents control",
    /// "abilities your opponents control").
    OpponentsSources(Filter),
    /// "spells or activated abilities": any spell or activated ability, not triggered
    /// abilities (CR 113.3b-c).
    SpellsOrActivatedAbilities,
}

/// Cost modification static effects (CR 601.2f).
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct CostModifier {
    /// Spells (or abilities) affected.
    pub applies_to: CostTarget,
    /// Whose spells ("spells you cast", "spells your opponents cast").
    pub who: PlayerRel,
    pub change: CostChange,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub enum CostTarget {
    Spells(Filter),
    /// Activated abilities of sources matching.
    Abilities(Filter),
    /// The source itself (a spell that costs less, e.g. affinity-like).
    ThisSpell,
    /// Specific: "Equip abilities", "ninjutsu abilities".
    Keyword(KeywordKind),
    /// "[Keyword] abilities of [sources matching]" ("Exhaust abilities of other permanents
    /// you control", Boom Scholar).
    KeywordAbilitiesOf(KeywordKind, Filter),
    /// Loyalty abilities of sources matching (CR 606.4).
    LoyaltyAbilities(Filter),
    /// Activated abilities chosen by kind, source, targets and order ("Abilities your
    /// opponents activate that target a Merfolk you control", "the first equip ability you
    /// activate each turn"); see `activation_costs.rs`.
    ActivatedAbilities(Box<AbilityScope>),
}

/// Which activated abilities a cost change or an activation permission applies to.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct AbilityScope {
    /// The abilities' sources, relative to the effect's source.
    pub sources: Filter,
    pub class: AbilityClass,
    /// "that aren't mana abilities".
    pub nonmana: bool,
    /// "that target [filter]": one of the ability's targets matches (CR 601.2f: targets
    /// are chosen before the total cost is determined).
    pub targeting: Option<Filter>,
    /// "the first [such] ability you activate each turn".
    pub first_each_turn: bool,
}

impl AbilityScope {
    pub fn new(sources: Filter, class: AbilityClass) -> Self {
        AbilityScope {
            sources,
            class,
            nonmana: false,
            targeting: None,
            first_each_turn: false,
        }
    }
}

/// Which abilities of other objects [`Modification::AddAbilitiesOf`] gives: "all activated
/// abilities", "all activated and triggered abilities", "all loyalty abilities", "...
/// except mana abilities", "... except for loyalty abilities".
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct AbilitySelection {
    pub activated: bool,
    pub triggered: bool,
    /// Only activated abilities of this class ("all loyalty abilities").
    pub only: Option<AbilityClass>,
    /// Not activated abilities of this class ("except mana abilities").
    pub except: Option<AbilityClass>,
}

impl AbilitySelection {
    pub const ACTIVATED: AbilitySelection = AbilitySelection {
        activated: true,
        triggered: false,
        only: None,
        except: None,
    };
    pub const ACTIVATED_AND_TRIGGERED: AbilitySelection = AbilitySelection {
        activated: true,
        triggered: true,
        only: None,
        except: None,
    };
}

/// Activation instructions an effect that gives activated abilities includes for them
/// (CR 113.10a): see [`Modification::AddAbilitiesOf`].
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct GainedTerms {
    /// "You may activate each of those abilities only once each turn" (CR 602.5b): each
    /// gained ability, as acquired from that object (CR 602.5c).
    #[serde(default)]
    pub max_per_turn: Option<u32>,
    /// "You may spend [blue] mana as though it were mana of any color to activate those
    /// abilities" (CR 609.4b): the mana types that may be spent so (empty: any).
    #[serde(default)]
    pub spend_as_any_color: Option<Vec<crate::mana::ManaType>>,
}

impl GainedTerms {
    pub fn is_empty(&self) -> bool {
        self.max_per_turn.is_none() && self.spend_as_any_color.is_none()
    }

    /// `act` with these terms.
    pub fn apply(&self, act: &mut ActivatedAbility) {
        if let Some(n) = self.max_per_turn {
            act.max_per_turn = Some(act.max_per_turn.map_or(n, |m| m.min(n)));
        }
        if let Some(t) = &self.spend_as_any_color {
            act.spend_as_any_color = Some(t.clone());
        }
    }
}

/// A kind of activated ability.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum AbilityClass {
    Any,
    /// Loyalty abilities (CR 606).
    Loyalty,
    /// Mana abilities (CR 605).
    Mana,
    /// Abilities a keyword defines ("equip abilities", "cycling costs").
    Keyword(KeywordKind),
}

/// "You may activate [abilities] any time you could cast an instant", "... twice each
/// turn rather than only once", "... as though those creatures had haste": a permission
/// that relaxes when or how often its controller may activate abilities (CR 602.5d,
/// 606.3, 302.6 with 609.4); see `activation_costs.rs`.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ActivationPermission {
    pub scope: AbilityScope,
    /// Instant timing instead of sorcery timing (CR 602.5d, 606.3).
    pub instant_timing: bool,
    /// How many times each turn the loyalty abilities of each permanent may be activated
    /// (CR 606.3: once).
    pub loyalty_per_turn: Option<u32>,
    /// {T}/{Q} abilities of creatures as though they had haste (CR 302.6, 609.4).
    pub as_though_haste: bool,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub enum CostChange {
    /// Costs {N} more.
    IncreaseGeneric(Value),
    /// Costs {N} less (generic only).
    ReduceGeneric(Value),
    /// Costs specific mana more ("costs {W} more").
    IncreaseMana(ManaCost),
    /// Costs specific colored mana less.
    ReduceColored(Color, Value),
    /// Costs {N} less, but "this effect can't reduce the mana in that cost to less than
    /// one mana" (Training Grounds): never reduces a cost with no generic mana, and never
    /// adds mana to one.
    ReduceGenericMinOne(Value),
    /// Costs the given mana symbols less (CR 118.7a–g). `colored_only`: "This effect
    /// reduces only the amount of colored mana you pay."
    ReduceMana { mana: ManaCost, colored_only: bool },
    /// Additional non-mana cost ("As an additional cost to cast spells, pay 2 life").
    AdditionalCost(Cost),
    /// "You may pay X rather than pay this spell's mana cost."
    AlternativeCost(Cost),
    /// An alternative cost that also lets the spell be cast as though it had flash: "You
    /// may cast creature spells with mana value 3 or less by paying {E} rather than paying
    /// their mana costs. If you cast a spell this way, you may cast it as though it had
    /// flash." (CR 118.9, 601.3c; see `kw/offered_costs.rs`).
    AlternativeCostWithFlash(Cost),
    /// "You may cast this spell as though it had flash if you pay [cost] more to cast it"
    /// (CR 601.3c).
    FlashForAdditionalCost(Cost),
    /// "As an additional cost to cast this spell, you may [cost]": an optional additional
    /// cost announced as the spell is cast (CR 601.2b), recorded as `name` in the spell's
    /// `CastInfo::paid` if it's paid (see `cost_choices.rs`).
    OptionalAdditionalCost { name: SmolStr, cost: Cost },
    /// "As an additional cost to cast this spell, [cost] or [cost]": the player chooses
    /// which one to pay as the spell is cast (CR 601.2b); the chosen option's name is
    /// recorded in the spell's `CastInfo::paid` (see `cost_choices.rs`).
    AdditionalCostChoice(Vec<(SmolStr, Cost)>),
    /// "You can spend mana of any type to cast creature spells." (CR 609.4b, 118.14): the
    /// cost doesn't change, but each of its mana symbols can be paid with mana of any type.
    SpendAnyType,
    /// A rule the text of a spell or activated ability makes about announcing or paying
    /// its own cost ("X can't be 0.", "Spend only black mana on X.", "You can't spend mana
    /// to cast this spell."): the cost doesn't change (see `payment_rules.rs`).
    Rule(CostRule),
}

/// A rule about announcing or paying the cost of the spell or activated ability whose text
/// states it (see `payment_rules.rs`).
#[derive(Clone, Debug, Serialize, Deserialize)]
pub enum CostRule {
    /// "X can't be 0." (CR 107.3a): the least value that may be announced for X.
    XAtLeast(u32),
    /// "X can't be greater than the number of players in the game." (CR 107.3a, 601.2b):
    /// the greatest value that may be announced for X, determined as X is announced.
    XAtMost(Box<Value>),
    /// "X is the number of artifact and/or creature cards in an opponent's graveyard as
    /// you cast this spell." (Spoils of War, CR 107.3c): X is exactly the value for one of
    /// the players matching, `value` evaluated with each as the iterated player; the
    /// caster announces which by announcing X (interpretation `x-defined-for-a-player`).
    XOneOf(PlayerFilter, Box<Value>),
    /// "Spend only black mana on X.", "Spend only black and/or red mana on X.", "Spend
    /// only colored mana on X.": only mana of these colors may pay the part of the cost
    /// that X represents (CR 107.3a, 601.2h). It's still generic mana (cost reductions
    /// may reduce it, and life can't pay it). `distinct`: "No more than one mana of each
    /// color may be spent this way."
    XOnlyColors { colors: ColorSet, distinct: bool },
    /// "You can't spend mana to cast this spell." (Hogaak, Arisen Necropolis): no mana may
    /// pay its total cost, so only other ways of paying it can (CR 601.2h): convoke, delve,
    /// and life where an effect lets a mana symbol be paid with life (CR 118.3).
    NoMana,
    /// "Spend only mana produced by basic lands to cast ~." (Imperiosaur): only mana from
    /// a source matching the filter may pay the spell's total cost (CR 601.2h). The source
    /// is checked as it last existed.
    OnlyManaFrom(crate::mana::SpendFilter),
    /// "Spend only mana of the chosen color to activate this ability." (Throne of Eldraine):
    /// only mana of the color chosen for the source may pay the ability's (generic) mana
    /// cost; none may without a choice (CR 607.5a).
    OnlyChosenColor,
    /// A rule that applies only when the spell is cast a particular way ("Spend only mana
    /// produced by Treasures to cast it this way." after an alternative cost, Security
    /// Rhox; "If you cast ~ this way, X can't be 0." after flashback, Light Up the Night).
    CastThisWay { way: CastWay, rule: Box<CostRule> },
    /// "For each mana in this ability's activation cost, you may tap an untapped creature
    /// you control rather than pay that mana." (Heirloom Epic): as the ability's total cost
    /// is paid (CR 602.1e: the modification applies to the total cost, increases and
    /// reductions included), its activator may tap untapped permanents matching the filter
    /// (relative to the source), each rather than pay one mana of it; no more than the
    /// mana in that cost (Heirloom Epic's rulings). They're tapped as the total cost is
    /// paid, after mana abilities are activated (CR 601.2g–h). See
    /// `cast_rules::pay_activation_otherwise`.
    TapRatherThanPayMana(Filter),
}

/// A way of casting a spell that a [`CostRule::CastThisWay`] names.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum CastWay {
    /// With a keyword's alternative cost or permission (flashback, ...).
    Keyword(crate::keywords::KeywordKind),
    /// With an alternative cost the spell's own text offers ("You may pay {R}{G} rather
    /// than pay this spell's mana cost").
    OwnAlternativeCost,
}

impl PartialEq for CostRule {
    fn eq(&self, other: &Self) -> bool {
        // (`Value` has no equality of its own: compared as data.)
        serde_json::to_string(self).ok() == serde_json::to_string(other).ok()
    }
}

impl Eq for CostRule {}

/// Static abilities (CR 604) and what they do.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub enum StaticEffect {
    /// A characteristic-changing continuous effect applied to objects matching `affected`
    /// (relative to the source).
    Continuous {
        affected: Filter,
        mods: Vec<Modification>,
    },
    /// Effects on players ("You have hexproof", "Your maximum hand size is ...").
    PlayerEffect {
        affected: PlayerFilter,
        effect: PlayerModification,
    },
    Restriction(Restriction),
    CostModifier(CostModifier),
    Replacement(ReplacementDef),
    /// A permission that relaxes activation timing or limits (CR 602.5d, 606.3, 302.6).
    ActivationPermission(ActivationPermission),
    /// Permission to play/cast cards from a zone ("You may play lands from the top of your
    /// library", "You may cast spells from your graveyard").
    PlayPermission(PlayPermission),
    /// Can be cast as though it had flash (a filter of spells).
    FlashPermission {
        who: PlayerRel,
        what: Filter,
    },
    /// "If [cause] causes a triggered ability of [sources] to trigger, that ability triggers
    /// an additional time" (CR 603.2d). `cause: None` means any trigger event.
    AdditionalTrigger {
        sources: Filter,
        cause: Option<Box<TriggerCond>>,
    },
    /// "You may spend [types] mana as though it were mana of any color to pay [costs]"
    /// (CR 602.1e). An empty list means mana of any type.
    SpendAsAnyColor {
        applies_to: CostTarget,
        types: Vec<ManaType>,
    },
    /// An action a player may take with this card from their opening hand (CR 103.6):
    /// with no delayed ability, "you may begin the game with it on the battlefield";
    /// otherwise "you may reveal this card from your opening hand. If you do, [delayed
    /// triggered ability]", whose source is this card (CR 603.7g).
    OpeningHand {
        delayed: Option<Box<(TriggerCond, Body)>>,
        /// "If ~ is in your opening hand and you're not the starting player, ..." (Gemstone
        /// Caverns): only a player who isn't the starting player may take the action
        /// (CR 103.1, 103.6).
        #[serde(default)]
        not_starting_player: bool,
        /// "... with a luck counter on it": counters the permanent begins the game with
        /// (CR 103.6a, 122.6).
        #[serde(default)]
        counters: Vec<(CounterKind, u32)>,
        /// "If you do, exile a card from your hand.": an instruction the player performs
        /// right after beginning the game with it on the battlefield.
        #[serde(default)]
        then: Option<Box<Effect>>,
    },
    /// "If this card is your commander, choose a color before the game begins" (CR 607.2p):
    /// the choice is linked to the characteristic-defining ability in the same paragraph
    /// and persists as the card changes zones.
    PregameChoice {
        kind: ChoiceKind,
        only_if_commander: bool,
    },
    /// "Before you shuffle your deck to start the game, you may reveal this card from your
    /// deck and exile [a card matching `what`] you drafted that isn't in your deck"
    /// (CR 607.2n). Functions in the library before the game begins.
    BeforeShuffleExile {
        what: Filter,
        /// "exile three or more creature cards you drafted that aren't in your deck"
        /// (Volatile Chimera): any number, at least this many; 0 for exactly one.
        #[serde(default)]
        at_least: u32,
    },
    /// Companion (CR 702.139a): the condition the owner's starting deck must fulfill for
    /// this card to be revealed as their companion before the game (CR 103.2b).
    Companion(crate::start::DeckCondition),
    /// "Any time you could mulligan and this card is in your hand, you may [effect]"
    /// (CR 103.5b). Functions in the hand while mulligans are declared.
    AnyTimeCouldMulligan(Box<Effect>),
    /// A static ability that functions on the stack and creates a delayed triggered ability
    /// as the permanent spell resolves and the permanent enters (CR 608.3g), e.g. dash's
    /// "return it to its owner's hand at the beginning of the next end step". The
    /// condition is checked against the spell ("if it was cast for its dash cost").
    DelayedTriggerAsEnters {
        condition: Option<Condition>,
        trigger: TriggerCond,
        body: Body,
    },
    /// A special action players may take any time they have priority (CR 116.2d, 116.2e):
    /// "You may discard this card any time you could cast an instant", "Any player may pay
    /// {2} for that player to ignore this effect until end of turn".
    SpecialAction(SpecialActionDef),
    /// "You may look at the top card of your library any time."
    LookAtTopCard(PlayerRel),
    /// "Play with the top card of your library revealed."
    RevealTopCard(PlayerRel),
    /// Additional land plays per turn ([`ANY_NUMBER_OF_LANDS`]: "You may play any number
    /// of lands on each of your turns.").
    AdditionalLandPlays(PlayerRel, u32),
    /// How coins are flipped and dice are rolled, and die-roll modifiers (CR 705, 706).
    Dice(crate::dice::DiceStatic),
    /// "Cast this spell only [condition]" — e.g. "only during combat before blockers are
    /// declared" (CR 506.8). Checked from the card itself while it's being cast.
    CastOnlyIf(Condition),
    /// "~ can be attached only to a [filter]" (Gate Smasher, Konda's Banner): an Equipment
    /// that can't legally be attached to other objects (CR 301.5, 701.3b, 704.5n).
    AttachOnlyTo(Filter),
    /// An optional cost to attack with the source, paid "as it attacks" (CR 508.1g), e.g.
    /// "You may exert this creature as it attacks. When you do, [then]."
    OptionalAttackCost {
        cost: Cost,
        then: Option<Box<Body>>,
    },
    /// "Enchant [filter]" is a keyword; this covers "can be attached only to ..." etc.
    /// Mana abilities that tap for more: handled via Replacement(ProduceMana).
    /// "Prevent all combat damage that would be dealt ..." is a Replacement.
    /// Custom behavior implemented in code, by name.
    Custom(SmolStr),
    /// "If you cast a spell this way, it gains [ability]": spells matching `what` that a
    /// player casts from `zone` using a permission from this object gain the
    /// modifications; they last until the end of the game, even after the spell becomes a
    /// permanent and even if this object leaves (CR 611.3d).
    CastGrant {
        zone: ZoneKind,
        what: Filter,
        mods: Vec<Modification>,
    },
    /// "The "legend rule" doesn't apply [to tokens you control]" (CR 704.5j): legendary
    /// permanents matching the filter (relative to the source) are left out of the legend
    /// rule (see `legend_rule.rs`).
    LegendRuleExempt(Filter),
    /// "Damage isn't removed from [permanents matching the filter] during cleanup steps"
    /// (an exception to CR 514.2; see `rule_statics::cleanup_damage`).
    DamageNotRemoved(Filter),
    /// "Counters remain on ~ as it moves to any zone other than a player's hand or library"
    /// (an exception to CR 122.2 and 400.7; see `rule_statics::counters_remain`).
    CountersRemain,
    /// A rule-modifying static ability that changes one game rule for the objects or
    /// players it names ("Planeswalkers you control aren't put into their owners'
    /// graveyards for having 0 loyalty"): see [`GameRule`].
    Rule(GameRule),
}

/// One game rule a static ability or a resolved effect changes (CR 604.1, 613.11): an
/// exception to a rule of the Comprehensive Rules or a change to how it applies, scoped to
/// the objects or players it names.
///
/// # Where they come from
///
/// * A static ability [`StaticEffect::Rule`] (with the ability's own condition, "As long
///   as you control a creature, ..."), collected while its ability functions.
/// * A resolved spell or ability's effect for a duration ([`Effect::AddPlayerEffect`] with
///   [`PlayerModification::Rule`], "... this turn", "... this combat"), collected for each
///   player it affects for as long as it lasts; it may have a condition ("if ~ is
///   untapped") and may apply only the next time ("once").
///
/// `layers.rs` (`collect_statics`) gathers the active ones into `g.statics.rules`
/// ([`crate::game_rules::ActiveRule`]: the rule, its source and the player it's relative
/// to), with no change needed there for a new variant; both kinds of conditions are
/// checked there, so an active rule's condition holds. Every filter and player filter in
/// a rule is evaluated relative to that source and player (`ActiveRule::ctx`,
/// `Ctx::new(Some(source), player)`): "you" is the static ability's controller, or the
/// player a resolved effect affects. The collection is as of the last `recompute`.
///
/// # Adding a variant
///
/// 1. Add the variant here, with the rule it changes (cite the CR) and its scope as a
///    [`Filter`] (objects) or [`PlayerFilter`] (players).
/// 2. Read it where the engine applies that rule, through a query helper in
///    `crate::game_rules` (add one there, next to the others): never by card name. A rule
///    a resolved effect can give "the next time" (`once`) ends that effect in the query
///    that applies it (`end_effect`; see `adapts_ignoring_counters`). A rule about events
///    that happen at the same time is read once for all of them (see
///    `ZoneState::damage_batch_as_infect`).
/// 3. Lock references to chosen objects or players of a resolved effect in
///    `game_rules::lock` (targets become `Filter::Objects`; class phrases such as "spells
///    you control" stay as they are, CR 611.2c).
/// 4. Parse the wording in an `oracle/patterns/game_rules*.rs` file (a `StaticPattern` for
///    a static ability; an `EffectPattern` producing [`Effect::AddPlayerEffect`] with
///    [`PlayerModification::Rule`] for a resolved effect), and render it in
///    `oracle/render/game_rules.rs` (`game_rule`, and `game_rule_effect` for a resolved
///    effect's wording) so the card round-trips.
/// 5. Test it on the card (`tests/cards/`) and on a neutral wording of each scope the
///    pattern accepts (`tests/cr/r613_011_game_rule_grammar.rs`).
#[derive(Clone, Debug, Serialize, Deserialize)]
pub enum GameRule {
    /// "[Permanents] can't be attacked" (The Aetherspark): they aren't among the
    /// planeswalkers and battles a creature can attack (CR 506.3c, 508.1b); one already
    /// being attacked stays attacked.
    CantBeAttacked(Filter),
    /// "You can't be attacked" (Personal Decoy), "you can't be attacked except by creatures
    /// with flying and/or islandwalk" (Island Sanctuary): the players `who` can't be
    /// declared as the player a creature attacks, unless the creature matches `except` (a
    /// restriction on the declaration of attackers, CR 508.1b-c; not on creatures put onto
    /// the battlefield attacking, CR 508.4c: register `player-cant-be-attacked-at-declaration`).
    PlayersCantBeAttacked {
        who: PlayerFilter,
        #[serde(default)]
        except: Option<Filter>,
    },
    /// "Attacking doesn't cause [creatures] to tap" (Johan): they don't tap as they're
    /// declared as attackers (CR 508.1f), as though they had vigilance.
    AttacksWithoutTapping(Filter),
    /// "Lethal damage dealt to [creatures] is determined by their power rather than their
    /// toughness" (Zilortha): lethal damage for the state-based action (CR 704.5g),
    /// trample and every other "lethal damage" (CR 120.6, 702.19b) is their power.
    LethalDamageByPower(Filter),
    /// "[Creatures] can't be destroyed by lethal damage unless lethal damage dealt by a
    /// single source is marked on [them]" (Ogre Enforcer): an exception to CR 704.5g.
    LethalDamageOnlyFromOneSource(Filter),
    /// "All damage is dealt to [players] as though its source had infect" (Phyrexian
    /// Unlife): damage to them gives poison counters (CR 120.3b, 702.90b).
    DamageAsThoughInfect(PlayerFilter),
    /// "[Objects] are colorless sources of damage" (Ghostly Flame): as sources of damage
    /// they're colorless for prevention, replacement and protection (CR 702.16e); they
    /// keep their colors otherwise.
    ColorlessDamageSources(Filter),
    /// "[Kind] counters can't be removed from [permanents]" (Fear of Sleep Paralysis): no
    /// rule or effect removes them (CR 122.1, 122.1d).
    CountersCantBeRemoved { kind: CounterKind, from: Filter },
    /// "[Planeswalkers] aren't put into their owners' graveyards for having 0 loyalty"
    /// (Sanctum Lurker): an exception to CR 704.5i.
    SurvivesZeroLoyalty(Filter),
    /// "[Spells] can't be countered by [spells]" (Autumn's Veil): the part of a matching
    /// spell's effect that would counter one of them does nothing (CR 701.6a); `by` is
    /// checked as it would counter.
    CantBeCounteredBy { what: Filter, by: Filter },
    /// "Rather than pay {2} for each previous time you've cast ~ from the command zone
    /// this game, pay N life that many times." (Liesa): the source's commander tax
    /// (CR 903.8) is paid with `life` life per previous cast, in one payment, instead of {2}.
    CommanderTaxInLife { life: u32 },
    /// "[Players] draw cards from the bottom of [their] library rather than the top"
    /// (River Song): every card they draw is the bottom card (CR 121.1); it's still a
    /// draw.
    DrawFromBottom(PlayerFilter),
    /// "If damage dealt to [planeswalkers] would result in all loyalty counters on it
    /// being removed, instead all but one of those counters are removed" (Deification):
    /// a replacement of that result of damage (CR 120.3c, 614.1); the damage is still
    /// dealt.
    DamageLeavesOneLoyalty(Filter),
    /// "[Players] can't venture into the dungeon more than N times each turn"
    /// (Keen-Eared Sentry): ventures earlier in the turn count (CR 701.49).
    MaxVenturesPerTurn { who: PlayerFilter, max: u32 },
    /// "[Creatures] adapt as though [they] had no +1/+1 counters on [them]" (Biomancer's
    /// Familiar, as "the next time ... this turn"): CR 701.46a.
    AdaptsAsThoughNoCounters(Filter),
    /// "For each [planeswalker], you may activate one of its loyalty abilities once [more]
    /// as though none of its loyalty abilities have been activated" (The Chain Veil): one
    /// more loyalty activation each turn for each such rule (CR 606.3).
    ExtraLoyaltyActivation(Filter),
    /// "If [creature]'s power is negative, it assigns combat damage as though its power
    /// were positive" (Loot, the Anomaly): CR 510.1a with the absolute value.
    NegativePowerAssignsAsPositive(Filter),
    /// "[Objects] can't be the target of spells or abilities that can target only
    /// [`only`]" (Wall of Shadows, "... that can target only Walls"): a spell or ability
    /// all of whose target slots, in all its modes, can target only such objects can't
    /// target them (CR 115.1, 601.2c).
    CantBeTargetedByOnly { what: Filter, only: Filter },
    /// "Rather than the attacking player, you assign the combat damage of each creature
    /// attacking you. You can divide that creature's combat damage as you choose among any
    /// of the creatures blocking it." (Defensive Formation): the rule's player assigns the
    /// combat damage of the attacking creatures matching the filter, dividing it freely
    /// among their blockers, as the defending player does against banding (CR 702.22j, an
    /// exception to CR 510.1c), and makes every choice of how it's assigned (trample,
    /// other ways to assign it).
    AssignsCombatDamageOf(Filter),
    /// "If ~ is unblocked, you may have it assign its combat damage to a creature defending
    /// player controls" (Cunning Giant: `unblocked_only`, one creature), "You may assign
    /// ~'s combat damage divided as you choose among defending player and/or any number of
    /// creatures they control" (Butcher Orgg: `player`, `divided`): attacking creatures
    /// matching `what` may assign their combat damage that way instead (an exception to CR
    /// 510.1b–c), the choice made as combat damage is assigned. A blocked creature whose
    /// blockers are all gone assigns none (CR 510.1c; Butcher Orgg's ruling).
    AssignsCombatDamageAmong {
        what: Filter,
        player: bool,
        divided: bool,
        unblocked_only: bool,
    },
    /// "Instead of declaring blockers, each defending player chooses any number of
    /// creatures they control and divides them into a number of piles equal to the number
    /// of attacking creatures for whom that player is the defending player. Creatures
    /// those players control that can block additional creatures may likewise be put into
    /// additional piles. Assign each pile to a different one of those attacking creatures
    /// at random. Each creature in a pile that can block the creature that pile is
    /// assigned to does so." (Camouflage, "this turn"): replaces the declaration of
    /// blockers (CR 509.1, 614.1) for every defending player.
    BlockersByRandomPiles,
    /// "[Players] reveal each card they draw" (Booby Trap: "The chosen player reveals each
    /// card they draw."): each card a matching player draws is revealed as it's drawn
    /// (CR 121.1, 701.20a; see `kw/reveal_drawn.rs`).
    RevealsDrawnCards(PlayerFilter),
    /// "Each [spell] that would cost less than N mana to cast costs N mana to cast"
    /// (Trinisphere): a minimum for the mana in the total cost of a matching spell (X
    /// counted as chosen), applied after every other cost increase and reduction with
    /// generic mana (CR 601.2f); several don't add up (the greatest applies). The spell's
    /// mana value doesn't change. See `cast_rules::raised_to_minimum`.
    MinimumSpellCost { what: Filter, mana: u32 },
    /// "You may cast ~ from your graveyard, but not from anywhere else." (Haakon,
    /// Stromgald Scourge): cards matching `what` can't be cast from anywhere but their
    /// caster's own `zone` (CR 601.3), even with another effect's permission (Haakon's
    /// ruling). A rule about the card itself (`what` is `Filter::Source`) is read from the
    /// card's own abilities, wherever it is (CR 113.6). See `cast_rules::cast_prohibited`.
    CastOnlyFromOwn { what: Filter, zone: ZoneKind },
    /// "[Players] can't cast spells that share a color with the spell most recently cast
    /// this turn" (Mana Maze, CR 601.3): the colors that spell had as it was put on the
    /// stack (CR 601.2a, `TurnHistory::last_spell_colors`; Mana Maze's ruling), so the
    /// first spell each turn is never affected.
    CantCastSharingColorWithLastSpell(PlayerFilter),
    /// "You can cast only N more spells this turn" (Irencrag Feat), as a resolved effect
    /// for the player it affects: they can't cast a spell once they've cast `n` spells
    /// this turn after the effect began (CR 601.3; Irencrag Feat's rulings: spells cast
    /// before don't count, and it overrides permissions to cast more). `after` is the
    /// number of spells cast this turn (by anyone) as the effect began (`game_rules::lock`).
    OnlyMoreSpellsThisTurn { n: u32, after: u32 },
    /// "For one spell this turn, you may spend mana as though it were mana of any type to
    /// pay that spell's mana cost." (North Star), as a resolved effect for the player it
    /// affects: as they cast a spell paying its mana cost (not an alternative cost, CR
    /// 118.9), they may use it for that spell, and it ends (a use-once permission). Each
    /// mana symbol of the spell's mana cost may then be paid with mana of any type (CR
    /// 609.4b: how the cost is paid, not what it is); additional costs and cost increases
    /// are paid normally. See `cast_rules::spend_permission`.
    SpendAnyTypeForOneSpell,
    /// "You may tap lands you don't control for mana. Spend this mana only to cast
    /// spells." (Piracy), as a resolved effect for the player it affects: they may
    /// activate the mana abilities with {T} in their costs of permanents matching `what`
    /// that other players control (CR 605.3a; normally only a permanent's controller may,
    /// CR 602.2), and the mana they add that way has the spending restriction `spend` (CR
    /// 106.6). See `cast_rules::may_activate_others_mana_ability`.
    TapForManaOthers {
        what: Filter,
        spend: Option<crate::mana::ManaRestriction>,
    },
    /// "While you're searching your library, you may cast ~ from your library." (Panglacial
    /// Wurm): as its owner begins a search of their own library (before any card is
    /// found), they may cast it, paying its costs, during the resolution of the searching
    /// spell or ability (CR 608.2g); it can't be found by that search, and several may be
    /// cast (rulings). A rule about the card itself (`Filter::Source`), read from the
    /// abilities of the cards in the library. See `cast_rules::searching_library`.
    CastWhileSearching(Filter),
    /// "Until that player's next turn, that player plays with that card revealed in their
    /// hand and can't play it." (Firestorm Phoenix), as a resolved effect for the player
    /// whose hand the cards matching `what` are in: while they're in that hand, before
    /// that player's next turn begins (`turns`: the turns they had taken as it began, set
    /// by `game_rules::lock`), the cards are revealed and can't be played (CR 601.3,
    /// 305.2; rulings: only that card, which other effects can still put onto the
    /// battlefield). See `cast_rules::revealed_and_unplayable`.
    RevealedAndUnplayable { what: Filter, turns: u32 },
    /// "While an opponent is searching their library, they exile each card they find. You
    /// may play those cards for as long as they remain exiled, and you may spend mana as
    /// though it were mana of any color to cast them." (Opposition Agent): the cards a
    /// player matching `searchers` finds in a search of their own library are exiled
    /// instead of being put where the effect says (the rest of the effect still happens,
    /// ruling), and the rule's controller may play them for as long as they remain exiled,
    /// spending mana as though any color to cast them (CR 609.4b). With several such rules
    /// of different players, the owner of each card (under the control of the latest's
    /// controller, CR 724) chooses which applies (CR 616.1; ruling). See
    /// `cast_rules::search_found`.
    SearchFoundExiled { searchers: PlayerFilter },
    /// "Each creature you control stations permanents using its toughness rather than its
    /// power", "... crews Vehicles and stations permanents as though its power were 2
    /// greater" (CR 702.184c, 613.11): creatures matching `who`, as they are once every
    /// characteristic is determined, are tapped to station or crew as `how` says (names
    /// of `kw/crew.rs`). See `kw::crew::power_for`.
    TappedForPowerAs { who: Filter, how: Vec<SmolStr> },
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub enum PlayerModification {
    Hexproof,
    /// "You have hexproof from blue" (CR 702.11d on a player, Veil of Summer): spells with
    /// the quality and abilities from sources with it that the player's opponents control
    /// can't target them.
    HexproofFrom(Filter),
    Shroud,
    ProtectionFrom(Filter),
    MaxHandSize(Option<Value>),
    /// Hand size modifier (+N).
    HandSizeDelta(i32),
    /// "You may play an additional land on each of your turns."
    AdditionalLandPlays(u32),
    CantLoseGame,
    /// A cost modifier (CR 601.2f) for the affected player's spells or abilities, created
    /// by a resolved effect for a duration ("Until your next turn, instant, sorcery, and
    /// planeswalker spells that player casts cost {2} less to cast."). Its `who` is
    /// relative to the affected player. Applied with the static cost modifiers (see
    /// `layers.rs`, `collect_statics`).
    CostModifier(CostModifier),
    /// "You may cast [spells] this turn as though they had flash" (CR 601.3b): a timing
    /// permission for the affected player's spells matching the filter, created by a
    /// resolved effect for a duration. Applied with the static flash permissions (see
    /// `layers.rs`, `collect_statics`).
    FlashPermission(Filter),
    /// A permission to play cards (CR 601.2, 305.1) created by a resolved effect for a
    /// duration ("Until end of turn, you may play lands and cast spells from the top of
    /// your library."). Its `who` is relative to the affected player. Collected with the
    /// static play permissions (see `layers.rs`, `collect_statics`).
    PlayPermission(PlayPermission),
    /// A permission to activate abilities with other timing or more often, created by a
    /// resolved effect for a duration ("Until end of turn, you may activate loyalty
    /// abilities of Jace planeswalkers you control on any player's turn any time you could
    /// cast an instant."). Collected with the static permissions (`collect_statics`).
    ActivationPermission(ActivationPermission),
    /// "For as long as ~ remains tapped, if a triggered ability of that creature triggers,
    /// that ability triggers an additional time" (CR 603.2d): a resolved effect's
    /// [`StaticEffect::AdditionalTrigger`] for the triggered abilities of the objects
    /// matching the filter, collected with the static ones (`collect_statics`).
    AdditionalTriggers(Filter),
    /// "For each {B} in a cost, you may pay 2 life rather than pay that mana." (K'rrik,
    /// Son of Yawgmoth): each mana symbol of that color in a cost the player pays may be
    /// paid with `life` life instead (CR 118.3b, 119.4). It changes only how costs are paid,
    /// not the costs (see `payment_rules.rs`).
    PayLifeForMana {
        color: Color,
        life: u32,
    },
    /// "Until end of turn, you may look at the top card of their library any time"
    /// (Xanathar, Guild Kingpin): the player may look at the top card of that player's
    /// library (CR 401.5); the player is the one the effect means as it begins (locked to
    /// `PlayerRef::Player` then, see `permissions::lock_permission_players`).
    LookAtTopCardOf(PlayerRef),
    /// A rule-modifying effect for the affected player, created by a resolved effect for a
    /// duration ("Spells you control can't be countered by blue or black spells this
    /// turn", "The next time target creature adapts this turn, ..."): see [`GameRule`];
    /// its filters are relative to the affected player. `condition` is checked while it
    /// lasts ("... this combat if ~ is untapped"); with `once`, it ends the first time it
    /// applies ("the next time").
    Rule {
        rule: GameRule,
        #[serde(default)]
        condition: Option<Condition>,
        #[serde(default)]
        once: bool,
    },
    /// "Spells you cast have ..." etc. are handled elsewhere.
    /// Skip draw step etc. handled via replacements.
    /// "You can't be attacked", etc.
    Custom(SmolStr),
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct PlayPermission {
    pub who: PlayerRel,
    pub zone: ZoneKind,
    /// Only the top card of the library, if zone is Library.
    pub top_only: bool,
    pub what: Filter,
    /// Lands can be played.
    pub lands: bool,
    /// Spells can be cast.
    pub spells: bool,
    /// Alternative cost, e.g. "without paying its mana cost" or "by paying life".
    pub cost: Option<Cost>,
    /// "If you cast a spell this way, you may cast it as though it had flash" (CR 702.8a):
    /// spells cast with this permission may be cast any time their player could cast an
    /// instant.
    #[serde(default)]
    pub flash: bool,
    /// Other terms the permission comes with (see [`PlayTerms`]): an additional cost ("by
    /// discarding a card in addition to paying its other costs", CR 601.2b, 601.2f), mana
    /// flexibility ("and you may spend mana as though it were mana of any color to cast
    /// those spells", CR 609.4b), "you can't cast more than one spell this way each turn"
    /// (`limit`), ...
    #[serde(default)]
    pub terms: PlayTerms,
}

/// The terms an effect's permission to play particular cards comes with (CR 601.3,
/// 305.1): what it allows, and how spells cast with it are cast. A player who has several
/// permissions to play a card chooses which one they're using as they begin to play it,
/// and gets that one's terms (see `permissions.rs`).
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct PlayTerms {
    /// "You may cast that card": a permission to cast it, not to play it as a land (to
    /// play a card is to play it as a land or cast it, whichever is appropriate; a land
    /// can't be cast, CR 305.9).
    #[serde(default)]
    pub spells_only: bool,
    /// The alternative cost a spell cast with the permission must be cast for ("If you
    /// cast a spell this way, pay life equal to its mana value rather than pay its mana
    /// cost.", CR 118.9b): no other alternative cost can be used with it (CR 118.9a).
    /// `Value::ManaValueOf(Sel::This)` in it is the mana value of the spell the card would
    /// become (X being 0, CR 107.3b).
    #[serde(default)]
    pub alt_cost: Option<Cost>,
    /// An additional cost a spell cast with the permission must be cast with ("by paying 2
    /// life in addition to paying its other costs", CR 601.2b, 601.2f); amounts may be
    /// relative to the spell as for `alt_cost`.
    #[serde(default)]
    pub extra_cost: Option<Cost>,
    /// "You may cast it as though it had flash" (CR 702.8a, 601.3b).
    #[serde(default)]
    pub flash: bool,
    /// "A spell cast this way costs {N} more to cast" (CR 601.2f).
    #[serde(default)]
    pub cost_increase: u32,
    /// "Each land played this way enters tapped" (CR 614.1d).
    #[serde(default)]
    pub lands_enter_tapped: bool,
    /// "You may spend mana as though it were mana of any color to cast that spell": for
    /// spells cast with this permission only (CR 609.4b, 118.14).
    #[serde(default)]
    pub spend_as_any_color: bool,
    /// "Mana of any type can be spent to cast it": for spells cast with this permission
    /// only (CR 118.14).
    #[serde(default)]
    pub spend_any_type: bool,
    /// "You may cast red spells from among them", "a creature spell from among those
    /// cards": the qualities the card must have as it's played with the permission, judged
    /// by the characteristics it would have as it's played (CR 601.3e). Relative to the
    /// permission's source and player.
    #[serde(default)]
    pub what: Option<Filter>,
    /// "You may cast a spell from among those cards", "you may play one of those cards",
    /// "up to two of those cards": how many of the cards the effect's permissions are for
    /// may be played with them; once that many are, the others' permissions end.
    #[serde(default)]
    pub limit: Option<u32>,
    /// The permissions an effect gave together with a `limit` share this number, given
    /// as they're given (0: none).
    #[serde(default)]
    pub group: u32,
    /// "You may play it until you exile another card with ~": the permission ends when
    /// its source gives another such permission.
    #[serde(default)]
    pub until_another: bool,
    /// "During any turn you attacked with ~, you may play that card", "you may play it if
    /// you control a Kavu": the card may be played with the permission only while the
    /// condition holds (relative to the permission's source and player).
    #[serde(default)]
    pub condition: Option<Condition>,
    /// "During your next turn, you may play that card": not during the turn the
    /// permission was given.
    #[serde(default)]
    pub later_turn: bool,
    /// "If that spell would be put into your graveyard, exile it instead": a replacement
    /// effect for each spell cast with the permission (CR 614.1a), for as long as it's
    /// that object (CR 400.7).
    #[serde(default)]
    pub exile_instead: bool,
    /// "If you cast a creature spell this way, it gains haste until end of turn.": done as
    /// a spell is cast with the permission (not a triggered ability), with `Var(IT)` the
    /// spell; by CR 400.7a, what it does to a permanent spell applies to the permanent it
    /// becomes.
    #[serde(default)]
    pub on_cast: Option<Box<Effect>>,
    /// "If you do, it gains \"...\"" for a land played with the permission: done as it's
    /// played, with `Var(IT)` the land (CR 305.1, 400.7i).
    #[serde(default)]
    pub on_land: Option<Box<Effect>>,
    /// "Spells you cast this way cost {2} less to cast" (CR 601.2f): a generic reduction
    /// for spells cast with the permission.
    #[serde(default)]
    pub cost_reduction: u32,
    /// "You may cast Equipment spells this way without paying their mana costs": spells
    /// with these qualities (relative to the permission's source and player) may also be
    /// cast with the permission without paying their mana costs (CR 118.9).
    #[serde(default)]
    pub free_option: Option<Filter>,
    /// "If that spell would be put into a graveyard, put it on the bottom of its owner's
    /// library instead": where each spell cast with the permission goes instead (CR 614.1a).
    #[serde(default)]
    pub graveyard_instead: Option<Destination>,
    /// "from any graveyard": a static permission's zone is every player's, not only its
    /// player's.
    #[serde(default)]
    pub any_owner: bool,
    /// "you may cast it from your graveyard as an Adventure": spells are cast with the
    /// permission only as that face or half (CR 716.3).
    #[serde(default)]
    pub cast_face: Option<crate::object::FaceState>,
    /// "if you pay {1} more to cast it for each other creature card in your graveyard": a
    /// generic cost increase for spells cast with the permission (CR 601.2f), counted
    /// relative to the permission's source and player as the cost is determined.
    #[serde(default)]
    pub cost_increase_each: Option<Value>,
    /// "you may spend colorless mana as though it were mana of any color to cast that
    /// spell": mana of this type, for spells cast with the permission (CR 609.4b).
    #[serde(default)]
    pub spend_type_as_any_color: Option<ManaType>,
    /// "you may spend mana from snow sources as though it were mana of any color to cast
    /// those spells" (CR 609.4b, 106.3).
    #[serde(default)]
    pub snow_as_any_color: bool,
    /// The effect that gave the permission (0: none recorded), which "cast this way"
    /// refers to (see `permissions::PermissionUse`).
    #[serde(default)]
    pub way: u32,
    /// "Until your next end step, each player may play the card they exiled this way": a
    /// duration said relative to the controller of the effect giving the permission, not
    /// to the player who gets it (see `PlayGrant::duration_player`).
    #[serde(default)]
    pub controller_duration: bool,
    /// For an effect's permission given with `controller_duration`: that controller (set
    /// as the permission is given).
    #[serde(default)]
    pub duration_player: Option<PlayerId>,
    /// For an effect's permission given with `until_another`: the link of the ability
    /// that gave it (set as the permission is given), which "another card with ~" is
    /// relative to: an ability linked to itself (CR 607.1c), and each instance of it an
    /// object gains is linked only to itself (CR 607.5).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub given_by_link: Option<u16>,
    /// "If that spell doesn't target a creature you control, it costs {8} more to cast
    /// this way." (Mavinda, Students' Advocate): a generic increase (CR 601.2f) for a spell
    /// cast with the permission that has no target with these qualities (relative to the
    /// permission's source and player) once its targets are chosen (CR 601.2c).
    #[serde(default)]
    pub cost_increase_unless_targets: Option<(u32, Filter)>,
    /// "You may cast creature spells from your graveyard using their sneak abilities."
    /// (Ninja Teen): spells are cast with the permission only for that keyword's cost
    /// (and its other rules), not their mana costs.
    #[serde(default)]
    pub only_keyword: Option<crate::keywords::KeywordKind>,
    /// "for as long as that card remains on top of your library" (Temporal Aperture): the
    /// permission ends for good once the card isn't the top card of its owner's library,
    /// or once that library is shuffled (Temporal Aperture's ruling: if the library is
    /// shuffled or the card otherwise leaves the top, the effect ends; CR 611.2b). See
    /// `cast_rules::still_on_top`, `cast_rules::library_shuffled`.
    #[serde(default)]
    pub while_on_top: bool,
}

impl PlayTerms {
    /// Adds `other`'s terms to these.
    pub fn merge(&mut self, other: &PlayTerms) {
        if let Some(f) = &other.what {
            self.what = Some(match self.what.take() {
                Some(w) => Filter::and(vec![w, f.clone()]),
                None => f.clone(),
            });
        }
        if other.limit.is_some() {
            self.limit = other.limit;
        }
        if other.group != 0 {
            self.group = other.group;
        }
        self.until_another |= other.until_another;
        if let Some(c) = &other.condition {
            self.condition = Some(match self.condition.take() {
                Some(w) => Condition::And(vec![w, c.clone()]),
                None => c.clone(),
            });
        }
        self.later_turn |= other.later_turn;
        self.exile_instead |= other.exile_instead;
        self.spells_only |= other.spells_only;
        if other.alt_cost.is_some() {
            self.alt_cost = other.alt_cost.clone();
        }
        if let Some(e) = &other.extra_cost {
            match self.extra_cost.as_mut() {
                Some(c) => crate::casting::add_cost(c, e),
                None => self.extra_cost = Some(e.clone()),
            }
        }
        self.flash |= other.flash;
        self.cost_increase += other.cost_increase;
        self.lands_enter_tapped |= other.lands_enter_tapped;
        self.spend_as_any_color |= other.spend_as_any_color;
        self.spend_any_type |= other.spend_any_type;
        if let Some(e) = &other.on_cast {
            self.on_cast = Some(match self.on_cast.take() {
                Some(mine) => Box::new(Effect::seq(vec![*mine, (**e).clone()])),
                None => e.clone(),
            });
        }
        if let Some(e) = &other.on_land {
            self.on_land = Some(match self.on_land.take() {
                Some(mine) => Box::new(Effect::seq(vec![*mine, (**e).clone()])),
                None => e.clone(),
            });
        }
        self.cost_reduction += other.cost_reduction;
        if let Some(f) = &other.free_option {
            self.free_option = Some(match self.free_option.take() {
                Some(w) => Filter::Or(vec![w, f.clone()]),
                None => f.clone(),
            });
        }
        self.any_owner |= other.any_owner;
        if other.cast_face.is_some() {
            self.cast_face = other.cast_face;
        }
        if other.spend_type_as_any_color.is_some() {
            self.spend_type_as_any_color = other.spend_type_as_any_color;
        }
        self.snow_as_any_color |= other.snow_as_any_color;
        self.controller_duration |= other.controller_duration;
        self.while_on_top |= other.while_on_top;
        if other.only_keyword.is_some() {
            self.only_keyword = other.only_keyword;
        }
        if other.cost_increase_unless_targets.is_some() {
            self.cost_increase_unless_targets = other.cost_increase_unless_targets.clone();
        }
        if other.cost_increase_each.is_some() {
            self.cost_increase_each = other.cost_increase_each.clone();
        }
        if other.graveyard_instead.is_some() {
            self.graveyard_instead = other.graveyard_instead.clone();
        }
    }
}

/// Trigger events (CR 603). Filters are relative to the ability's source.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub enum TriggerCond {
    /// "When/Whenever [filter] enters" (CR 603.6a).
    EntersBattlefield(Filter),
    /// "When/Whenever [filter] leaves the battlefield" (look back in time, CR 603.10a).
    LeavesBattlefield(Filter),
    /// "When/Whenever [filter] dies".
    Dies(Filter),
    /// General zone change.
    ZoneChange {
        filter: Filter,
        from: Option<ZoneKind>,
        to: Option<ZoneKind>,
    },
    /// "Whenever [player] casts a [filter] spell".
    CastSpell {
        who: PlayerRel,
        filter: Filter,
    },
    /// "Whenever you cast your Nth spell each turn".
    NthSpellCast {
        who: PlayerRel,
        n: u32,
    },
    /// "Whenever [player] activates an ability" (of matching source).
    AbilityActivated {
        who: PlayerRel,
        source: Filter,
        include_mana: bool,
    },
    /// "Whenever [filter] attacks".
    Attacks(Filter),
    /// "Whenever you attack" / "Whenever [player] attacks" (one or more creatures).
    PlayerAttacks(PlayerRel),
    /// "Whenever [filter] attacks and isn't blocked".
    AttacksUnblocked(Filter),
    /// "Whenever [filter] blocks" / "blocks a creature".
    Blocks(Filter),
    /// "Whenever [filter] becomes blocked".
    BecomesBlocked(Filter),
    /// "Whenever [filter] blocks or becomes blocked".
    BlocksOrBecomesBlocked(Filter),
    /// "Whenever [filter] attacks alone" (CR 506.5).
    AttacksAlone(Filter),
    /// "Whenever [filter] attacks a player alone" (CR 506.6).
    AttacksPlayerAlone(Filter),
    /// "Whenever ~ and another creature attack different players" (Canal Courier): a
    /// creature matching `what` attacks a player and another creature matching `other`
    /// attacks a different player (CR 508.3; attacking a planeswalker or battle isn't
    /// attacking a player, CR 506.2). Event object = the creature matching `what`.
    AttackDifferentPlayers {
        what: Filter,
        other: Filter,
    },
    /// "Whenever [player] puts [a nontoken permanent] onto the battlefield": the player
    /// who put it there (who cast it, played it, or whose effect put it there), whoever
    /// controls it (Arboria's ruling).
    PutOntoBattlefield {
        who: PlayerRel,
        what: Filter,
    },
    /// "Whenever [attacker] attacks [you / a planeswalker you control / ...]" (CR 508.3a).
    AttacksRecipient {
        attacker: Filter,
        recipient: DamageRecipient,
    },
    /// "Whenever [a player, planeswalker, or battle] is attacked" (CR 508.3b): once per
    /// attacked player/permanent.
    IsAttacked(DamageRecipient),
    /// "Whenever [player] attacks with [N or more] [filter]" (CR 508.3c).
    PlayerAttacksWith {
        who: PlayerRel,
        filter: Filter,
        min: u32,
    },
    /// "Whenever [player] attacks [another player]" (CR 508.3e): once per attacked player.
    PlayerAttacksPlayer {
        attacker: PlayerRel,
        defender: PlayerRel,
    },
    /// "Whenever [player] attacks [you and/or planeswalkers you control]" (CR 508.3b,
    /// 508.3e): once per attacking player and attacked player or permanent.
    PlayerAttacksRecipient {
        attacker: PlayerRel,
        recipient: DamageRecipient,
    },
    /// "Whenever [blocker] blocks a creature" (CR 509.3b): once per attacker blocked.
    /// Event object = the blocked attacker ("that creature"), other = the blocker.
    BlocksCreature {
        blocker: Filter,
        attacker: Filter,
    },
    /// "Whenever [attacker] becomes blocked by a creature" (CR 509.3d): once per blocker.
    /// Event object = the blocker ("that creature"), other = the attacker.
    BlockedByCreature {
        attacker: Filter,
        blocker: Filter,
    },
    /// "Whenever [attacker] becomes blocked by N or more [blockers]" (CR 509.3e): as
    /// blockers are declared, if at least N of its blockers match `blocker`, and when an
    /// effect adds a matching blocker that brings their number to N. "Becomes blocked by
    /// one or more colorless creatures" (Hedron Blade) is N = 1: once, not once for each.
    BlockedByN {
        attacker: Filter,
        blocker: Filter,
        n: u32,
    },
    /// "Whenever [blocker] blocks N or more [attackers]" (CR 509.3e): as blockers are
    /// declared, if it blocks at least N attackers matching `attacker`, and when an effect
    /// makes it block a matching attacker that brings their number to N (not when it's
    /// put onto the battlefield blocking, as with "blocks", CR 509.3a–b). Once, not once
    /// for each. Event object = the blocker, objects = those attackers.
    BlocksN {
        blocker: Filter,
        attacker: Filter,
        n: u32,
    },
    /// "Whenever [source filter] deals (combat) damage to [recipient]".
    DealsDamage {
        source: Filter,
        to: DamageRecipient,
        combat_only: bool,
    },
    /// "Whenever [filter] is dealt damage".
    IsDealtDamage {
        filter: Filter,
        combat_only: bool,
    },
    /// "Whenever [filter] is dealt excess damage" (CR 120.10).
    DealtExcessDamage {
        filter: Filter,
        noncombat_only: bool,
    },
    /// "Whenever [player] is dealt damage".
    PlayerDealtDamage {
        who: PlayerRel,
        combat_only: bool,
    },
    /// "At the beginning of [whose] [step]".
    BeginningOf {
        step: TriggerStep,
        whose: PlayerRel,
    },
    Draws {
        who: PlayerRel,
    },
    Discards {
        who: PlayerRel,
        filter: Filter,
    },
    GainsLife {
        who: PlayerRel,
    },
    LosesLife {
        who: PlayerRel,
    },
    CountersPut {
        filter: Filter,
        kind: Option<CounterKind>,
        /// "Whenever a [kind] counter is put on …": triggers once for each counter put
        /// (Fathom Mage's and Flourishing Defenses's rulings), rather than once for each
        /// put action ("one or more [kind] counters are put on …").
        #[serde(default)]
        each: bool,
    },
    /// "Whenever [who] put(s) one or more [kind] counters on [objects or players]" (once
    /// for each put action on each permanent or player) / "Whenever [who] put(s) a [kind]
    /// counter on …" (`each`: once for each counter) (CR 122.6, 122.6a): counters put by a
    /// player matching `who`, however they were put (by an effect, as a cost, as the result
    /// of damage, or by a turn-based action, [`crate::events::CounterOrigin`]). Event
    /// object = the permanent (none for a player), player = the player who put them,
    /// amount = how many.
    CountersPutBy {
        who: PlayerRel,
        on_objects: Option<Filter>,
        on_players: Option<PlayerFilter>,
        kind: Option<CounterKind>,
        each: bool,
    },
    /// "Whenever a spell or ability [by] controls destroys [filter]" (CR 701.8): a
    /// permanent destroyed by the effect of a spell or ability (not by a state-based
    /// action, CR 704.5g–h, and not sacrificed or exiled). Looks back in time
    /// (CR 603.10a). Event object = the permanent as it last existed on the battlefield,
    /// player = the controller of the spell or ability.
    DestroyedBy {
        filter: Filter,
        by: PlayerRel,
    },
    /// "When/Whenever [filter spell] is countered by a spell or ability [by] controls"
    /// (CR 701.6). Looks back in time (CR 603.10e). Event object = the spell as it last
    /// existed on the stack, player = the controller of the spell or ability that
    /// countered it.
    CounteredBy {
        filter: Filter,
        by: PlayerRel,
    },
    /// Counters are removed from [filter]: once for each removal action, or with `each`
    /// ("Whenever a +1/+1 counter is removed from ~", Protean Hydra), once for each
    /// counter removed.
    CountersRemoved {
        filter: Filter,
        kind: Option<CounterKind>,
        #[serde(default)]
        each: bool,
    },
    /// "When the Nth [kind] counter is put on [filter]": one or more counters are put on it
    /// such that it had fewer than N before and N or more after (CR 122.7).
    CounterThreshold {
        filter: Filter,
        kind: CounterKind,
        n: u32,
    },
    BecomesTapped(Filter),
    BecomesUntapped(Filter),
    /// "Whenever [filter] is tapped for mana of a specified type" / "Whenever you tap a
    /// permanent for {C}" (CR 106.12a): only if that type of mana was produced. `who` as in
    /// [`TriggerCond::TappedForMana`].
    TappedForManaOfType {
        who: PlayerRel,
        filter: Filter,
        mana: ManaType,
    },
    /// "Whenever [filter] becomes the target of a spell or ability [opponent controls]".
    BecomesTarget {
        filter: Filter,
        by: PlayerRel,
    },
    Sacrificed(Filter),
    TokenCreated(Filter),
    LandPlayed {
        who: PlayerRel,
        filter: Filter,
    },
    /// "Whenever you cycle or discard" / "When you cycle this card".
    Cycled {
        who: PlayerRel,
        filter: Filter,
    },
    /// "Whenever a player searches their library".
    Searched(PlayerRel),
    /// "Whenever [filter] is turned face up".
    TurnedFaceUp(Filter),
    Transforms(Filter),
    /// "Whenever you sacrifice [filter]".
    YouSacrifice(Filter),
    /// "Whenever a spell or ability an opponent controls causes you to discard" etc. use Custom.
    /// State triggers (CR 603.8): "When you control no Islands, sacrifice this".
    State(Condition),
    /// A state trigger about an object in a state (CR 603.8): "Whenever a creature has four
    /// or more fuse counters on it, ..." (Bomb Squad): it triggers for a permanent matching
    /// the filter (one that says the state), and doesn't trigger again, for that one or
    /// another, until the ability has left the stack. Event object = the permanent.
    StateOf(Filter),
    /// "Whenever you gain control of" etc.
    ControlChanged(Filter),
    /// "Whenever a player loses the game".
    PlayerLoses,
    /// "Whenever you roll a die".
    RollDie(PlayerRel),
    /// "Whenever you flip a coin" / "win a coin flip".
    FlipCoin(PlayerRel),
    /// "Whenever [player] mills"/"cards are put into graveyard from library".
    Mills(PlayerRel),
    /// "Whenever you commit a crime" (CR 700.13).
    CommitCrime(PlayerRel),
    /// "Whenever day becomes night or night becomes day".
    DayNightChanges,
    /// "Whenever you expend N" (CR 700.14).
    Expend {
        who: PlayerRel,
        n: u32,
    },
    /// "Whenever [filter] phases out" (looks back in time, CR 603.10b).
    PhasesOut(Filter),
    /// "Whenever [filter] becomes unattached from a permanent" (looks back, CR 603.10c).
    /// "That permanent" is the trigger object.
    BecomesUnattached(Filter),
    /// "When you lose control of [filter]" (looks back in time, CR 603.10d).
    LoseControl(Filter),
    /// "When/Whenever [filter spell] is countered" (looks back in time, CR 603.10e).
    SpellCountered(Filter),
    /// "Whenever an ability of [source] resolves" / "Whenever the final chapter ability of
    /// a Saga you control resolves" (CR 608.2p): triggers once the ability has finished
    /// resolving. "That Saga" is the trigger object.
    AbilityResolved {
        source: Filter,
        final_chapter: bool,
    },
    /// "Whenever [cause] causes a triggered ability [of a matching source] to trigger":
    /// triggers on another ability triggering (CR 603.3b). `cause` names the kind of
    /// event and what it's about (e.g. `EntersBattlefield(Permanent)`); "that ability" is
    /// the trigger spell.
    AbilityTriggered {
        cause: Box<TriggerCond>,
        source: Filter,
    },
    /// An ability with several trigger conditions ("When ~ enters or dies", "At the
    /// beginning of your upkeep and whenever you cast a green spell"). It triggers once for
    /// each event that matches any of them (CR 603.2c): for a single event, the first
    /// matching condition is used.
    AnyOf(Vec<TriggerCond>),
    /// A trigger event qualified by a condition that is part of the trigger event itself
    /// ("attacks alone", "while you control …", "your second card each turn"). The
    /// condition is evaluated with the event information when the event occurs; unlike an
    /// intervening "if" clause (CR 603.4) it isn't checked again on resolution.
    Where {
        trigger: Box<TriggerCond>,
        cond: Condition,
    },
    /// "… for the first time each turn": triggers only if no earlier event this turn
    /// matched the inner trigger condition.
    FirstTimeEachTurn(Box<TriggerCond>),
    /// Triggers once for each batch of simultaneous events matching the inner condition
    /// (CR 603.2c), grouped by `per`: "whenever one or more creatures die" (once per
    /// batch), "one or more creatures you control deal combat damage to a player" (once
    /// per damaged player), "whenever ~ is dealt damage" (once however many sources dealt
    /// damage at the same time). The event info carries all matching objects (`objects`)
    /// and the total amount; other fields come from the first matching event.
    Batched {
        trigger: Box<TriggerCond>,
        per: BatchPer,
    },
    /// "Whenever [player] copies a [filter] spell" ("whenever you cast or copy an instant or
    /// sorcery spell"): a copy of a spell was put onto the stack (CR 707.10).
    SpellCopied {
        who: PlayerRel,
        filter: Filter,
    },
    /// A player performed a named keyword action reported as [`crate::events::Event::Custom`]
    /// ("scry", "surveil", "proliferate"): "whenever you scry".
    PlayerAction {
        name: SmolStr,
        who: PlayerRel,
    },
    /// "Whenever [attacker] attacks [defender] [with N or more [filter]]" (CR 508.3e): once
    /// for each player attacked by creatures the attacking player controls, when attackers
    /// are declared. Needs at least `min` attackers matching `with` attacking that player.
    /// Event player = the attacked player, objects = the creatures attacking them, amount =
    /// their number. Batched per player, "whenever [defender] is attacked" (CR 508.3b).
    PlayerAttacked {
        attacker: PlayerRel,
        defender: PlayerFilter,
        with: Filter,
        min: u32,
    },
    /// "Whenever [obj] becomes attached to [other]" (`attached`) / "becomes unattached from
    /// [other]" (CR 701.3). Event object = the Aura/Equipment, other = the permanent.
    AttachChanged {
        attached: bool,
        obj: Filter,
        other: Filter,
    },
    /// "Whenever [filter] phases in" (`phased_in`) / "phases out" (CR 702.26).
    Phases {
        phased_in: bool,
        filter: Filter,
    },
    /// A delayed triggered ability that lasts for the rest of the turn ("until end of
    /// turn, whenever …", "whenever … this turn", CR 603.7b), every cleanup step included
    /// (it isn't one of the effects CR 514.2 ends): removed once the turn is over
    /// (`Game::end_delayed_triggers_of_past_turns`).
    ThisTurn(Box<TriggerCond>),
    /// A delayed triggered ability that lasts until its controller's next turn ("until your
    /// next turn, whenever …", CR 603.7b): removed as that turn begins, even if its untap
    /// step is skipped.
    UntilYourNextTurn(Box<TriggerCond>),
    /// A delayed triggered ability that triggers each time for the rest of the game ("at the
    /// beginning of each of your upkeeps for the rest of the game, ...", Cyclopean Tomb;
    /// CR 603.7b: its stated duration). [`Effect::DelayedTrigger`] creates it with the
    /// inner condition, lasting for the rest of the game.
    ForRestOfGame(Box<TriggerCond>),
    /// A delayed triggered ability that lasts for as long as the condition holds ("For as
    /// long as ~ remains tapped, ... at the beginning of each of your draw steps, ...",
    /// Giant Oyster; CR 603.7b, 611.2b): it's removed for good once the condition is false
    /// (checked with the context it was created with; see `layers.rs`).
    ForAsLongAs(Box<TriggerCond>, Condition),
    /// A delayed triggered ability that lasts for the rest of the combat phase it was
    /// created in ("whenever that creature deals combat damage to a player this combat",
    /// CR 603.7b, 506.1): removed as that combat phase ends (CR 500.5a).
    ThisCombat(Box<TriggerCond>),
    /// The inner damage trigger ("deals damage", "is dealt damage"), for noncombat damage
    /// only: "whenever a source you control deals noncombat damage to an opponent".
    Noncombat(Box<TriggerCond>),
    /// "Whenever [filter] is tapped for mana", "whenever [player] taps [filter] for mana"
    /// (CR 106.12a): a mana ability with {T} in its cost resolved and produced mana. `who`
    /// is the player who activated it, who doesn't have to be the permanent's controller
    /// (Piracy). Event object = the permanent, player = `who`.
    TappedForMana {
        who: PlayerRel,
        filter: Filter,
    },
    /// "Whenever a mana ability of [filter] resolves" (CR 605.3b): a mana ability of a
    /// matching object was activated and resolved, whether or not it produced mana (and
    /// whatever its cost). Event object = that object, player = the player who activated
    /// it, amount = the amount of mana it produced ("the amount of mana ~ produced").
    ManaAbilityResolves(Filter),
    /// Keyword-provided and card-specific triggers implemented in code, by name.
    Custom(SmolStr),
}

/// How a [`TriggerCond::Batched`] trigger groups the events of one batch.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum BatchPer {
    /// Once per batch.
    Batch,
    /// Once per player in the events (`EventInfo::player`).
    Player,
    /// Once per object the events are about (`EventInfo::object`), e.g. the creature dealt
    /// damage.
    Object,
    /// Once per other object (`EventInfo::other`), e.g. the source dealing damage.
    Other,
    /// Once per batch, if the events of at least one player (`EventInfo::player`) meet the
    /// trigger's condition on their own ("Whenever one or more opponents each lose
    /// exactly 1 life": each player's total, CR 603.2c).
    AnyPlayer,
    /// Once per recipient of the damage events: each player or permanent dealt damage
    /// ("Whenever one or more Dragons you control deal combat damage to a player or
    /// battle": once for each player or battle dealt damage). The batch's objects are the
    /// sources (`EventInfo::other`). Likewise for counters ("Whenever you put one or more
    /// counters on a permanent or player": once for each permanent or player given them).
    Recipient,
    /// Once per controller of the other objects (`EventInfo::other`, e.g. the sources of
    /// damage): "Whenever one or more creatures an opponent controls deal combat damage to
    /// you" triggers once for each opponent whose creatures dealt it.
    OtherController,
    /// Once per controller of the objects the events are about (`EventInfo::object`):
    /// "Whenever one or more creatures an opponent controls attack you and aren't
    /// blocked" triggers once for each opponent whose creatures they are (with shared team
    /// turns, several opponents attack at once; Coveted Jewel's ruling). Each object's
    /// controller as the trigger condition saw it: a permanent that left the battlefield,
    /// for an ability that looks back in time, by the player who controlled it there
    /// (`Game::event_object_controller`).
    ObjectController,
    /// Once per attacking player (`EventInfo::attacking_player`): "Whenever an opponent
    /// attacks you and/or one or more planeswalkers you control" triggers once for each
    /// opponent who does (CR 508.3e; several attack at once with shared team turns).
    AttackingPlayer,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub enum DamageRecipient {
    Any,
    Player(PlayerRel),
    /// A creature/permanent matching.
    Object(Filter),
    PlayerOrPlaneswalker(PlayerRel),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum TriggerStep {
    Untap,
    Upkeep,
    Draw,
    PrecombatMain,
    BeginningOfCombat,
    DeclareAttackers,
    DeclareBlockers,
    CombatDamage,
    EndOfCombat,
    PostcombatMain,
    End,
    Cleanup,
}

/// Instructions performed as a spell or ability resolves.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub enum Effect {
    #[default]
    Noop,
    /// "This ability still resolves if its target becomes illegal." (Gilded Drake): a
    /// marker in a body's effect (the last part of its [`Effect::Seq`], where the sentence
    /// is) making it an exception to CR 608.2b: with all its targets illegal, the spell or
    /// ability still resolves, and the parts of its effect that need the illegal target do
    /// nothing (`game_rules::resolves_despite_illegal_targets`). Does nothing as it
    /// resolves.
    ResolvesDespiteIllegalTargets,
    Seq(Vec<Effect>),
    If {
        cond: Condition,
        then: Box<Effect>,
        otherwise: Box<Effect>,
    },
    /// "[Player] may [effect]" — the result is recorded for `Condition::PrevHappened`.
    May {
        who: PlayerRef,
        effect: Box<Effect>,
    },
    /// "[Player] may pay [cost]. If they do, [then]. If they don't, [otherwise]."
    /// Also covers "unless [player] pays" (swap then/otherwise). With several players
    /// ("any opponent may", "unless any player pays"), each in turn order is offered the
    /// cost, even after one has paid; `then` follows the first payment (CR 118.12a).
    PayOptional {
        who: PlayerRef,
        cost: Cost,
        then: Box<Effect>,
        otherwise: Box<Effect>,
    },
    /// Perform for each entity in the selection, binding it to `var`.
    ForEach {
        sel: Sel,
        var: Var,
        effect: Box<Effect>,
    },
    /// For each player (APNAP order), binding `PlayerRef::Iterated`.
    ForEachPlayer {
        who: PlayerRef,
        effect: Box<Effect>,
    },
    /// "Starting with you, each player chooses a creature", "starting with the next opponent
    /// in turn order, each opponent chooses ...": each of the players matching `who`, one
    /// at a time in turn order beginning with `first` (CR 101.4b), performs the whole
    /// instruction, knowing what those before did; `PlayerRef::Iterated` is that player.
    /// See `turn_order_choices.rs`.
    InTurnOrder {
        first: TurnOrderStart,
        who: PlayerFilter,
        effect: Box<Effect>,
        /// "and proceeding in the chosen direction": around the table that way (the
        /// default, to the left, is turn order).
        #[serde(default)]
        direction: SeatSide,
    },
    /// "For each opponent, tap up to one untapped creature you control. When you do, ...
    /// that player ..." (Nihiloor's ruling: "you choose up to one creature for each
    /// opponent, and tap them all at the same time. Then, a separate triggered ability is
    /// put on the stack for each creature you tapped this way"): every choice is made
    /// first — for each player matching `who`, in turn order starting with `first` (CR
    /// 101.4b), `chooser` chooses up to one object matching `filter` that wasn't chosen
    /// for an earlier player — then `act` is performed once, on all the chosen objects
    /// (`vars::IT`), and then, for each chosen object in the same order, `each` is
    /// performed with `PlayerRef::Iterated` the player it was chosen for, `vars::IT` that
    /// object, and `done` that object if `act` stored it in `done` (what `act` was
    /// performed on: `vars::TAPPED` for a tap), else nothing. See `turn_order_choices.rs`.
    ChooseForEachPlayer {
        first: TurnOrderStart,
        who: PlayerFilter,
        chooser: PlayerRef,
        filter: Filter,
        act: Box<Effect>,
        done: Var,
        each: Box<Effect>,
    },
    /// Adds `value` to each of `who`'s own running totals under `var` ("each player may
    /// pay any amount of life ... for each 1 life they paid this way"), read back with
    /// [`Value::PlayerTally`]; kept for the rest of the resolution.
    AddToPlayerTally {
        var: Var,
        who: PlayerRef,
        value: Value,
    },
    /// "[player] does the same": the player performs the effect in place of its
    /// controller, so "you" in it is that player (none if `who` names no player).
    AsPlayer {
        who: PlayerRef,
        effect: Box<Effect>,
    },
    Repeat {
        times: Value,
        effect: Box<Effect>,
    },
    /// "Put that card onto the battlefield and the rest into your graveyard.": one verb, so
    /// everything the instructions in it move moves at the same time (CR 608.2c, 608.2f;
    /// see `one_move.rs`).
    OneMove(Box<Effect>),
    /// "You may pay [cost] any number of times" (CR 608.2d): the controller chooses how many
    /// times, then pays the cost that often; X is that number for the instructions after it
    /// and the reflexive abilities it creates ("when you pay this cost one or more times ...
    /// that many", CR 603.12a). See [`crate::pay_times`].
    PayAnyNumberOfTimes {
        cost: Cost,
    },
    /// "[instructions]. If [condition], repeat this process." / "You may repeat this
    /// process any number of times.": the process (`body`) is performed, and performed
    /// again, with new choices, after each pass in which it performed
    /// [`Effect::RepeatThisProcess`] — so whether to repeat is decided anew after every
    /// pass, from that pass's results, and repeating includes the instruction to repeat
    /// (CR 608.2c). See [`crate::repeat_process`].
    RepeatProcess {
        body: Box<Effect>,
    },
    /// "repeat this process", inside the body of [`Effect::RepeatProcess`]: once the
    /// current pass ends, the process is performed again.
    RepeatThisProcess,
    /// Choose one of several effects at resolution ("choose one —" when not modal on cast,
    /// or "choose one at random").
    ChooseOne {
        who: PlayerRef,
        options: Vec<(String, Effect)>,
    },
    /// Store a selection into a variable (evaluated now).
    Store {
        var: Var,
        sel: Sel,
    },
    /// Store a number into a variable.
    StoreValue {
        var: Var,
        value: Value,
    },
    /// "Note [a number]": records information for the abilities linked to this one to refer
    /// to ("the noted number", CR 607.2e). Read with `Value::Chosen`.
    Note {
        value: Value,
    },
    /// "Note the type [and amount] of mana spent to pay this activation cost": records the
    /// mana spent on the resolving ability's cost for the abilities linked to this one
    /// (CR 607.2e), read with [`ManaProduction::Noted`]. With `amount`, every mana
    /// that paid the activation cost is noted; otherwise one type, that of the mana that paid
    /// it. Which mana that is, if an increase was paid too, the ability's controller says as
    /// they pay (`noted_mana::choose_paid`).
    /// Noting again replaces the note; with no mana spent nothing is noted.
    NoteManaSpent {
        amount: bool,
    },
    /// Sets the value of X for the rest of the resolution, and for reflexive triggers it
    /// creates ("that many" after paying a cost any number of times, CR 603.12a).
    SetX {
        value: Value,
    },

    // --- Objects -----------------------------------------------------------
    Destroy {
        what: Sel,
        no_regen: bool,
    },
    Exile {
        what: Sel,
        face_down: bool,
        /// Link exiled cards to the source (CR 607, "exiled with this").
        link: bool,
    },
    /// "[Player] sacrifices [count] [filter]" — the player chooses.
    Sacrifice {
        who: PlayerRef,
        filter: Filter,
        count: Value,
    },
    /// Sacrifice specific objects (e.g. "sacrifice this creature").
    SacrificeObjects {
        what: Sel,
    },
    /// Move objects to a destination ("return to owner's hand", "put on top of library",
    /// "put onto the battlefield").
    Move {
        what: Sel,
        to: Destination,
    },
    Tap {
        what: Sel,
    },
    Untap {
        what: Sel,
    },
    DealDamage {
        source: Sel,
        amount: Value,
        to: Sel,
    },
    /// Damage whose excess (beyond lethal damage, loyalty, or defense) is dealt to
    /// another permanent or player instead (CR 120.4a): "Excess damage is dealt to that
    /// creature's controller instead."
    DealDamageExcess {
        source: Sel,
        amount: Value,
        to: Sel,
        excess_to: Sel,
    },
    /// Divided damage using the division chosen on casting (CR 601.2d).
    DealDividedDamage {
        source: Sel,
        slot: u8,
    },
    Fight {
        a: Sel,
        b: Sel,
    },
    AddCounters {
        what: Sel,
        kind: CounterKind,
        n: Value,
    },
    /// "Remove N [kind] counters from [what]" (CR 122). `kind: None`: N counters in all,
    /// of the kinds the controller of the spell or ability chooses where the object has
    /// several (every counter if N is at least how many it has: "remove all counters").
    RemoveCounters {
        what: Sel,
        kind: Option<CounterKind>,
        n: Value,
    },
    /// "Remove up to N [kind] counters from [what]", "remove any number of counters from
    /// [what]" (`max: None`): for each object, the controller of the spell or ability
    /// chooses how many to remove (at most `max`) and, of several kinds, which.
    RemoveCountersUpTo {
        what: Sel,
        kind: Option<CounterKind>,
        max: Option<Value>,
    },
    /// "Choose a counter on [from]. Put an additional counter of that kind on ...": the
    /// controller chooses a kind of counter among the counters on `from` (objects or
    /// players), then `then` is performed with [`CHOSEN_COUNTER_KIND`] standing for that
    /// kind. Nothing happens if there are none.
    ChooseCounterKind {
        from: Sel,
        then: Box<Effect>,
    },
    /// "For each kind of counter on target permanent or player, give that permanent or
    /// player another counter of that kind": `then` is performed once for each kind of
    /// counter on `from` (as the instruction begins, CR 608.2h), with
    /// [`CHOSEN_COUNTER_KIND`] standing for that kind: one event for all of them.
    ForEachCounterKind {
        from: Sel,
        then: Box<Effect>,
    },
    /// "Move [n / all] [kind] counters from [from] onto [to]" (CR 122.5). `kind: None`:
    /// counters of each kind; `n: None`: all of them.
    MoveCounters {
        from: Sel,
        to: Sel,
        kind: Option<CounterKind>,
        n: Option<Value>,
    },
    /// "Put [its] counters on [to]" for an object that has left the battlefield: the same
    /// number of each kind of counter it had (or only of `kind`) (CR 122.8, 122.9).
    PutCountersOf {
        from: Sel,
        to: Sel,
        kind: Option<CounterKind>,
    },
    /// Counters removed from among the objects (or players) of `from`, or moved from them
    /// onto `to` (CR 122.5), the player choosing how many of each kind come from each:
    /// "remove any number of counters from among permanents on the battlefield", "you may
    /// remove three quest counters from among permanents you control", "move any number
    /// of counters from among creatures you control onto that creature", "move one or
    /// more counters from ~ onto another target permanent you control". At least `min` in
    /// all (nothing happens if there aren't that many), at most `max` (`None`: no limit).
    /// `each_missing_kind`: "move a counter of each kind not on ~ from [object] onto ~",
    /// one counter of each kind the destination doesn't have. See
    /// `kw/counter_groups.rs`.
    CountersFromAmong {
        from: Sel,
        to: Option<Sel>,
        kind: Option<CounterKind>,
        min: Value,
        max: Option<Value>,
        each_missing_kind: bool,
    },
    /// "Distribute three +1/+1 counters among one, two, or three creatures you control",
    /// "... among any number of creatures you control" with no targets: the objects (at
    /// least `min_objects`, at most `max_objects` and `n`) and the division are chosen as
    /// it resolves (CR 608.2d), each chosen object getting at least one counter. `up_to`:
    /// "distribute up to N", the player chooses how many first.
    DistributeCounters {
        n: Value,
        kind: CounterKind,
        among: Sel,
        min_objects: u32,
        max_objects: Option<u32>,
        up_to: bool,
    },
    /// "[they] put the same number and kind of counters on ~", "put one of each of those
    /// kinds of counters on [object]" (`one_each`): counters of every kind the triggering
    /// event put (CR 122.6, `EventInfo::counters`), as many of each as it put or one.
    PutEventCounters {
        to: Sel,
        one_each: bool,
    },
    /// Apply layer modifications to the selected objects for a duration (CR 611.2).
    Modify {
        what: Sel,
        mods: Vec<Modification>,
        duration: Duration,
    },
    /// Create a rule-modifying effect (restriction/requirement) for a duration.
    AddRestriction {
        restriction: Restriction,
        duration: Duration,
    },
    /// Create a player effect for a duration.
    AddPlayerEffect {
        who: PlayerRef,
        effect: PlayerModification,
        duration: Duration,
    },
    /// Create a replacement/prevention effect for a duration (or until used).
    AddReplacement {
        def: ReplacementDef,
        duration: Duration,
        /// Number of times it can apply before it's used up.
        uses: Option<u32>,
    },
    GainControl {
        what: Sel,
        who: PlayerRef,
        duration: Duration,
    },
    ExchangeControl {
        a: Sel,
        b: Sel,
    },
    CreateToken {
        spec: TokenSpec,
        count: Value,
        controller: PlayerRef,
        tapped: bool,
        attacking: bool,
    },
    /// "Create an X/X [token]": a token whose power and toughness are numbers the effect
    /// defines (CR 107.3c), determined as the token is created, so they're part of its
    /// copiable values (CR 707.2); otherwise as [`Effect::CreateToken`] (`spec`'s own power
    /// and toughness are replaced).
    CreateTokenWithPT {
        spec: TokenSpec,
        power: Value,
        toughness: Value,
        count: Value,
        controller: PlayerRef,
        tapped: bool,
        attacking: bool,
    },
    /// "Create a 0/0 green Ooze creature token ... The token enters with X +1/+1 counters
    /// on it" (Printlifter Ooze): the tokens `effect` creates enter with these counters
    /// (CR 122.6) — abilities that trigger on them entering see them with the counters.
    /// Each number is determined just before the tokens are created ("other creatures"
    /// than them are the creatures already there).
    TokensEnterWithCounters {
        counters: Vec<(CounterKind, Value)>,
        effect: Box<Effect>,
    },
    /// "create a token that's a copy of that permanent attached to that creature" (Arna
    /// Kennerüd, Skycaptain): the tokens `effect` creates enter attached to `to` (CR
    /// 303.4f–i, 301.5e); an Aura token that can't legally enchant it isn't created.
    TokensEnterAttached {
        to: Sel,
        effect: Box<Effect>,
    },
    /// "Create a Monster Role token attached to it": tokens that enter the battlefield
    /// attached to an object or player (CR 111.10j, 303.4f–i, 301.5e). An Aura token that
    /// can't legally enchant it isn't created.
    CreateTokenAttached {
        spec: TokenSpec,
        count: Value,
        controller: PlayerRef,
        to: Sel,
    },
    /// Create token copies of objects (CR 707.2, 111.10).
    CreateTokenCopy {
        of: Sel,
        count: Value,
        controller: PlayerRef,
        tapped: bool,
        attacking: bool,
        /// Exceptions ("except it's a 1/1", "except it has haste").
        mods: Vec<Modification>,
    },
    CounterSpell {
        what: Sel,
    },
    CopySpell {
        what: Sel,
        count: Value,
        new_targets: bool,
    },
    /// "Create a 1/1 ... token that's tapped and attacking that player" (`attacking`: the
    /// tokens attack that player, CR 508.4), "create a 1/1 ... token that's blocking that
    /// creature" (`blocking`: the tokens `effect` creates block that creature, CR 509.4).
    TokensJoinCombat {
        effect: Box<Effect>,
        attacking: Option<PlayerRef>,
        blocking: Option<Sel>,
    },
    /// "Copy it, except the copy isn't legendary" (CR 707.9, 707.10): `CopySpell` whose
    /// exceptions become part of each copy's copiable values (CR 707.9b), and so of the
    /// token a copy of a permanent spell becomes (CR 608.3f).
    CopySpellExcept {
        what: Sel,
        count: Value,
        new_targets: bool,
        mods: Vec<Modification>,
    },
    /// "Until end of turn, you may pay {1} any time you could cast an instant. If you do,
    /// ..." (CR 116.2c): lets the players take a special action later, while `duration`
    /// lasts. `repeatable`: whether it can be taken more than once.
    OfferSpecialAction {
        def: Box<SpecialActionDef>,
        duration: Duration,
        repeatable: bool,
    },
    /// "[Player] puts a [kind of] sticker on [objects]" (CR 123.3): they choose one of the
    /// stickers they have access to that isn't on an object they own, and pay its ticket
    /// cost unless `free` (CR 123.3c). `max_ticket`: "with ticket cost X or less".
    PutSticker {
        who: PlayerRef,
        what: Sel,
        kind: Option<StickerType>,
        max_ticket: Option<Value>,
        free: bool,
    },
    /// "Mana of any type can be spent to cast [that spell]" (CR 118.14): `who` may spend
    /// mana as though it were colorless mana or mana of any color to cast the card.
    SpendAnyTypeMana {
        who: PlayerRef,
        what: Sel,
        duration: Duration,
    },
    /// "[Player] may change the target(s) of / choose new targets for [spell or ability]"
    /// (CR 115.7). With `to`, the new target must be that object or player ("change the
    /// target of target spell to this creature").
    ChangeTargets {
        what: Sel,
        who: PlayerRef,
        how: TargetChange,
        to: Option<Sel>,
    },
    /// "Reselect its target at random" (Grip of Chaos), "reselect the targets at random for
    /// the spell and the copy. The new targets can't be you or a permanent you control."
    /// (Chef's Kiss): each target of each selected spell or ability is chosen again at
    /// random among its legal targets other than `except` (CR 115.7d), see
    /// [`crate::target_rules::reselect_at_random`].
    ReselectTargetsAtRandom {
        what: Sel,
        except: Option<Sel>,
    },
    /// "[this] becomes a copy of [object]" (CR 707).
    BecomeCopy {
        what: Sel,
        of: Sel,
        duration: Duration,
    },
    /// `BecomeCopy` with the copy effect's exceptions ("..., except those creatures aren't
    /// legendary", CR 707.9), which become part of the copiable values.
    BecomeCopyExcept {
        what: Sel,
        of: Sel,
        duration: Duration,
        exceptions: Vec<Modification>,
    },
    Transform {
        what: Sel,
    },
    Regenerate {
        what: Sel,
    },
    /// Regeneration with what happens when a shield this creates is used: "When it
    /// regenerates this way, put a -1/-1 counter on it." (a reflexive triggered ability),
    /// "You gain control of that creature if it regenerates this way." (part of the
    /// regeneration). The regenerated permanent is `vars::IT` (CR 701.19a).
    RegenerateWith {
        what: Sel,
        then: Box<Effect>,
    },
    /// Attach the source (or selection) to a target (CR 701.3).
    Attach {
        what: Sel,
        to: Sel,
    },
    /// Attach as though the permanent it's attached to were a creature ("equip
    /// planeswalker", CR 702.6e).
    AttachAsCreature {
        what: Sel,
        to: Sel,
    },
    Unattach {
        what: Sel,
    },
    PhaseOut {
        what: Sel,
    },
    /// "That permanent phases in" (CR 702.26c): phased-out permanents phase in, with what
    /// phased out indirectly with them (unless they can't phase in).
    PhaseIn {
        what: Sel,
    },
    /// Turn face down / face up.
    TurnFaceUp {
        what: Sel,
    },
    /// "Turn [permanents] face down" (CR 708.2a, 708.2b).
    TurnFaceDown {
        what: Sel,
    },
    /// Put a creature/permanent into its owner's library at a position.
    /// (Use Move.)
    /// Remove from combat.
    RemoveFromCombat {
        what: Sel,
    },
    /// "[attacking creatures] become unblocked": blocked attacking creatures become
    /// unblocked creatures (an exception to CR 509.1h an effect states).
    BecomeUnblocked {
        what: Sel,
    },
    /// "[it] blocks an attacking creature of your choice": the effect's controller chooses
    /// an attacking creature the creature could block (one attacking its controller, a
    /// planeswalker they control or a battle they protect, CR 509.1a) and it blocks it
    /// (CR 509.3); nothing happens if there's none.
    BlockAttackerOfChoice {
        blocker: Sel,
    },
    /// Two creatures in combat exchange their blocks (`what` selects the two):
    /// * `attackers` (General Jarkeld): "If each of those creatures could be blocked by all
    ///   creatures that the other is blocked by, each creature that's blocking exactly one
    ///   of those attacking creatures stops blocking it and is blocking the other attacking
    ///   creature." The switched blockers don't block anew (no "blocks" triggers).
    /// * blockers (Sorrow's Path): "If each of those creatures could block all creatures
    ///   that the other is blocking, remove both of them from combat. Each one then blocks
    ///   all creatures the other was blocking." (CR 506.4, 509.1b).
    /// Nothing happens unless the two are still in combat and the condition holds.
    SwapBlocks {
        what: Sel,
        attackers: bool,
    },
    /// "That creature deals damage equal to its power divided as its controller chooses
    /// among any number of those Wolves." (Master of the Wild Hunt): `source` deals
    /// `amount` damage divided as `chooser` chooses among the objects `among` selects
    /// still on the battlefield (not targets: divided as the effect happens, its rulings;
    /// CR 120.3, 608.2b). Nothing happens if the source has left the battlefield.
    DealDamageDividedAmong {
        source: Sel,
        amount: Value,
        among: Sel,
        chooser: PlayerRef,
    },
    /// "Each defending player divides all creatures without flying they control into a
    /// "left" pile and a "right" pile. Then, for each attacking creature you control,
    /// choose "left" or "right." That creature can't be blocked this combat except by
    /// creatures with flying and creatures in a pile with the chosen label." (Raging
    /// River; CR 700.3, 509.1b): each such attacker gets a restriction until end of combat
    /// naming the creatures of its pile, so creatures that weren't in a pile (they entered
    /// later) can't block it, and attackers that join the combat later aren't restricted
    /// (its rulings).
    LeftRightPiles,
    /// "Choose a player or planeswalker that opponent is attacking" (Tahngarth, First
    /// Mate): the effect's controller chooses a player or planeswalker that creatures
    /// `attacker` controls are attacking, kept in `store` for a following
    /// [`Effect::BecomeAttacking`]; nothing is chosen if there's none.
    ChooseAttackedBy {
        attacker: PlayerRef,
        store: Var,
    },
    /// "~ is attacking that player or planeswalker": the creatures `what` selects become
    /// attacking creatures attacking the player or planeswalker in `target`, without
    /// having been declared as attackers (CR 508.4: attack restrictions and requirements
    /// don't apply, "attacks" doesn't trigger); nothing happens with nothing chosen.
    BecomeAttacking {
        what: Sel,
        target: Var,
    },
    /// "Choose a color/creature type/card name/number" — stored on the source object.
    Choose {
        who: PlayerRef,
        kind: ChoiceKind,
    },
    /// "[It] enters tapped": only meaningful inside [`ReplacementAction::AsEnters`], where
    /// it modifies how the permanent enters (CR 614.1c); elsewhere it does nothing.
    EnterTapped,
    /// "[It] enters with N [kind] counters on it": only meaningful inside
    /// [`ReplacementAction::AsEnters`] (CR 614.1c, 122.6); elsewhere it does nothing.
    EnterWithCounters {
        kind: CounterKind,
        n: Value,
    },
    /// "[It] enters prepared": only meaningful inside [`ReplacementAction::AsEnters`]
    /// (CR 723.3a); elsewhere it does nothing.
    EnterPrepared,
    /// "... enter as a copy of X, except [exceptions]": if the permanent enters as a copy,
    /// these modifications are part of its copiable values (CR 707.9b). Only meaningful
    /// inside [`ReplacementAction::AsEnters`].
    EnterCopyExceptions(Vec<Modification>),
    /// "... enter as a copy of X, except [if it's a creature,] it enters with N additional
    /// counters [and has ...]" / "When you do, ...": parts of a copy exception that are
    /// additional effects (CR 707.9e), conditional (CR 707.9f), or linked triggered
    /// abilities (CR 707.9g). They happen only if it enters as a copy and no other copy
    /// effect is applied after this one. Only meaningful inside
    /// [`ReplacementAction::AsEnters`].
    EnterCopyExtra {
        /// Applies only if the copy (without this exception) matches.
        only_if: Option<Filter>,
        /// Modifications that become part of its copiable values.
        mods: Vec<Modification>,
        /// `EnterWithCounters` (placed as it enters) or an effect performed as it enters
        /// (e.g. a reflexive triggered ability).
        effect: Box<Effect>,
    },
    /// "[It] enters with haste", "as ~ enters, it becomes a 3/3 creature": an effect on
    /// the permanent performed as it's put onto the battlefield, with the permanent as
    /// its source (CR 614.1c). Only meaningful inside [`ReplacementAction::AsEnters`],
    /// where it's deferred until right after the permanent enters (before its
    /// zone-change event); elsewhere it does nothing.
    OnEntry(Box<Effect>),
    /// "As ~ enters, it becomes your choice of a 3/3 creature or a 2/2 creature with
    /// flying": an "as enters" ability that sets power and toughness (and maybe other
    /// characteristics) modifies the permanent's copiable values (CR 707.2). Only
    /// meaningful inside [`ReplacementAction::AsEnters`].
    EnterAs(Vec<Modification>),
    /// "It becomes day" / "it becomes night" (CR 732.1).
    SetDayNight {
        day: bool,
    },
    /// "[permanents] become prepared" / "become unprepared" (CR 723.3a–c).
    SetPrepared {
        what: Sel,
        prepared: bool,
    },

    // --- Players ------------------------------------------------------------
    Draw {
        who: PlayerRef,
        n: Value,
    },
    Discard {
        who: PlayerRef,
        n: Value,
        random: bool,
        filter: Filter,
    },
    DiscardHand {
        who: PlayerRef,
    },
    Mill {
        who: PlayerRef,
        n: Value,
    },
    GainLife {
        who: PlayerRef,
        n: Value,
    },
    LoseLife {
        who: PlayerRef,
        n: Value,
    },
    SetLife {
        who: PlayerRef,
        n: Value,
    },
    /// Two players exchange life totals (CR 119.7, 119.8).
    ExchangeLifeTotals {
        a: PlayerRef,
        b: PlayerRef,
    },
    AddMana {
        who: PlayerRef,
        mana: ManaProduction,
        restriction: Option<ManaRestriction>,
    },
    /// "Add [mana]. When that mana is spent to cast [a spell], [effect]." (CR 106.6): the
    /// inner `AddMana` adds mana carrying a delayed triggered ability that triggers when
    /// that mana is spent (one per mana produced, CR 106.6a). `abilities`: "... to cast a
    /// spell or activate an ability" (Sunken Palace): it also triggers when the mana is
    /// spent to activate an ability, which is then "that ability".
    AddManaWithSpentTrigger {
        add: Box<Effect>,
        spell_filter: Filter,
        body: Box<Body>,
        #[serde(default)]
        abilities: bool,
        /// "If that mana is spent to cast [a spell], [effect]": an additional effect that
        /// affects the spell the mana is spent on (CR 106.6), applied as the mana is spent
        /// rather than by a delayed triggered ability.
        #[serde(default)]
        additional: bool,
    },
    /// "[Add mana]. Until end of turn, you don't lose this mana as steps and phases end."
    /// (CR 500.4): the mana the inner effect adds stays in its pool until the turn's cleanup
    /// step ends (the effect ends in CR 514.2).
    PersistentMana(Box<Effect>),
    /// "[Add mana]. Until end of combat, you don't lose this mana as steps end." (Avatar
    /// Roku, Firebender; as firebending's mana, CR 702.189a): the mana the inner effect adds
    /// doesn't empty from its pool as the steps of combat end; it's lost as the combat
    /// phase's end of combat step ends (CR 500.4).
    CombatMana(Box<Effect>),
    /// "This Class's level becomes N" (a class level bar's activated ability, CR 107.16a,
    /// 717.2a).
    SetClassLevel {
        level: u32,
    },
    /// "[Player] activates a mana ability of each [filter] they control" (Drain Power).
    ActivateManaAbilities {
        who: PlayerRef,
        filter: Filter,
    },
    /// "[Player] loses all unspent mana [and you add the mana lost this way]" (CR 106.13):
    /// empties the player's mana pool; the lost mana (with its sources, restrictions, and
    /// riders) is added to `to`'s mana pool, if any.
    LoseUnspentMana {
        who: PlayerRef,
        to: Option<PlayerRef>,
    },
    AddPlayerCounters {
        who: PlayerRef,
        kind: CounterKind,
        n: Value,
    },
    Scry {
        who: PlayerRef,
        n: Value,
    },
    Surveil {
        who: PlayerRef,
        n: Value,
    },
    /// Search a library for cards matching filter and put them into a destination.
    Search {
        who: PlayerRef,
        whose: PlayerRef,
        filter: Filter,
        count: Value,
        to: Destination,
        reveal: bool,
        shuffle: bool,
    },
    /// The general search (CR 701.23, see [`crate::search_rules`]): one or more zones,
    /// several card descriptions, distinct names, split destinations.
    SearchCards(Box<SearchSpec>),
    Shuffle {
        who: PlayerRef,
    },
    /// Shuffle objects into their owners' libraries.
    ShuffleInto {
        what: Sel,
    },
    /// "[Player] shuffles [objects] into their library" (CR 701.24): the objects are put
    /// into their owners' libraries at the same time, then each of those libraries and
    /// `library`'s is shuffled once, even if some or none of the objects could be put
    /// there (CR 701.24c, 701.24d). The number of objects moved is the result
    /// (`Value::Prev`, "then draw that many cards").
    ShuffleIntoLibrary {
        what: Sel,
        library: PlayerRef,
    },
    /// Reveal/look at the top N cards and choose some to put somewhere
    /// ("Look at the top N cards, put M of them into your hand and the rest on the bottom").
    Dig {
        who: PlayerRef,
        n: Value,
        reveal: bool,
        filter: Filter,
        take: Value,
        take_up_to: bool,
        take_to: Destination,
        rest_to: Destination,
    },
    /// A step of a dig (see [`DigStep`] and `dig_steps.rs`).
    DigStep(Box<DigStep>),
    RevealHand {
        who: PlayerRef,
    },
    /// "Look at [player]'s hand": the controller sees the cards in those players' hands;
    /// unlike revealing (CR 701.20a), no other player sees them.
    LookAtHand {
        who: PlayerRef,
    },
    /// Reveal cards from the top until a card matching filter is revealed.
    RevealUntil {
        who: PlayerRef,
        filter: Filter,
        found_to: Destination,
        rest_to: Destination,
    },
    ExtraTurn {
        who: PlayerRef,
    },
    /// "Take an extra turn after this one. At the beginning of that turn's end step, ...":
    /// an extra turn (CR 500.7) and what happens as that turn begins, if it does (a skipped
    /// turn never begins, CR 614.10) — effects that refer to "that turn", performed then as
    /// effects of "this turn" (e.g. `AtNext` an end step).
    ExtraTurnWith {
        who: PlayerRef,
        at_start: Box<Effect>,
    },
    ExtraCombat {
        after_this: bool,
    },
    /// "After this phase, there is an additional combat phase", "you get an additional
    /// upkeep step after this step" (CR 500.8–500.10): adds `parts` (in this order) to the
    /// current turn directly after the current step, or after the current phase; `n`
    /// times. If `who` is set ("you get ..."), nothing is added unless it's that player's
    /// turn (CR 500.10a).
    AddTurnParts {
        parts: Vec<TurnPart>,
        after_phase: bool,
        n: Value,
        who: Option<PlayerRef>,
    },
    /// Skip a player's next step/phase/turn.
    Skip {
        who: PlayerRef,
        step: StepKind,
    },
    /// Create a delayed triggered ability (CR 603.7).
    DelayedTrigger {
        trigger: TriggerCond,
        body: Box<Body>,
        /// Fires once and is then removed.
        once: bool,
    },
    /// Notes the selected objects and players for the abilities linked to this one
    /// (CR 607.1, 607.2e): what the ability affected or what a player chose, which a
    /// linked ability refers to as "that player" or "the last chosen card"
    /// ([`PlayerRef::LinkedNoted`], [`Sel::LinkedNoted`]). With `replace`, the new note
    /// replaces earlier ones ("the last chosen card"); otherwise it adds to them
    /// (CR 607.3). See `linked_notes.rs`.
    NoteLinked {
        what: Sel,
        replace: bool,
    },
    /// A reflexive triggered ability ("When you do, ..."): created during resolution, it
    /// triggers immediately and is put on the stack the next time a player would receive
    /// priority, with its own targets (CR 603.12). Wrap it in a condition to make it
    /// trigger only if the action was taken.
    Reflexive {
        body: Box<Body>,
    },
    /// "At the beginning of the next end step" / "at end of combat" (common delayed triggers).
    AtNext {
        step: TriggerStep,
        effect: Box<Effect>,
    },
    /// "During [player]'s next turn, [effect]", "[effect] during its controller's next
    /// combat phase": rule-modifying effects (restrictions, requirements, skips) that apply
    /// only during that player's next turn (each player's, for several players) or the next
    /// combat phase of that turn's player. `effect` lasts "this turn" (or until end of
    /// combat); it's created as that turn (combat phase) begins, with "that player"
    /// ([`PlayerRef::Iterated`]) the player whose turn it is. See `next_turn.rs`.
    DuringNext {
        who: PlayerRef,
        part: NextTurnPart,
        effect: Box<Effect>,
    },
    /// "[Player] gets an emblem with [ability]" (CR 114.2): each such player puts an
    /// emblem with the abilities into the command zone; they own and control it.
    CreateEmblem {
        who: PlayerRef,
        abilities: Vec<Ability>,
    },
    /// "Each player chooses from among the permanents they control an artifact, a creature,
    /// an enchantment, and a land, then sacrifices the rest" (CR 101.4): each player, in
    /// APNAP order, chooses one permanent they control among `among` for each of `keep`
    /// in the order given (CR 101.4c; a permanent with several of those types may be
    /// chosen for each of them), then all their other permanents among `among` are
    /// sacrificed at the same time. A filter repeated in `keep` ("chooses three lands
    /// they control") is a choice of another permanent each time; with `up_to` ("chooses
    /// up to two creatures they control"), each choice may be declined. With `counter`
    /// ("each player puts a vow counter on a creature they control and sacrifices the
    /// rest"), each player puts a counter of that kind on each permanent they keep, one that
    /// can have it, before the rest are sacrificed (CR 608.2e).
    KeepAndSacrificeRest {
        who: PlayerRef,
        among: Filter,
        keep: Vec<Filter>,
        #[serde(default)]
        up_to: bool,
        #[serde(default)]
        counter: Option<CounterKind>,
    },
    /// "Restart the game[, leaving in exile all ... exiled with ~]" (CR 104.6, 728): the
    /// game ends and a new one begins with the resolving ability's controller as the
    /// starting player. Cards selected by `keep` stay in exile, out of their owners' decks
    /// (CR 728.5); they're "it" for the rest of the effect, which happens just before the
    /// new game's first untap step (CR 728.4).
    RestartGame {
        keep: Option<Sel>,
    },
    /// Win or lose the game.
    WinGame {
        who: PlayerRef,
    },
    LoseGame {
        who: PlayerRef,
    },
    /// Cast a card during resolution (CR 608.2g), optionally without paying its mana cost.
    CastCard {
        who: PlayerRef,
        what: Sel,
        free: bool,
        optional: bool,
    },
    /// "[You] may play that card [without paying its mana cost]" during resolution: a land
    /// card is played (only during the player's turn with a land play left, CR 305.2b,
    /// 305.3); any other card is cast (CR 608.2g).
    PlayCard {
        who: PlayerRef,
        what: Sel,
        free: bool,
        optional: bool,
    },
    /// Play a land / cast a spell from exile etc. later: grant a play permission to the
    /// selected cards for a duration.
    GrantPlayPermission {
        who: PlayerRef,
        what: Sel,
        duration: Duration,
        free: bool,
    },
    /// The permissions to play cards `effect` gives (`GrantPlayPermission`) come with
    /// `terms`: "you may cast that card" (not play it as a land), "If you cast a spell
    /// this way, pay life equal to its mana value rather than pay its mana cost", "you may
    /// cast them as though they had flash" (see [`PlayTerms`], `permissions.rs`).
    WithPlayTerms {
        terms: PlayTerms,
        effect: Box<Effect>,
    },
    /// Prevent the next N damage / all damage (CR 615).
    PreventDamage {
        to: Sel,
        amount: Option<Value>,
        duration: Duration,
        combat_only: bool,
        /// The rest of the effect, performed right after damage is prevented (CR 615.5):
        /// "For each 1 damage prevented this way, put a +1/+1 counter on that creature."
        /// The event amount is the damage prevented; the event object, the recipient.
        #[serde(default)]
        then: Option<Box<Effect>>,
    },
    /// "Prevent the next N damage that would be dealt this turn to any number of targets,
    /// divided as you choose": a prevention shield for each target of the slot, of the
    /// amount divided to it as the spell was cast (CR 601.2d, 615).
    PreventDividedDamage {
        slot: u8,
        duration: Duration,
    },
    /// Become the monarch (CR 726).
    BecomeMonarch {
        who: PlayerRef,
    },
    TakeInitiative {
        who: PlayerRef,
    },
    /// Keyword actions implemented in code (proliferate, explore, amass, connive, ...).
    KeywordAction {
        action: KeywordAction,
        who: PlayerRef,
        what: Sel,
        n: Value,
    },
    /// Keyword actions with parameters beyond who/what/N (amass's Army subtype, the
    /// options of a villainous choice or a vote), implemented in the `kwa/` registry.
    KeywordActionEx(Box<crate::kwa::Spec>),
    /// "Change the text of [objects] by replacing all instances of one [kind of word] with
    /// another" (CR 612): the words are chosen as it resolves; a layer 3 effect results.
    ChangeText {
        what: Sel,
        words: crate::text_change::TextWords,
        /// Words the new word can't be ("The new creature type can't be Wall").
        exclude: Vec<SmolStr>,
        duration: Duration,
    },
    /// "Exile [objects] until [event]" (CR 610.3): when the event happens, the objects
    /// return to the zones they were in (to the battlefield under their owners' control).
    ExileUntil {
        what: Sel,
        until: UntilEvent,
    },
    /// "[Permanents] phase out until [event]" (CR 610.4). With `tapped`, they're tapped as
    /// they phase in when the event happens ("Tap that creature as it phases in this way.",
    /// Oubliette): they phase in tapped, without becoming tapped.
    PhaseOutUntil {
        what: Sel,
        until: UntilEvent,
        #[serde(default)]
        tapped: bool,
    },
    /// Performs `effect`, with `replacement` applying to the events it causes as a
    /// self-replacement effect (CR 614.15): "Counter target spell. If that spell is
    /// countered this way, put it on top of its owner's library instead of into that
    /// player's graveyard."
    SelfReplace {
        replacement: ReplacementDef,
        effect: Box<Effect>,
    },
    /// "A source of your choice" (CR 609.7a): the player chooses a source of damage —
    /// a permanent, a spell, or a face-up object in the command zone — matching the
    /// filter. The choice is stored in `var`.
    ChooseSource {
        who: PlayerRef,
        filter: Filter,
        var: Var,
    },
    /// "The next [filter] spell you cast this turn [has ...]" (CR 611.2f): a continuous
    /// effect that begins to apply to the next matching spell its controller puts on the
    /// stack. `expires` is how long the effect waits for that spell.
    NextSpell {
        filter: Filter,
        mods: Vec<Modification>,
        expires: Duration,
    },
    /// "Copy [spell] for each other [object or player] it could target" (CR 707.10d), or
    /// "copy [spell]. The copy targets [target]" (`target`, CR 707.10e).
    CopySpellRetargeted {
        what: Sel,
        target: Option<Sel>,
        /// "for each other [creature you control] that spell could target": only the
        /// other legal targets that are objects matching this filter (evaluated for the
        /// player who copies), not every other object or player.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        among: Option<Filter>,
    },
    /// "Copy [card]": a copy of each selected card, created in the zone the card is in
    /// (CR 707.12); "create a copy of the card with the chosen/noted name" (`named`):
    /// created outside the game from the Oracle card reference (CR 707.13), or from the
    /// last known information of the card with that name (CR 707.14). The copies are
    /// stored in `vars::CREATED` ("you may cast the copy").
    CopyCard {
        what: Sel,
        named: Option<crate::copy_rules::NamedCopy>,
    },
    /// "Roll a d20. 1—9 | ..." (CR 706).
    RollDice(Box<crate::dice::DieRoll>),
    /// "Flip a coin. If you win the flip, ..." (CR 705).
    FlipCoins(Box<crate::dice::CoinFlip>),
    /// Separating objects into two piles, or choosing one of them (CR 700.3).
    Piles(Box<crate::piles::PileAction>),
    /// Exchanging numerical values or the contents of zones (CR 701.12d, 701.12g).
    Exchange(Box<crate::exchange::ExchangeSpec>),
    /// A one-shot procedure with choices and moves of its own (see
    /// [`crate::procedures::Procedure`]).
    Procedure(Box<crate::procedures::Procedure>),
    /// Card-specific behavior implemented in code, by name.
    Custom(SmolStr),
}

/// The event that ends an "until" effect (CR 610.3, 610.4).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum UntilEvent {
    /// "until [this object] leaves the battlefield".
    SourceLeavesBattlefield,
    /// "until an opponent becomes the monarch" (an opponent of the effect's controller,
    /// CR 726): it ends when one does, not merely because an opponent is the monarch.
    OpponentBecomesMonarch,
    /// "until [target enchantment you control] leaves the battlefield": the object chosen
    /// as the target in that slot, as the effect begins (CR 610.3).
    TargetLeavesBattlefield(u8),
    /// "until you roll a 3 or less while rolling to visit your Attractions" (Ferris Wheel):
    /// the effect's controller rolls to visit their Attractions (CR 701.52) with a result
    /// of at most this.
    YouRollToVisitAtMost(u32),
}

impl Effect {
    /// The permissions to play cards this effect gives are permissions to cast them ("you
    /// may cast that card"): a land can't be played with them (CR 305.9).
    pub fn cast_only(self) -> Effect {
        Effect::WithPlayTerms {
            terms: PlayTerms {
                spells_only: true,
                ..Default::default()
            },
            effect: Box::new(self),
        }
    }

    /// The effects of `v` in order, nested sequences joined into one. One instruction the
    /// compiler splits ("create a Food token and a Treasure token") stays a sequence of its
    /// own, and instructions kept apart from such a one stay apart
    /// (`trigger_timing::join_instructions`).
    pub fn seq(v: Vec<Effect>) -> Effect {
        let mut out = Vec::new();
        for e in v {
            match e {
                Effect::Noop => {}
                Effect::Seq(inner)
                    if inner.len() == 1 || crate::trigger_timing::happens_together(&inner) =>
                {
                    out.push(Effect::Seq(inner))
                }
                Effect::Seq(inner) => out.extend(inner),
                other => out.push(other),
            }
        }
        let mut out = crate::trigger_timing::keep_apart(out);
        match out.len() {
            0 => Effect::Noop,
            1 => out.pop().unwrap(),
            _ => Effect::Seq(out),
        }
    }
}

/// Choices stored on the source ("the chosen color", "the chosen creature type").
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum ChoiceKind {
    Color,
    /// "choose a color other than [color]".
    ColorOtherThan(Color),
    /// "the color or colors of your choice": one or more of the five colors, never
    /// colorless (CR 105.4).
    Colors,
    /// "choose two colors": exactly that many different colors (stored as the chosen
    /// colors).
    ColorsExactly(u8),
    /// "choose A, B, or C": one of the listed words — creature types, land types, card
    /// types, colors, or anchor words (CR 614.12c, 607.2f). Stored as the chosen text
    /// (and as the chosen type/color when the word is one).
    OneOf(Vec<String>),
    CreatureType,
    /// "choose a creature type other than Wall": any creature type but those listed.
    CreatureTypeOtherThan(Vec<String>),
    CardName,
    /// A card name of a nonland card, etc.
    CardNameFiltered(String),
    Number {
        min: i32,
        max: i32,
    },
    /// "choose a number between 1 and 5 that hasn't been chosen": a number in the range
    /// not chosen before for the source object (`modal_history::ModalHistory::numbers`);
    /// with none left, nothing is chosen.
    NumberNotChosen {
        min: i32,
        max: i32,
    },
    Opponent,
    Player,
    BasicLandType,
    CardType,
    OddOrEven,
    /// One of several words with no rules meaning, e.g. anchor words ("choose Khans or
    /// Dragons", CR 607.2f, 607.2m, 614.12b).
    Word(Vec<String>),
    /// "choose two basic land types", "choose two abilities from among first strike,
    /// vigilance, and lifelink": that many different ones of the listed words, in order
    /// (kept as the chosen list, see `object::Choices::list`).
    Distinct(u8, Vec<String>),
    /// "choose two players": that many different players (`object::Choices::players`).
    Players(u8),
}

/// Keyword actions (CR 701) that aren't expressible as simple effect sequences.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum KeywordAction {
    Proliferate,
    Investigate,
    Explore,
    Amass,
    Connive,
    Goad,
    Populate,
    Bolster,
    Adapt,
    Monstrosity,
    Manifest,
    ManifestDread,
    Cloak,
    Support,
    Detain,
    Fateseal,
    Clash,
    Venture,
    Incubate,
    Discover,
    CollectEvidence,
    Suspect,
    Forage,
    Endure,
    TimeTravel,
    Learn,
    TheRingTemptsYou,
    OpenAttraction,
    RollAttractions,
    Planeswalk,
    SetInMotion,
    Abandon,
    Vote,
    Exert,
    Meld,
    Convert,
    Double,
    Triple,
    Assemble,
    VillainousChoice,
    Harness,
    Airbend,
    Earthbend,
    Waterbend,
    Blight,
    Heal,
    /// CR 701.72 (`kwa/assimilate.rs`).
    Assimilate,
    Recruit,
    EmpowerJace,
    Behold,
    Exchange,
    Seek,
    Conjure,
    Specialize,
    Perpetually,
    Mutate,
    Other,
}
