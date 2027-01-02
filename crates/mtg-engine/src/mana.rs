//! Mana, mana symbols, mana costs, mana pools, and payment (CR 106, 107.4, 118, 202).

use crate::types::{CardType, CardTypeSet, Color, ColorSet, ObjectId, Subtype};
use serde::{Deserialize, Serialize};
use smallvec::SmallVec;
use std::fmt;

/// One of the six types of mana (CR 106.1b).
#[derive(Copy, Clone, PartialEq, Eq, Hash, PartialOrd, Ord, Debug, Serialize, Deserialize)]
pub enum ManaType {
    W,
    U,
    B,
    R,
    G,
    C,
}

impl ManaType {
    pub const ALL: [ManaType; 6] = [
        ManaType::W,
        ManaType::U,
        ManaType::B,
        ManaType::R,
        ManaType::G,
        ManaType::C,
    ];

    pub fn color(self) -> Option<Color> {
        Some(match self {
            ManaType::W => Color::White,
            ManaType::U => Color::Blue,
            ManaType::B => Color::Black,
            ManaType::R => Color::Red,
            ManaType::G => Color::Green,
            ManaType::C => return None,
        })
    }

    pub fn from_color(c: Color) -> ManaType {
        match c {
            Color::White => ManaType::W,
            Color::Blue => ManaType::U,
            Color::Black => ManaType::B,
            Color::Red => ManaType::R,
            Color::Green => ManaType::G,
        }
    }

    /// The type named by a one-letter string ("W", "C").
    pub fn from_letter_str(s: &str) -> Option<ManaType> {
        let mut it = s.chars();
        let c = it.next()?;
        it.next()
            .is_none()
            .then(|| ManaType::from_letter(c))
            .flatten()
    }

    pub fn from_letter(c: char) -> Option<ManaType> {
        match c.to_ascii_uppercase() {
            'C' => Some(ManaType::C),
            c => Color::from_letter(c).map(ManaType::from_color),
        }
    }
}

/// A mana symbol as it appears in a cost (CR 107.4).
#[derive(Copy, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Debug, Serialize, Deserialize)]
pub enum ManaSymbol {
    /// {0}, {1}, {2}, ...
    Generic(u32),
    /// {W} {U} {B} {R} {G}
    Colored(Color),
    /// {C}
    Colorless,
    /// {S}
    Snow,
    /// {X}
    X,
    /// {Y}
    Y,
    /// {Z}
    Z,
    /// {W/U} etc.
    Hybrid(Color, Color),
    /// {2/W} etc. — one colored mana or two generic.
    TwoHybrid(Color),
    /// {C/W} etc. — one colorless mana or one colored mana.
    ColorlessHybrid(Color),
    /// {W/P} etc. — one colored mana or 2 life.
    Phyrexian(Color),
    /// {W/U/P} etc.
    PhyrexianHybrid(Color, Color),
    /// A Phyrexian symbol ({W/P}, or {W/U/P} with the second color) that mana of any type
    /// may pay, or 2 life: what a permission to spend mana as though it were mana of any
    /// type or color makes of it in a cost being paid (CR 107.4f, 609.4b; North Star).
    /// Never printed: it exists only in a total cost, and keeps the colors so the payment
    /// way announced for the original symbol (CR 601.2b) still applies.
    PhyrexianAny(Color, Option<Color>),
    /// A colored or hybrid symbol ({B}, or {B/R} with the second color) that mana of any
    /// type may pay: what a permission to spend mana as though it were mana of any type or
    /// color makes of it in a cost being paid. The permission "doesn't change that cost"
    /// (CR 609.4b), so the symbol keeps its colors: it isn't generic mana (delve and
    /// improvise can't pay it, CR 702.66a, 702.126a; convoke only with a creature of one of
    /// its colors, CR 702.51a), and life an effect lets the payer pay rather than mana of
    /// one of its colors still pays it (K'rrik, Son of Yawgmoth's "For each {B} in a cost,
    /// you may pay 2 life rather than pay that mana"). Never printed.
    AnyType(Color, Option<Color>),
    /// A {C} symbol that mana of any type may pay (CR 118.14, 609.4b: "mana of any type can
    /// be spent"): like [`ManaSymbol::AnyType`], not generic mana, so delve, improvise and
    /// convoke can't pay it. Never printed.
    AnyTypeColorless,
    /// Un-set half mana ({HW}, {½}). Treated as contributing 0.5 to mana value.
    Half(Option<Color>),
    /// {∞}
    Infinity,
}

/// The greatest value of X a player may announce for a spell or an activated ability
/// (CR 107.3a, 601.2b): the engine's ceiling for a number a player chooses
/// (`choices::MAX_CHOSEN_NUMBER`, register entry `unbounded-number-ceiling`), which is
/// also the mana value it gives {∞}. A greater announcement is treated as one that can't
/// be paid: the casting or activation is reversed (CR 601.2h, 734.1; register entry
/// `x-announced-beyond-a-million-is-unpayable`).
pub const MAX_X: i64 = crate::choices::MAX_CHOSEN_NUMBER as i64;

impl ManaSymbol {
    /// Contribution to mana value (CR 202.3), with X counted as `x`.
    pub fn mana_value(self, x: u32) -> u32 {
        match self {
            ManaSymbol::Generic(n) => n,
            ManaSymbol::X | ManaSymbol::Y | ManaSymbol::Z => x,
            ManaSymbol::TwoHybrid(_) => 2,
            ManaSymbol::Half(_) => 0,
            ManaSymbol::Infinity => MAX_X as u32,
            _ => 1,
        }
    }

    pub fn colors(self) -> ColorSet {
        match self {
            ManaSymbol::Colored(c)
            | ManaSymbol::TwoHybrid(c)
            | ManaSymbol::ColorlessHybrid(c)
            | ManaSymbol::Phyrexian(c)
            | ManaSymbol::PhyrexianAny(c, None)
            | ManaSymbol::AnyType(c, None)
            | ManaSymbol::Half(Some(c)) => ColorSet::single(c),
            ManaSymbol::PhyrexianAny(a, Some(b)) | ManaSymbol::AnyType(a, Some(b)) => {
                let mut s = ColorSet::single(a);
                s.insert(b);
                s
            }
            ManaSymbol::Hybrid(a, b) | ManaSymbol::PhyrexianHybrid(a, b) => {
                let mut s = ColorSet::single(a);
                s.insert(b);
                s
            }
            _ => ColorSet::NONE,
        }
    }

    /// One of the fifteen Phyrexian mana symbols (CR 107.4f, 107.4g).
    pub fn is_phyrexian(self) -> bool {
        matches!(
            self,
            ManaSymbol::Phyrexian(_)
                | ManaSymbol::PhyrexianHybrid(..)
                | ManaSymbol::PhyrexianAny(..)
        )
    }

    /// The symbol a Phyrexian symbol becomes when mana may be spent as though it were mana
    /// of any type or color to pay it: one mana of any type, or 2 life (CR 107.4f, 609.4b).
    /// `None` for other symbols.
    pub fn paid_with_any_mana(self) -> Option<ManaSymbol> {
        match self {
            ManaSymbol::Phyrexian(c) => Some(ManaSymbol::PhyrexianAny(c, None)),
            ManaSymbol::PhyrexianHybrid(a, b) => Some(ManaSymbol::PhyrexianAny(a, Some(b))),
            _ => None,
        }
    }

    /// The symbol a colored, hybrid or Phyrexian symbol becomes when mana may be spent as
    /// though it were mana of any color to pay it: one mana of any type, keeping its colors
    /// ([`ManaSymbol::AnyType`]: the permission "doesn't change that cost", CR 609.4b, so the
    /// symbol isn't generic mana, and life an effect lets the payer pay rather than mana of
    /// one of its colors still pays it); a Phyrexian symbol, one mana of any type or 2 life
    /// ([`Self::paid_with_any_mana`]). `None` for other symbols.
    pub fn paid_with_any_mana_by(self) -> Option<ManaSymbol> {
        if let Some(any) = self.paid_with_any_mana() {
            return Some(any);
        }
        match self {
            ManaSymbol::Colored(c) | ManaSymbol::TwoHybrid(c) | ManaSymbol::ColorlessHybrid(c) => {
                Some(ManaSymbol::AnyType(c, None))
            }
            ManaSymbol::Hybrid(a, b) => Some(ManaSymbol::AnyType(a, Some(b))),
            _ => None,
        }
    }

    pub fn is_variable(self) -> bool {
        matches!(self, ManaSymbol::X | ManaSymbol::Y | ManaSymbol::Z)
    }

