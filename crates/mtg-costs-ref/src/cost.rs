//! Costs as data and the determination of the total cost (CR 601.2b, 601.2f, 118, 107.3).

use std::fmt;

use crate::mana::{Color, HybridHalf, ManaCost, Symbol, COLORS};
use crate::model::{Card, CardType, Chars, Filter, Game, ObjId, PaidFor, PlayerId, Who, Zone};
use crate::policy::{Choice, Decision, DecisionKind, IllegalChoice, Policy, TraceEntry};

/// A number in a cost: fixed, or the announced X (CR 107.3a).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Amount {
    Fixed(u64),
    X,
}

impl Default for Amount {
    fn default() -> Self {
        Amount::Fixed(0)
    }
}

impl Amount {
    pub fn resolve(self, x: u64) -> u64 {
        match self {
            Amount::Fixed(n) => n,
            Amount::X => x,
        }
    }
}

/// A loyalty cost (CR 606.4): `[+N]`, `[−N]` (`delta`), or `[−X]` (`minus_x`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Loyalty {
    pub delta: i64,
    pub minus_x: bool,
}

/// A non-mana part of a cost (CR 118.1, 601.2h).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum NonManaCost {
    /// "Sacrifice [count] [filter]" (permanents the payer controls).
    Sacrifice { filter: Filter, count: u32 },
    /// Sacrifice this particular permanent (chosen at announcement: emerge, CR 702.119c).
    SacrificeSpecific(ObjId),
    /// "Sacrifice this [permanent]" (an ability's source).
    SacrificeSelf,
    /// "Discard [count] [filter] card(s)".
    Discard { filter: Filter, count: u32 },
    /// "Exile [count] [filter] card(s) from your hand" (Force of Will).
    ExileFromHand { filter: Filter, count: u32 },
    /// "Exile [count] [filter] card(s) from your graveyard" (not delve).
    ExileFromGraveyard { filter: Filter, count: u32 },
    /// "Tap [count] untapped [filter] you control".
    TapUntapped { filter: Filter, count: u32 },
    /// `{T}` (CR 107.5).
    TapSelf,
    /// `{Q}` (CR 107.6).
    UntapSelf,
    /// "Remove [count] [kind] counter(s) from this permanent".
    RemoveCountersSelf { kind: String, count: u64 },
    /// "Put [count] [kind] counter(s) on this permanent".
    PutCountersSelf { kind: String, count: u64 },
}

/// A cost: mana, life, non-mana actions, loyalty.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct CostSpec {
    pub mana: Option<ManaCost>,
    pub life: Amount,
    pub other: Vec<NonManaCost>,
    pub loyalty: Option<Loyalty>,
}

impl CostSpec {
    /// A cost with no parts (`{0}` once announced).
    pub fn nothing() -> CostSpec {
        CostSpec::default()
    }
    /// A cost that is just mana.
    pub fn mana(cost: ManaCost) -> CostSpec {
        CostSpec {
            mana: Some(cost),
            ..CostSpec::default()
        }
    }
    pub fn with_life(mut self, a: Amount) -> CostSpec {
        self.life = a;
        self
    }
    pub fn with(mut self, c: NonManaCost) -> CostSpec {
        self.other.push(c);
        self
    }
    pub fn with_loyalty(mut self, delta: i64) -> CostSpec {
        self.loyalty = Some(Loyalty {
            delta,
            minus_x: false,
        });
        self
    }
    pub fn with_loyalty_minus_x(mut self) -> CostSpec {
        self.loyalty = Some(Loyalty {
            delta: 0,
            minus_x: true,
        });
        self
    }
    fn has_x(&self) -> bool {
        self.mana.as_ref().is_some_and(|m| m.has_x())
            || self.life == Amount::X
            || self.loyalty.is_some_and(|l| l.minus_x)
    }
}

/// The base an alternative cost replaces the mana cost with (CR 118.9).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum AltBase {
    /// A stated cost (Force of Will, Fist of Suns, flashback {2}{R}).
    Cost(CostSpec),
    /// "Without paying its mana cost" (Omniscience; CR 118.9, 107.3b).
    WithoutPayingManaCost,
    /// A cost "equal to its mana cost" (Snapcaster Mage's flashback); a card with no mana
    /// cost has no such cost.
    CardManaCost,
    /// Emerge (CR 702.119): the cost, plus sacrificing a permanent matching `sacrifice`,
    /// with the total cost reduced by its mana value.
    Emerge { cost: CostSpec, sacrifice: Filter },
}

/// An alternative cost (CR 118.9) offered by the card or granted by an effect.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AltCostDef {
    /// "flashback", "emerge", "Force of Will", "Jodah", ... (effects such as Catalyst Stone
    /// apply when the alternative cost with this name is paid).
    pub name: String,
    pub base: AltBase,
    /// Offered only when the card is cast from this zone (flashback: graveyard; Omniscience:
    /// hand).
    pub zone: Option<Zone>,
    /// Offered only if the resulting spell is an instant or sorcery (CR 702.34a).
    pub instant_or_sorcery_only: bool,
}

impl AltCostDef {
    pub fn new(name: &str, base: AltBase) -> AltCostDef {
        AltCostDef {
            name: name.to_string(),
            base,
            zone: None,
            instant_or_sorcery_only: false,
        }
    }
    /// Flashback [cost] (CR 702.34a).
    pub fn flashback(cost: CostSpec) -> AltCostDef {
        AltCostDef {
            name: "flashback".into(),
            base: AltBase::Cost(cost),
            zone: Some(Zone::Graveyard),
            instant_or_sorcery_only: true,
        }
    }
    /// Flashback whose cost is the card's mana cost (Snapcaster Mage).
    pub fn flashback_mana_cost() -> AltCostDef {
        AltCostDef {
            base: AltBase::CardManaCost,
            ..AltCostDef::flashback(CostSpec::nothing())
        }
    }
}

/// How often an additional cost may be paid (CR 118.8, 702.33).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AddKind {
    /// "As an additional cost to cast this spell, ..." (always paid once).
    Mandatory,
    /// Kicker, buyback: paid zero times or once.
    Optional,
    /// Multikicker: any number of times.
    Multi,
    /// "you may pay any amount of mana" (Chorus of the Conclave): the announced amount of
    /// generic mana.
    AnyAmountOfMana,
}

/// An additional cost (CR 118.8).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AddCostDef {
    pub name: String,
    pub kind: AddKind,
    pub cost: CostSpec,
}

