//! The data the reference reads: players, objects with the characteristics targeting looks
//! at, target requirements, effects as ordered instructions, and stack items.

/// A player, by seat index. Turn order is seat order.
pub type PlayerId = usize;

/// An object. Every zone change makes a new object with a new id (CR 400.7); the old record
/// stays as the object's last known information and `exists` becomes false.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, PartialOrd, Ord)]
pub struct ObjId(pub usize);

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Zone {
    Library,
    Hand,
    Battlefield,
    Graveyard,
    Stack,
    Exile,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum CardType {
    Artifact,
    Battle,
    Creature,
    Enchantment,
    Instant,
    Land,
    Planeswalker,
    Sorcery,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Color {
    White,
    Blue,
    Black,
    Red,
    Green,
}

/// A quality named by protection, "hexproof from" or a "can't be the target of" ability.
#[derive(Clone, PartialEq, Eq, Debug)]
pub enum Quality {
    Color(Color),
    Monocolored,
    CardType(CardType),
    Everything,
}

impl Quality {
    /// Whether an object with these characteristics has the quality.
    pub fn matches(&self, c: &Characteristics) -> bool {
        match self {
            Quality::Color(col) => c.colors.contains(col),
            Quality::Monocolored => c.colors.len() == 1,
            Quality::CardType(t) => c.types.contains(t),
            Quality::Everything => true,
        }
    }
}

/// "This permanent can't be the target of [qualities] spells [or abilities from [qualities]
/// sources]" (Karplusan Strider, Raiding Party). Any of the qualities matches.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct TargetBan {
    pub qualities: Vec<Quality>,
    pub spells: bool,
    pub abilities: bool,
}

/// "Cards in [zone] can't be the targets of spells or abilities" (Dennick, Pious Apprentice):
/// an ability of a permanent that applies to the objects in another zone, while the permanent
/// is on the battlefield (CR 113.6). The ban is read against the targeting spell or ability
/// like a permanent's own `TargetBan`.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct ZoneBan {
    pub zone: Zone,
    pub ban: TargetBan,
}

/// A "whenever this permanent becomes the target of a spell or ability" trigger (ward is one,
/// CR 702.21a). Only whether it triggers is modelled, not what it does.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct TargetTrigger {
    pub name: String,
    /// Only spells and abilities an opponent of the permanent's controller controls.
    pub opponents_only: bool,
    /// Only spells (Tectonic Giant), not abilities.
    pub spells_only: bool,
}

/// The characteristics and abilities targeting reads.
#[derive(Clone, PartialEq, Debug, Default)]
pub struct Characteristics {
    pub name: String,
    pub types: Vec<CardType>,
    pub subtypes: Vec<String>,
    pub colors: Vec<Color>,
    pub power: i32,
    pub toughness: i32,
    pub mana_value: i32,
    pub flying: bool,
    pub first_strike: bool,
    pub shroud: bool,
    pub hexproof: bool,
    pub hexproof_from: Vec<Quality>,
    pub protection: Vec<Quality>,
    pub bans: Vec<TargetBan>,
    /// Bans this permanent's abilities put on the objects in another zone.
    pub zone_bans: Vec<ZoneBan>,
    pub target_triggers: Vec<TargetTrigger>,
}

impl Characteristics {
    pub fn new(name: &str, types: &[CardType], colors: &[Color]) -> Self {
        Characteristics {
            name: name.to_string(),
            types: types.to_vec(),
            colors: colors.to_vec(),
            ..Default::default()
        }
    }
    pub fn creature(name: &str, colors: &[Color], power: i32, toughness: i32) -> Self {
        let mut c = Self::new(name, &[CardType::Creature], colors);
        c.power = power;
        c.toughness = toughness;
        c
    }
    pub fn mv(mut self, mana_value: i32) -> Self {
        self.mana_value = mana_value;
        self
    }
    pub fn subtype(mut self, s: &str) -> Self {
        self.subtypes.push(s.to_string());
        self
    }
    pub fn flying(mut self) -> Self {
        self.flying = true;
        self
    }
    pub fn shroud(mut self) -> Self {
        self.shroud = true;
        self
    }
    pub fn hexproof(mut self) -> Self {
        self.hexproof = true;
        self
    }
    pub fn hexproof_from(mut self, q: Quality) -> Self {
        self.hexproof_from.push(q);
        self
    }
    pub fn protection(mut self, q: Quality) -> Self {
        self.protection.push(q);
        self
    }
    pub fn ban(mut self, b: TargetBan) -> Self {
        self.bans.push(b);
        self
    }
    pub fn zone_ban(mut self, zone: Zone, ban: TargetBan) -> Self {
        self.zone_bans.push(ZoneBan { zone, ban });
        self
    }
    /// Ward (CR 702.21a): triggers when it becomes the target of a spell or ability an
    /// opponent controls.
    pub fn ward(mut self, cost: &str) -> Self {
        self.target_triggers.push(TargetTrigger {
            name: format!("ward {cost}"),
            opponents_only: true,
            spells_only: false,
        });
        self
    }
    pub fn is(&self, t: CardType) -> bool {
        self.types.contains(&t)
    }
}

