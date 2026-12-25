//! The small game model the reference needs: players, cards in hand / graveyard / exile,
//! permanents (with mana abilities, activated abilities and cost-changing effects as data),
//! mana in the mana pool, and filters.

use std::collections::BTreeMap;

use crate::activate::ActivatedAbility;
use crate::cost::{AddCostDef, AltCostDef, CostEffect};
use crate::mana::{Color, ManaCost, ManaType};

/// A player, by seat index.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct PlayerId(pub u32);

/// An object (card or permanent). Ids are unique within a [`Game`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct ObjId(pub u32);

/// Card types (CR 300.1) the model distinguishes.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum CardType {
    Artifact,
    Battle,
    Creature,
    Enchantment,
    Instant,
    Kindred,
    Land,
    Planeswalker,
    Sorcery,
}

/// Zones a card can be cast from.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Zone {
    Hand,
    Graveyard,
    Exile,
}

/// Relative player selector, read from the point of view of an effect's controller (or,
/// for a spell's own text, its caster).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Who {
    #[default]
    Any,
    You,
    Opponents,
}

impl Who {
    pub fn matches(self, viewpoint: PlayerId, player: PlayerId) -> bool {
        match self {
            Who::Any => true,
            Who::You => viewpoint == player,
            Who::Opponents => viewpoint != player,
        }
    }
}

/// The characteristics filters look at.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Chars {
    /// The object these are the characteristics of, if it is one the model knows.
    pub id: Option<ObjId>,
    pub name: String,
    pub types: Vec<CardType>,
    pub subtypes: Vec<String>,
    pub colors: Vec<Color>,
    pub snow: bool,
    pub token: bool,
    pub controller: PlayerId,
    pub mana_value: u64,
    pub power: i64,
}

/// A conjunction of conditions on [`Chars`]; the default matches everything.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Filter {
    /// Has at least one of these types (empty: no condition).
    pub any_type: Vec<CardType>,
    /// Has none of these types.
    pub not_type: Vec<CardType>,
    /// Is at least one of these colors (empty: no condition).
    pub any_color: Vec<Color>,
    /// `Some(true)`: colorless; `Some(false)`: one or more colors.
    pub colorless: Option<bool>,
    /// Has at least one of these subtypes (empty: no condition).
    pub any_subtype: Vec<String>,
    /// Only nontoken objects (cards).
    pub nontoken: bool,
    /// `Some(true)`: snow; `Some(false)`: nonsnow.
    pub snow: Option<bool>,
    /// Whose object, relative to the viewpoint player.
    pub controller: Who,
    /// Mana value at least this.
    pub min_mana_value: Option<u64>,
    /// Has this name.
    pub name: Option<String>,
    /// Is this very object ("this creature", "it").
    pub object: Option<ObjId>,
}

impl Filter {
    pub fn any() -> Filter {
        Filter::default()
    }
    pub fn types(t: &[CardType]) -> Filter {
        Filter {
            any_type: t.to_vec(),
            ..Filter::default()
        }
    }
    pub fn not_types(t: &[CardType]) -> Filter {
        Filter {
            not_type: t.to_vec(),
            ..Filter::default()
        }
    }
    pub fn colors(c: &[Color]) -> Filter {
        Filter {
            any_color: c.to_vec(),
            ..Filter::default()
        }
    }
    pub fn subtype(s: &str) -> Filter {
        Filter {
            any_subtype: vec![s.to_string()],
            ..Filter::default()
        }
    }
    pub fn yours(mut self) -> Filter {
        self.controller = Who::You;
        self
    }
    pub fn opponents(mut self) -> Filter {
        self.controller = Who::Opponents;
        self
    }
    pub fn and_colors(mut self, c: &[Color]) -> Filter {
        self.any_color = c.to_vec();
        self
    }
    pub fn and_colorless(mut self, v: bool) -> Filter {
        self.colorless = Some(v);
        self
    }
    pub fn and_subtype(mut self, s: &str) -> Filter {
        self.any_subtype.push(s.to_string());
        self
    }
    /// This very object ("that target this creature").
    pub fn object(id: ObjId) -> Filter {
        Filter {
            object: Some(id),
            ..Filter::default()
        }
    }

    /// Whether `c` matches, with "you" being `viewpoint`.
    pub fn matches(&self, c: &Chars, viewpoint: PlayerId) -> bool {
        (self.any_type.is_empty() || self.any_type.iter().any(|t| c.types.contains(t)))
            && !self.not_type.iter().any(|t| c.types.contains(t))
            && (self.any_color.is_empty() || self.any_color.iter().any(|x| c.colors.contains(x)))
            && self.colorless.is_none_or(|v| v == c.colors.is_empty())
            && (self.any_subtype.is_empty()
                || self.any_subtype.iter().any(|s| c.subtypes.contains(s)))
            && (!self.nontoken || !c.token)
            && self.snow.is_none_or(|v| v == c.snow)
            && self.controller.matches(viewpoint, c.controller)
            && self.min_mana_value.is_none_or(|m| c.mana_value >= m)
            && self.name.as_ref().is_none_or(|n| *n == c.name)
            && self.object.is_none_or(|o| c.id == Some(o))
    }
}