impl AddCostDef {
    pub fn mandatory(cost: CostSpec) -> AddCostDef {
        AddCostDef {
            name: "additional".into(),
            kind: AddKind::Mandatory,
            cost,
        }
    }
    pub fn kicker(cost: CostSpec) -> AddCostDef {
        AddCostDef {
            name: "kicker".into(),
            kind: AddKind::Optional,
            cost,
        }
    }
    pub fn buyback(cost: CostSpec) -> AddCostDef {
        AddCostDef {
            name: "buyback".into(),
            kind: AddKind::Optional,
            cost,
        }
    }
    pub fn multikicker(cost: CostSpec) -> AddCostDef {
        AddCostDef {
            name: "multikicker".into(),
            kind: AddKind::Multi,
            cost,
        }
    }
    pub fn any_amount_of_mana() -> AddCostDef {
        AddCostDef {
            name: "any amount of mana".into(),
            kind: AddKind::AnyAmountOfMana,
            cost: CostSpec::nothing(),
        }
    }
}

/// A target as announced (CR 601.2c), as far as costs care.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Target {
    Player(PlayerId),
    Object(Chars),
}

/// "For each" multipliers of cost-changing effects. Counts are read as the total cost is
/// determined (CR 601.2f), from the point of view of the effect's controller.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Count {
    One,
    Fixed(u64),
    /// Targets beyond the first (Fireball, strive).
    TargetsBeyondFirst,
    /// Permanents on the battlefield matching the filter (affinity, Blasphemous Act).
    Permanents(Filter),
    /// Total power of matching permanents, 0 if negative (Ghalta).
    TotalPower(Filter),
    /// Counters of a kind on the effect's source (Animar).
    CountersOnSource(String),
    /// The caster's opponents still in the game (undaunted, CR 702.125).
    Opponents,
}

/// Which spells a cost-changing effect applies to.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct SpellScope {
    /// The spell's characteristics; `controller` is the caster, relative to the effect's
    /// controller ("spells you cast": `Who::You`).
    pub spell: Filter,
    /// "except during its controller's turn" (Defense Grid).
    pub not_casters_turn: bool,
    /// Only spells cast from this zone.
    pub from_zone: Option<Zone>,
    /// Only when the alternative cost with this name is paid (Catalyst Stone: "flashback").
    pub alt_name: Option<String>,
    /// Only spells with a target matching this filter (Kopala, Terror of the Peaks).
    pub target: Option<Filter>,
}

/// Which activated abilities a cost-changing effect applies to.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct AbilityScope {
    /// The ability's source (`controller` relative to the effect's controller).
    pub source: Filter,
    /// Who activates it, relative to the effect's controller.
    pub activator: Who,
    /// Only loyalty abilities (Carth the Lion, Eidolon of Obstruction).
    pub loyalty_only: bool,
    /// Only abilities with this keyword ("Equip", "Boast").
    pub keyword: Option<String>,
    /// Only abilities with a target matching this filter (Ghostfire Blade).
    pub target: Option<Filter>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Applies {
    Spells(SpellScope),
    Abilities(AbilityScope),
}

/// A keyword that changes how a spell's cost may be paid.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PayKeyword {
    Convoke,
    Delve,
    Improvise,
}

/// What a cost-changing effect does.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum EffectKind {
    /// "costs [cost] more" / "costs an additional [cost]", `per` times.
    Increase { cost: CostSpec, per: Count },
    /// "costs {amount} less", `per` times; `max` caps the reduction ("can't reduce ... by
    /// more than {5}"); `floor_one`: "can't reduce the mana in that cost to less than one
    /// mana".
    ReduceGeneric {
        amount: u64,
        per: Count,
        max: Option<u64>,
        floor_one: bool,
    },
    /// "costs [mana symbols] less" (colored, colorless, hybrid, Phyrexian, snow: CR
    /// 118.7b–g), `per` times. `colored_only`: "This effect reduces only the amount of
    /// colored mana you pay."
    ReduceMana {
        cost: ManaCost,
        per: Count,
        colored_only: bool,
    },
    /// "each spell that would cost less than [n] mana to cast costs [n] mana to cast"
    /// (Trinisphere), applied after the total cost is otherwise determined (CR 601.2f).
    MinimumTotalMana(u64),
    /// Grants an alternative cost (Jodah, Fist of Suns, Omniscience).
    GrantAlternative(AltCostDef),
    /// Grants an additional cost (Chorus of the Conclave).
    GrantAdditional(AddCostDef),
    /// Grants a payment keyword (Inspiring Statuary: improvise).
    GrantKeyword(PayKeyword),
    /// "mana of any type can be spent" (CR 118.14).
    SpendAnyType,
}

/// When a static cost effect of a permanent functions.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EffCondition {
    /// "As long as this artifact is untapped" (Trinisphere).
    SourceUntapped,
}

/// A cost-changing effect.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CostEffect {
    pub applies: Applies,
    pub kind: EffectKind,
    pub condition: Option<EffCondition>,
}

impl CostEffect {
    pub fn spells(scope: SpellScope, kind: EffectKind) -> CostEffect {
        CostEffect {
            applies: Applies::Spells(scope),
            kind,
            condition: None,
        }
    }
    pub fn abilities(scope: AbilityScope, kind: EffectKind) -> CostEffect {
        CostEffect {
            applies: Applies::Abilities(scope),
            kind,
            condition: None,
        }
    }
    /// A spell's own ability ("This spell costs ...").
    pub fn this_spell(kind: EffectKind) -> CostEffect {
        CostEffect::spells(SpellScope::default(), kind)
    }
}

/// How a Phyrexian symbol will be paid (announced, CR 601.2b).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PhyPay {
    Mana(Color),
    Life,
}

/// The choices announced at CR 601.2b (and the targets of 601.2c the costs look at).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Announcement {
    /// Index into the offered alternative costs ([`offered_alternatives`]).
    pub alternative: Option<usize>,
    /// The value of X (CR 107.3a).
    pub x: u64,
    /// Times each offered additional cost is paid ([`offered_additional`]), by index;
    /// missing entries are 0. Mandatory costs are always paid once. For
    /// [`AddKind::AnyAmountOfMana`] it is the amount.
    pub additional: Vec<u64>,
    /// The nonhybrid equivalent of each hybrid symbol, in order: the base cost's symbols,
    /// then each paid additional cost's (repeated per payment).
    pub hybrid: Vec<HybridHalf>,
    /// How each Phyrexian symbol is paid, in the same order.
    pub phyrexian: Vec<PhyPay>,
    /// The permanent to sacrifice for emerge (CR 702.119c).
    pub emerge_sacrifice: Option<ObjId>,
    pub targets: Vec<Target>,
}