#[derive(Clone, PartialEq, Debug)]
pub struct Player {
    pub life: i32,
    pub in_game: bool,
    pub hexproof: bool,
    pub shroud: bool,
    pub protection: Vec<Quality>,
    pub cards_drawn: i32,
}

impl Default for Player {
    fn default() -> Self {
        Player {
            life: 20,
            in_game: true,
            hexproof: false,
            shroud: false,
            protection: Vec::new(),
            cards_drawn: 0,
        }
    }
}

/// A target: a player or an object (a permanent, a spell or ability on the stack, a card in
/// a graveyard).
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, PartialOrd, Ord)]
pub enum TargetRef {
    Player(PlayerId),
    Object(ObjId),
}

/// What a player target must be, relative to the spell's or ability's controller.
#[derive(Clone, PartialEq, Eq, Debug)]
pub enum PlayerPred {
    Any,
    Opponent,
}

/// A predicate on an object, evaluated with the current characteristics.
#[derive(Clone, PartialEq, Eq, Debug)]
pub enum Pred {
    Any,
    Type(CardType),
    Subtype(String),
    Color(Color),
    PowerAtLeast(i32),
    Flying,
    YouControl,
    /// Controlled by the player this target instance is bound to ("for each opponent, ...
    /// target permanent that player controls").
    ControlledByBound,
    /// A spell or ability on the stack with a single target: one target chosen once in
    /// total (CR 115.9a, the Deflection rulings).
    SingleTarget,
    Not(Box<Pred>),
    And(Vec<Pred>),
    Or(Vec<Pred>),
}

impl Pred {
    pub fn not(p: Pred) -> Pred {
        Pred::Not(Box::new(p))
    }
}

/// What a target must be. Objects must be permanents unless the filter names another zone
/// (CR 115.2).
#[derive(Clone, PartialEq, Eq, Debug)]
pub enum Filter {
    /// "any target": a creature, player, planeswalker or battle (CR 115.4).
    AnyTarget,
    Player(PlayerPred),
    Permanent(Pred),
    /// A spell on the stack.
    Spell(Pred),
    /// A spell or an ability on the stack.
    SpellOrAbility(Pred),
    /// A card in a graveyard ("your graveyard" when `yours`).
    CardInGraveyard {
        yours: bool,
        pred: Pred,
    },
    Or(Vec<Filter>),
}

/// A relation the targets of one instance must have among themselves.
#[derive(Clone, PartialEq, Eq, Debug)]
pub enum Relation {
    /// "target creatures controlled by different players" (Chaos Mutation).
    DifferentControllers,
    /// "two target permanents that share a card type" (Shifting Loyalties).
    ShareCardType,
}

/// One instance of the word "target" (CR 115.3), with how many objects or players it takes.
#[derive(Clone, PartialEq, Debug)]
pub struct TargetSlot {
    pub filter: Filter,
    pub min: usize,
    /// None: "any number".
    pub max: Option<usize>,
    /// The count is one more than the number of times the spell was kicked (Comet Storm).
    pub one_plus_kicks: bool,
    /// The slot exists only if this mode was chosen (CR 700.2c, 601.2c).
    pub mode: Option<usize>,
    /// The slot exists only if the spell was kicked (CR 601.2c).
    pub only_if_kicked: bool,
    /// "another target": must differ from the targets of these slots.
    pub other_than: Vec<usize>,
    /// "For each opponent, ... target ... that player controls": one instance per opponent.
    pub for_each_opponent: bool,
    pub relation: Option<Relation>,
    /// An amount divided among this slot's targets as the spell is cast (CR 601.2d).
    pub divided: Option<Amount>,
}

impl TargetSlot {
    /// Exactly one target.
    pub fn one(filter: Filter) -> Self {
        Self::range(filter, 1, Some(1))
    }
    pub fn range(filter: Filter, min: usize, max: Option<usize>) -> Self {
        TargetSlot {
            filter,
            min,
            max,
            one_plus_kicks: false,
            mode: None,
            only_if_kicked: false,
            other_than: Vec::new(),
            for_each_opponent: false,
            relation: None,
            divided: None,
        }
    }
    pub fn in_mode(mut self, m: usize) -> Self {
        self.mode = Some(m);
        self
    }
    pub fn kicked(mut self) -> Self {
        self.only_if_kicked = true;
        self
    }
    pub fn other_than(mut self, slot: usize) -> Self {
        self.other_than.push(slot);
        self
    }
    pub fn divided(mut self, a: Amount) -> Self {
        self.divided = Some(a);
        self
    }
    pub fn each_opponent(mut self) -> Self {
        self.for_each_opponent = true;
        self
    }
    pub fn relation(mut self, r: Relation) -> Self {
        self.relation = Some(r);
        self
    }
}

