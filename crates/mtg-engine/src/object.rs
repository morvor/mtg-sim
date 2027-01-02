//! Game objects (CR 109) and their characteristics (CR 109.3).

use crate::ability::{Ability, AbilityKind, ZoneKind};
use crate::card::CardDef;
use crate::game::Layer1;
use crate::keywords::{Keyword, KeywordKind};
use crate::mana::{ManaCost, ManaType};
use crate::types::*;
use serde::{Deserialize, Serialize};
use smallvec::SmallVec;
use smol_str::SmolStr;
use std::collections::BTreeMap;
use std::sync::Arc;

/// An object's characteristics (CR 109.3): name, mana cost, color, color indicator,
/// card type, subtype, supertype, rules text (abilities), power, toughness, loyalty,
/// defense, hand modifier, and life modifier.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Characteristics {
    pub name: SmolStr,
    pub mana_cost: Option<ManaCost>,
    pub color_indicator: Option<ColorSet>,
    pub colors: ColorSet,
    pub supertypes: SupertypeSet,
    pub card_types: CardTypeSet,
    pub subtypes: SmallVec<[Subtype; 3]>,
    pub abilities: Vec<Ability>,
    pub power: Option<i32>,
    pub toughness: Option<i32>,
    pub loyalty: Option<i32>,
    /// The printed loyalty is X (Nissa, Steward of Elements): it enters with as many
    /// loyalty counters as the X chosen for the spell it was (CR 306.5b, 107.3m), none
    /// otherwise.
    #[serde(default)]
    pub loyalty_is_x: bool,
    pub defense: Option<i32>,
    pub hand_modifier: Option<i32>,
    pub life_modifier: Option<i32>,
    /// Oracle text, for display and text-changing effects.
    pub rules_text: Arc<str>,
    /// Also has the name of each nonlegendary creature card (Spy Kit, CR 612.7).
    #[serde(default)]
    pub all_creature_names: bool,
    /// Names interchangeable with its name (CR 201.3): for all rules and effects that
    /// refer to names, the object has these names too (CR 201.3a).
    #[serde(default)]
    pub interchangeable_names: SmallVec<[SmolStr; 1]>,
    /// Is every creature type (changeling, CR 702.73a; "is every creature type",
    /// CR 205.3m), in addition to its listed subtypes. Only a creature or kindred object
    /// can have it (CR 205.3d).
    #[serde(default)]
    pub all_creature_types: bool,
    /// The card these characteristics come from, with all its halves, faces and
    /// alternative characteristics. It's part of the copiable values: a copy of a Room has
    /// both doors (CR 709.5b), a copy of an adventurer, omen or preparation card has its
    /// Adventure, Omen or prepare spell (CR 716.2b, 721.2b, 723.2b).
    #[serde(skip)]
    pub printed: Option<crate::card::PrintedCard>,
    /// A Room beneath the topmost component of a merged permanent: the merged permanent has
    /// its abilities (CR 702.140e), the static abilities its shared type line represents
    /// included, and so its halves (CR 709.5, `rooms.rs`).
    #[serde(skip)]
    pub room_beneath: Option<crate::card::PrintedCard>,
    /// An effect has it lose all its abilities, all but its mana abilities (Blood Sun), or those
    /// of its rules text and types as it becomes a basic land type (CR 305.7). The intrinsic
    /// abilities by which a planeswalker, a battle or a Saga enters with counters (CR 306.5b,
    /// 310.4b, 715.3a) aren't among `abilities`; one entering as this has lost them too
    /// (CR 614.12; interpretations `no-intrinsic-entering-counters-without-abilities` and
    /// `urzas-saga-under-blood-moon-enters-without-a-lore-counter`).
    #[serde(default)]
    pub lost_abilities: bool,
}