/// The mana component of a total cost, after hybrid and Phyrexian choices.
#[derive(Clone, Debug, Default, PartialEq, Eq, Hash)]
pub struct ManaReq {
    pub generic: u64,
    /// Generic mana from X that must be paid with mana of the spell's `x_colors`.
    pub restricted: u64,
    pub snow: u64,
    pub colorless: u64,
    pub colored: [u64; 5],
}

impl ManaReq {
    /// Total amount of mana; `None` if it doesn't fit in a u64.
    pub fn checked_total(&self) -> Option<u64> {
        let mut t = self.generic.checked_add(self.restricted)?;
        t = t.checked_add(self.snow)?;
        t = t.checked_add(self.colorless)?;
        for c in self.colored {
            t = t.checked_add(c)?;
        }
        Some(t)
    }
    /// Total amount of mana, saturating.
    pub fn total(&self) -> u64 {
        self.checked_total().unwrap_or(u64::MAX)
    }
    pub fn is_zero(&self) -> bool {
        self.total() == 0
    }
    /// Reduce the generic component (restricted generic first) by up to `n`.
    fn reduce_generic(&mut self, n: u64) {
        let a = n.min(self.restricted);
        self.restricted -= a;
        let b = (n - a).min(self.generic);
        self.generic -= b;
    }
}

impl fmt::Display for ManaReq {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let g = self.generic.saturating_add(self.restricted);
        if self.is_zero() {
            return write!(f, "{{0}}");
        }
        if g > 0 {
            write!(f, "{{{g}}}")?;
        }
        // Up to 64 copies of a symbol are written out; more are written `{S}×100`.
        let run = |f: &mut fmt::Formatter<'_>, sym: Symbol, n: u64| -> fmt::Result {
            if n > 64 {
                return write!(f, "{sym}×{n}");
            }
            for _ in 0..n {
                write!(f, "{sym}")?;
            }
            Ok(())
        };
        run(f, Symbol::Snow, self.snow)?;
        run(f, Symbol::Colorless, self.colorless)?;
        for c in COLORS {
            run(f, Symbol::Color(c), self.colored[c.index()])?;
        }
        Ok(())
    }
}

/// The locked-in total cost (CR 601.2f) and how it may be paid.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TotalCost {
    pub payer: PlayerId,
    /// The cost is unpayable (CR 118.6): no mana cost and no alternative cost.
    pub unpayable: bool,
    pub mana: ManaReq,
    pub life: u64,
    pub other: Vec<NonManaCost>,
    /// Net loyalty counters to put on (positive) or remove (negative) (CR 606.4–606.5).
    pub loyalty: Option<i64>,
    /// The activated ability's source (for `{T}`, "sacrifice this", counters).
    pub source: Option<ObjId>,
    pub convoke: bool,
    pub delve: bool,
    pub improvise: bool,
    /// CR 118.14.
    pub any_type: bool,
    /// Mana must come from sources matching this (Myr Superion).
    pub mana_from: Option<Filter>,
    /// "Spend only [colors] mana on X."
    pub x_colors: Option<Vec<Color>>,
    pub paid_for: PaidFor,
}

/// The total cost and what was decided while determining it.
#[derive(Clone, Debug)]
pub struct CostOutcome {
    pub total: TotalCost,
    /// The spell's mana value on the stack (CR 202.3, 202.3e); for an ability, 0.
    pub mana_value: u64,
    pub trace: Vec<TraceEntry>,
}

/// Why a total cost can't be determined from an announcement.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CostError {
    NoSuchCard,
    NoSuchPlayer,
    /// The announced alternative cost index isn't offered.
    AlternativeNotOffered(usize),
    /// The chosen alternative cost doesn't exist (a cost "equal to its mana cost" of a card
    /// with no mana cost).
    AlternativeUnavailable,
    /// More additional-cost entries than offered.
    TooManyAdditional,
    /// An additional cost announced more times than it may be paid.
    AdditionalTimes {
        index: usize,
        times: u64,
    },
    /// CR 107.3b: X must be 0.
    XMustBeZero,
    /// X announced for a spell or ability with no X in its costs.
    XNotApplicable,
    HybridChoices {
        expected: u64,
        got: usize,
    },
    PhyrexianChoices {
        expected: u64,
        got: usize,
    },
    BadHybridChoice(Symbol, HybridHalf),
    BadPhyrexianChoice(Symbol, PhyPay),
    EmergeSacrificeMissing,
    EmergeSacrificeIllegal,
    /// A cost increase containing symbols the model doesn't support in increases.
    UnsupportedIncrease(Symbol),
    /// An amount doesn't fit in 64 bits (an unpayable cost, reported as an error).
    Overflow,
    /// [`all_spell_total_costs`] found more than 100,000 orders to try.
    TooManyOrders,
    Illegal(Box<IllegalChoice>),
}

impl From<Box<IllegalChoice>> for CostError {
    fn from(e: Box<IllegalChoice>) -> Self {
        CostError::Illegal(e)
    }
}

// ---------------------------------------------------------------------------------------
// Effects in play.

/// An effect that applies, with its controller and source.
#[derive(Clone, Debug)]
pub(crate) struct Applied<'a> {
    pub viewpoint: PlayerId,
    pub source: Option<ObjId>,
    pub effect: &'a CostEffect,
}

/// All cost effects currently functioning: permanents' (in battlefield order, minding their
/// conditions), then the game's other effects.
pub(crate) fn effects_in_play(game: &Game) -> Vec<Applied<'_>> {
    let mut out = Vec::new();
    for p in &game.battlefield {
        for e in &p.cost_effects {
            let on = match e.condition {
                None => true,
                Some(EffCondition::SourceUntapped) => !p.tapped,
            };
            if on {
                out.push(Applied {
                    viewpoint: p.controller,
                    source: Some(p.id),
                    effect: e,
                });
            }
        }
    }
    for (pl, e) in &game.other_effects {
        out.push(Applied {
            viewpoint: *pl,
            source: None,
            effect: e,
        });
    }
    out
}

fn targets_match(f: &Option<Filter>, targets: &[Target], viewpoint: PlayerId) -> bool {
    match f {
        None => true,
        Some(f) => targets.iter().any(|t| match t {
            Target::Object(c) => f.matches(c, viewpoint),
            Target::Player(_) => false,
        }),
    }
}