/// A number an instruction uses.
#[derive(Clone, PartialEq, Eq, Debug)]
pub enum Amount {
    Fixed(i32),
    X,
    /// The power of the creature sacrificed to cast the spell (Fling), as it last existed on
    /// the battlefield (CR 608.2h).
    SacrificedPower,
    /// The mana value of the target of this slot (needs information about it, CR 608.2b).
    ManaValueOf(usize),
    /// The power of the target of this slot.
    PowerOf(usize),
}

/// Who or what an instruction acts on.
#[derive(Clone, PartialEq, Eq, Debug)]
pub enum Who {
    /// The controller of the spell or ability (CR 115.10b: "you" isn't a target).
    You,
    /// Each legal target of the slot.
    Slot(usize),
    /// The controller of the slot's target (needs information about it).
    ControllerOf(usize),
}

/// How an effect changes the targets of a spell or ability (CR 115.7).
#[derive(Clone, PartialEq, Eq, Debug)]
pub enum ChangeKind {
    /// "change the target(s)" (115.7a; Deflection, Willbender, Bolt Bend).
    TheTargets,
    /// "change a target ... to this" (115.7b; Spellskite): the new target is the source.
    ATargetToSource,
    /// "choose new targets" (115.7d; Redirect).
    ChooseNew,
}

/// One instruction of an effect. Instructions run in order (CR 608.2c).
#[derive(Clone, PartialEq, Debug)]
pub enum Instr {
    Damage {
        to: Who,
        amount: Amount,
    },
    /// Damage divided as announced (CR 601.2d).
    DamageDivided {
        slot: usize,
    },
    /// "X damage divided evenly, rounded down, among any number of targets" (Fireball): among
    /// the targets legal on resolution.
    DamageDividedEvenly {
        slot: usize,
        amount: Amount,
    },
    /// "Destroy target A and target B": destroys the legal targets of all the slots once.
    Destroy {
        slots: Vec<usize>,
    },
    Exile {
        slot: usize,
    },
    ReturnToHand {
        slot: usize,
    },
    GainControl {
        slot: usize,
    },
    Pump {
        slot: usize,
        power: i32,
        toughness: i32,
    },
    /// +1/+1 counters distributed as announced.
    DistributeCounters {
        slot: usize,
    },
    Untap {
        slot: usize,
    },
    /// Taps every permanent matching the predicate (relative to the controller); untargeted.
    TapAll(Pred),
    /// Each permanent matching the predicate gains the keyword; untargeted.
    GainKeywordAll {
        pred: Pred,
        keyword: String,
    },
    GainLife {
        who: Who,
        amount: Amount,
    },
    LoseLife {
        who: Who,
        amount: Amount,
    },
    /// Exchange control of the slot's two targets: only if both are still legal (CR 701.12).
    ExchangeControl {
        slot: usize,
    },
    Draw {
        who: Who,
        n: i32,
    },
    /// Counter target spell or ability (CR 701.6).
    Counter {
        slot: usize,
    },
    ChangeTargets {
        slot: usize,
        kind: ChangeKind,
    },
    /// Copy target spell; `new_targets`: "you may choose new targets for the copy" (707.10c).
    Copy {
        slot: usize,
        new_targets: bool,
        color: Option<Color>,
    },
    /// An effect outside the model (scry, the Ring tempts you): logged when it happens.
    Note(String),
    InMode(usize, Box<Instr>),
    IfKicked(Box<Instr>),
}

/// A spell's or ability's text as data.
#[derive(Clone, PartialEq, Debug, Default)]
pub struct SpellDef {
    pub name: String,
    pub slots: Vec<TargetSlot>,
    pub instrs: Vec<Instr>,
    /// Number of modes (0: not modal) and how many may be chosen.
    pub modes: usize,
    pub mode_min: usize,
    pub mode_max: usize,
    /// An Aura spell: slot 0 is its enchant target (CR 115.1b, 303.4a).
    pub aura: bool,
    /// A permanent spell: it becomes a permanent when it resolves (CR 608.3).
    pub permanent: bool,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ItemKind {
    Spell,
    Activated,
    Triggered,
}

/// One instance of "target" as announced: the slot it comes from, the player it is bound to
/// (for "for each opponent"), its targets and their division.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Chosen {
    pub slot: usize,
    pub bound: Option<PlayerId>,
    pub targets: Vec<TargetRef>,
    /// Parallel to `targets` when the slot divides an amount (CR 601.2d, 115.7f).
    pub division: Vec<i32>,
}