/// A card (in hand, graveyard or exile, or being cast).
#[derive(Clone, Debug)]
pub struct Card {
    pub id: ObjId,
    pub name: String,
    pub owner: PlayerId,
    /// `None`: the card has no mana cost (CR 202.1b, 118.6).
    pub mana_cost: Option<ManaCost>,
    pub types: Vec<CardType>,
    pub subtypes: Vec<String>,
    /// Overrides the colors derived from the mana cost (color indicator, devoid, CR 202.2e–f).
    pub colors_override: Option<Vec<Color>>,
    pub snow: bool,
    pub power: i64,
    /// Convoke (CR 702.51), delve (702.66), improvise (702.126).
    pub convoke: bool,
    pub delve: bool,
    pub improvise: bool,
    /// The card's own alternative costs (CR 118.9): Force of Will's, flashback, emerge, ...
    pub alt_costs: Vec<AltCostDef>,
    /// The card's own additional costs (CR 118.8): mandatory, kicker, multikicker, buyback.
    pub additional_costs: Vec<AddCostDef>,
    /// The card's own cost-changing abilities that function on the stack ("This spell costs
    /// {1} less to cast for each ...", affinity, undaunted, strive, Fireball's increase).
    pub self_effects: Vec<CostEffect>,
    /// "Spend only [colors] mana on X." (Consume Spirit, Crimson Hellkite.)
    pub x_colors: Option<Vec<Color>>,
    /// "Spend only mana produced by [sources] to cast this spell." (Myr Superion.)
    pub mana_from: Option<Filter>,
    /// "Mana of any type can be spent to cast this spell." (CR 118.14.)
    pub any_type: bool,
    /// If this card were discarded from the hand, a replacement effect would put it somewhere
    /// other than a graveyard (CR 614.6): madness (702.35a), Rest in Peace, Darksteel
    /// Colossus's own ability. It is still discarded, so it still pays a discard cost, but it
    /// can't then be exiled from the graveyard for the same payment. The model doesn't know
    /// replacement effects, so the caller sets this; `false` (the default) is the ordinary
    /// discard (701.9a). It says nothing about a card already in a graveyard.
    pub discard_misses_graveyard: bool,
}

impl Card {
    /// A card with a name, a mana cost and types; everything else empty.
    pub fn new(
        id: u32,
        owner: PlayerId,
        name: &str,
        cost: Option<ManaCost>,
        types: &[CardType],
    ) -> Card {
        Card {
            id: ObjId(id),
            name: name.to_string(),
            owner,
            mana_cost: cost,
            types: types.to_vec(),
            subtypes: vec![],
            colors_override: None,
            snow: false,
            power: 0,
            convoke: false,
            delve: false,
            improvise: false,
            alt_costs: vec![],
            additional_costs: vec![],
            self_effects: vec![],
            x_colors: None,
            mana_from: None,
            any_type: false,
            discard_misses_graveyard: false,
        }
    }

    pub fn colors(&self) -> Vec<Color> {
        match &self.colors_override {
            Some(c) => c.clone(),
            None => self
                .mana_cost
                .as_ref()
                .map(|c| c.colors())
                .unwrap_or_default(),
        }
    }

    /// Characteristics, with `controller` (the caster, or the owner off the stack) and the
    /// mana value given X (CR 202.3e).
    pub fn chars(&self, controller: PlayerId, x: u64) -> Chars {
        Chars {
            id: Some(self.id),
            name: self.name.clone(),
            types: self.types.clone(),
            subtypes: self.subtypes.clone(),
            colors: self.colors(),
            snow: self.snow,
            token: false,
            controller,
            mana_value: self.mana_cost.as_ref().map_or(0, |c| c.mana_value(x)),
            power: self.power,
        }
    }
}

/// What a mana ability costs (CR 605): the model supports tapping and sacrificing the
/// source and paying life.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ManaAbilityCost {
    pub tap: bool,
    pub sacrifice_self: bool,
    pub life: u64,
}

/// "Spend this mana only ..." (CR 106.6): what the mana may be spent on.
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct SpendRestriction {
    /// Spells it may be spent to cast (`None`: no spells), checked against the spell's
    /// characteristics with the caster as viewpoint.
    pub spells: Option<FilterKey>,
    /// Sources whose activated abilities it may be spent to activate (`None`: none).
    pub abilities: Option<FilterKey>,
}