/// What a spell being cast looks like to spell scopes.
pub(crate) struct SpellView<'a> {
    pub chars: &'a Chars,
    pub caster: PlayerId,
    pub zone: Zone,
    pub alt_name: Option<&'a str>,
    pub targets: &'a [Target],
}

pub(crate) fn spell_scope_applies(
    scope: &SpellScope,
    viewpoint: PlayerId,
    game: &Game,
    v: &SpellView<'_>,
) -> bool {
    scope.spell.matches(v.chars, viewpoint)
        && (!scope.not_casters_turn || !game.active_players.contains(&v.caster))
        && scope.from_zone.is_none_or(|z| z == v.zone)
        && scope
            .alt_name
            .as_ref()
            .is_none_or(|n| v.alt_name == Some(n.as_str()))
        && targets_match(&scope.target, v.targets, viewpoint)
}

pub(crate) fn eval_count(c: &Count, game: &Game, a: &Applied<'_>, ann: &Announcement) -> u64 {
    match c {
        Count::One => 1,
        Count::Fixed(n) => *n,
        Count::TargetsBeyondFirst => (ann.targets.len() as u64).saturating_sub(1),
        Count::Permanents(f) => game
            .battlefield
            .iter()
            .filter(|p| f.matches(&p.chars(), a.viewpoint))
            .count() as u64,
        Count::TotalPower(f) => {
            // Summed exactly (i128 can't overflow for any number of i64 powers the
            // battlefield can hold): a negative power subtracts from the others (Ghalta's
            // ruling), and a negative total counts as 0.
            let t = game
                .battlefield
                .iter()
                .filter(|p| f.matches(&p.chars(), a.viewpoint))
                .fold(0i128, |acc, p| acc + i128::from(p.power));
            u64::try_from(t.max(0)).unwrap_or(u64::MAX)
        }
        Count::CountersOnSource(kind) => a
            .source
            .and_then(|s| game.permanent(s))
            .map_or(0, |p| p.counter(kind)),
        Count::Opponents => game.opponents(a.viewpoint),
    }
}

// ---------------------------------------------------------------------------------------
// Determination (CR 601.2f).

/// A cost reduction ready to apply.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Reduction {
    Generic {
        amount: u64,
        floor_one: bool,
    },
    Mana {
        cost: ManaCost,
        times: u64,
        colored_only: bool,
    },
}

/// Everything the determination needs.
pub(crate) struct Inputs<'a> {
    pub game: &'a Game,
    /// The base: mana cost / alternative cost / activation cost; `None`: unpayable.
    pub base: Option<CostSpec>,
    /// Additional costs and how many times each is paid.
    pub additional: Vec<(CostSpec, u64)>,
    /// Generic mana announced for "pay any amount of mana" costs.
    pub any_amount: u64,
    /// Effects applying to this spell or ability.
    pub effects: Vec<Applied<'a>>,
    /// Reductions from the alternative cost itself (emerge).
    pub extra_reductions: Vec<Reduction>,
    pub extra_other: Vec<NonManaCost>,
    pub ann: &'a Announcement,
    pub x_colors: Option<Vec<Color>>,
}

pub(crate) struct Determined {
    pub unpayable: bool,
    pub mana: ManaReq,
    pub life: u64,
    pub other: Vec<NonManaCost>,
    pub loyalty: Option<i64>,
}

struct ChoiceCursor<'a> {
    hybrid: &'a [HybridHalf],
    phyrexian: &'a [PhyPay],
    hi: usize,
    pi: usize,
}

fn count_choices(cost: &ManaCost) -> (u64, u64) {
    let mut h = 0;
    let mut p = 0;
    for s in &cost.symbols {
        match s {
            Symbol::Hybrid(..) => h += 1,
            Symbol::Phyrexian(_) | Symbol::HybridPhyrexian(..) => p += 1,
            _ => {}
        }
    }
    (h, p)
}

fn add_n(t: &mut u64, n: u64) -> Result<(), CostError> {
    *t = t.checked_add(n).ok_or(CostError::Overflow)?;
    Ok(())
}

fn mul(a: u64, b: u64) -> Result<u64, CostError> {
    a.checked_mul(b).ok_or(CostError::Overflow)
}

/// Adds `times` copies of a mana cost to the requirement, consuming hybrid and Phyrexian
/// choices (CR 601.2b) when `cur` is given.
fn add_mana(
    req: &mut ManaReq,
    life: &mut u64,
    cost: &ManaCost,
    times: u64,
    x: u64,
    x_colors: bool,
    cur: Option<&mut ChoiceCursor<'_>>,
) -> Result<(), CostError> {
    if times == 0 {
        return Ok(());
    }
    // Plain symbols: multiply.
    for s in &cost.symbols {
        match *s {
            Symbol::Generic(n) => add_n(&mut req.generic, mul(n, times)?)?,
            Symbol::Color(c) => add_n(&mut req.colored[c.index()], times)?,
            Symbol::Colorless => add_n(&mut req.colorless, times)?,
            Symbol::Snow => add_n(&mut req.snow, times)?,
            Symbol::X => {
                let n = mul(x, times)?;
                if x_colors {
                    add_n(&mut req.restricted, n)?
                } else {
                    add_n(&mut req.generic, n)?
                }
            }
            Symbol::Hybrid(..) | Symbol::Phyrexian(_) | Symbol::HybridPhyrexian(..) => {
                if cur.is_none() {
                    return Err(CostError::UnsupportedIncrease(*s));
                }
            }
        }
    }
    let (h, p) = count_choices(cost);
    if h == 0 && p == 0 {
        return Ok(());
    }
    let Some(cur) = cur else { return Ok(()) };
    let need_h = mul(h, times)?;
    let need_p = mul(p, times)?;
    if ((cur.hybrid.len() - cur.hi) as u64) < need_h {
        return Err(CostError::HybridChoices {
            expected: need_h,
            got: cur.hybrid.len() - cur.hi,
        });
    }
    if ((cur.phyrexian.len() - cur.pi) as u64) < need_p {
        return Err(CostError::PhyrexianChoices {
            expected: need_p,
            got: cur.phyrexian.len() - cur.pi,
        });
    }
    // Bounded by the number of choices supplied.
    for _ in 0..times {
        for s in &cost.symbols {
            match *s {
                Symbol::Hybrid(a, b) => {
                    let h = cur.hybrid[cur.hi];
                    cur.hi += 1;
                    if h != a && h != b {
                        return Err(CostError::BadHybridChoice(*s, h));
                    }
                    match h {
                        HybridHalf::Color(c) => add_n(&mut req.colored[c.index()], 1)?,
                        HybridHalf::Colorless => add_n(&mut req.colorless, 1)?,
                        HybridHalf::Generic(n) => add_n(&mut req.generic, n)?,
                    }
                }
                Symbol::Phyrexian(c) | Symbol::HybridPhyrexian(c, _) => {
                    let other = match *s {
                        Symbol::HybridPhyrexian(_, d) => d,
                        _ => c,
                    };
                    let pp = cur.phyrexian[cur.pi];
                    cur.pi += 1;
                    match pp {
                        PhyPay::Life => add_n(life, 2)?,
                        PhyPay::Mana(m) if m == c || m == other => {
                            add_n(&mut req.colored[m.index()], 1)?
                        }
                        PhyPay::Mana(_) => return Err(CostError::BadPhyrexianChoice(*s, pp)),
                    }
                }
                _ => {}
            }
        }
    }
    Ok(())
}