    pub fn parse(inner: &str) -> Option<ManaSymbol> {
        let s = inner
            .trim_matches(|c| c == '{' || c == '}')
            .to_ascii_uppercase();
        if let Ok(n) = s.parse::<u32>() {
            return Some(ManaSymbol::Generic(n));
        }
        let parts: Vec<&str> = s.split('/').collect();
        Some(match parts.as_slice() {
            ["C"] => ManaSymbol::Colorless,
            ["S"] => ManaSymbol::Snow,
            ["X"] => ManaSymbol::X,
            ["Y"] => ManaSymbol::Y,
            ["Z"] => ManaSymbol::Z,
            ["∞"] => ManaSymbol::Infinity,
            ["½"] => ManaSymbol::Half(None),
            [c] if c.len() == 1 => ManaSymbol::Colored(Color::from_letter(c.chars().next()?)?),
            [c] if c.len() == 2 && c.starts_with('H') => {
                ManaSymbol::Half(Some(Color::from_letter(c.chars().nth(1)?)?))
            }
            ["2", c] => ManaSymbol::TwoHybrid(Color::from_letter(c.chars().next()?)?),
            ["C", c] => ManaSymbol::ColorlessHybrid(Color::from_letter(c.chars().next()?)?),
            [c, "P"] => ManaSymbol::Phyrexian(Color::from_letter(c.chars().next()?)?),
            [a, b, "P"] => ManaSymbol::PhyrexianHybrid(
                Color::from_letter(a.chars().next()?)?,
                Color::from_letter(b.chars().next()?)?,
            ),
            [a, b] => ManaSymbol::Hybrid(
                Color::from_letter(a.chars().next()?)?,
                Color::from_letter(b.chars().next()?)?,
            ),
            _ => return None,
        })
    }
}

impl fmt::Display for ManaSymbol {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ManaSymbol::Generic(n) => write!(f, "{{{n}}}"),
            ManaSymbol::Colored(c) => write!(f, "{{{}}}", c.letter()),
            ManaSymbol::Colorless => write!(f, "{{C}}"),
            ManaSymbol::Snow => write!(f, "{{S}}"),
            ManaSymbol::X => write!(f, "{{X}}"),
            ManaSymbol::Y => write!(f, "{{Y}}"),
            ManaSymbol::Z => write!(f, "{{Z}}"),
            ManaSymbol::Hybrid(a, b) => write!(f, "{{{}/{}}}", a.letter(), b.letter()),
            ManaSymbol::TwoHybrid(c) => write!(f, "{{2/{}}}", c.letter()),
            ManaSymbol::ColorlessHybrid(c) => write!(f, "{{C/{}}}", c.letter()),
            ManaSymbol::Phyrexian(c) => write!(f, "{{{}/P}}", c.letter()),
            ManaSymbol::PhyrexianHybrid(a, b) => write!(f, "{{{}/{}/P}}", a.letter(), b.letter()),
            // Shown as the symbol it stands for.
            ManaSymbol::PhyrexianAny(a, None) => write!(f, "{{{}/P}}", a.letter()),
            ManaSymbol::PhyrexianAny(a, Some(b)) => {
                write!(f, "{{{}/{}/P}}", a.letter(), b.letter())
            }
            ManaSymbol::AnyType(a, None) => write!(f, "{{{}}}", a.letter()),
            ManaSymbol::AnyType(a, Some(b)) => write!(f, "{{{}/{}}}", a.letter(), b.letter()),
            ManaSymbol::AnyTypeColorless => write!(f, "{{C}}"),
            ManaSymbol::Half(Some(c)) => write!(f, "{{H{}}}", c.letter()),
            ManaSymbol::Half(None) => write!(f, "{{½}}"),
            ManaSymbol::Infinity => write!(f, "{{∞}}"),
        }
    }
}

/// A mana cost: an ordered list of mana symbols (CR 202.1). An empty cost with
/// `is_none == false` is `{0}`-like "no mana"; cards with *no* mana cost (e.g. lands)
/// are represented with `Option<ManaCost> = None` at the characteristic level.
#[derive(Clone, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
pub struct ManaCost {
    pub symbols: SmallVec<[ManaSymbol; 6]>,
    /// The generic mana a reduction of the cost still takes off what its {X} symbols come to
    /// stand for: a foretell cost that's {X}{R} "reduced by {2}" is {1}{R} with X = 3 (CR
    /// 107.4b: they represent generic mana; X is chosen before costs are reduced).
    #[serde(default, skip_serializing_if = "no_reduction")]
    pub x_reduced: u32,
}

fn no_reduction(n: &u32) -> bool {
    *n == 0
}

impl ManaCost {
    pub fn new() -> Self {
        Self::default()
    }

    /// Parses "{2}{W}{U}" style costs. Returns `None` for an empty string.
    pub fn parse(s: &str) -> Option<ManaCost> {
        let s = s.trim();
        if s.is_empty() {
            return None;
        }
        let mut symbols = SmallVec::new();
        let mut rest = s;
        while let Some(start) = rest.find('{') {
            let end = rest[start..].find('}')? + start;
            symbols.push(ManaSymbol::parse(&rest[start + 1..end])?);
            rest = &rest[end + 1..];
        }
        Some(ManaCost {
            symbols,
            x_reduced: 0,
        })
    }

    pub fn generic(n: u32) -> ManaCost {
        let mut symbols = SmallVec::new();
        if n > 0 {
            symbols.push(ManaSymbol::Generic(n));
        }
        ManaCost {
            symbols,
            x_reduced: 0,
        }
    }

    /// Mana value with the given value for X (CR 202.3). X is 0 everywhere except on
    /// the stack (CR 107.3f).
    pub fn mana_value_with_x(&self, x: u32) -> u32 {
        self.symbols
            .iter()
            .fold(0u32, |m, s| m.saturating_add(s.mana_value(x)))
    }

    pub fn mana_value(&self) -> u32 {
        self.mana_value_with_x(0)
    }

    /// Colors of the cost (CR 202.2).
    pub fn colors(&self) -> ColorSet {
        self.symbols
            .iter()
            .fold(ColorSet::NONE, |acc, s| acc.union(s.colors()))
    }

    pub fn has_x(&self) -> bool {
        self.symbols.iter().any(|s| matches!(s, ManaSymbol::X))
    }

    pub fn x_count(&self) -> u32 {
        self.symbols
            .iter()
            .filter(|s| matches!(s, ManaSymbol::X))
            .count() as u32
    }

    pub fn is_zero(&self) -> bool {
        self.symbols
            .iter()
            .all(|s| matches!(s, ManaSymbol::Generic(0)))
    }

    /// Count of a specific colored symbol (for devotion, CR 700.5).
    pub fn devotion_to(&self, c: Color) -> u32 {
        self.symbols
            .iter()
            .filter(|s| s.colors().contains(c))
            .count() as u32
    }

    /// The cost as a spell proposed with X = `x` would have it for its mana value (CR
    /// 202.3e) while its {X} symbols stay in it ("spells with {X} in their mana costs"
    /// still holds of it): the generic amount grows by `x` for each X.
    pub fn with_x_counted_as(&self, x: u32) -> ManaCost {
        let mut out = self.clone();
        let extra = x * self.x_count();
        if extra > 0 {
            out.symbols.push(ManaSymbol::Generic(extra));
        }
        out
    }

    /// The generic mana its {X} symbols represent with X = `x` ({X}{X}: twice `x`).
    pub fn x_amount(&self, x: u32) -> u32 {
        let n = self
            .symbols
            .iter()
            .filter(|s| matches!(s, ManaSymbol::X | ManaSymbol::Y | ManaSymbol::Z))
            .count() as u32;
        (x * n).saturating_sub(self.x_reduced)
    }

    /// Replaces X/Y/Z with generic amounts.
    pub fn with_x(&self, x: u32) -> ManaCost {
        let mut out = ManaCost::default();
        let mut generic = self.x_amount(x);
        for s in &self.symbols {
            match s {
                ManaSymbol::X | ManaSymbol::Y | ManaSymbol::Z => {}
                ManaSymbol::Generic(n) => generic += n,
                other => out.symbols.push(*other),
            }
        }
        if generic > 0 {
            out.symbols.insert(0, ManaSymbol::Generic(generic));
        }
        out
    }

    /// The most mana its symbols take: {2/R} takes two, variable symbols none.
    pub fn symbol_mana(&self) -> u32 {
        self.symbols
            .iter()
            .map(|s| match *s {
                ManaSymbol::Generic(n) => n,
                ManaSymbol::TwoHybrid(_) => 2,
                ManaSymbol::X | ManaSymbol::Y | ManaSymbol::Z => 0,
                ManaSymbol::Half(_) | ManaSymbol::Infinity => 0,
                _ => 1,
            })
            .sum()
    }

    pub fn generic_amount(&self) -> u32 {
        self.symbols
            .iter()
            .map(|s| {
                if let ManaSymbol::Generic(n) = s {
                    *n
                } else {
                    0
                }
            })
            .sum()
    }