/// A [`Filter`] usable as part of a mana unit's identity (ordered, hashable).
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct FilterKey(pub String);

/// The registry of spend-restriction filters a game uses, keyed by name.
pub type FilterRegistry = BTreeMap<String, Filter>;

/// A mana ability as data: its cost and the outputs it can produce (the player picks one
/// alternative when activating it).
#[derive(Clone, Debug)]
pub struct ManaAbility {
    pub cost: ManaAbilityCost,
    /// Each entry is one possible result (a multiset of mana types).
    pub outputs: Vec<Vec<ManaType>>,
    pub restriction: Option<SpendRestriction>,
}

impl ManaAbility {
    /// `{T}: Add <fixed>.`
    pub fn tap_for(mana: &[ManaType]) -> ManaAbility {
        ManaAbility {
            cost: ManaAbilityCost {
                tap: true,
                ..Default::default()
            },
            outputs: vec![mana.to_vec()],
            restriction: None,
        }
    }
    /// `{T}: Add {A} or {B} ...` (one mana of one of these types).
    pub fn tap_for_one_of(types: &[ManaType]) -> ManaAbility {
        ManaAbility {
            cost: ManaAbilityCost {
                tap: true,
                ..Default::default()
            },
            outputs: types.iter().map(|t| vec![*t]).collect(),
            restriction: None,
        }
    }
    /// `{T}: Add one mana of any color.`
    pub fn tap_any_color() -> ManaAbility {
        ManaAbility::tap_for_one_of(&[
            ManaType::W,
            ManaType::U,
            ManaType::B,
            ManaType::R,
            ManaType::G,
        ])
    }
}

/// Where a unit of mana came from, as far as costs care (CR 106.3, 107.4h; "spend only mana
/// produced by creatures").
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Default)]
pub struct ManaSource {
    pub types: Vec<CardType>,
    pub subtypes: Vec<String>,
    pub snow: bool,
}

/// One mana in a mana pool.
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct ManaUnit {
    pub ty: ManaType,
    /// `None`: produced by something the model doesn't describe (e.g. a spell).
    pub source: Option<ManaSource>,
    pub restriction: Option<SpendRestriction>,
}

impl ManaUnit {
    pub fn plain(ty: ManaType) -> ManaUnit {
        ManaUnit {
            ty,
            source: None,
            restriction: None,
        }
    }
    /// Produced by a snow source.
    pub fn is_snow(&self) -> bool {
        self.source.as_ref().is_some_and(|s| s.snow)
    }
}

/// A permanent on the battlefield.
#[derive(Clone, Debug)]
pub struct Permanent {
    pub id: ObjId,
    pub name: String,
    pub owner: PlayerId,
    pub controller: PlayerId,
    pub types: Vec<CardType>,
    pub subtypes: Vec<String>,
    pub colors: Vec<Color>,
    pub snow: bool,
    pub token: bool,
    pub mana_value: u64,
    pub power: i64,
    pub tapped: bool,
    /// Not continuously controlled since its controller's most recent turn began (CR 302.6).
    pub summoning_sick: bool,
    pub haste: bool,
    pub counters: BTreeMap<String, u64>,
    pub mana_abilities: Vec<ManaAbility>,
    pub abilities: Vec<ActivatedAbility>,
    /// Static cost-changing abilities (Thalia, Helm of Awakening, Jodah, Trinisphere, ...).
    pub cost_effects: Vec<CostEffect>,
    /// Activations this turn of each restricted ability, keyed by the ability's identity
    /// ([`ActivatedAbility::key`]: one acquisition of one ability). Kept on the object, so it
    /// survives a change of control (CR 602.5b); a key no ability has any more is harmless.
    pub activations: BTreeMap<String, u32>,
    /// Loyalty abilities of this permanent activated this turn (CR 606.3).
    pub loyalty_activations: u32,
    /// How many loyalty abilities of this permanent may be activated each turn (CR 606.3:
    /// normally one; effects such as The Chain Veil's add more).
    pub loyalty_activations_allowed: u32,
}

impl Permanent {
    pub fn new(id: u32, controller: PlayerId, name: &str, types: &[CardType]) -> Permanent {
        Permanent {
            id: ObjId(id),
            name: name.to_string(),
            owner: controller,
            controller,
            types: types.to_vec(),
            subtypes: vec![],
            colors: vec![],
            snow: false,
            token: false,
            mana_value: 0,
            power: 0,
            tapped: false,
            summoning_sick: false,
            haste: false,
            counters: BTreeMap::new(),
            mana_abilities: vec![],
            abilities: vec![],
            cost_effects: vec![],
            activations: BTreeMap::new(),
            loyalty_activations: 0,
            loyalty_activations_allowed: 1,
        }
    }