fn add_other(
    out: &mut Vec<NonManaCost>,
    other: &[NonManaCost],
    times: u64,
) -> Result<(), CostError> {
    if times == 0 {
        return Ok(());
    }
    let t32 = |n: u32| -> Result<u32, CostError> {
        u32::try_from(mul(n as u64, times)?).map_err(|_| CostError::Overflow)
    };
    for c in other {
        let c2 = match c {
            NonManaCost::Sacrifice { filter, count } => NonManaCost::Sacrifice {
                filter: filter.clone(),
                count: t32(*count)?,
            },
            NonManaCost::Discard { filter, count } => NonManaCost::Discard {
                filter: filter.clone(),
                count: t32(*count)?,
            },
            NonManaCost::ExileFromHand { filter, count } => NonManaCost::ExileFromHand {
                filter: filter.clone(),
                count: t32(*count)?,
            },
            NonManaCost::ExileFromGraveyard { filter, count } => NonManaCost::ExileFromGraveyard {
                filter: filter.clone(),
                count: t32(*count)?,
            },
            NonManaCost::TapUntapped { filter, count } => NonManaCost::TapUntapped {
                filter: filter.clone(),
                count: t32(*count)?,
            },
            NonManaCost::RemoveCountersSelf { kind, count } => NonManaCost::RemoveCountersSelf {
                kind: kind.clone(),
                count: mul(*count, times)?,
            },
            NonManaCost::PutCountersSelf { kind, count } => NonManaCost::PutCountersSelf {
                kind: kind.clone(),
                count: mul(*count, times)?,
            },
            // Paying "{T}" or "sacrifice this" twice is impossible; two copies keep it so.
            NonManaCost::TapSelf
            | NonManaCost::UntapSelf
            | NonManaCost::SacrificeSelf
            | NonManaCost::SacrificeSpecific(_) => {
                out.push(c.clone());
                if times > 1 {
                    out.push(c.clone());
                }
                continue;
            }
        };
        out.push(c2);
    }
    Ok(())
}

fn loyalty_of(l: &Loyalty, x: u64) -> Result<i64, CostError> {
    if l.minus_x {
        let x = i64::try_from(x).map_err(|_| CostError::Overflow)?;
        Ok(-x)
    } else {
        Ok(l.delta)
    }
}

fn apply_reduction(
    req: &mut ManaReq,
    r: &Reduction,
    idx: usize,
    policy: &mut Policy<'_>,
    trace: &mut Vec<TraceEntry>,
) -> Result<(), CostError> {
    match r {
        Reduction::Generic { amount, floor_one } => {
            let mut n = (*amount).min(req.generic.saturating_add(req.restricted));
            if *floor_one {
                let t = req.total();
                n = if t <= 1 { 0 } else { n.min(t - 1) };
            }
            req.reduce_generic(n);
        }
        Reduction::Mana {
            cost,
            times,
            colored_only,
        } => {
            for s in &cost.symbols {
                // CR 118.7e: the player chooses the half as the reduction is applied.
                // A hybrid Phyrexian symbol is "one mana of that symbol's color" (118.7f) for
                // either of its colors: chosen like a hybrid half.
                let s = match *s {
                    Symbol::HybridPhyrexian(a, b) => {
                        Symbol::Hybrid(HybridHalf::Color(a), HybridHalf::Color(b))
                    }
                    other => other,
                };
                let s = match s {
                    Symbol::Hybrid(a, b) => {
                        let d = Decision {
                            kind: DecisionKind::ReductionHalf { reduction: idx },
                            options: vec![Choice::ReductionHalf(a), Choice::ReductionHalf(b)],
                        };
                        let i = policy.decide(&d)?;
                        let half = [a, b][i];
                        trace.push(TraceEntry {
                            choice: d.options[i].clone(),
                            decision: d,
                            forced: false,
                        });
                        match half {
                            HybridHalf::Color(c) => Symbol::Color(c),
                            HybridHalf::Colorless => Symbol::Colorless,
                            HybridHalf::Generic(n) => Symbol::Generic(n),
                        }
                    }
                    // CR 118.7f.
                    Symbol::Phyrexian(c) => Symbol::Color(c),
                    other => other,
                };
                let n = *times;
                match s {
                    Symbol::Generic(k) => req.reduce_generic(k.saturating_mul(n)),
                    // CR 118.7g.
                    Symbol::Snow => req.reduce_generic(n),
                    Symbol::Color(c) => {
                        let have = &mut req.colored[c.index()];
                        let r = n.min(*have);
                        *have -= r;
                        // CR 118.7b-c.
                        if !colored_only {
                            req.reduce_generic(n - r);
                        }
                    }
                    Symbol::Colorless => {
                        let r = n.min(req.colorless);
                        req.colorless -= r;
                        // CR 118.7b, 118.7d.
                        if !colored_only {
                            req.reduce_generic(n - r);
                        }
                    }
                    _ => {}
                }
            }
        }
    }
    Ok(())
}

/// The types of mana (W, U, B, R, G, colorless) a reduction by these symbols can take from
/// the colored or colorless components of a cost: its colored and colorless symbols, both
/// colors of a hybrid or hybrid Phyrexian symbol, and a Phyrexian symbol's color.
fn reduced_types(cost: &ManaCost) -> Vec<Option<Color>> {
    let mut out = Vec::new();
    let mut add = |t: Option<Color>| {
        if !out.contains(&t) {
            out.push(t);
        }
    };
    for s in &cost.symbols {
        match *s {
            Symbol::Color(c) | Symbol::Phyrexian(c) => add(Some(c)),
            Symbol::Colorless => add(None),
            Symbol::HybridPhyrexian(a, b) => {
                add(Some(a));
                add(Some(b));
            }
            Symbol::Hybrid(a, b) => {
                for h in [a, b] {
                    match h {
                        HybridHalf::Color(c) => add(Some(c)),
                        HybridHalf::Colorless => add(None),
                        HybridHalf::Generic(_) => {}
                    }
                }
            }
            Symbol::Generic(_) | Symbol::X | Symbol::Snow => {}
        }
    }
    out
}