    /// Adds another cost's symbols (for additional costs / cost increases).
    pub fn add(&mut self, other: &ManaCost) {
        let mut generic = self.generic_amount() + other.generic_amount();
        let mut syms: SmallVec<[ManaSymbol; 6]> = SmallVec::new();
        for s in self.symbols.iter().chain(other.symbols.iter()) {
            if !matches!(s, ManaSymbol::Generic(_)) {
                syms.push(*s);
            }
        }
        if generic > 0 {
            syms.insert(0, ManaSymbol::Generic(generic));
            generic = 0;
        }
        let _ = generic;
        self.symbols = syms;
        self.x_reduced += other.x_reduced;
    }

    /// Reduces the generic component by up to `n` (CR 601.2f; can't go below {0}).
    /// What's left of the reduction reduces what an {X} in it stands for (`x_reduced`).
    pub fn reduce_generic(&mut self, n: u32) {
        let was = self.generic_amount();
        let g = was.saturating_sub(n);
        if self.has_x() {
            self.x_reduced += n.saturating_sub(was);
        }
        self.symbols
            .retain(|s| !matches!(s, ManaSymbol::Generic(_)));
        if g > 0 {
            self.symbols.insert(0, ManaSymbol::Generic(g));
        }
    }
}

impl fmt::Display for ManaCost {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.symbols.is_empty() {
            return write!(f, "{{0}}");
        }
        for s in &self.symbols {
            write!(f, "{s}")?;
        }
        Ok(())
    }
}

impl fmt::Debug for ManaCost {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{self}")
    }
}

/// Restrictions on how a unit of mana may be spent (CR 106.6).
#[derive(Clone, PartialEq, Eq, Hash, Debug, Serialize, Deserialize)]
pub enum ManaRestriction {
    /// "Spend this mana only to cast creature spells."
    SpellOfType(CardType),
    /// "Spend this mana only to cast a creature spell of the chosen type."
    SpellWithSubtype(Subtype),
    /// [`ManaRestriction::SpellWithSubtype`] of the type chosen for the mana's source
    /// (CR 607.2d); bound when the mana is produced. Unbound (no choice was made), it
    /// permits nothing (CR 607.5a).
    SpellOfChosenType,
    /// "Spend this mana only to cast spells" (not activate abilities).
    SpellsOnly,
    /// "Spend this mana only to activate abilities."
    AbilitiesOnly,
    /// "Spend this mana only on costs that include {X}" etc.
    XCostsOnly,
    /// "Spend this mana only to cast artifact spells or activate abilities of artifacts."
    ArtifactSpellOrAbility,
    /// "Spend this mana only to cast instant or sorcery spells."
    InstantOrSorcery,
    /// "Spend this mana only to cast noncreature spells."
    NoncreatureSpell,
    /// "This mana can't be spent to cast a nonartifact spell." (Powerstone, CR 111.10h):
    /// it can pay for anything except casting a nonartifact spell.
    NotNonartifactSpell,
    /// Several restrictions, any of which permits the spend.
    AnyOf(Vec<ManaRestriction>),
    /// "Spend this mana only to cast Dragon spells": the spell being cast matches the
    /// filter (checked with the game, see [`ManaRestriction::allows_in`]).
    CastSpell(SpendFilter),
    /// "... or activate abilities of Dragons": the source of the ability being activated
    /// matches the filter.
    ActivateAbilityOf(SpendFilter),
    /// "... to activate other mana abilities of lands the player controls" (Word of
    /// Command): the ability being activated is a mana ability (its cost is paid as a mana
    /// ability's, [`SpendContext::cost_of`]) of a source matching the filter.
    ActivateManaAbilityOf(SpendFilter),
    /// "... or to gain a Class level": to activate a class level bar's ability
    /// (CR 717.2c).
    ClassLevel,
    /// "This mana can't be spent to pay generic mana costs." (Jegantha, the Wellspring):
    /// it can be spent on anything, but only to pay a colored or colorless mana symbol (or
    /// the colored half of a hybrid one), never generic mana: numbers, {X}, {S} or the
    /// generic half of a {2/W}-style symbol. Checked symbol by symbol as the cost is paid
    /// (see [`Mana::pays_generic`]).
    NotGeneric,
    /// "This mana can't be spent to cast spells from your hand.": it can pay for anything
    /// except casting a spell matching the filter.
    NotCastSpell(SpendFilter),
    /// "Spend this mana only to pay cumulative upkeep costs", "... to activate equip
    /// abilities", "... to foretell cards", "... to unlock doors": the cost being paid is
    /// for that purpose ([`SpendContext::purpose`]).
    Purpose(SpendPurpose),
    /// "... or pay a cost that contains {C}": the mana cost being paid has a {C} symbol.
    CostWithColorless,
    /// "Spend this mana only to turn permanents face up" (any way: a morph or disguise
    /// cost, or the mana cost of a manifested or cloaked permanent, CR 116.2b), or only
    /// one way ("pay a morph cost", "pay a mana cost to turn a manifested creature face
    /// up"): the cost being paid is that special action's ([`SpendPurpose::TurnFaceUp`]).
    TurnFaceUp(Option<FaceUpWay>),
}

/// How a face-down permanent is turned face up by the special action (CR 116.2b): for its
/// morph (or megamorph, CR 702.37b) cost, its disguise cost (CR 702.168d), or the mana
/// cost of a manifested (CR 701.40b) or cloaked (CR 701.58b) creature card.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Serialize, Deserialize)]
pub enum FaceUpWay {
    Morph,
    Disguise,
    Manifest,
    Cloak,
}

/// What a cost is paid for, beyond casting a spell or activating an ability, for spending
/// restrictions (CR 106.6).
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Serialize, Deserialize)]
pub enum SpendPurpose {
    /// The cost of a keyword ability: activating an equip or power-up ability, the
    /// cumulative upkeep cost paid as that triggered ability resolves, the foretell
    /// special action (CR 702.143a).
    Keyword(crate::keywords::KeywordKind),
    /// Unlocking a door of a Room (CR 709.5e).
    UnlockDoor,
    /// Turning a face-down permanent face up (CR 116.2b).
    TurnFaceUp(FaceUpWay),
}

/// A filter inside a [`ManaRestriction`], compared structurally.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct SpendFilter(pub Box<crate::ability::Filter>);

impl SpendFilter {
    pub fn new(f: crate::ability::Filter) -> Self {
        SpendFilter(Box::new(f))
    }
}

impl PartialEq for SpendFilter {
    fn eq(&self, o: &Self) -> bool {
        format!("{:?}", self.0) == format!("{:?}", o.0)
    }
}
impl Eq for SpendFilter {}
impl std::hash::Hash for SpendFilter {
    fn hash<H: std::hash::Hasher>(&self, h: &mut H) {
        format!("{:?}", self.0).hash(h)
    }
}