impl Characteristics {
    /// It loses all its abilities, the intrinsic ones that aren't listed among them included
    /// (see [`Characteristics::lost_abilities`]).
    pub fn lose_all_abilities(&mut self) {
        self.abilities.clear();
        self.lost_abilities = true;
    }
    pub fn is(&self, t: CardType) -> bool {
        self.card_types.contains(t)
    }
    pub fn is_creature(&self) -> bool {
        self.is(CardType::Creature)
    }
    pub fn is_land(&self) -> bool {
        self.is(CardType::Land)
    }
    /// Whether it's a permanent card, or a permanent spell (CR 110.4a, 110.4b). An instant or
    /// sorcery is neither, whatever card types an effect has given it (it keeps its own, CR
    /// 205.1a): it can't enter the battlefield (CR 110.4) and resolves as one (CR 608.2).
    pub fn is_permanent_type(&self) -> bool {
        let spell_type = self.is(CardType::Instant) || self.is(CardType::Sorcery);
        self.card_types.has_permanent_type() && !spell_type
    }
    pub fn has_supertype(&self, s: Supertype) -> bool {
        self.supertypes.contains(s)
    }
    pub fn is_legendary(&self) -> bool {
        self.has_supertype(Supertype::Legendary)
    }
    pub fn has_subtype(&self, s: &str) -> bool {
        self.subtypes.iter().any(|x| x.as_str() == s)
            || (self.all_creature_types
                && (self.is(CardType::Creature) || self.is(CardType::Kindred))
                && is_creature_type(s))
    }
    pub fn mana_value(&self) -> u32 {
        self.mana_cost.as_ref().map_or(0, |m| m.mana_value())
    }
    pub fn keywords(&self) -> impl Iterator<Item = &Keyword> {
        self.abilities.iter().filter_map(|a| a.keyword())
    }
    pub fn has_keyword(&self, k: KeywordKind) -> bool {
        self.keyword(k).is_some()
    }
    pub fn keyword(&self, k: KeywordKind) -> Option<&Keyword> {
        let a = self
            .abilities
            .iter()
            .find(|a| a.keyword().is_some_and(|kw| kw.kind == k))?;
        // The keyword is consulted: it's exercised (see `structure`).
        crate::structure::record(a, &self.name, "keyword");
        a.keyword()
    }
    pub fn keyword_count(&self, k: KeywordKind) -> usize {
        self.keywords_of(k).count()
    }
    /// The object's keyword abilities of kind `k`, for rules that consult them (each one
    /// yielded counts as exercised, see `structure`).
    pub fn keywords_of(&self, k: KeywordKind) -> impl Iterator<Item = &Keyword> + '_ {
        self.abilities.iter().filter_map(move |a| {
            let kw = a.keyword().filter(|kw| kw.kind == k)?;
            crate::structure::record(a, &self.name, "keyword");
            Some(kw)
        })
    }
    /// Each of the object's own names (CR 201.2): a split card's combined name "A // B"
    /// is two names (CR 709.4a), and names interchangeable with its name are its names
    /// too (CR 201.3a). (The names of "all nonlegendary creature cards", CR 612.7, aren't
    /// listed; see [`Characteristics::has_name`].)
    pub fn names(&self) -> impl Iterator<Item = &str> {
        self.name
            .split(" // ")
            .map(str::trim)
            .filter(|n| !n.is_empty())
            .chain(self.interchangeable_names.iter().map(SmolStr::as_str))
    }
    /// True if the object has at least one name (CR 201.2a: a face-down permanent, for
    /// example, has none).
    pub fn has_a_name(&self) -> bool {
        self.names().next().is_some() || self.all_creature_names
    }
    /// True if the object has the name `n` (CR 201.2): one of its own names, or, with "all
    /// names of nonlegendary creature cards" (CR 612.7), any such card's name.
    pub fn has_name(&self, n: &str) -> bool {
        let n = n.trim();
        !n.is_empty()
            && (self.names().any(|x| x.eq_ignore_ascii_case(n))
                || (self.all_creature_names
                    && crate::text_change::is_nonlegendary_creature_name(n)))
    }
    /// True if the two objects have the same name: at least one name in common, even if
    /// either has additional names. An object with no name doesn't have the same name as
    /// any other object, including another object with no name (CR 201.2a).
    pub fn shares_name_with(&self, other: &Characteristics) -> bool {
        if !self.has_a_name() || !other.has_a_name() {
            return false;
        }
        (self.all_creature_names && other.all_creature_names)
            || self.names().any(|n| other.has_name(n))
            || other.names().any(|n| self.has_name(n))
    }
    /// True if the object has no abilities other than those the compiler couldn't parse.
    pub fn has_no_abilities(&self) -> bool {
        self.abilities
            .iter()
            .all(|a| matches!(a.kind, AbilityKind::Unsupported(_)))
    }
}

/// What sort of object this is (CR 109.1).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum ObjKind {
    /// A physical card.
    Card,
    /// A token (CR 111).
    Token,
    /// A copy of a card (e.g. cast from a copy effect, CR 707.12).
    CardCopy,
    /// A copy of a spell on the stack (CR 707.10).
    SpellCopy,
    /// An activated or triggered ability on the stack (CR 113.1b).
    StackAbility,
    /// An emblem in the command zone (CR 114).
    Emblem,
}

/// A zone (CR 400).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Zone {
    Library(PlayerId),
    Hand(PlayerId),
    Battlefield,
    Graveyard(PlayerId),
    Stack,
    Exile,
    Command,
    Ante,
    /// Outside the game (sideboard etc., CR 400.11).
    Outside(PlayerId),
    /// No longer exists (tokens/copies that ceased to exist, abilities that resolved).
    Nowhere,
}

impl Zone {
    pub fn kind(self) -> Option<ZoneKind> {
        Some(match self {
            Zone::Library(_) => ZoneKind::Library,
            Zone::Hand(_) => ZoneKind::Hand,
            Zone::Battlefield => ZoneKind::Battlefield,
            Zone::Graveyard(_) => ZoneKind::Graveyard,
            Zone::Stack => ZoneKind::Stack,
            Zone::Exile => ZoneKind::Exile,
            Zone::Command => ZoneKind::Command,
            Zone::Ante => ZoneKind::Ante,
            Zone::Outside(_) => ZoneKind::Outside,
            Zone::Nowhere => return None,
        })
    }
    /// Public zones (CR 400.2).
    pub fn is_public(self) -> bool {
        !matches!(self, Zone::Library(_) | Zone::Hand(_) | Zone::Outside(_))
    }
    pub fn of_kind(kind: ZoneKind, owner: PlayerId) -> Zone {
        match kind {
            ZoneKind::Library => Zone::Library(owner),
            ZoneKind::Hand => Zone::Hand(owner),
            ZoneKind::Battlefield => Zone::Battlefield,
            ZoneKind::Graveyard => Zone::Graveyard(owner),
            ZoneKind::Stack => Zone::Stack,
            ZoneKind::Exile => Zone::Exile,
            ZoneKind::Command => Zone::Command,
            ZoneKind::Ante => Zone::Ante,
            ZoneKind::Outside => Zone::Outside(owner),
        }
    }
}

/// Which face or half of a multi-part card is being used.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum FaceState {
    /// Normal: front face, or combined characteristics for split cards off the stack.
    #[default]
    Front,
    /// Back face of a double-faced card (transformed/converted, or cast as its back face).
    Back,
    /// Casting/using one half of a split card, or the Adventure/Omen part (index into faces).
    Half(u8),
    /// Fused split card on the stack (CR 702.102).
    Fused,
    /// Flip card flipped (CR 710).
    Flipped,
    /// A melded permanent (CR 713.1).
    Melded,
}

/// How a spell is being cast (alternative costs and casting permissions).
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum CastMethod {
    #[default]
    Normal,
    /// Without paying its mana cost (CR 118.9).
    Free,
    /// A named keyword alternative cost / permission (Flashback, Evoke, Dash, ...).
    Keyword(KeywordKind),
    /// Face down (morph/disguise, CR 708).
    FaceDown(KeywordKind),
    /// An alternative cost from a static ability or effect.
    Alternative(u64),
    /// Cast with a face other than the normal one (index into faces): one half of a split
    /// card, an Adventure or Omen, or the back face of a modal double-faced card.
    Half(u8),
}