/// Whether the order in which the remaining reductions are applied can change the total
/// cost (CR 601.2f: "the player may apply them in any order"). Generic reductions, and
/// reductions by mana symbols that spill into generic mana (118.7b–d, g), each take a fixed
/// amount from one component, so they commute. The order matters when one of them has a
/// one-mana floor ("can't reduce the mana in that cost to less than one mana"), or when a
/// reduction that "reduces only the amount of colored mana you pay" (Morophon, Edgewalker)
/// shares a type of mana with one that spills into generic mana (Aang, Master of Elements,
/// Khalni Hydra): applied first, the colored-only one leaves the other nothing of that type
/// to reduce, so the other reduces generic mana instead.
fn order_can_matter(reductions: &[Reduction], remaining: &[usize]) -> bool {
    if remaining.len() < 2 {
        return false;
    }
    let rs: Vec<&Reduction> = remaining.iter().map(|i| &reductions[*i]).collect();
    if rs.iter().any(|r| {
        matches!(
            r,
            Reduction::Generic {
                floor_one: true,
                ..
            }
        )
    }) {
        return true;
    }
    rs.iter().any(|a| {
        let Reduction::Mana {
            cost: ca,
            colored_only: true,
            ..
        } = a
        else {
            return false;
        };
        let ta = reduced_types(ca);
        rs.iter().any(|b| match b {
            Reduction::Mana {
                cost: cb,
                colored_only: false,
                ..
            } => reduced_types(cb).iter().any(|t| ta.contains(t)),
            _ => false,
        })
    })
}

struct Acc<'a> {
    req: &'a mut ManaReq,
    life: &'a mut u64,
    other: &'a mut Vec<NonManaCost>,
    loyalty: &'a mut Option<i64>,
}

/// Adds `times` copies of a cost; returns the hybrid and Phyrexian choices it needed.
/// Without `cur` (a cost increase), X isn't supported: an increase has no announced X of its
/// own (refused rather than borrowing the spell's).
fn add_spec(
    spec: &CostSpec,
    times: u64,
    x: u64,
    xc: bool,
    acc: &mut Acc<'_>,
    cur: Option<&mut ChoiceCursor<'_>>,
) -> Result<(u64, u64), CostError> {
    if cur.is_none() && spec.has_x() {
        return Err(CostError::UnsupportedIncrease(Symbol::X));
    }
    let mut needed = (0, 0);
    if let Some(m) = &spec.mana {
        if cur.is_some() {
            let (h, p) = count_choices(m);
            needed = (h.saturating_mul(times), p.saturating_mul(times));
        }
        add_mana(acc.req, acc.life, m, times, x, xc, cur)?;
    }
    add_n(acc.life, mul(spec.life.resolve(x), times)?)?;
    add_other(acc.other, &spec.other, times)?;
    if let Some(l) = &spec.loyalty {
        let d = loyalty_of(l, x)?;
        let d = d
            .checked_mul(i64::try_from(times).map_err(|_| CostError::Overflow)?)
            .ok_or(CostError::Overflow)?;
        let cur_l = acc.loyalty.unwrap_or(0);
        *acc.loyalty = Some(cur_l.checked_add(d).ok_or(CostError::Overflow)?);
    }
    Ok(needed)
}

/// CR 601.2f: base + additional costs + increases − reductions, then effects that directly
/// affect the total cost.
pub(crate) fn determine(
    inp: Inputs<'_>,
    min_total: u64,
    policy: &mut Policy<'_>,
    trace: &mut Vec<TraceEntry>,
) -> Result<Determined, CostError> {
    let x = inp.ann.x;
    let xc = inp.x_colors.is_some();
    let mut req = ManaReq::default();
    let mut life = 0u64;
    let mut other = Vec::new();
    let mut loyalty: Option<i64> = None;
    let mut cur = ChoiceCursor {
        hybrid: &inp.ann.hybrid,
        phyrexian: &inp.ann.phyrexian,
        hi: 0,
        pi: 0,
    };
    let unpayable = inp.base.is_none();
    let base = inp.base.clone().unwrap_or_default();
    let mut expected_h = 0u64;
    let mut expected_p = 0u64;
    // The mana cost, alternative cost or activation cost (CR 601.2b) ...
    let mut acc = Acc {
        req: &mut req,
        life: &mut life,
        other: &mut other,
        loyalty: &mut loyalty,
    };
    let (h, p) = add_spec(&base, 1, x, xc, &mut acc, Some(&mut cur))?;
    expected_h = expected_h.saturating_add(h);
    expected_p = expected_p.saturating_add(p);
    // ... plus additional costs ...
    for (spec, times) in &inp.additional {
        let (h, p) = add_spec(spec, *times, x, xc, &mut acc, Some(&mut cur))?;
        expected_h = expected_h.saturating_add(h);
        expected_p = expected_p.saturating_add(p);
    }
    add_n(&mut req.generic, inp.any_amount)?;
    other.extend(inp.extra_other.iter().cloned());
    if cur.hi != cur.hybrid.len() || expected_h != cur.hybrid.len() as u64 {
        return Err(CostError::HybridChoices {
            expected: expected_h,
            got: cur.hybrid.len(),
        });
    }
    if cur.pi != cur.phyrexian.len() || expected_p != cur.phyrexian.len() as u64 {
        return Err(CostError::PhyrexianChoices {
            expected: expected_p,
            got: cur.phyrexian.len(),
        });
    }
    // ... plus cost increases ...
    let mut reductions: Vec<Reduction> = Vec::new();
    for a in &inp.effects {
        match &a.effect.kind {
            EffectKind::Increase { cost, per } => {
                let n = eval_count(per, inp.game, a, inp.ann);
                let mut acc = Acc {
                    req: &mut req,
                    life: &mut life,
                    other: &mut other,
                    loyalty: &mut loyalty,
                };
                add_spec(cost, n, x, xc, &mut acc, None)?;
            }
            EffectKind::ReduceGeneric {
                amount,
                per,
                max,
                floor_one,
            } => {
                let n = eval_count(per, inp.game, a, inp.ann);
                let mut amt = amount.saturating_mul(n);
                if let Some(m) = max {
                    amt = amt.min(*m);
                }
                // A reduction of nothing (a "for each" count of 0) changes nothing in any
                // order: left out, so it doesn't make the order a decision.
                if amt > 0 {
                    reductions.push(Reduction::Generic {
                        amount: amt,
                        floor_one: *floor_one,
                    });
                }
            }
            EffectKind::ReduceMana {
                cost,
                per,
                colored_only,
            } => {
                let n = eval_count(per, inp.game, a, inp.ann);
                if n > 0 && cost.mana_value(0) > 0 {
                    reductions.push(Reduction::Mana {
                        cost: cost.clone(),
                        times: n,
                        colored_only: *colored_only,
                    });
                }
            }
            _ => {}
        }
    }
    reductions.extend(
        inp.extra_reductions
            .iter()
            .filter(|r| !matches!(r, Reduction::Generic { amount: 0, .. }))
            .cloned(),
    );
    // ... minus cost reductions, in an order the player chooses (asked only when it can
    // matter: see `order_can_matter`).
    let mut remaining: Vec<usize> = (0..reductions.len()).collect();
    while !remaining.is_empty() {
        let order_matters = order_can_matter(&reductions, &remaining);
        let pick = if order_matters {
            let d = Decision {
                kind: DecisionKind::ReductionOrder,
                options: remaining
                    .iter()
                    .map(|i| Choice::ApplyReduction(*i))
                    .collect(),
            };
            let k = policy.decide(&d)?;
            trace.push(TraceEntry {
                choice: d.options[k].clone(),
                decision: d,
                forced: false,
            });
            k
        } else {
            0
        };
        let idx = remaining.remove(pick);
        apply_reduction(&mut req, &reductions[idx], idx, policy, trace)?;
    }
    // "Once the total cost is determined, any effects that directly affect the total cost
    // are applied." (Trinisphere.)
    if !unpayable && min_total > 0 {
        // A total too large to count is not "less than" the minimum.
        if let Some(t) = req.checked_total() {
            if t < min_total {
                req.generic += min_total - t;
            }
        }
    }
    // A total amount of mana that doesn't fit in 64 bits is an error, not a cost (each
    // component was checked as it was added; their sum is checked here).
    if req.checked_total().is_none() {
        return Err(CostError::Overflow);
    }
    Ok(Determined {
        unpayable,
        mana: req,
        life,
        other,
        loyalty,
    })
}