/// What the mana is being spent on, for checking restrictions.
#[derive(Clone, Debug, Default)]
pub struct SpendContext {
    pub is_spell: bool,
    pub is_ability: bool,
    pub card_types: CardTypeSet,
    pub subtypes: Vec<Subtype>,
    /// The spell is every creature type (changeling, CR 702.73a) besides `subtypes`.
    pub all_creature_types: bool,
    pub has_x: bool,
    pub source: Option<ObjectId>,
    /// Mana types that may be spent as though they were mana of any color for this
    /// payment (e.g. "You may spend blue mana as though it were mana of any color to pay
    /// the activation costs of this creature's abilities", CR 602.1e).
    pub any_color: Vec<ManaType>,
    /// Those that a static ability lets be spent so ("You can spend mana of any type to cast
    /// creature spells."), with its source: they count as long as that's there (CR 611.3b).
    pub any_color_by: Vec<(ObjectId, Vec<ManaType>)>,
    /// A rough "could this be paid" check made without knowing what the mana would be
    /// spent on: spending restrictions (CR 106.6) are ignored. An actual payment never
    /// sets it, so restricted mana isn't planned for a purpose it can't pay.
    pub check_only: bool,
    /// Only whether the payment can be made is asked, as it will be made: the first plan found
    /// does, and no cheaper one is looked for (`mana_abilities::payable_by`).
    pub any_payment: bool,
    /// The ability being activated is a class level bar's: activating it is gaining a
    /// Class level (CR 717.2c).
    pub class_level: bool,
    /// What the costs being paid are for: casting a spell or activating an ability, or
    /// `None` for a cost a resolving spell or ability asks for (CR 118.3; see
    /// `rule_statics::payment`).
    pub cost_of: Option<crate::rule_statics::payment::CostOf>,
    /// "Spend only black mana on X": how much of the generic mana of the cost X still
    /// represents, and the mana that may pay it (see `payment_rules.rs`).
    pub x_spend: Option<XSpend>,
    /// Colors whose mana symbols the payer may pay with life instead ("For each {B} in a
    /// cost, you may pay 2 life rather than pay that mana"), with the life each costs. The
    /// payment fills it in from the payer's modifications (`payment_rules::life_for_mana`).
    pub pay_life_for: Vec<(Color, u32)>,
    /// What life pays for of the cost's symbols is settled, and mana pays for the others: that
    /// `pay_life_for` lets the payer pay life for none of them (`life_payments::symbol_ways`).
    pub life_settled: bool,
    /// How much life is paid for some of the cost's symbols, whose ways were chosen
    /// (`cost_rules::choose_payment_ways_for`): a payment of life among its parts, of which life
    /// for its other symbols is a part too (`life_payments::symbol_ways`).
    pub life_announced: u32,
    /// Some of that life, or of the life settled on since, is paid for symbols only because an
    /// effect lets it be ("For each {B} in a cost, you may pay 2 life rather than pay that mana."):
    /// what lets the payer pay so (`kept`) must be there as the cost is paid.
    pub life_permitted: bool,
    /// The ability on the stack whose activation cost is being paid ("When you spend this
    /// mana to cast a spell or activate an ability", CR 106.6).
    pub ability_on_stack: Option<ObjectId>,
    /// No mana may be spent ("You can't spend mana to cast this spell"): only life may pay
    /// symbols that can be paid with it (see `payment_rules`).
    pub no_mana: bool,
    /// The object reserved from the payment (see `mana_abilities::plan_payment`) isn't
    /// tapped by the cost, only sacrificed, exiled, returned or untapped by it: its own
    /// mana abilities that don't sacrifice it may still pay, since mana abilities are
    /// activated before the costs are paid (CR 601.2g-h, 602.2b; Heart Warden's "{T}: Add
    /// {G}" helps pay its "{2}, Sacrifice this creature").
    pub reserve_may_tap: bool,
    /// The payment's source must stay where it is whatever the cost: a special action
    /// that acts on it once the cost is paid ("turn it face up", CR 116.2b, 702.37e;
    /// unlocking a door, 116.2m; `special_actions::pay_keeping_source`). No mana ability
    /// may sacrifice it (see `reserve_may_tap`).
    pub keep_source: bool,
    /// What the cost is paid for beyond casting or activating ([`SpendPurpose`]).
    pub purpose: Option<SpendPurpose>,
    /// The mana cost being paid contains {C} ("pay a cost that contains {C}").
    pub cost_has_colorless: bool,
    /// "Spend only mana produced by basic lands to cast ~": only mana whose source matches
    /// the filter may pay (see `payment_rules`).
    pub only_from: Option<SpendFilter>,
    /// How the payer may spend mana as though it were mana of another type
    /// ([`SpendRules`], CR 609.4b).
    pub rules: SpendRules,
    /// When checking whether an ability could be activated: that ability (source, uid).
    /// The mana abilities that could pay for it are those that could be activated once
    /// its activation has begun (CR 602.2, 605.3a; see `KeywordRules::
    /// activation_allowed_during`).
    pub beginning: Option<(ObjectId, u64)>,
    /// When checking whether a card could be cast: that card, where it is now. It's on the
    /// stack by the time mana abilities are activated (CR 601.2a, 601.2g), so those that count
    /// or take the cards in that zone do without it.
    pub casting: Option<ObjectId>,
    /// What the other parts of the cost being paid take, which are paid after the mana
    /// abilities are activated (CR 601.2g–h): the automatic payment keeps enough of them
    /// out of what its mana abilities sacrifice, exile, discard or tap (see
    /// `cost_needs.rs`).
    pub cost_needs: Vec<CostNeed>,
    /// The objects of which those other parts need some total: the creatures teamwork taps for
    /// their power, the permanents counters are removed from. The payment keeps enough of them
    /// too (`cost_needs::each_way_to_reach`).
    pub totals_needed: Vec<TotalNeed>,
    /// The life the other parts of the cost being paid take after the mana abilities are
    /// activated (CR 601.2g–h, 119.4): what's paid for the mana, and what those cost and the
    /// damage they deal, must leave it (`cost_needs::life_needed`).
    pub life_needed: u32,
    /// The energy counters the other parts take ("{2}, Pay {E}{E}: ..."), likewise.
    pub energy_kept: u32,
    /// What delve may pay with cards the payment's own mana abilities put into the
    /// graveyard first ([`FedToDelve`]).
    pub fed: FedToDelve,
    /// The keywords that pay part of the total cost of the spell being cast (convoke,
    /// improvise, delve): it must still have them once the mana abilities are activated
    /// (CR 601.2g–h, 611.3b).
    pub relied_on: Vec<crate::keywords::KeywordKind>,
    /// Something else pays mana of the total cost (convoke, delve): it includes a mana payment, so
    /// mana abilities may be activated even if life pays what's left (CR 601.2g).
    pub mana_paid_otherwise: bool,
    /// What lets the payer pay as they do ("For each {B} in a cost, you may pay 2 life rather than
    /// pay that mana."): no mana ability takes it, as it must be there when the cost is paid.
    /// [`crate::mana_abilities::pay_mana`] fills it in (`payment_rules::permitting`, and those of
    /// `any_color_by`).
    pub kept: Vec<ObjectId>,
}

/// Permanents that may help pay a cost twice over: the mana ability that sacrifices each
/// ("Sacrifice this creature: Add {B}{B}.") is activated before the total cost is paid (CR
/// 601.2g–h), and its card, by then in the payer's graveyard, may be exiled for delve
/// rather than pay a generic mana (CR 702.66a: `permanents`, `generic` of them at most); or
/// it may be among the cards that the cost's "exile [cards] from your graveyard" parts take
/// (`needed`: for each such part, the permanents it accepts and how many of them it takes). With
/// `one`, the card of one of `permanents` is exiled for delve in any case, beside those `generic`.
/// Only the planner uses it (`mana_abilities::plan_payment`), for `kw/delve.rs` and
/// `cost_order.rs`.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct FedToDelve {
    pub permanents: Vec<ObjectId>,
    pub generic: usize,
    pub one: bool,
    pub needed: Vec<(Vec<ObjectId>, usize)>,
    /// The most permanents the payment may sacrifice for their own mana, when there's a
    /// payment that sacrifices more (`None`: any number).
    pub most: Option<usize>,
    /// A permanent sacrificed before the rest of the mana is paid, for its card to be exiled:
    /// chosen for a mana ability that sacrifices any of a kind (Phyrexian Altar), or by its own
    /// as that makes the mana (Gemstone Mine, with its last counter).
    pub first: Option<FedFirst>,
}

impl FedToDelve {
    /// How many cards each part takes: those `needed`, and then `one` for delve.
    pub fn parts(&self) -> impl Iterator<Item = usize> + '_ {
        let needed = self.needed.iter().map(|(_, n)| *n);
        needed.chain(self.one.then_some(1))
    }

    /// The permanents whose cards part `i` of those accepts.
    pub fn accepted_by(&self, i: usize) -> &[ObjectId] {
        let needed = self.needed.get(i).map(|(accepted, _)| accepted);
        needed.unwrap_or(&self.permanents)
    }
}

/// A permanent whose card pays for a part of a cost once a mana ability has sacrificed it
/// ([`FedToDelve::first`]).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FedFirst {
    pub object: ObjectId,
    /// Its own mana ability, if that taps it for mana before it's sacrificed: its uid and the
    /// type of each mana it makes.
    pub tapped: Option<(u64, Vec<ManaType>)>,
    /// The mana ability that sacrifices it: its source and its uid.
    pub by: (ObjectId, u64),
    /// The type of each mana it makes.
    pub types: Vec<ManaType>,
}

/// "Tap any number of creatures you control with total power 3 or more", "Remove two +1/+1 counters
/// from among creatures you control", or "Collect evidence 4", another part of a cost: the objects
/// it could be paid with, each with what it counts for (its power, its counters, its mana value),
/// and the total. They're tapped (`taps`), or have to be there still.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct TotalNeed {
    pub pool: Vec<(ObjectId, i64)>,
    pub total: i64,
    pub taps: bool,
}

/// Objects another part of a cost takes ("As an additional cost to cast this spell,
/// sacrifice a creature."): `count` of `pool`, removed from where they are (sacrificed,
/// exiled, discarded, returned, or kept in hand to be revealed) or, with `taps`, tapped (or
/// sacrificed while untapped).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct CostNeed {
    pub pool: Vec<ObjectId>,
    pub count: usize,
    pub taps: bool,
}

/// Ways a payer may spend mana as though it were mana of another type (CR 609.4b): "You
/// may spend white mana as though it were red mana." (`as_color`), "You may spend other
/// mana only as though it were colorless mana." (`colorless_only`), "you may spend mana
/// from snow sources as though it were mana of any color" (`snow_any_color`). They change
/// only how a cost may be paid, not the mana spent.
#[derive(Clone, Debug, Default)]
pub struct SpendRules {
    pub as_color: Vec<(ManaType, Color)>,
    pub colorless_only: Vec<ManaType>,
    pub snow_any_color: bool,
}

/// The part of a cost's generic mana that X represents, which only mana of `colors` may pay
/// ("Spend only black mana on X", "Spend only colored mana on X"; with `distinct`, "No more
/// than one mana of each color may be spent this way"). Mana that may be spent as though it
/// were mana of any color counts as any of them (CR 609.4b).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct XSpend {
    pub amount: u32,
    pub colors: ColorSet,
    pub distinct: bool,
}