/// Record of how a spell was cast and what was paid, kept on the permanent it becomes
/// (for "if it was kicked", "if X was 5 or more", etc.).
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct CastInfo {
    pub method: CastMethod,
    pub from: Option<ZoneKind>,
    pub x: Option<i32>,
    pub times_kicked: u32,
    /// Names of optional additional/alternative costs that were paid ("kicker", "bargain", ...).
    pub paid: Vec<SmolStr>,
    pub mana_spent: Vec<ManaType>,
    pub mana_spent_snow: u32,
    /// The types of the snow mana spent (CR 106.3: "{S} of any of that spell's colors").
    #[serde(default)]
    pub mana_spent_snow_types: Vec<ManaType>,
    /// The objects that produced the mana spent, one per mana with a source ("if mana from
    /// a Treasure was spent to cast it"; see `kw/cast_history.rs`). For an ability on the
    /// stack, the mana spent to activate it (with `mana_spent`).
    #[serde(default)]
    pub mana_sources: Vec<ObjectId>,
    /// Objects sacrificed/exiled/discarded to pay costs (last known info ids).
    pub cost_objects: Vec<ObjectId>,
    pub was_cast: bool,
    /// Who cast it: not a player who gained control of the spell later ("if you cast it",
    /// `Condition::ByYou`).
    #[serde(default)]
    pub by: Option<PlayerId>,
    /// Turn number on which it was cast.
    pub turn: u32,
    /// Creatures tapped to pay for it with convoke: they "convoked" it (CR 702.51c).
    #[serde(default)]
    pub convoked: Vec<ObjectId>,
    /// It was cast "any time a sorcery couldn't have been cast": without its controller
    /// having priority, outside their main phase, or while another object was on the stack
    /// (CR 307.5a).
    #[serde(default)]
    pub instant_timing: bool,
    /// The player whose hand it was cast from, if it was cast from a hand (a card cast
    /// from an opponent's hand, Reversal of Fortune).
    #[serde(default)]
    pub from_hand_of: Option<PlayerId>,
    /// Cards exiled from a graveyard to pay for it with delve (CR 702.66a), as they are in
    /// exile: the cards "exiled with it".
    #[serde(default)]
    pub delved: Vec<ObjectId>,
    /// How many Phyrexian mana symbols of its cost its caster paid 2 life for rather than
    /// mana (CR 107.4f; compleated, CR 702.150a).
    #[serde(default)]
    pub phyrexian_paid_with_life: u32,
    /// It was cast during its caster's main phase ("if you cast this spell during your
    /// main phase", addendum).
    #[serde(default)]
    pub main_phase: bool,
    /// The generic cost increase that came with the permission it was cast with ("A spell
    /// cast this way costs {2} more to cast", CR 601.2f).
    #[serde(default)]
    pub permission_cost_increase: u32,
    /// The mana spent on an X that only mana of particular colors may pay ("Spend only
    /// black and/or red mana on X": "the amount of {B} spent on X", see `payment_rules`).
    #[serde(default)]
    pub mana_spent_on_x: Vec<ManaType>,
    /// The life paid to cast the spell or activate the ability (CR 119.4, 601.2h, 602.2b):
    /// life payment costs and Phyrexian mana paid with life ("if life was paid to
    /// activate it, you may pay that much life again").
    #[serde(default)]
    pub life_paid: u32,
    /// The loyalty counters removed from the source to activate a loyalty ability
    /// (CR 606.4: "if you removed two or more loyalty counters to activate it").
    #[serde(default)]
    pub loyalty_removed: u32,
    /// The spell's colors as it was put on the stack (CR 601.2a), before the choices made
    /// and the costs paid while it was cast could change them: "the spell most recently
    /// cast this turn" shares a color by these (Mana Maze's ruling: "use the color at the
    /// time it was when you started announcement").
    #[serde(default)]
    pub announced_colors: Option<ColorSet>,
    /// The other players who spent mana to cast it, with assist (CR 702.132a).
    #[serde(default)]
    pub assisted_by: Vec<PlayerId>,
}