// ---------------------------------------------------------------------------------------
// Spells.

/// A spell about to be cast: the card, from where, by whom (the card is already on the
/// stack, CR 601.2a: it is in none of `game`'s zones).
#[derive(Clone, Copy)]
pub struct SpellCast<'a> {
    pub game: &'a Game,
    pub caster: PlayerId,
    pub card: &'a Card,
    pub zone: Zone,
}

impl SpellCast<'_> {
    fn chars(&self, x: u64) -> Chars {
        self.card.chars(self.caster, x)
    }
    fn view<'b>(
        &self,
        chars: &'b Chars,
        alt: Option<&'b str>,
        targets: &'b [Target],
    ) -> SpellView<'b> {
        SpellView {
            chars,
            caster: self.caster,
            zone: self.zone,
            alt_name: alt,
            targets,
        }
    }
    /// Effects in play that apply to this spell, then its own (CR 601.2f).
    fn applicable(&self, x: u64, alt: Option<&str>, targets: &[Target]) -> Vec<Applied<'_>> {
        let chars = self.chars(x);
        let v = self.view(&chars, alt, targets);
        let mut out: Vec<Applied<'_>> = effects_in_play(self.game)
            .into_iter()
            .filter(|a| match &a.effect.applies {
                Applies::Spells(s) => spell_scope_applies(s, a.viewpoint, self.game, &v),
                Applies::Abilities(_) => false,
            })
            .collect();
        for e in &self.card.self_effects {
            let ok = match &e.applies {
                Applies::Spells(s) => spell_scope_applies(s, self.caster, self.game, &v),
                Applies::Abilities(_) => false,
            };
            if ok {
                out.push(Applied {
                    viewpoint: self.caster,
                    source: None,
                    effect: e,
                });
            }
        }
        out
    }
}

fn is_instant_or_sorcery(c: &Card) -> bool {
    c.types.contains(&CardType::Instant) || c.types.contains(&CardType::Sorcery)
}

/// The alternative costs offered for this spell (CR 118.9): its own, then those granted by
/// effects, in order. Announce one by index.
pub fn offered_alternatives(s: &SpellCast<'_>) -> Vec<AltCostDef> {
    let ok = |a: &AltCostDef| {
        a.zone.is_none_or(|z| z == s.zone)
            && (!a.instant_or_sorcery_only || is_instant_or_sorcery(s.card))
    };
    let mut out: Vec<AltCostDef> = s.card.alt_costs.iter().filter(|a| ok(a)).cloned().collect();
    for a in s.applicable(0, None, &[]) {
        if let EffectKind::GrantAlternative(def) = &a.effect.kind {
            if ok(def) {
                out.push(def.clone());
            }
        }
    }
    out
}

/// The additional costs offered for this spell (CR 118.8): its own, then granted ones.
pub fn offered_additional(s: &SpellCast<'_>) -> Vec<AddCostDef> {
    let mut out = s.card.additional_costs.clone();
    for a in s.applicable(0, None, &[]) {
        if let EffectKind::GrantAdditional(def) = &a.effect.kind {
            out.push(def.clone());
        }
    }
    out
}

/// Validates the additional-cost entries against what is offered and returns the costs
/// with their payment counts, plus the "any amount" total.
pub(crate) fn resolve_additional(
    offered: &[AddCostDef],
    ann: &[u64],
) -> Result<(Vec<(CostSpec, u64)>, u64), CostError> {
    if ann.len() > offered.len() {
        return Err(CostError::TooManyAdditional);
    }
    let mut out = Vec::new();
    let mut any = 0u64;
    for (i, def) in offered.iter().enumerate() {
        let t = ann.get(i).copied().unwrap_or(0);
        match def.kind {
            AddKind::Mandatory => out.push((def.cost.clone(), 1)),
            AddKind::Optional => {
                if t > 1 {
                    return Err(CostError::AdditionalTimes { index: i, times: t });
                }
                out.push((def.cost.clone(), t));
            }
            AddKind::Multi => out.push((def.cost.clone(), t)),
            AddKind::AnyAmountOfMana => any = any.checked_add(t).ok_or(CostError::Overflow)?,
        }
    }
    Ok((out, any))
}