    pub fn chars(&self) -> Chars {
        Chars {
            id: Some(self.id),
            name: self.name.clone(),
            types: self.types.clone(),
            subtypes: self.subtypes.clone(),
            colors: self.colors.clone(),
            snow: self.snow,
            token: self.token,
            controller: self.controller,
            mana_value: self.mana_value,
            power: self.power,
        }
    }

    pub fn is(&self, t: CardType) -> bool {
        self.types.contains(&t)
    }

    pub fn counter(&self, kind: &str) -> u64 {
        self.counters.get(kind).copied().unwrap_or(0)
    }

    pub fn source_info(&self) -> ManaSource {
        ManaSource {
            types: self.types.clone(),
            subtypes: self.subtypes.clone(),
            snow: self.snow,
        }
    }
}

/// A player's resources.
#[derive(Clone, Debug)]
pub struct Player {
    pub id: PlayerId,
    pub life: i64,
    pub left_game: bool,
    pub pool: Vec<ManaUnit>,
    pub hand: Vec<Card>,
    pub graveyard: Vec<Card>,
    pub exile: Vec<Card>,
}

impl Player {
    pub fn new(id: u32, life: i64) -> Player {
        Player {
            id: PlayerId(id),
            life,
            left_game: false,
            pool: vec![],
            hand: vec![],
            graveyard: vec![],
            exile: vec![],
        }
    }
}

/// The game state the reference reads.
#[derive(Clone, Debug)]
pub struct Game {
    pub players: Vec<Player>,
    pub battlefield: Vec<Permanent>,
    /// Whose turn it is: one player, or a whole team in Two-Headed Giant (CR 805.4a).
    pub active_players: Vec<PlayerId>,
    pub main_phase: bool,
    pub stack_empty: bool,
    /// Cost-changing effects not tied to a permanent (emblems, resolved spells), each with
    /// its controller.
    pub other_effects: Vec<(PlayerId, CostEffect)>,
    /// Named filters used by [`SpendRestriction`]s.
    pub filters: FilterRegistry,
}

impl Game {
    /// A two-player game at 20 life, player 0 active, in a main phase with an empty stack.
    pub fn two_player() -> Game {
        Game {
            players: vec![Player::new(0, 20), Player::new(1, 20)],
            battlefield: vec![],
            active_players: vec![PlayerId(0)],
            main_phase: true,
            stack_empty: true,
            other_effects: vec![],
            filters: BTreeMap::new(),
        }
    }

    pub fn player(&self, p: PlayerId) -> Option<&Player> {
        self.players.iter().find(|x| x.id == p)
    }

    pub fn player_mut(&mut self, p: PlayerId) -> Option<&mut Player> {
        self.players.iter_mut().find(|x| x.id == p)
    }

    pub fn permanent(&self, id: ObjId) -> Option<&Permanent> {
        self.battlefield.iter().find(|x| x.id == id)
    }

    pub fn permanent_mut(&mut self, id: ObjId) -> Option<&mut Permanent> {
        self.battlefield.iter_mut().find(|x| x.id == id)
    }

    /// Players still in the game who are opponents of `p` (CR 102.2, 702.125b).
    pub fn opponents(&self, p: PlayerId) -> u64 {
        self.players
            .iter()
            .filter(|x| x.id != p && !x.left_game)
            .count() as u64
    }

    /// Adds a permanent and returns its id.
    pub fn add_permanent(&mut self, perm: Permanent) -> ObjId {
        let id = perm.id;
        self.battlefield.push(perm);
        id
    }

    /// Finds a card in a player's hand, graveyard or exile.
    pub fn find_card(&self, owner: PlayerId, id: ObjId) -> Option<(Zone, &Card)> {
        let p = self.player(owner)?;
        if let Some(c) = p.hand.iter().find(|c| c.id == id) {
            return Some((Zone::Hand, c));
        }
        if let Some(c) = p.graveyard.iter().find(|c| c.id == id) {
            return Some((Zone::Graveyard, c));
        }
        p.exile
            .iter()
            .find(|c| c.id == id)
            .map(|c| (Zone::Exile, c))
    }

    /// Whether a restriction lets mana be spent for `purpose`.
    pub fn restriction_allows(
        &self,
        r: &SpendRestriction,
        purpose: &PaidFor,
        viewpoint: PlayerId,
    ) -> bool {
        let check = |k: &Option<FilterKey>, chars: &Chars| match k {
            None => false,
            Some(FilterKey(name)) => self
                .filters
                .get(name)
                .is_some_and(|f| f.matches(chars, viewpoint)),
        };
        match purpose {
            PaidFor::Spell(chars) => check(&r.spells, chars),
            PaidFor::Ability(chars) => check(&r.abilities, chars),
        }
    }
}

/// What a cost is being paid for: a spell (its characteristics on the stack) or an
/// activated ability (its source's characteristics).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PaidFor {
    Spell(Chars),
    Ability(Chars),
}