/// Data from the event that caused a triggered ability to trigger, used by "that
/// creature", "that player", "that much damage", etc.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct EventInfo {
    /// The object the event is about. For zone changes this is the object in its new
    /// zone ("return it to its owner's hand").
    pub object: Option<ObjectId>,
    /// Last known information of the object before the event (for zone changes).
    pub lki: Option<ObjectId>,
    pub other: Option<ObjectId>,
    pub player: Option<PlayerId>,
    pub amount: i32,
    pub spell: Option<ObjectId>,
    /// Objects involved (e.g. all attackers).
    pub objects: Vec<ObjectId>,
    /// The mana produced, for "whenever [a permanent] is tapped for mana" ("add one mana of
    /// any type that land produced").
    pub mana: Vec<ManaType>,
    /// For a zone change, why the object moved ("whenever a player mills a nonland card",
    /// "whenever a land enters without being played"): see `kw::trigger_event_causes`.
    #[serde(default)]
    pub cause: Option<crate::events::MoveCause>,
    /// For counters being put on something, how many of each kind ("put the same number and
    /// kind of counters on ~", "put one of each of those kinds of counters on ..."): every
    /// kind put on it at the same time, for a "one or more counters" trigger (CR 603.2c).
    #[serde(default)]
    pub counters: Vec<(CounterKind, u32)>,
    /// For counters put on a player, that player (`player` is the one who put them).
    #[serde(default)]
    pub recipient: Option<PlayerId>,
    /// For a permanent becoming tapped: it was tapped by being declared as an attacker
    /// (CR 508.1f; "if it isn't being declared as an attacker").
    #[serde(default)]
    pub attack_declaration: bool,
    /// The controller of the spell or ability that caused the event, when the event
    /// records it ("whenever a spell or ability an opponent controls causes you to discard
    /// a card"). For a permanent entering the battlefield, the player who put it there
    /// (`Event::ZoneChange::by`; CR 110.2a), read by `PlayerRef::TriggerMover`.
    #[serde(default)]
    pub caused_by: Option<PlayerId>,
    /// For a "one or more" trigger (CR 603.2c), the players of its batch of events, each
    /// once ("the number of opponents dealt damage this way", "each of those opponents").
    #[serde(default)]
    pub players: Vec<PlayerId>,
    /// For a batch of events that triggered one ability ("whenever you roll one or more
    /// dice"), each event's amount (the results of those dice), in order.
    #[serde(default)]
    pub amounts: Vec<i32>,
    /// For a batch of events with recipients (damage), each event's recipient, in the order
    /// of `amounts` ("at least one permanent or player was dealt exactly 2 of that damage").
    #[serde(default)]
    pub recipients: Vec<Entity>,
    /// For a spell being cast, or a spell or ability something became the target of, what it
    /// targeted as the ability triggered, of what the trigger condition speaks of: "that
    /// creature" of "whenever you cast a spell that targets only a single creature" and "those
    /// creatures" of "... that targets one or more creatures" are those targets even if the
    /// spell's targets change later (Vesuvan Duplimancy ruling), one of them is no creature any
    /// more (CR 608.2k) or leaves its zone (then as it last existed, CR 608.2h). "Each other
    /// creature" of an effect that copies the spell is other than those
    /// (`copy_rules::first_targets`).
    #[serde(default)]
    pub spell_targets: Vec<Entity>,
    /// The kind of event that made the ability trigger, for abilities that trigger on
    /// another ability triggering ("whenever a permanent entering causes a triggered
    /// ability to trigger", CR 603.2): whatever the wording of that ability's trigger
    /// condition ("enters or attacks", "enters, if ...").
    #[serde(default)]
    pub triggered_by: Option<crate::events::TriggeringEvent>,
    /// The controllers of `object` and `other` as the ability triggered (CR 603.2,
    /// 603.10): "that player" of "Whenever a creature an opponent controls enters, that
    /// player loses 1 life" or of "Whenever a source an opponent controls deals damage to
    /// you, that player sacrifices a permanent" is the opponent the trigger condition
    /// named, even if the object changes control before the ability resolves
    /// (`that-opponent-fixed-as-it-triggers`). Read by `PlayerRef::ControllerAsTriggered`.
    #[serde(default)]
    pub object_controller: Option<PlayerId>,
    #[serde(default)]
    pub other_controller: Option<PlayerId>,
    /// For a triggered ability: how many of this turn's events (`Game::turn_events`) had
    /// happened when it triggered, its trigger event and the events simultaneous with it
    /// included. "If it's the first time ... this turn" is about the trigger event, which
    /// later events don't change ([`crate::ability::HistoryWindow::ThisTurnUntilTriggered`];
    /// interpretation `first-time-is-about-the-trigger-event`).
    #[serde(default)]
    pub turn_events_seen: Option<usize>,
    /// For a trigger condition with alternatives ("becomes tapped or is dealt damage",
    /// `TriggerCond::AnyOf`): which of them the event matched (the outermost such list's
    /// index). The parties of the event are those of that alternative (CR 801.7; see
    /// `multiplayer::range::trigger_in_range`).
    #[serde(default)]
    pub alternative: Option<u8>,
    /// For zone changes, the objects the trigger condition saw in the zone they moved to
    /// (`object`, and the objects of a "one or more" batch, `objects`) rather than as they
    /// last existed (`lki`, each one's `prev`): those of an ability that doesn't look back in
    /// time (CR 603.10), such as "Whenever a card is put into a graveyard from anywhere",
    /// which is never a leaves-the-battlefield ability (CR 603.6c). With a limited range of
    /// influence such an object is judged where it went, using the game state after the
    /// event (CR 801.7a), and so is its controller (a card's owner there, CR 108.4a;
    /// `Game::event_object_controller`). Each object of a batch is judged as its own event
    /// was matched: a batch whose events matched alternatives of both kinds ("one or more
    /// cards are put into exile from your hand or ... permanents from the battlefield", Hero
    /// of Bretagard) judges a card from the hand where it went and a permanent as it last
    /// existed, in whatever order they moved.
    #[serde(default)]
    pub seen_in_new_zone: Vec<ObjectId>,
    /// The abilities that trigger on an ability triggering (Aboleth Spawn, Strict Proctor)
    /// that functioned as the ability triggered on this event, with their sources and those
    /// sources' controllers then: they trigger at that moment (CR 603.2, 603.3a), though the
    /// engine finds it out only as the ability is put on the stack (CR 603.3b), when their
    /// source may have left. `None` when it isn't known (`Game::detect_triggers`).
    #[serde(default)]
    pub seen_by: Option<Arc<Vec<(ObjectId, PlayerId, Ability)>>>,
    /// For "whenever [a player] attacks ([a player or permanent])" (CR 508.3d-e), the player
    /// whose attack made the ability trigger: "that player" of "Whenever an opponent attacks
    /// you, ... that player", "that attacking player" and "the attacking player" (Norn's
    /// Decree), even when several players attack
    /// together (shared team turns, CR 805.10a; register
    /// `attacking-player-with-shared-team-turns`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub attacking_player: Option<PlayerId>,
}

/// The kind of object on the stack.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub enum StackKind {
    Spell,
    Activated { source: ObjectId, ability: Ability },
    Triggered { source: ObjectId, ability: Ability },
}

/// Choices made for a spell or ability as it was put on the stack.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct ChosenMode {
    /// `None` for non-modal bodies.
    pub mode: Option<usize>,
    /// Targets per target slot.
    pub targets: Vec<Vec<Entity>>,
    /// Division of damage/counters among targets (CR 601.2d), per slot.
    pub divided: Vec<Vec<u32>>,
    /// For a slot whose targets are chosen for each player ("for each opponent, ... up
    /// to one target creature that player controls", `TargetSpec::per_player`): the
    /// player each target was chosen for, parallel to `targets`. Empty otherwise.
    #[serde(default)]
    pub target_players: Vec<Vec<PlayerId>>,
    /// For a slot with one target for each card type ("up to one target nonland card of
    /// each card type", `TargetGroup::OnePerCardType`): the card type each target was
    /// chosen for, parallel to `targets`. Empty otherwise.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub target_types: Vec<Vec<CardType>>,
}