/// Determines the total cost of casting a spell (CR 601.2f) from the announcement
/// (601.2b), asking `policy` the order of reductions and hybrid halves where they matter.
pub fn spell_total_cost(
    s: &SpellCast<'_>,
    ann: &Announcement,
    policy: &mut Policy<'_>,
) -> Result<CostOutcome, CostError> {
    let alts = offered_alternatives(s);
    let alt = match ann.alternative {
        None => None,
        Some(i) => Some(alts.get(i).ok_or(CostError::AlternativeNotOffered(i))?),
    };
    let mut extra_reductions = Vec::new();
    let mut extra_other = Vec::new();
    let base: Option<CostSpec> = match alt {
        None => s.card.mana_cost.clone().map(CostSpec::mana),
        Some(a) => Some(match &a.base {
            AltBase::Cost(c) => c.clone(),
            AltBase::WithoutPayingManaCost => CostSpec::nothing(),
            AltBase::CardManaCost => CostSpec::mana(
                s.card
                    .mana_cost
                    .clone()
                    .ok_or(CostError::AlternativeUnavailable)?,
            ),
            AltBase::Emerge { cost, sacrifice } => {
                let id = ann
                    .emerge_sacrifice
                    .ok_or(CostError::EmergeSacrificeMissing)?;
                let p = s
                    .game
                    .permanent(id)
                    .ok_or(CostError::EmergeSacrificeIllegal)?;
                if p.controller != s.caster || !sacrifice.matches(&p.chars(), s.caster) {
                    return Err(CostError::EmergeSacrificeIllegal);
                }
                extra_reductions.push(Reduction::Generic {
                    amount: p.mana_value,
                    floor_one: false,
                });
                extra_other.push(NonManaCost::SacrificeSpecific(id));
                cost.clone()
            }
        }),
    };
    if ann.emerge_sacrifice.is_some()
        && !matches!(alt.map(|a| &a.base), Some(AltBase::Emerge { .. }))
    {
        return Err(CostError::EmergeSacrificeIllegal);
    }
    let offered_add = offered_additional(s);
    let (additional, any_amount) = resolve_additional(&offered_add, &ann.additional)?;
    // X (CR 107.3a-b).
    let card_x = s.card.mana_cost.as_ref().is_some_and(|m| m.has_x());
    let base_x = base.as_ref().is_some_and(|b| b.has_x());
    let add_x = additional.iter().any(|(c, t)| *t > 0 && c.has_x());
    if card_x && !base_x && ann.x != 0 {
        // Paying neither the mana cost nor an alternative cost that includes X.
        return Err(CostError::XMustBeZero);
    }
    if !card_x && !base_x && !add_x && ann.x != 0 {
        return Err(CostError::XNotApplicable);
    }
    let alt_name = alt.map(|a| a.name.as_str());
    let effects = s.applicable(ann.x, alt_name, &ann.targets);
    let mut convoke = s.card.convoke;
    let mut delve = s.card.delve;
    let mut improvise = s.card.improvise;
    let mut any_type = s.card.any_type;
    let mut min_total = 0u64;
    for a in &effects {
        match &a.effect.kind {
            EffectKind::GrantKeyword(PayKeyword::Convoke) => convoke = true,
            EffectKind::GrantKeyword(PayKeyword::Delve) => delve = true,
            EffectKind::GrantKeyword(PayKeyword::Improvise) => improvise = true,
            EffectKind::SpendAnyType => any_type = true,
            EffectKind::MinimumTotalMana(n) => min_total = min_total.max(*n),
            _ => {}
        }
    }
    let mut trace = Vec::new();
    let d = determine(
        Inputs {
            game: s.game,
            base,
            additional,
            any_amount,
            effects,
            extra_reductions,
            extra_other,
            ann,
            x_colors: s.card.x_colors.clone(),
        },
        min_total,
        policy,
        &mut trace,
    )?;
    let mana_value = s.card.mana_cost.as_ref().map_or(0, |m| m.mana_value(ann.x));
    Ok(CostOutcome {
        total: TotalCost {
            payer: s.caster,
            unpayable: d.unpayable,
            mana: d.mana,
            life: d.life,
            other: d.other,
            loyalty: d.loyalty,
            source: None,
            convoke,
            delve,
            improvise,
            any_type,
            mana_from: s.card.mana_from.clone(),
            x_colors: s.card.x_colors.clone(),
            paid_for: PaidFor::Spell(s.chars(ann.x)),
        },
        mana_value,
        trace,
    })
}

/// Every total cost the player could arrive at for this announcement, over all orders of
/// cost reductions and hybrid halves (deduplicated, in discovery order).
pub fn all_spell_total_costs(
    s: &SpellCast<'_>,
    ann: &Announcement,
) -> Result<Vec<TotalCost>, CostError> {
    explore(|p| spell_total_cost(s, ann, p).map(|o| o.total))
}

/// Runs `f` under every combination of answers to its decisions.
pub(crate) fn explore<T: PartialEq>(
    mut f: impl FnMut(&mut Policy<'_>) -> Result<T, CostError>,
) -> Result<Vec<T>, CostError> {
    // Depth-first over answer prefixes: each run records (options count, chosen index).
    let mut out: Vec<T> = Vec::new();
    let mut prefix: Vec<usize> = Vec::new();
    let mut runs = 0usize;
    loop {
        runs += 1;
        if runs > 100_000 {
            return Err(CostError::TooManyOrders);
        }
        let mut seen: Vec<(usize, usize)> = Vec::new();
        let r = {
            let pre = prefix.clone();
            let seen_ref = &mut seen;
            let mut policy = Policy::Callback(Box::new(move |d: &Decision| {
                let k = seen_ref.len();
                let i = pre
                    .get(k)
                    .copied()
                    .unwrap_or(0)
                    .min(d.options.len().saturating_sub(1));
                seen_ref.push((d.options.len(), i));
                d.options.get(i).cloned()
            }));
            f(&mut policy)
        };
        let v = r?;
        if !out.contains(&v) {
            out.push(v);
        }
        // Advance to the next prefix: the deepest decision with an untried option.
        let mut next = None;
        for k in (0..seen.len()).rev() {
            if seen[k].1 + 1 < seen[k].0 {
                next = Some(k);
                break;
            }
        }
        match next {
            None => return Ok(out),
            Some(k) => {
                prefix = seen[..k].iter().map(|s| s.1).collect();
                prefix.push(seen[k].1 + 1);
            }
        }
    }
}