impl ManaRestriction {
    pub fn allows(&self, ctx: &SpendContext) -> bool {
        match self {
            ManaRestriction::SpellOfType(t) => ctx.is_spell && ctx.card_types.contains(*t),
            ManaRestriction::SpellWithSubtype(s) => {
                ctx.is_spell
                    && ctx.card_types.contains(CardType::Creature)
                    && (ctx.subtypes.iter().any(|x| x == s)
                        || (ctx.all_creature_types && crate::types::is_creature_type(s)))
            }
            ManaRestriction::SpellOfChosenType => false,
            ManaRestriction::SpellsOnly => ctx.is_spell,
            ManaRestriction::AbilitiesOnly => ctx.is_ability,
            ManaRestriction::XCostsOnly => ctx.has_x,
            ManaRestriction::ArtifactSpellOrAbility => {
                ctx.card_types.contains(CardType::Artifact) && (ctx.is_spell || ctx.is_ability)
            }
            ManaRestriction::InstantOrSorcery => {
                ctx.is_spell
                    && (ctx.card_types.contains(CardType::Instant)
                        || ctx.card_types.contains(CardType::Sorcery))
            }
            ManaRestriction::NoncreatureSpell => {
                ctx.is_spell && !ctx.card_types.contains(CardType::Creature)
            }
            ManaRestriction::NotNonartifactSpell => {
                !ctx.is_spell || ctx.card_types.contains(CardType::Artifact)
            }
            ManaRestriction::ClassLevel => ctx.is_ability && ctx.class_level,
            // What it may pay is decided symbol by symbol.
            ManaRestriction::NotGeneric => true,
            ManaRestriction::AnyOf(v) => v.iter().any(|r| r.allows(ctx)),
            // Filters need the game: see `allows_in`.
            ManaRestriction::CastSpell(_)
            | ManaRestriction::ActivateAbilityOf(_)
            | ManaRestriction::ActivateManaAbilityOf(_) => false,
            ManaRestriction::NotCastSpell(_) => !ctx.is_spell,
            ManaRestriction::Purpose(p) => ctx.purpose == Some(*p),
            ManaRestriction::CostWithColorless => ctx.cost_has_colorless,
            ManaRestriction::TurnFaceUp(way) => match ctx.purpose {
                Some(SpendPurpose::TurnFaceUp(w)) => way.is_none_or(|x| x == w),
                _ => false,
            },
        }
    }

    /// [`ManaRestriction::allows`], also checking filter restrictions against the spell
    /// or the ability's source being paid for (`ctx.source`). "You" in a filter is the
    /// player spending the mana.
    pub fn allows_in(
        &self,
        g: &crate::game::Game,
        payer: crate::types::PlayerId,
        mana_source: Option<ObjectId>,
        ctx: &SpendContext,
    ) -> bool {
        let matches = |f: &SpendFilter| {
            ctx.source.is_some_and(|s| {
                g.try_obj(s).is_some()
                    && g.matches(s, &f.0, &crate::eval::Ctx::new(mana_source, payer))
            })
        };
        match self {
            ManaRestriction::CastSpell(f) => ctx.is_spell && matches(f),
            ManaRestriction::ActivateAbilityOf(f) => ctx.is_ability && matches(f),
            ManaRestriction::ActivateManaAbilityOf(f) => {
                ctx.is_ability
                    && ctx.cost_of == Some(crate::rule_statics::payment::CostOf::ManaAbility)
                    && matches(f)
            }
            ManaRestriction::NotCastSpell(f) => !(ctx.is_spell && matches(f)),
            // "Abilities of artifacts": of artifact permanents, not of artifact cards in
            // other zones (Renowned Weaponsmith's and Dalakos's rulings).
            ManaRestriction::ArtifactSpellOrAbility if ctx.is_ability => {
                self.allows(ctx)
                    && ctx.source.is_some_and(|s| {
                        g.try_obj(s)
                            .is_some_and(|o| o.zone == crate::object::Zone::Battlefield)
                    })
            }
            ManaRestriction::AnyOf(v) => v.iter().any(|r| r.allows_in(g, payer, mana_source, ctx)),
            other => other.allows(ctx),
        }
    }
}

/// A delayed triggered ability created by the spell or ability that produced a unit of
/// mana, which triggers when that mana is spent to cast a matching spell (CR 106.6,
/// 603.7a). Each unit of mana carries its own, so an effect that increases the amount of
/// mana produced creates one per mana (CR 106.6a).
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ManaRider {
    pub id: u64,
    /// The spell the mana must be spent to cast.
    pub spell_filter: crate::ability::Filter,
    /// It also triggers when the mana is spent to activate an ability ("When you spend
    /// this mana to cast a spell or activate an ability", CR 106.6).
    #[serde(default)]
    pub abilities: bool,
    /// An additional effect of the mana (CR 106.6: "if that mana is spent to cast ..."),
    /// applied as it's spent instead of triggering.
    #[serde(default)]
    pub additional: bool,
    /// The triggered ability's effect ("that spell" is the spell the mana was spent on).
    pub body: crate::ability::Body,
    pub controller: crate::types::PlayerId,
    pub source: Option<ObjectId>,
}

impl PartialEq for ManaRider {
    fn eq(&self, o: &Self) -> bool {
        self.id == o.id
    }
}
impl Eq for ManaRider {}

/// Which activation of a mana ability made a unit of mana (`kept_mana_abilities`; 0: none).
/// Units made by different activations are otherwise the same mana, so comparing two units
/// ignores it.
#[derive(Clone, Copy, Debug, Default)]
pub struct MadeIn(pub u32);

impl PartialEq for MadeIn {
    fn eq(&self, _: &Self) -> bool {
        true
    }
}
impl Eq for MadeIn {}

/// A single unit of mana in a pool.
#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct Mana {
    pub ty: ManaType,
    /// Produced by a snow source (CR 106.3, 107.4h).
    pub snow: bool,
    /// The object that produced it (for "mana from a Treasure", etc.).
    pub source: Option<ObjectId>,
    pub restriction: Option<ManaRestriction>,
    /// Doesn't empty from the pool at end of steps/phases (e.g. Upwelling-style effects
    /// or "until end of turn" mana).
    pub persistent: bool,
    /// "Until end of combat, you don't lose this mana as steps and phases end"
    /// (firebending, CR 702.189a): it doesn't empty from the pool as combat steps end, and
    /// is lost as the combat phase ends.
    #[serde(default)]
    pub until_end_of_combat: bool,
    /// "When that mana is spent to cast ..." (CR 106.6).
    #[serde(default)]
    pub rider: Option<Box<ManaRider>>,
    /// In Grand Melee, with several turns at once: the number of the turn it was added
    /// during (0 until known), whose steps empty it (see `multiplayer::grand_melee`).
    #[serde(default)]
    pub turn: u32,
    /// The mana ability activation that made it, while each activation's mana must be spent
    /// (Word of Command, `player_control::PlayerControlState::activations`); 0 otherwise.
    #[serde(default)]
    pub activation: u32,
    /// The activation that made it, for reversing illegal actions (CR 734.1).
    #[serde(skip)]
    pub made_in: MadeIn,
}

impl Mana {
    pub fn new(ty: ManaType) -> Self {
        Mana {
            ty,
            snow: false,
            source: None,
            restriction: None,
            persistent: false,
            until_end_of_combat: false,
            rider: None,
            turn: 0,
            activation: 0,
            made_in: MadeIn::default(),
        }
    }
    pub fn can_spend(&self, ctx: &SpendContext) -> bool {
        self.restriction.as_ref().is_none_or(|r| r.allows(ctx))
    }
    /// [`Mana::can_spend`], checking filter restrictions with the game (CR 106.6). (A rough
    /// "could this be paid" check, `check_only`, ignores the restrictions on this mana.)
    pub fn can_spend_in(
        &self,
        g: &crate::game::Game,
        payer: crate::types::PlayerId,
        ctx: &SpendContext,
    ) -> bool {
        let allowed = |r: &ManaRestriction| r.allows_in(g, payer, self.source, ctx);
        self.from_source_asked(g, payer, ctx)
            && (ctx.check_only || self.restriction.as_ref().is_none_or(allowed))
    }
    /// Whether what's being paid for takes mana from its source: "Spend only mana produced by
    /// creatures to cast ~", the source as it last existed.
    pub(crate) fn from_source_asked(
        &self,
        g: &crate::game::Game,
        payer: crate::types::PlayerId,
        ctx: &SpendContext,
    ) -> bool {
        ctx.only_from.as_ref().is_none_or(|f| {
            self.source.is_some_and(|s| {
                g.try_obj(s).is_some() && g.matches(s, &f.0, &crate::eval::Ctx::new(Some(s), payer))
            })
        })
    }
    /// Whether it may pay generic mana ("This mana can't be spent to pay generic mana
    /// costs", [`ManaRestriction::NotGeneric`]).
    pub fn pays_generic(&self) -> bool {
        !matches!(self.restriction, Some(ManaRestriction::NotGeneric))
    }
}