/// Stack-specific data for spells and abilities on the stack.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct StackInfo {
    pub kind: StackKind,
    pub chosen: Vec<ChosenMode>,
    pub x: Option<i32>,
    pub cast: CastInfo,
    pub event: Option<EventInfo>,
    /// Characteristics of the source as last known (for abilities, CR 113.7a).
    pub source_lki: Option<Box<Characteristics>>,
    /// Numeric/object variables fixed when put on the stack (e.g. "choose a number").
    pub chosen_values: BTreeMap<u16, i64>,
    /// What an ability's source was attached to when the ability was put onto the stack:
    /// the "equipped creature" (or "enchanted creature") a targeting restriction names is
    /// checked then (CR 113.7a), so a target chosen as "a creature blocking equipped
    /// creature" stays legal when the Equipment is moved in response (Plasma Caster).
    #[serde(default)]
    pub source_attached_to: Option<Entity>,
    /// The period of the "for as long as" durations of its effects while it waits (CR
    /// 611.2b; see `duration_windows`).
    #[serde(default)]
    pub window: crate::duration_windows::Window,
    /// The text of the cards spliced onto it, in order (CR 702.47c): a choice made as it was
    /// cast, which a copy of it has too, also of a spell that has left the stack.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub spliced: Vec<crate::ability::Modification>,
}

/// Values chosen for a permanent ("as this enters, choose a color").
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Choices {
    pub color: Option<Color>,
    pub creature_type: Option<Subtype>,
    /// The card name chosen last.
    pub card_name: Option<SmolStr>,
    /// The card names chosen, in order, by an ability of the object that another one refers
    /// to: all of them are "the chosen name" (`Choices::chosen_names`).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub card_names: Vec<SmolStr>,
    pub number: Option<i32>,
    pub player: Option<PlayerId>,
    /// The chosen basic land type ("choose a basic land type"), or any land type ("choose
    /// a land type").
    pub basic_land_type: Option<Subtype>,
    pub card_type: Option<CardType>,
    /// Modal permanent choices (anchor words, CR 614.12c), etc.
    pub mode: Option<usize>,
    pub text: Option<SmolStr>,
    /// "The color or colors of your choice" (one or more colors).
    #[serde(default)]
    pub colors: Option<ColorSet>,
    /// Each player's own choices for this object ("each player chooses war or peace",
    /// CR 607.2d): what that player chose most recently. See `choices.rs`.
    #[serde(default)]
    pub by_player: Vec<(PlayerId, Choices)>,
    /// The players whose choices for this object are secret: made without showing them
    /// to the other players, until they're revealed ("secretly choose an opponent"); with
    /// each, what they chose in secret.
    #[serde(default)]
    pub secret: Vec<(PlayerId, Choices)>,
    /// The next choice made for this object is secret (until revealed).
    #[serde(default)]
    pub secret_next: bool,
    /// The secret choices revealed so far, in order (`choices::REVEALED_CHOICE`).
    #[serde(default)]
    pub revealed: Vec<(PlayerId, Choices)>,
    /// For a player's own choices (`by_player`): the spell or ability on the stack whose
    /// resolution they were made in, if any.
    #[serde(default)]
    pub made_during: Option<ObjectId>,
    /// The words, types and names chosen for this object, in the order they were chosen
    /// ("choose two basic land types" + "the first chosen type", "the second chosen
    /// type"; "choose two abilities from among ..." + "each of the chosen abilities").
    #[serde(default)]
    pub list: Vec<SmolStr>,
    /// The words of a choice of several different ones ("choose two abilities from among
    /// ..."), in order: what the choice is shown as.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub several: Vec<SmolStr>,
    /// The players chosen for this object by a choice of several players ("choose two
    /// players").
    #[serde(default)]
    pub players: Vec<PlayerId>,
    /// The objects chosen or revealed for this spell as it was cast ("choose a creature
    /// you control or reveal a creature card from your hand"), as they were then.
    #[serde(default)]
    pub objects: Vec<ObjectId>,
    /// The mana noted ("note the type and amount of mana spent to pay this activation
    /// cost", CR 607.2e): one mana per element (a single element for "the type").
    #[serde(default)]
    pub mana: Vec<ManaType>,
}

/// How an object's copiable values came from the face of its card that's up, in layer 1a (CR
/// 613.2a). A copy of a double-faced object is one too, and each of its faces has what the same
/// face of the original has (CR 707.8a, 707.10g): the changes, which the face that isn't up has
/// as well, are read from here (`copy_rules::face_effects`).
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct CopiableChanges {
    /// A copy effect gives it the values of something else, whichever face is up.
    pub is_copy: bool,
    /// The timestamp of the last copy effect that did, if the object was there before that
    /// effect: the abilities it gave are as new as it is (CR 613.7a, [`GameObject::copied_at`]).
    #[serde(default)]
    pub copied_at: Option<Timestamp>,
    /// The changes made to the values of the face that's up, in the order they applied.
    pub changes: Vec<Layer1>,
}

/// What the engine computed for a permanent (`GameObject::controller`, `chars`, `copiable`,
/// `copiable_changes` and `base_pt`), kept aside while it's phased out.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ComputedValues {
    pub controller: PlayerId,
    pub chars: Characteristics,
    pub copiable: Characteristics,
    #[serde(default)]
    pub copiable_changes: Option<Box<CopiableChanges>>,
    pub base_pt: (Option<i32>, Option<i32>),
}