/// A spell or ability on the stack.
#[derive(Clone, PartialEq, Debug)]
pub struct StackItem {
    pub kind: ItemKind,
    pub def: SpellDef,
    pub controller: PlayerId,
    /// The source: the spell itself, or the object an ability came from (CR 113.7a, 707.10b).
    pub source: ObjId,
    pub is_copy: bool,
    pub modes: Vec<usize>,
    pub x: i32,
    pub kicks: u32,
    /// The creature sacrificed to cast the spell, by the id it had on the battlefield (its
    /// record is the last known information); a copy keeps the original's (707.10).
    pub sacrificed: Option<ObjId>,
    pub chosen: Vec<Chosen>,
}

impl StackItem {
    /// Every chosen target, counting a target chosen for several instances each time.
    pub fn all_targets(&self) -> Vec<TargetRef> {
        self.chosen
            .iter()
            .flat_map(|c| c.targets.iter().copied())
            .collect()
    }
    /// Whether the item is targeted: one or more targets chosen (CR 115.6).
    pub fn is_targeted(&self) -> bool {
        self.chosen.iter().any(|c| !c.targets.is_empty())
    }
}

#[derive(Clone, PartialEq, Debug)]
pub struct Object {
    pub id: ObjId,
    pub exists: bool,
    pub zone: Zone,
    pub owner: PlayerId,
    pub controller: PlayerId,
    pub chars: Characteristics,
    pub tapped: bool,
    pub damage: i32,
    pub counters: i32,
    pub pt_mod: (i32, i32),
    pub gained_keywords: Vec<String>,
    pub attached_to: Option<TargetRef>,
    pub item: Option<StackItem>,
    /// The id this object had before its last zone change.
    pub previous: Option<ObjId>,
}

impl Object {
    pub fn power(&self) -> i32 {
        self.chars.power + self.counters + self.pt_mod.0
    }
    /// Whether it has gained a keyword from a resolved effect (Odric's trigger).
    pub fn gained(&self, keyword: &str) -> bool {
        self.gained_keywords.iter().any(|k| k == keyword)
    }
    pub fn has_flying(&self) -> bool {
        self.chars.flying || self.gained("flying")
    }
    pub fn has_hexproof(&self) -> bool {
        self.chars.hexproof || self.gained("hexproof")
    }
    pub fn has_shroud(&self) -> bool {
        self.chars.shroud || self.gained("shroud")
    }
}

/// What a call reports happening, in order.
#[derive(Clone, PartialEq, Eq, Debug)]
pub enum Event {
    BecameTarget {
        item: ObjId,
        target: TargetRef,
    },
    /// A "becomes the target" trigger of `permanent` (ward and others) triggered.
    TargetTriggered {
        permanent: ObjId,
        trigger: String,
        item: ObjId,
    },
    Damage {
        source: ObjId,
        to: TargetRef,
        amount: i32,
    },
    Destroyed(ObjId),
    Exiled(ObjId),
    ReturnedToHand(ObjId),
    ControlChanged {
        obj: ObjId,
        to: PlayerId,
    },
    Pumped {
        obj: ObjId,
        power: i32,
        toughness: i32,
    },
    Counters {
        obj: ObjId,
        n: i32,
    },
    Untapped(ObjId),
    Tapped(ObjId),
    GainedKeyword {
        obj: ObjId,
        keyword: String,
    },
    LifeGained {
        player: PlayerId,
        n: i32,
    },
    LifeLost {
        player: PlayerId,
        n: i32,
    },
    Drew {
        player: PlayerId,
        n: i32,
    },
    Countered(ObjId),
    TargetsChanged {
        item: ObjId,
        before: Vec<Chosen>,
        after: Vec<Chosen>,
    },
    Copied {
        original: ObjId,
        copy: ObjId,
    },
    /// A 707.10e copy wasn't created because the object or player isn't a legal target for
    /// each instance of "target".
    CopyNotCreated {
        original: ObjId,
    },
    Note(String),
    /// The item resolved (CR 608.2).
    Resolved(ObjId),
    /// Every target was illegal: the item didn't resolve (CR 608.2b, 608.3b).
    DidNotResolve(ObjId),
    /// A triggered ability with no legal choices was removed (CR 603.3d).
    RemovedFromStack(ObjId),
    EnteredBattlefield {
        obj: ObjId,
        attached_to: Option<TargetRef>,
    },
}