/// A player's mana pool (CR 106.4).
#[derive(Clone, Default, Debug, Serialize, Deserialize)]
pub struct ManaPool {
    pub mana: Vec<Mana>,
}

impl ManaPool {
    pub fn add(&mut self, m: Mana) {
        self.mana.push(m);
    }
    pub fn add_type(&mut self, ty: ManaType, n: u32) {
        for _ in 0..n {
            self.mana.push(Mana::new(ty));
        }
    }
    pub fn total(&self) -> usize {
        self.mana.len()
    }
    pub fn count(&self, ty: ManaType) -> usize {
        self.mana.iter().filter(|m| m.ty == ty).count()
    }
    pub fn is_empty(&self) -> bool {
        self.mana.is_empty()
    }
    /// Empties the pool except persistent mana; returns the mana lost.
    pub fn empty(&mut self) -> Vec<Mana> {
        let (keep, lose): (Vec<_>, Vec<_>) = self.mana.drain(..).partition(|m| m.persistent);
        self.mana = keep;
        lose
    }
}

/// One way to pay each symbol, produced by [`find_payment`].
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct PaymentPlan {
    /// Indices into the pool that will be spent.
    pub pool_indices: Vec<usize>,
    /// Life to pay instead of mana: for Phyrexian symbols, and for symbols an effect lets
    /// the payer pay with life ([`SpendContext::pay_life_for`]).
    pub life: u32,
    /// How many Phyrexian symbols are paid with life (CR 107.4f, 702.150a).
    pub phyrexian: u32,
    /// The indices into the pool (among `pool_indices`) of the mana that pays the X a
    /// spell or ability limits to mana of particular colors ([`XSpend`]): "the amount of
    /// {B} spent on X".
    pub x_indices: Vec<usize>,
}

#[derive(Clone, Copy, Debug)]
enum Req {
    Colored(Color),
    Colorless,
    Snow,
    Generic,
    /// One generic mana that X represents, which only mana of these colors may pay
    /// ([`XSpend`]).
    XOf(ColorSet),
    Hybrid(Color, Color),
    /// one colored or two generic
    TwoHybrid(Color),
    ColorlessHybrid(Color),
    Phyrexian(Color),
    PhyrexianHybrid(Color, Color),
    /// One mana of any type or 2 life ([`ManaSymbol::PhyrexianAny`]).
    PhyrexianAny,
    /// One mana of any type, or the life an effect lets the payer pay for mana of one of
    /// these colors ([`ManaSymbol::AnyType`]).
    AnyType(Color, Option<Color>),
}

impl Req {
    fn rank(self) -> u8 {
        match self {
            Req::Colored(_) | Req::Colorless => 0,
            Req::ColorlessHybrid(_) | Req::Hybrid(..) => 1,
            Req::Snow | Req::XOf(_) => 2,
            Req::TwoHybrid(_) | Req::Phyrexian(_) | Req::PhyrexianHybrid(..) => 3,
            Req::PhyrexianAny | Req::AnyType(..) => 3,
            Req::Generic => 4,
        }
    }

    /// The life that may pay the symbol instead of mana, and whether that's paying for a
    /// Phyrexian symbol (CR 107.4f): 2 life for a Phyrexian symbol, or what an effect lets
    /// the payer pay for a symbol of (or with a half of) a color ("For each {B} in a cost,
    /// you may pay 2 life rather than pay that mana" — never for generic mana).
    fn life(self, life_for: &[(Color, u32)]) -> Option<(u32, bool)> {
        let of = |c: Color| life_for.iter().find(|(x, _)| *x == c).map(|(_, n)| *n);
        match self {
            Req::Phyrexian(_) | Req::PhyrexianHybrid(..) | Req::PhyrexianAny => Some((2, true)),
            Req::Colored(c) | Req::TwoHybrid(c) | Req::ColorlessHybrid(c) => {
                of(c).map(|n| (n, false))
            }
            Req::Hybrid(a, b) | Req::AnyType(a, Some(b)) => match (of(a), of(b)) {
                (Some(x), Some(y)) => Some((x.min(y), false)),
                (Some(x), None) | (None, Some(x)) => Some((x, false)),
                (None, None) => None,
            },
            Req::AnyType(c, None) => of(c).map(|n| (n, false)),
            Req::Colorless | Req::Snow | Req::Generic | Req::XOf(_) => None,
        }
    }
}

/// The requirements of a mana cost (X already substituted), with `x` of its generic mana
/// being X that only mana of particular colors may pay. `None` for an unpayable cost.
fn requirements(cost: &ManaCost, x: Option<XSpend>) -> Option<Vec<Req>> {
    let mut reqs: Vec<Req> = Vec::new();
    for s in &cost.symbols {
        match *s {
            ManaSymbol::Generic(n) => reqs.extend(std::iter::repeat_n(Req::Generic, n as usize)),
            ManaSymbol::Colored(c) => reqs.push(Req::Colored(c)),
            ManaSymbol::Colorless => reqs.push(Req::Colorless),
            ManaSymbol::Snow => reqs.push(Req::Snow),
            ManaSymbol::X | ManaSymbol::Y | ManaSymbol::Z => {}
            ManaSymbol::Hybrid(a, b) => reqs.push(Req::Hybrid(a, b)),
            ManaSymbol::TwoHybrid(c) => reqs.push(Req::TwoHybrid(c)),
            ManaSymbol::ColorlessHybrid(c) => reqs.push(Req::ColorlessHybrid(c)),
            ManaSymbol::Phyrexian(c) => reqs.push(Req::Phyrexian(c)),
            ManaSymbol::PhyrexianHybrid(a, b) => reqs.push(Req::PhyrexianHybrid(a, b)),
            ManaSymbol::PhyrexianAny(..) => reqs.push(Req::PhyrexianAny),
            ManaSymbol::AnyType(a, b) => reqs.push(Req::AnyType(a, b)),
            // One mana of any type (no life pays it).
            ManaSymbol::AnyTypeColorless => reqs.push(Req::Generic),
            ManaSymbol::Half(_) => {}
            ManaSymbol::Infinity => return None,
        }
    }
    if let Some(x) = x {
        // The generic mana X represents (as much of it as is left to pay).
        let n = x.amount.min(cost.generic_amount()) as usize;
        let mut left = n;
        reqs.retain(|r| {
            if left > 0 && matches!(r, Req::Generic) {
                left -= 1;
                false
            } else {
                true
            }
        });
        reqs.extend(std::iter::repeat_n(Req::XOf(x.colors), n));
    }
    reqs.sort_by_key(|r| r.rank());
    Some(reqs)
}

/// Finds a way to pay `cost` (X already substituted) from `pool`, spending only mana
/// allowed by `ctx`. `max_life` bounds the life that may be paid for Phyrexian
/// symbols (use 0 to require mana). Prefers mana payment over life.
pub fn find_payment(
    pool: &[Mana],
    cost: &ManaCost,
    ctx: &SpendContext,
    max_life: u32,
) -> Option<PaymentPlan> {
    let usable: Vec<bool> = pool
        .iter()
        .map(|m| !ctx.no_mana && m.can_spend(ctx))
        .collect();
    find_payment_with(pool, cost, ctx, max_life, &usable)
}

/// [`find_payment`] where `usable[i]` says whether `pool[i]` may be spent on this payment
/// (its restrictions, CR 106.6, already checked).
pub fn find_payment_with(
    pool: &[Mana],
    cost: &ManaCost,
    ctx: &SpendContext,
    max_life: u32,
    usable: &[bool],
) -> Option<PaymentPlan> {
    find_payment_covering(pool, cost, ctx, max_life, usable, &[])
}

/// The most steps [`find_payment_covering`] takes looking for a payment that spends mana of
/// each group.
const COVERING_STEPS: u32 = 20_000;