/// A game object. Objects in zones are referenced by id; when an object changes zones
/// a new object is created and this one is kept as last known information.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct GameObject {
    pub id: ObjectId,
    pub kind: ObjKind,
    pub owner: PlayerId,
    /// Controller before layer-2 control-changing effects (the player who put it onto
    /// the battlefield, or the caster).
    pub base_controller: PlayerId,
    /// Current controller (computed).
    pub controller: PlayerId,
    pub zone: Zone,
    /// The card this object represents (None for tokens without a card and abilities).
    #[serde(skip)]
    pub card: Option<Arc<CardDef>>,
    pub face: FaceState,
    /// Printed/defined characteristics for the current face, before any effects.
    pub base: Characteristics,
    /// Copiable values after layer 1 (CR 707.2).
    pub copiable: Characteristics,
    /// What layer 1a changed to get them from `base` (nothing for most objects).
    #[serde(default)]
    pub copiable_changes: Option<Box<CopiableChanges>>,
    /// Current characteristics after all layers.
    pub chars: Characteristics,
    // Status (CR 110.5)
    pub tapped: bool,
    pub flipped: bool,
    pub face_down: bool,
    pub phased_out: bool,
    /// Phased out indirectly (attached to something that phased out, CR 702.26g).
    pub phased_out_indirectly: bool,
    /// The player under whose control it phased out: it phases in during that player's
    /// untap step (CR 702.26a, 702.26n).
    #[serde(default)]
    pub phased_out_under: Option<PlayerId>,
    /// While it's phased out: its controller and characteristics as it last existed before
    /// that, which `controller` and `chars` then hold (CR 113.7a, 608.2h, 702.26b;
    /// `kw::phasing::as_it_last_existed`).
    #[serde(default)]
    pub before_phasing_out: Option<Box<ComputedValues>>,
    /// While it's phased out: what they are now, for what specifically mentions phased-out
    /// permanents (CR 702.26b).
    #[serde(default)]
    pub phased_out_now: Option<Box<ComputedValues>>,
    pub counters: BTreeMap<CounterKind, u32>,
    /// Timestamp of each kind of counter (CR 613.7c): all counters of a kind share the
    /// timestamp of the most recently placed one.
    #[serde(default)]
    pub counter_timestamps: BTreeMap<CounterKind, Timestamp>,
    /// Damage marked (CR 120.6).
    pub damage: u32,
    /// The marked damage by the source that dealt it, in the order it was marked ("lethal
    /// damage dealt by a single source is marked on it", Ogre Enforcer): kept by
    /// [`GameObject::mark_damage`] and [`GameObject::remove_damage`].
    #[serde(default)]
    pub damage_from: Vec<(ObjectId, u32)>,
    /// Dealt damage by a deathtouch source since the last SBA check (CR 704.5h).
    pub deathtouch_damage: bool,
    pub attached_to: Option<Entity>,
    /// What it was attached to when it became unattached because that object left the
    /// battlefield: "Equipment attached to that creature" after the creature left means
    /// the Equipment attached to it as it last existed there (CR 608.2h).
    #[serde(default)]
    pub last_attached_to: Option<Entity>,
    /// The resolving spell or ability during which it became unattached that way (an
    /// earlier instruction moved the object, CR 701.3d): that spell or ability's later
    /// references to what it's attached to ("destroy enchanted land and this Aura deals 2
    /// damage to that land's controller") are to that object as it last existed (CR 608.2c,
    /// 608.2h).
    #[serde(default)]
    pub unattached_while: Option<ObjectId>,
    /// The timestamp it got as it became attached to what it's attached to; what became
    /// attached at the same moment, whose timestamps follow one another (CR 613.7m), has the
    /// earliest of theirs ([`crate::attach::attached_simultaneously`]).
    #[serde(default)]
    pub attached_since: Timestamp,
    pub timestamp: Timestamp,
    /// The timestamp it got as it came into existence, whatever new ones it has received.
    #[serde(default)]
    pub created_at: Timestamp,
    /// Hasn't been continuously controlled since its controller's most recent turn began
    /// (CR 302.6 "summoning sickness").
    pub summoning_sick: bool,
    /// Timestamp of the moment it came under its current controller's control (it was
    /// created, or control of it changed), e.g. for echo (CR 702.30a).
    #[serde(default)]
    pub control_since: Timestamp,
    pub stack: Option<Box<StackInfo>>,
    /// How this permanent was cast, if it was.
    pub cast: Option<Box<CastInfo>>,
    pub choices: Choices,
    /// Choices made by this object's abilities, by link id (CR 607.2d, 607.5a): an ability
    /// refers only to choices made by the abilities it's linked to.
    pub linked_choices: BTreeMap<u16, Choices>,
    /// Objects linked to this one by CR 607 (e.g. cards exiled with it), by link id.
    pub linked: BTreeMap<u16, Vec<ObjectId>>,
    /// The object (and link) whose ability created this token or put this permanent onto
    /// the battlefield (CR 607.1d).
    pub created_by: Option<(ObjectId, u16)>,
    /// The permission this spell was cast with, or this land played with (CR 601.3,
    /// 305.1): "When you cast a spell this way" finds it (CR 400.7h, 400.7i).
    #[serde(default)]
    pub played_with: Option<crate::permissions::PermissionUse>,
    /// The player who put it into its current zone, if the move had one (the controller
    /// of the effect that exiled it, who sacrificed or discarded it, ...): "cards you
    /// exiled", "cards they exiled with ~" (see `kw/exile_provenance.rs`).
    #[serde(default)]
    pub moved_by: Option<PlayerId>,
    /// Previous incarnation of this card (before its last zone change).
    pub prev: Option<ObjectId>,
    /// Next incarnation (after it changed zones).
    pub next: Option<ObjectId>,
    /// Turn number this object entered its current zone.
    pub entered_turn: u32,
    /// Times each activated ability (by uid) has been activated this turn.
    pub activations_this_turn: BTreeMap<u64, u32>,
    /// Of those, the activations of loyalty abilities (CR 606.3): an ability it has lost
    /// since counts too.
    #[serde(default)]
    pub loyalty_activations_this_turn: BTreeMap<u64, u32>,
    /// Times each activated ability (by uid) has been activated since this object came
    /// into existence ("Activate only once", CR 702.177a): a new object after a zone
    /// change starts afresh (CR 400.7).
    #[serde(default)]
    pub activations: BTreeMap<u64, u32>,
    /// Times each triggered ability (by uid) has triggered/resolved this turn.
    pub triggers_this_turn: BTreeMap<u64, u32>,
    /// Times each triggered ability with a limit "only once" (by uid) has triggered since
    /// this object came into existence (CR 400.7, `trigger_limits.rs`).
    #[serde(default)]
    pub triggers_ever: BTreeMap<u64, u32>,
    /// Timestamp when this permanent gained the world supertype (CR 704.5k).
    pub world_since: Option<Timestamp>,
    /// The components of a merged or melded permanent, topmost first (`merge.rs`).
    pub merged_with: Vec<ObjectId>,
    /// For a component of a merged permanent: when it merged with the permanent, the timestamp
    /// of what that made of the permanent (CR 731.2a). `None` for the component the permanent
    /// was before anything merged with it.
    #[serde(default)]
    pub merged_at: Option<Timestamp>,
    /// For objects representing an emblem, plane, etc., this is where extra flags live.
    pub monstrous: bool,
    pub renowned: bool,
    pub suspected: bool,
    pub saddled: bool,
    pub solved: bool,
    pub exerted: bool,
    /// Class level (CR 717).
    pub class_level: u32,
    /// Goaded by these players until their next turns (CR 701.15).
    pub goaded_by: Vec<PlayerId>,
    /// Was a commander (card identity carried across zones, CR 903.3).
    pub is_commander: bool,
    /// Sector designation (space sculptor).
    pub sector: Option<SmolStr>,
    /// Paired with (soulbond).
    pub paired_with: Option<ObjectId>,
    /// The "prepared" designation (CR 723.3a): the copy of its prepare spell in exile
    /// that its controller may cast (CR 723.3c).
    pub prepared: Option<ObjectId>,
    /// Base power and toughness (CR 208.4b): its power and toughness after
    /// characteristic-defining abilities and effects that set power and toughness
    /// (layers 7a-7b), ignoring effects and counters that modify them without setting them.
    #[serde(default)]
    pub base_pt: (Option<i32>, Option<i32>),
    /// For a permanent that left the battlefield: its combat role and what was attached to
    /// it as it last existed there (last known information, CR 603.10a, 608.2h), which
    /// leaving the battlefield erases (CR 506.4).
    #[serde(default)]
    pub left_battlefield: Option<Box<LeftBattlefield>>,
    /// The object has dealt damage (`.0`) / combat damage (`.1`) since it became this
    /// object (CR 400.7): "as long as it hasn't dealt damage yet". Recorded by
    /// `kw/grant_conditions.rs`.
    #[serde(default)]
    pub dealt_damage: (bool, bool),
    /// Stands, in no zone, for a card that was discarded into a hidden zone: what is known of
    /// that card, which can't be found where it is (`discard_rules::known`).
    #[serde(default)]
    pub stand_in: Option<StandIn>,
    /// The zone a token or a copy of a card was in as it ceased to exist there (CR 704.5d,
    /// 704.5e), which leaves it in no zone.
    #[serde(default)]
    pub ceased_in: Option<ZoneKind>,
}

/// What is known of the card an object stands for ([`GameObject::stand_in`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum StandIn {
    /// Nothing: its characteristics are undefined (CR 701.9c).
    Undefined,
    /// What it was in the hand: every player saw it on its way to the hidden zone.
    Seen,
}

/// Status a permanent had as it last existed on the battlefield ("if it was attacking",
/// "if it wasn't blocking", "if it was enchanted or equipped"), or as it phased out, while
/// it's phased out (CR 702.26b).
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct LeftBattlefield {
    pub attacking: bool,
    pub blocking: bool,
    pub blocked: bool,
    pub enchanted: bool,
    pub equipped: bool,
    /// An Aura, Equipment or Fortification was still attached to the object or player it
    /// was attached to (which may have left the battlefield at the same time). One whose
    /// object left the battlefield before it did wasn't attached to anything as it last
    /// existed there.
    #[serde(default)]
    pub attached: bool,
    /// The (blocker, attacker) pairs it was part of as it left, during combat: an
    /// ability whose source left the battlefield uses its last known information
    /// ("target creature blocking or blocked by it", CR 113.7a, 608.2h).
    #[serde(default)]
    pub blocks: Vec<(ObjectId, ObjectId)>,
    /// The permanents attached to it as it left (CR 608.2h, 704.5m, 704.5n): "each Aura
    /// you controlled that was attached to it". Each is judged as it last existed then if
    /// it has left the battlefield too (an Aura put into a graveyard by a state-based
    /// action is a new object, CR 400.7).
    #[serde(default)]
    pub attachments: Vec<ObjectId>,
    /// "attacking alone", "blocking alone", "attacking a player alone" as it left (CR
    /// 506.5, 506.6): judged before any of the creatures leaving with it had left.
    #[serde(default)]
    pub alone: crate::combat::AloneStatus,
}

/// The value of X an object uses (CR 107.3e): the value announced for a spell or ability
/// on the stack. Off the stack, X is 0 (CR 107.3g, 107.3m).
pub fn x_value_of(o: &GameObject) -> i32 {
    if o.zone == Zone::Stack {
        o.stack.as_ref().and_then(|s| s.x).unwrap_or(0).max(0)
    } else {
        0
    }
}

/// How the spell that became a permanent was cast, for that permanent's own
/// enters-the-battlefield triggered ability: such an ability that refers to X uses the
/// value of X of the spell (CR 107.3m), and conditions like "if it was kicked" see the
/// spell's costs.
pub fn etb_trigger_cast_info(
    g: &crate::game::Game,
    t: &crate::game::PendingTrigger,
) -> Option<CastInfo> {
    use crate::ability::TriggerCond;
    let AbilityKind::Triggered(tr) = &t.ability.kind else {
        return None;
    };
    // CR 702.37f: "When this is turned face up" abilities use the X of its morph cost.
    if !matches!(
        tr.trigger,
        TriggerCond::EntersBattlefield(_) | TriggerCond::TurnedFaceUp(_)
    ) || t.event.object != Some(t.source)
    {
        return None;
    }
    g.try_obj(t.source)?.cast.as_deref().cloned()
}

impl GameObject {
    /// When the copy effect began that gave the object the abilities it has in its copiable
    /// values, if that was after the object came into existence. The continuous effects of those
    /// static abilities have "the timestamp of the effect that created the ability" when it's
    /// later than the object's own (CR 613.7a; register
    /// `copied-static-ability-timestamped-from-the-copy-effect`). A face-down permanent has
    /// none of them (CR 613.2b, 708.2).
    pub fn copied_at(&self) -> Option<Timestamp> {
        let changes = self.copiable_changes.as_deref();
        changes
            .and_then(|c| c.copied_at)
            .filter(|_| !self.face_down)
    }