/// [`find_payment_with`] that spends at least one mana of each group: `groups[i]` is the
/// group of `pool[i]`, 0 for none (an empty slice: no groups).
pub fn find_payment_covering(
    pool: &[Mana],
    cost: &ManaCost,
    ctx: &SpendContext,
    max_life: u32,
    usable: &[bool],
    groups: &[u32],
) -> Option<PaymentPlan> {
    let reqs = requirements(cost, ctx.x_spend)?;
    // Mana that pays alike: the same type, snow or not, the same restriction, no trigger
    // when it's spent, and spendable alike. Each unit's kind is the first unit like it.
    let alike = |a: &Mana, b: &Mana| {
        a.rider.is_none()
            && b.rider.is_none()
            && a.ty == b.ty
            && a.snow == b.snow
            && a.restriction == b.restriction
    };
    let kind: Vec<usize> = (0..pool.len())
        .map(|j| {
            (0..j)
                .find(|&k| {
                    usable[k] == usable[j]
                        && groups.get(k) == groups.get(j)
                        && alike(&pool[k], &pool[j])
                })
                .unwrap_or(j)
        })
        .collect();
    // The mana that could pay X, each kind's together: mana of the first of X's colors
    // first ("the amount of {B} spent on X"), restricted mana and mana that triggers when
    // it's spent before the rest, as for any symbol (`try_unit`).
    let mut x_order: Vec<(usize, usize)> = match ctx.x_spend {
        Some(x) => (0..pool.len())
            .filter(|&j| usable[j] && pool[j].pays_generic())
            .filter_map(|j| {
                Color::ALL
                    .iter()
                    .position(|c| {
                        x.colors.contains(*c)
                            && matches_color(&pool[j], *c, &ctx.any_color, &ctx.rules)
                    })
                    .map(|first| (first, j))
            })
            .collect(),
        None => Vec::new(),
    };
    x_order.sort_by_key(|&(first, j)| {
        (
            first,
            pool[j].restriction.is_none(),
            pool[j].rider.is_none(),
            kind[j],
            j,
        )
    });
    let x_order: Vec<usize> = x_order.into_iter().map(|(_, j)| j).collect();
    let solver = PoolSolver {
        pool,
        usable,
        any: &ctx.any_color,
        rules: &ctx.rules,
        life_for: &ctx.pay_life_for,
        max_life,
        x_distinct: ctx.x_spend.is_some_and(|x| x.distinct),
        kind,
        x_order,
        groups,
        steps: std::cell::Cell::new(COVERING_STEPS),
    };
    let mut used = vec![false; pool.len()];
    let mut plan = PaymentPlan::default();
    if solver.solve(&reqs, 0, &mut used, &mut plan, XPaid::default()) {
        plan.pool_indices.sort_unstable();
        Some(plan)
    } else {
        None
    }
}

fn matches_color(m: &Mana, c: Color, any: &[ManaType], rules: &SpendRules) -> bool {
    // Mana that may be spent only as though it were colorless pays no colored symbol,
    // whatever other permissions there are, as in the payment planner (`mana_abilities::
    // solve_payment`; register `only-as-colorless-before-other-spend-permissions`).
    !rules.colorless_only.contains(&m.ty)
        && (m.ty.color() == Some(c)
            || any.contains(&m.ty)
            || rules.as_color.contains(&(m.ty, c))
            || (rules.snow_any_color && m.snow))
}

/// Whether `m` may pay a {C} symbol: colorless mana, or mana that may be spent only as
/// though it were colorless (CR 609.4b).
fn pays_colorless(m: &Mana, rules: &SpendRules) -> bool {
    m.ty == ManaType::C || rules.colorless_only.contains(&m.ty)
}

/// The backtracking search behind [`find_payment_with`].
struct PoolSolver<'a> {
    pool: &'a [Mana],
    usable: &'a [bool],
    /// Mana types that may be spent as though they were mana of any color.
    any: &'a [ManaType],
    rules: &'a SpendRules,
    life_for: &'a [(Color, u32)],
    max_life: u32,
    /// Each mana paying X is of a different color.
    x_distinct: bool,
    /// For each unit of the pool, the first unit that pays alike (see `find_payment_with`):
    /// which of two such units pays a symbol makes no difference.
    kind: Vec<usize>,
    /// The units that could pay X, in the order they're taken for it ([`PoolSolver::pay_x`]):
    /// each kind's together.
    x_order: Vec<usize>,
    /// The groups the payment must each spend mana of (see [`find_payment_covering`]).
    groups: &'a [u32],
    /// The steps left to look for such a payment.
    steps: std::cell::Cell<u32>,
}

/// The mana paying X so far: its colors, and the place in [`PoolSolver::x_order`] the next
/// unit paying X is taken from.
#[derive(Clone, Copy, Default)]
struct XPaid {
    colors: ColorSet,
    next: usize,
}