    /// The timestamp of the continuous effects of the static abilities the object has of its own
    /// or as a copy (CR 613.7a), rather than from an effect that granted them.
    pub fn statics_timestamp(&self) -> Timestamp {
        self.timestamp.max(self.copied_at().unwrap_or(0))
    }

    /// Marks `amount` damage dealt by `source` (CR 120.3e, 120.6).
    pub fn mark_damage(&mut self, source: ObjectId, amount: u32) {
        self.damage = self.damage.saturating_add(amount);
        match self.damage_from.last_mut() {
            Some((s, n)) if *s == source => *n = n.saturating_add(amount),
            _ => self.damage_from.push((source, amount)),
        }
    }

    /// Removes `amount` of the marked damage, the earliest marked first. A source with
    /// deathtouch has still dealt damage to it (CR 704.5h).
    pub fn remove_damage(&mut self, amount: u32) {
        self.damage = self.damage.saturating_sub(amount);
        let mut over = self
            .damage_from
            .iter()
            .fold(0u32, |sum, (_, n)| sum.saturating_add(*n))
            .saturating_sub(self.damage);
        for (_, n) in self.damage_from.iter_mut() {
            let taken = over.min(*n);
            *n -= taken;
            over -= taken;
        }
        self.damage_from.retain(|(_, n)| *n > 0);
    }

    /// Removes all damage marked on it (CR 120.6).
    pub fn remove_all_damage(&mut self) {
        self.damage = 0;
        self.damage_from.clear();
        self.deathtouch_damage = false;
    }

    /// The most damage marked on it that a single source dealt.
    pub fn most_damage_from_one_source(&self) -> u32 {
        let from = |source: ObjectId| -> u32 {
            self.damage_from
                .iter()
                .filter(|(s, _)| *s == source)
                .map(|(_, n)| *n)
                .sum()
        };
        self.damage_from
            .iter()
            .map(|(s, _)| from(*s))
            .max()
            .unwrap_or(0)
    }

    pub fn new(
        id: ObjectId,
        kind: ObjKind,
        owner: PlayerId,
        zone: Zone,
        base: Characteristics,
    ) -> GameObject {
        GameObject {
            id,
            kind,
            owner,
            base_controller: owner,
            controller: owner,
            zone,
            card: None,
            face: FaceState::Front,
            copiable: base.clone(),
            copiable_changes: None,
            chars: base.clone(),
            base,
            tapped: false,
            flipped: false,
            face_down: false,
            phased_out: false,
            phased_out_indirectly: false,
            phased_out_under: None,
            before_phasing_out: None,
            phased_out_now: None,
            counters: BTreeMap::new(),
            counter_timestamps: BTreeMap::new(),
            damage: 0,
            deathtouch_damage: false,
            damage_from: Vec::new(),
            attached_to: None,
            last_attached_to: None,
            unattached_while: None,
            attached_since: 0,
            timestamp: 0,
            summoning_sick: true,
            created_at: 0,
            control_since: 0,
            stack: None,
            cast: None,
            choices: Choices::default(),
            linked_choices: BTreeMap::new(),
            linked: BTreeMap::new(),
            created_by: None,
            played_with: None,
            moved_by: None,
            prev: None,
            next: None,
            entered_turn: 0,
            activations_this_turn: BTreeMap::new(),
            loyalty_activations_this_turn: BTreeMap::new(),
            activations: BTreeMap::new(),
            triggers_this_turn: BTreeMap::new(),
            triggers_ever: BTreeMap::new(),
            world_since: None,
            merged_with: vec![],
            merged_at: None,
            monstrous: false,
            renowned: false,
            suspected: false,
            saddled: false,
            solved: false,
            exerted: false,
            class_level: 0,
            goaded_by: vec![],
            is_commander: false,
            sector: None,
            paired_with: None,
            prepared: None,
            base_pt: (None, None),
            left_battlefield: None,
            dealt_damage: (false, false),
            stand_in: None,
            ceased_in: None,
        }
    }

    pub fn name(&self) -> &str {
        &self.chars.name
    }
    pub fn is_token(&self) -> bool {
        self.kind == ObjKind::Token
    }
    pub fn is_card(&self) -> bool {
        self.kind == ObjKind::Card
    }
    pub fn counter(&self, k: &str) -> u32 {
        self.counters.get(k).copied().unwrap_or(0)
    }
    pub fn is(&self, t: CardType) -> bool {
        self.chars.is(t)
    }
    pub fn is_creature(&self) -> bool {
        self.chars.is_creature()
    }
    pub fn has_keyword(&self, k: KeywordKind) -> bool {
        self.chars.has_keyword(k)
    }
    pub fn power(&self) -> i32 {
        self.chars.power.unwrap_or(0)
    }
    pub fn toughness(&self) -> i32 {
        self.chars.toughness.unwrap_or(0)
    }
    /// Loyalty: a planeswalker permanent's loyalty is the number of loyalty counters on
    /// it (CR 306.5b); anywhere else, it's the loyalty number printed on the card
    /// (CR 209.1).
    pub fn loyalty(&self) -> i32 {
        if self.zone == Zone::Battlefield {
            self.counter(crate::types::counters::LOYALTY) as i32
        } else {
            self.chars.loyalty.unwrap_or(0)
        }
    }
    /// Defense: a battle permanent's defense is the number of defense counters on it
    /// (CR 310.4c); anywhere else, it's the defense number printed on the card (CR 210.1).
    pub fn defense(&self) -> i32 {
        if self.zone == Zone::Battlefield {
            self.counter(crate::types::counters::DEFENSE) as i32
        } else {
            self.chars.defense.unwrap_or(0)
        }
    }
    pub fn on_battlefield(&self) -> bool {
        self.zone == Zone::Battlefield
    }
    pub fn is_spell(&self) -> bool {
        self.zone == Zone::Stack
            && matches!(
                self.stack.as_deref().map(|s| &s.kind),
                Some(StackKind::Spell)
            )
    }
    pub fn is_stack_ability(&self) -> bool {
        self.kind == ObjKind::StackAbility
    }
}