impl PoolSolver<'_> {
    /// The groups none of whose mana is spent yet.
    fn uncovered(&self, used: &[bool]) -> Vec<u32> {
        let mut out: Vec<u32> = Vec::new();
        for (j, &g) in self.groups.iter().enumerate() {
            let covered = || (0..used.len()).any(|k| used[k] && self.groups[k] == g);
            if g != 0 && !out.contains(&self.groups[j]) && !covered() {
                out.push(g);
            }
        }
        out
    }

    /// Pays `reqs[i..]`. `x_used`: the mana paying X so far.
    fn solve(
        &self,
        reqs: &[Req],
        i: usize,
        used: &mut Vec<bool>,
        plan: &mut PaymentPlan,
        x_used: XPaid,
    ) -> bool {
        let uncovered = self.uncovered(used);
        if !self.groups.is_empty() {
            // Each symbol left takes one mana, or two for a {2/C} symbol.
            let most: usize = reqs[i..]
                .iter()
                .map(|r| 1 + usize::from(matches!(r, Req::TwoHybrid(_))))
                .sum();
            let steps = self.steps.get();
            if uncovered.len() > most || steps == 0 {
                return false;
            }
            self.steps.set(steps - 1);
        }
        if i == reqs.len() {
            return true;
        }
        let (pool, any, rules) = (self.pool, self.any, self.rules);
        let req = reqs[i];
        // Generic requirements are all at the end: just count free mana that may pay
        // generic mana.
        if let Req::Generic = req {
            let need = reqs.len() - i;
            let mut free: Vec<usize> = (0..pool.len())
                .filter(|&j| self.usable[j] && !used[j] && pool[j].pays_generic())
                .collect();
            if free.len() < need {
                return false;
            }
            // Prefer spending colorless, then the most plentiful colors first to keep
            // options (mana that triggers when it's spent before other mana of its type).
            free.sort_by_key(|&j| {
                (
                    pool[j].ty != ManaType::C,
                    pool[j].restriction.is_none(),
                    pool[j].rider.is_none(),
                )
            });
            // One mana of each group not spent yet comes first.
            let mut first: Vec<usize> = Vec::new();
            for g in &uncovered {
                match free.iter().find(|&&j| self.groups[j] == *g) {
                    Some(&j) => first.push(j),
                    None => return false,
                }
            }
            free.sort_by_key(|j| !first.contains(j));
            for &j in free.iter().take(need) {
                used[j] = true;
                plan.pool_indices.push(j);
            }
            return true;
        }
        let rest = |used: &mut Vec<bool>, plan: &mut PaymentPlan| {
            self.solve(reqs, i + 1, used, plan, x_used)
        };
        let paid = match req {
            Req::Colored(c) | Req::Phyrexian(c) => {
                self.try_unit(&|m| matches_color(m, c, any, rules), used, plan, &rest)
            }
            Req::Colorless => self.try_unit(&|m| pays_colorless(m, rules), used, plan, &rest),
            // Mana of any type (CR 609.4b), or 2 life below.
            Req::PhyrexianAny | Req::AnyType(..) => {
                self.try_unit(&|m| m.pays_generic(), used, plan, &rest)
            }
            // {S} is generic mana that mana from a snow source pays (CR 107.4h).
            Req::Snow => self.try_unit(&|m| m.snow && m.pays_generic(), used, plan, &rest),
            Req::XOf(colors) => self.pay_x(reqs, i, colors, used, plan, x_used),
            Req::Hybrid(a, b) | Req::PhyrexianHybrid(a, b) => self.try_unit(
                &|m| matches_color(m, a, any, rules) || matches_color(m, b, any, rules),
                used,
                plan,
                &rest,
            ),
            Req::ColorlessHybrid(c) => self.try_unit(
                &|m| matches_color(m, c, any, rules) || pays_colorless(m, rules),
                used,
                plan,
                &rest,
            ),
            Req::TwoHybrid(c) => {
                self.try_unit(&|m| matches_color(m, c, any, rules), used, plan, &rest) || {
                    // Pay two generic instead: splice two Generic reqs at the end.
                    let mut more: Vec<Req> = reqs[i + 1..].to_vec();
                    more.push(Req::Generic);
                    more.push(Req::Generic);
                    more.sort_by_key(|r| r.rank());
                    self.solve(&more, 0, used, plan, x_used)
                }
            }
            Req::Generic => unreachable!(),
        };
        if paid {
            return true;
        }
        // Life instead of mana.
        let Some((life, phyrexian)) = req.life(self.life_for) else {
            return false;
        };
        if self.max_life < plan.life + life {
            return false;
        }
        plan.life += life;
        plan.phyrexian += phyrexian as u32;
        if rest(used, plan) {
            return true;
        }
        plan.life -= life;
        plan.phyrexian -= phyrexian as u32;
        false
    }

    /// Pays the requirement with one unit of mana `pred` accepts, then the rest (`next`).
    fn try_unit(
        &self,
        pred: &dyn Fn(&Mana) -> bool,
        used: &mut Vec<bool>,
        plan: &mut PaymentPlan,
        next: &dyn Fn(&mut Vec<bool>, &mut PaymentPlan) -> bool,
    ) -> bool {
        let pool = self.pool;
        // Try restricted mana first (it's less flexible elsewhere), then mana that
        // triggers when it's spent (CR 106.6: its player made it to spend).
        let mut cands: Vec<usize> = (0..pool.len())
            .filter(|&j| self.usable[j] && !used[j] && pred(&pool[j]))
            .collect();
        let uncovered = self.uncovered(used);
        cands.sort_by_key(|&j| {
            (
                !self.groups.get(j).is_some_and(|g| uncovered.contains(g)),
                pool[j].restriction.is_none(),
                pool[j].rider.is_none(),
            )
        });
        let mut seen: Vec<usize> = Vec::new();
        for j in cands {
            // Symmetry breaking: mana that pays alike (the same type, snow or not, the same
            // restriction, no trigger) is interchangeable.
            if seen.contains(&self.kind[j]) {
                continue;
            }
            seen.push(self.kind[j]);
            used[j] = true;
            plan.pool_indices.push(j);
            if next(used, plan) {
                return true;
            }
            plan.pool_indices.pop();
            used[j] = false;
        }
        false
    }

    /// Pays the generic mana `reqs[i]` of X with mana of one of `colors` (one not used for
    /// X yet, if each must differ), then the rest.
    ///
    /// X's units are interchangeable symbols (CR 107.3a): what matters is which mana pays
    /// them, not in which order. So they're taken in the order of `x_order`, each after the
    /// one before it, and of the mana that pays alike only the first unit still free:
    /// every set of kinds is tried once, not once per ordering of the units (Atalya,
    /// Samite Master's "Spend only white mana on X" with a dozen snow lands' mana in the
    /// pool tried every ordering of it). Any set of mana that pays X can be taken that way,
    /// alike units swapped for the first free ones.
    fn pay_x(
        &self,
        reqs: &[Req],
        i: usize,
        colors: ColorSet,
        used: &mut Vec<bool>,
        plan: &mut PaymentPlan,
        x_used: XPaid,
    ) -> bool {
        let open = |c: Color| colors.contains(c) && !(self.x_distinct && x_used.colors.contains(c));
        let pays =
            |j: usize, c: Color| open(c) && matches_color(&self.pool[j], c, self.any, self.rules);
        // Not enough mana left for the rest of X.
        let left = reqs[i..]
            .iter()
            .filter(|r| matches!(r, Req::XOf(_)))
            .count();
        let free = self.x_order[x_used.next..]
            .iter()
            .filter(|&&j| !used[j] && Color::ALL.iter().any(|c| pays(j, *c)))
            .count();
        if free < left {
            return false;
        }
        let mut tried: Option<usize> = None;
        for q in x_used.next..self.x_order.len() {
            let j = self.x_order[q];
            if used[j] || tried == Some(self.kind[j]) {
                continue;
            }
            tried = Some(self.kind[j]);
            for c in Color::ALL {
                if !pays(j, c) {
                    continue;
                }
                let mut now = x_used;
                now.colors.insert(c);
                now.next = q + 1;
                used[j] = true;
                plan.pool_indices.push(j);
                plan.x_indices.push(j);
                if self.solve(reqs, i + 1, used, plan, now) {
                    return true;
                }
                plan.x_indices.pop();
                plan.pool_indices.pop();
                used[j] = false;
                // The color it pays X as matters only when each must differ.
                if !self.x_distinct {
                    break;
                }
            }
        }
        false
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pool(types: &[ManaType]) -> Vec<Mana> {
        types.iter().map(|t| Mana::new(*t)).collect()
    }

    #[test]
    fn parse_and_value() {
        let c = ManaCost::parse("{2}{W}{U}").unwrap();
        assert_eq!(c.mana_value(), 4);
        assert_eq!(c.colors().count(), 2);
        let c = ManaCost::parse("{X}{R}{R}").unwrap();
        assert_eq!(c.mana_value(), 2);
        assert_eq!(c.mana_value_with_x(3), 5);
        let c = ManaCost::parse("{2/W}{W/U/P}{G/P}{C/R}").unwrap();
        assert_eq!(c.mana_value(), 5);
        assert_eq!(c.to_string(), "{2/W}{W/U/P}{G/P}{C/R}");
        assert!(ManaCost::parse("").is_none());
    }

    #[test]
    fn pay_basic() {
        use ManaType::*;
        let c = ManaCost::parse("{1}{W}{W}").unwrap();
        let ctx = SpendContext::default();
        assert!(find_payment(&pool(&[W, W, G]), &c, &ctx, 0).is_some());
        assert!(find_payment(&pool(&[W, G, G]), &c, &ctx, 0).is_none());
        let h = ManaCost::parse("{W/U}{W/U}").unwrap();
        assert!(find_payment(&pool(&[W, U]), &h, &ctx, 0).is_some());
        let two = ManaCost::parse("{2/R}").unwrap();
        assert!(find_payment(&pool(&[G, G]), &two, &ctx, 0).is_some());
        assert!(find_payment(&pool(&[G]), &two, &ctx, 0).is_none());
        let phy = ManaCost::parse("{1}{B/P}").unwrap();
        let p = find_payment(&pool(&[G]), &phy, &ctx, 20).unwrap();
        assert_eq!(p.life, 2);
        let colorless = ManaCost::parse("{C}").unwrap();
        assert!(find_payment(&pool(&[G]), &colorless, &ctx, 0).is_none());
        assert!(find_payment(&pool(&[C]), &colorless, &ctx, 0).is_some());
    }

    #[test]
    fn restricted_mana() {
        let mut m = Mana::new(ManaType::G);
        m.restriction = Some(ManaRestriction::SpellOfType(CardType::Creature));
        let c = ManaCost::parse("{1}").unwrap();
        let creature = SpendContext {
            is_spell: true,
            card_types: CardTypeSet::single(CardType::Creature),
            ..Default::default()
        };
        let sorcery = SpendContext {
            is_spell: true,
            card_types: CardTypeSet::single(CardType::Sorcery),
            ..Default::default()
        };
        assert!(find_payment(&[m.clone()], &c, &creature, 0).is_some());
        assert!(find_payment(&[m], &c, &sorcery, 0).is_none());
    }

    #[test]
    fn mana_that_cant_pay_generic_mana() {
        use ManaType::*;
        let not_generic = |t: ManaType| Mana {
            restriction: Some(ManaRestriction::NotGeneric),
            ..Mana::new(t)
        };
        let ctx = SpendContext::default();
        let p = vec![not_generic(G), not_generic(W)];
        assert!(find_payment(&p, &ManaCost::parse("{G}{W}").unwrap(), &ctx, 0).is_some());
        assert!(find_payment(&p, &ManaCost::parse("{1}{G}").unwrap(), &ctx, 0).is_none());
        // {2/W}: only its colored half.
        assert!(find_payment(&p, &ManaCost::parse("{2/W}{G}").unwrap(), &ctx, 0).is_some());
        assert!(find_payment(&p[..1], &ManaCost::parse("{2/W}").unwrap(), &ctx, 0).is_none());
    }

    #[test]
    fn x_paid_only_with_mana_of_its_colors() {
        use ManaType::*;
        let black_x = |amount: u32| SpendContext {
            x_spend: Some(XSpend {
                amount,
                colors: ColorSet::single(Color::Black),
                distinct: false,
            }),
            ..Default::default()
        };
        // {X}{1}{B} with X = 2: {3}{B}, two of the generic being X.
        let c = ManaCost::parse("{3}{B}").unwrap();
        assert!(find_payment(&pool(&[B, B, B, R]), &c, &black_x(2), 0).is_some());
        assert!(find_payment(&pool(&[B, B, R, R]), &c, &black_x(2), 0).is_none());
        let plan = find_payment(&pool(&[R, B, B, B]), &c, &black_x(2), 0).unwrap();
        assert_eq!(plan.x_indices.len(), 2);
        // Life can't pay it, even for a player who may pay life for {B}.
        let mut krrik = black_x(1);
        krrik.pay_life_for = vec![(Color::Black, 2)];
        let c = ManaCost::parse("{1}{B}").unwrap();
        let plan = find_payment(&pool(&[B]), &c, &krrik, 20).unwrap();
        assert_eq!((plan.life, plan.phyrexian), (2, 0));
        assert!(find_payment(&pool(&[R]), &c, &krrik, 20).is_none());
        // Distinct colors.
        let mut colored = black_x(2);
        colored.x_spend = Some(XSpend {
            amount: 2,
            colors: ColorSet::ALL,
            distinct: true,
        });
        let c = ManaCost::parse("{2}").unwrap();
        assert!(find_payment(&pool(&[W, W]), &c, &colored, 0).is_none());
        assert!(find_payment(&pool(&[W, U]), &c, &colored, 0).is_some());
    }
}
