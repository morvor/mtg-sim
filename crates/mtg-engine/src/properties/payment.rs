//! Mana payment (CR 601.2g–h, 106, 107.4, 118.3, 119.4): the automatic payer
//! (`mana_abilities::pay_mana`) against a brute-force search.
//!
//! [`check_board`] builds a small random board for a player — basic and snow lands, dual
//! and pain lands, mana creatures, Treasures, sources with spending restrictions, mana
//! already in the pool — and a spell with a small random cost (colored, colorless,
//! generic, hybrid, monocolored hybrid, Phyrexian, snow and X symbols). The oracle is
//! written from the rules, not from the engine's payer: each source is modeled by hand
//! from its Oracle text (what each of its mana abilities can add, the damage it deals,
//! the restriction on spending it), and the search tries every way of activating the
//! sources (each at most once, each choice of color) and every assignment of the mana to
//! the cost's symbols, with life for Phyrexian symbols (2 life each, CR 107.4f; only life
//! the player has, CR 119.4, after the damage the mana abilities dealt).
//!
//! Half the boards also change what the cost is or how mana may be spent (docs/PROPERTIES.md,
//! property 14), each modeled from its Oracle text and the rules:
//!
//! * reductions: Helm of Awakening, Etherium Sculptor (generic mana only, CR 118.7a, never
//!   below {0}, CR 601.2f) and, for an activated ability of a creature, Training Grounds,
//!   whose reduction has a floor ("can't reduce the mana in that cost to less than one
//!   mana"); Trinisphere, applied once the total is determined (CR 601.2f);
//! * alternative costs: the spell's own ("You may pay [cost] rather than pay this spell's
//!   mana cost") and Fist of Suns's, to which the reductions apply too (CR 118.9d), with X
//!   being 0 if the cost paid doesn't have it (CR 107.3b);
//! * mana spent as though it were of another color or type (CR 609.4b): Chromatic Orrery,
//!   Sunglasses of Urza, Vizier of the Menagerie.
//!
//! A quarter of the boards have a cost that takes life too ("As an additional cost to cast
//! this spell, pay N life."), paid with the life the mana abilities leave (CR 601.2g–h,
//! 119.4): some cost life (Mana Confluence), deal damage or gain life (Pristine Talisman).
//! Glacial Chasm prevents that damage, Furnace of Rath doubles it, Ashiok, Wicked Manipulator
//! exiles cards rather than let life be paid, and K'rrik, Son of Yawgmoth has {B} paid with
//! life.
//!
//! On an eighth of the boards a triggered mana ability adds mana as a permanent is tapped for
//! mana (CR 605.1b, 605.4a): a permanent's (Mana Flare), a plane's (Eloren Wilds) or a delayed
//! one (High Tide). That mana isn't the permanent's own: it's not snow mana, and may be spent on
//! anything (CR 106.3, 106.6).
//!
//! The halves of hybrid and Phyrexian symbols are announced before the total is determined
//! (CR 601.2b, 601.2f), so {2/W} announced as {2} is generic mana, which reductions reduce.
//!
//! * Whenever the search finds a payment, the spell must be among the player's legal
//!   actions, the values offered for its X must reach the one paid for, and casting it must
//!   succeed, with that X and with every choice left to its default.
//! * Every payment the engine makes must be legal: the sources it activated must be able
//!   to make the mana that was spent plus what's left in the pool, and the mana spent (with
//!   its snow status and restrictions) and the life paid must pay the cost.

use crate::ability::*;
use crate::card::CardDef;
use crate::decision::{Action, Decision};
use crate::mana::ManaType;
use crate::object::*;
use crate::testing::{DecisionKind, TestGame, P0, P1};
use crate::types::*;
use rand::seq::SliceRandom;
use rand::{Rng, SeedableRng};
use rand_chacha::ChaCha8Rng;
use std::sync::Arc;

/// A restriction on spending a unit of mana (from the source's Oracle text).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Spend {
    Any,
    /// "Spend this mana only to cast a creature spell." (Ancient Ziggurat)
    CreatureSpell,
    /// "Spend this mana only to cast a multicolored spell." (Pillar of the Paruns)
    MulticoloredSpell,
    /// "Spend this mana only to cast artifact spells." (Mishra's Workshop)
    ArtifactSpell,
}

/// One unit of mana: its type, whether a snow source made it, and its restriction.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Unit {
    ty: ManaType,
    snow: bool,
    spend: Spend,
}

/// One way to activate a source: the mana it adds, the damage it deals to its controller
/// and the life it gains them as it does, and the life it costs.
#[derive(Clone, Debug, Default)]
struct Option_ {
    units: Vec<Unit>,
    damage: u32,
    gains: u32,
    costs: u32,
}

/// A source of mana, modeled from its Oracle text.
struct Model {
    card: &'static str,
    /// The token to create instead of a card.
    token: bool,
    options: Vec<Option_>,
}

const COLORS: [ManaType; 5] = [
    ManaType::W,
    ManaType::U,
    ManaType::B,
    ManaType::R,
    ManaType::G,
];

fn unit(ty: ManaType) -> Unit {
    Unit {
        ty,
        snow: false,
        spend: Spend::Any,
    }
}

fn one(ty: ManaType) -> Option_ {
    Option_ {
        units: vec![unit(ty)],
        ..Default::default()
    }
}

fn any_color(spend: Spend) -> Vec<Option_> {
    COLORS
        .iter()
        .map(|c| Option_ {
            units: vec![Unit {
                ty: *c,
                snow: false,
                spend,
            }],
            ..Default::default()
        })
        .collect()
}

/// The sources boards are made of, with their models.
fn catalog() -> Vec<Model> {
    use ManaType::*;
    let basic = |card, ty| Model {
        card,
        token: false,
        options: vec![one(ty)],
    };
    let snow = |card, ty| Model {
        card,
        token: false,
        options: vec![Option_ {
            units: vec![Unit {
                ty,
                snow: true,
                spend: Spend::Any,
            }],
            ..Default::default()
        }],
    };
    let pain = |card, a, b| Model {
        card,
        token: false,
        options: vec![
            one(C),
            Option_ {
                damage: 1,
                ..one(a)
            },
            Option_ {
                damage: 1,
                ..one(b)
            },
        ],
    };
    vec![
        basic("Plains", W),
        basic("Island", U),
        basic("Swamp", B),
        basic("Mountain", R),
        basic("Forest", G),
        basic("Wastes", C),
        snow("Snow-Covered Forest", G),
        snow("Snow-Covered Island", U),
        snow("Snow-Covered Swamp", B),
        Model {
            card: "Taiga",
            token: false,
            options: vec![one(R), one(G)],
        },
        Model {
            card: "Underground Sea",
            token: false,
            options: vec![one(U), one(B)],
        },
        pain("Karplusan Forest", R, G),
        pain("Underground River", U, B),
        // "Whenever City of Brass becomes tapped, it deals 1 damage to you": a triggered
        // ability, which doesn't resolve during the payment.
        Model {
            card: "City of Brass",
            token: false,
            options: any_color(Spend::Any),
        },
        basic("Llanowar Elves", G),
        Model {
            card: "Birds of Paradise",
            token: false,
            options: any_color(Spend::Any),
        },
        Model {
            card: "Treasure",
            token: true,
            options: any_color(Spend::Any),
        },
        Model {
            card: "Ancient Ziggurat",
            token: false,
            options: any_color(Spend::CreatureSpell),
        },
        Model {
            card: "Pillar of the Paruns",
            token: false,
            options: any_color(Spend::MulticoloredSpell),
        },
        Model {
            card: "Sol Ring",
            token: false,
            options: vec![Option_ {
                units: vec![unit(C), unit(C)],
                ..Default::default()
            }],
        },
        Model {
            card: "Mishra's Workshop",
            token: false,
            options: vec![Option_ {
                units: vec![
                    Unit {
                        ty: C,
                        snow: false,
                        spend: Spend::ArtifactSpell,
                    };
                    3
                ],
                ..Default::default()
            }],
        },
        // The rest are only on boards with a cost that takes life ([`LIFE_SOURCES`]).
        // "{T}, Pay 1 life: Add one mana of any color."
        Model {
            card: "Mana Confluence",
            token: false,
            options: COLORS
                .iter()
                .map(|t| Option_ {
                    costs: 1,
                    ..one(*t)
                })
                .collect(),
        },
        // "{T}: Add {C}. You gain 1 life."
        Model {
            card: "Pristine Talisman",
            token: false,
            options: vec![Option_ { gains: 1, ..one(C) }],
        },
    ]
}

/// How many of the [`catalog`]'s last sources are about life.
const LIFE_SOURCES: usize = 2;

/// A mana symbol of the cost, as the oracle sees it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Sym {
    Colored(ManaType),
    Generic(u32),
    Hybrid(ManaType, ManaType),
    /// {2/W}
    TwoHybrid(ManaType),
    /// {W/P}
    Phyrexian(ManaType),
    Snow,
    X,
}

fn letter(t: ManaType) -> char {
    match t {
        ManaType::W => 'W',
        ManaType::U => 'U',
        ManaType::B => 'B',
        ManaType::R => 'R',
        ManaType::G => 'G',
        ManaType::C => 'C',
    }
}

fn sym_text(s: Sym) -> String {
    match s {
        Sym::Colored(t) => format!("{{{}}}", letter(t)),
        Sym::Generic(n) => format!("{{{n}}}"),
        Sym::Hybrid(a, b) => format!("{{{}/{}}}", letter(a), letter(b)),
        Sym::TwoHybrid(c) => format!("{{2/{}}}", letter(c)),
        Sym::Phyrexian(c) => format!("{{{}/P}}", letter(c)),
        Sym::Snow => "{S}".into(),
        Sym::X => "{X}".into(),
    }
}

/// What the spell is, for spending restrictions.
#[derive(Clone, Copy, Debug)]
struct SpellKind {
    creature: bool,
    artifact: bool,
    multicolored: bool,
}

fn may_spend(u: &Unit, c: &Case) -> bool {
    let spell = c.subject != Subject::Ability;
    match u.spend {
        Spend::Any => true,
        Spend::CreatureSpell => spell && c.kind.creature,
        Spend::MulticoloredSpell => spell && c.kind.multicolored,
        Spend::ArtifactSpell => spell && c.kind.artifact,
    }
}

/// Something on the board (or on the card) that changes the cost or how mana is spent.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Modifier {
    /// "Spells cost {1} less to cast."
    HelmOfAwakening,
    /// "Artifact spells you cast cost {1} less to cast."
    EtheriumSculptor,
    /// "Activated abilities of creatures you control cost {2} less to activate. This effect
    /// can't reduce the mana in that cost to less than one mana."
    TrainingGrounds,
    /// "... each spell that would cost less than three mana to cast costs three mana to
    /// cast."
    Trinisphere,
    /// "You may pay {W}{U}{B}{R}{G} rather than pay the mana cost for spells you cast."
    FistOfSuns,
    /// "You may spend mana as though it were mana of any color." (tapped, so that it makes
    /// no mana itself)
    ChromaticOrrery,
    /// "You may spend white mana as though it were red mana."
    SunglassesOfUrza,
    /// "You can spend mana of any type to cast creature spells."
    VizierOfTheMenagerie,
    /// "Prevent all damage that would be dealt to you."
    GlacialChasm,
    /// "If a source would deal damage to a permanent or player, it deals double that damage
    /// to that permanent or player instead."
    FurnaceOfRath,
    /// "If you would pay life while your library has at least that many cards in it, exile
    /// that many cards from the top of your library instead."
    Ashiok,
    /// "For each {B} in a cost, you may pay 2 life rather than pay that mana."
    Krrik,
}

const MODIFIERS: [(Modifier, &str); 8] = [
    (Modifier::HelmOfAwakening, "Helm of Awakening"),
    (Modifier::EtheriumSculptor, "Etherium Sculptor"),
    (Modifier::TrainingGrounds, "Training Grounds"),
    (Modifier::Trinisphere, "Trinisphere"),
    (Modifier::FistOfSuns, "Fist of Suns"),
    (Modifier::ChromaticOrrery, "Chromatic Orrery"),
    (Modifier::SunglassesOfUrza, "Sunglasses of Urza"),
    (Modifier::VizierOfTheMenagerie, "Vizier of the Menagerie"),
];

/// Those about the life lost or paid, for boards with a cost that takes life.
const LIFE_MODIFIERS: [(Modifier, &str); 4] = [
    (Modifier::GlacialChasm, "Glacial Chasm"),
    (Modifier::FurnaceOfRath, "Furnace of Rath"),
    (Modifier::Ashiok, "Ashiok, Wicked Manipulator"),
    (Modifier::Krrik, "K'rrik, Son of Yawgmoth"),
];

fn modifier_name(m: Modifier) -> &'static str {
    MODIFIERS
        .iter()
        .chain(&LIFE_MODIFIERS)
        .find(|(x, _)| *x == m)
        .map(|(_, n)| *n)
        .unwrap_or("?")
}

/// What adds mana as a permanent is tapped for mana. (Every source of the [`catalog`] has {T} in
/// the cost of its mana abilities, CR 106.12.)
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Added {
    /// "Until end of turn, whenever a player taps an Island for mana, that player adds an
    /// additional {U}.", resolved before.
    HighTide,
    /// "Whenever a player taps a land for mana, that player adds one mana of any type that land
    /// produced."
    ManaFlare,
    /// "Whenever a player taps a permanent for mana, that player adds one mana of any type that
    /// permanent produced."
    ElorenWilds,
}

const ADDED: [(Added, &str); 3] = [
    (Added::HighTide, "High Tide"),
    (Added::ManaFlare, "Mana Flare"),
    (Added::ElorenWilds, "Eloren Wilds"),
];

/// What is being paid for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Subject {
    /// A spell cast for its mana cost.
    Spell,
    /// A spell cast for the alternative cost its own text gives it.
    OwnAlternative,
    /// A spell cast for Fist of Suns's alternative cost.
    FistOfSuns,
    /// An activated ability of a creature.
    Ability,
}

/// A total cost locked in (CR 601.2f): the mana, each symbol one mana of a type, one of
/// two types, snow or any mana, and the life for the Phyrexian symbols announced as life (or
/// for {B}, with K'rrik).
#[derive(Clone, Debug, PartialEq, Eq)]
struct Total {
    mana: Vec<Sym>,
    life: u32,
    /// It includes a mana payment. It still does with its {B} paid with life: K'rrik "doesn't
    /// modify or reduce costs you pay" (his ruling of 2019-08-23), while a Phyrexian symbol
    /// announced as life is none.
    with_mana: bool,
}

/// The total costs the player can choose between by announcing how hybrid and Phyrexian
/// symbols will be paid (CR 601.2b), with the case's reductions applied (CR 601.2f).
fn totals(c: &Case) -> Vec<Total> {
    let has = |m| c.modifiers.contains(&m);
    let ability = c.subject == Subject::Ability;
    let mut announced: Vec<(Vec<Sym>, u32, u32)> = vec![(vec![], 0, 0)];
    let x = c.x_paid();
    for s in c.base_cost() {
        // Each symbol: the typed mana, the generic mana and the life it can be announced
        // as.
        let ways: Vec<(Option<Sym>, u32, u32)> = match s {
            Sym::Generic(n) => vec![(None, n, 0)],
            Sym::X => vec![(None, x, 0)],
            Sym::TwoHybrid(t) => vec![(Some(Sym::Colored(t)), 0, 0), (None, 2, 0)],
            Sym::Phyrexian(t) => vec![(Some(Sym::Colored(t)), 0, 0), (None, 0, 2)],
            s @ (Sym::Colored(_) | Sym::Hybrid(..) | Sym::Snow) => vec![(Some(s), 0, 0)],
        };
        announced = announced
            .iter()
            .flat_map(|(mana, generic, life)| {
                ways.iter().map(move |(m, g, l)| {
                    let mut mana = mana.clone();
                    mana.extend(*m);
                    (mana, generic + g, life + l)
                })
            })
            .collect();
    }
    let mut out: Vec<Total> = Vec::new();
    for (mut mana, mut generic, life) in announced {
        let typed = mana.len() as u32;
        if ability {
            if has(Modifier::TrainingGrounds) {
                let floor = if typed == 0 { generic.min(1) } else { 0 };
                generic = generic.saturating_sub(2).max(floor);
            }
        } else {
            if has(Modifier::HelmOfAwakening) {
                generic = generic.saturating_sub(1);
            }
            if has(Modifier::EtheriumSculptor) && c.kind.artifact {
                generic = generic.saturating_sub(1);
            }
            if has(Modifier::Trinisphere) {
                generic = generic.max(3u32.saturating_sub(typed));
            }
        }
        mana.extend((0..generic).map(|_| Sym::Generic(1)));
        let mut ways = vec![Total {
            mana: vec![],
            life,
            with_mana: !mana.is_empty(),
        }];
        for s in mana {
            let black = s == Sym::Colored(ManaType::B)
                || matches!(s, Sym::Hybrid(a, b) if a == ManaType::B || b == ManaType::B);
            let with_life = ways.clone();
            for t in &mut ways {
                t.mana.push(s);
            }
            if black && has(Modifier::Krrik) {
                ways.extend(with_life.into_iter().map(|mut t| {
                    t.life += 2;
                    t
                }));
            }
        }
        for t in ways {
            if !out.contains(&t) {
                out.push(t);
            }
        }
    }
    out
}

/// Whether the unit can be spent for mana of type `t` (CR 106.4, 609.4b).
fn spends_as(c: &Case, u: &Unit, t: ManaType) -> bool {
    u.ty == t
        || c.modifiers.iter().any(|m| match m {
            Modifier::ChromaticOrrery => t != ManaType::C,
            Modifier::SunglassesOfUrza => u.ty == ManaType::W && t == ManaType::R,
            Modifier::VizierOfTheMenagerie => c.subject != Subject::Ability && c.kind.creature,
            _ => false,
        })
}

/// Whether some of the `units`, one for each symbol, pay the mana of a total cost. Brute
/// force over assignments.
fn pays(c: &Case, units: &[Unit], mana: &[Sym]) -> bool {
    fn go(c: &Case, units: &[Unit], used: &mut Vec<bool>, mana: &[Sym]) -> bool {
        let Some((s, rest)) = mana.split_first() else {
            return true;
        };
        for j in 0..units.len() {
            let u = &units[j];
            let fits = match *s {
                Sym::Colored(t) => spends_as(c, u, t),
                Sym::Hybrid(a, b) => spends_as(c, u, a) || spends_as(c, u, b),
                Sym::Snow => u.snow,
                _ => true,
            };
            if fits && !used[j] {
                used[j] = true;
                let ok = go(c, units, used, rest);
                used[j] = false;
                if ok {
                    return true;
                }
            }
        }
        false
    }
    let usable: Vec<Unit> = units.iter().copied().filter(|u| may_spend(u, c)).collect();
    usable.len() >= mana.len() && go(c, &usable, &mut vec![false; usable.len()], mana)
}

/// One generated case.
#[derive(Clone, Debug)]
pub struct Case {
    pub seed: u64,
    sources: Vec<usize>,
    pool: Vec<ManaType>,
    cost: Vec<Sym>,
    x: u32,
    kind: SpellKind,
    life: i32,
    modifiers: Vec<Modifier>,
    subject: Subject,
    /// The alternative cost the card's own text gives it, with [`Subject::OwnAlternative`].
    alternative: Vec<Sym>,
    /// The life that's another part of the cost ("pay N life"), or 0.
    life_cost: u32,
    added: Option<Added>,
}

impl Case {
    /// What activating the source once can do here: what its own abilities do, and the mana added
    /// as it's tapped for mana.
    fn options(&self, m: &Model) -> Vec<Option_> {
        let land = ![
            "Llanowar Elves",
            "Birds of Paradise",
            "Treasure",
            "Sol Ring",
            "Pristine Talisman",
        ]
        .contains(&m.card);
        let island = ["Island", "Snow-Covered Island", "Underground Sea"].contains(&m.card);
        let mut options = m.options.clone();
        for o in &mut options {
            // (Each option's mana is all of one type.)
            let its_type = o.units[0].ty;
            let more = match self.added {
                Some(Added::HighTide) => island.then_some(ManaType::U),
                Some(Added::ManaFlare) => land.then_some(its_type),
                Some(Added::ElorenWilds) => Some(its_type),
                None => None,
            };
            o.units.extend(more.map(unit));
        }
        options
    }

    fn has(&self, m: Modifier) -> bool {
        self.modifiers.contains(&m)
    }

    /// The cost being paid before anything changes it: the mana cost, the alternative cost
    /// or the activation cost.
    fn base_cost(&self) -> Vec<Sym> {
        match self.subject {
            Subject::Spell | Subject::Ability => self.cost.clone(),
            Subject::OwnAlternative => self.alternative.clone(),
            Subject::FistOfSuns => COLORS.iter().map(|t| Sym::Colored(*t)).collect(),
        }
    }

    /// The value of X: 0 if the cost being paid doesn't include it (CR 107.3b).
    fn x_paid(&self) -> u32 {
        if self.base_cost().contains(&Sym::X) {
            self.x
        } else {
            0
        }
    }

    pub fn describe(&self) -> String {
        let cat = catalog();
        let names: Vec<&str> = self.sources.iter().map(|i| cat[*i].card).collect();
        format!(
            "board [{}], pool [{}], life {}, a {}{}{} {} costing {} with X={}{}{}",
            names.join(", "),
            self.pool.iter().map(|t| letter(*t)).collect::<String>(),
            self.life,
            if self.kind.creature { "creature " } else { "" },
            if self.kind.artifact { "artifact " } else { "" },
            if self.kind.multicolored {
                "(multicolored)"
            } else {
                ""
            },
            if self.subject == Subject::Ability {
                "ability of a creature"
            } else {
                "spell"
            },
            self.cost.iter().map(|s| sym_text(*s)).collect::<String>(),
            self.x,
            match self.subject {
                Subject::OwnAlternative => format!(
                    ", cast for its alternative cost {}",
                    self.alternative
                        .iter()
                        .map(|s| sym_text(*s))
                        .collect::<String>()
                ),
                Subject::FistOfSuns => ", cast for Fist of Suns's cost".into(),
                _ => String::new(),
            } + &match self.life_cost {
                0 => String::new(),
                n => format!(", and {n} life"),
            },
            if self.modifiers.is_empty() {
                String::new()
            } else {
                format!(
                    ", with {}",
                    self.modifiers
                        .iter()
                        .map(|m| modifier_name(*m))
                        .collect::<Vec<_>>()
                        .join(" and ")
                )
            } + &match ADDED.iter().find(|(a, _)| Some(*a) == self.added) {
                Some((_, name)) => format!(", and {name}'s mana"),
                None => String::new(),
            }
        )
    }
}

/// A random cost of one to four symbols, with its generic mana in one symbol.
fn random_cost(rng: &mut ChaCha8Rng) -> Vec<Sym> {
    use ManaType::C;
    let mut cost = Vec::new();
    let n_syms = rng.gen_range(1..=4);
    for _ in 0..n_syms {
        let c = *COLORS.choose(rng).unwrap();
        let d = *COLORS.choose(rng).unwrap();
        let s = match rng.gen_range(0..10) {
            0 | 1 => Sym::Colored(c),
            2 => Sym::Colored(C),
            3 => Sym::Generic(rng.gen_range(1..=2)),
            4 if c != d => Sym::Hybrid(c, d),
            5 => Sym::TwoHybrid(c),
            6 => Sym::Phyrexian(c),
            7 => Sym::Snow,
            8 if !cost.contains(&Sym::X) => Sym::X,
            _ => Sym::Colored(c),
        };
        cost.push(s);
    }
    // Generic mana first, as costs are written (CR 107.4: the order doesn't matter to the
    // payment).
    cost.sort_by_key(|s| match s {
        Sym::X => 0,
        Sym::Generic(_) => 1,
        _ => 2,
    });
    // Merge generic symbols.
    let total: u32 = cost
        .iter()
        .map(|s| if let Sym::Generic(n) = s { *n } else { 0 })
        .sum();
    cost.retain(|s| !matches!(s, Sym::Generic(_)));
    if total > 0 {
        let at = cost.iter().position(|s| *s != Sym::X).unwrap_or(cost.len());
        cost.insert(at, Sym::Generic(total));
    }
    cost
}

/// The random case of `seed`.
pub fn case(seed: u64) -> Case {
    use ManaType::*;
    let mut rng = ChaCha8Rng::seed_from_u64(seed ^ 0x9a7_3e47);
    let cat = catalog();
    let n_sources = rng.gen_range(0..=5);
    let first_life_source = cat.len() - LIFE_SOURCES;
    let mut sources: Vec<usize> = (0..n_sources)
        .map(|_| rng.gen_range(0..first_life_source))
        .collect();
    let pool: Vec<ManaType> = if rng.gen_bool(0.2) {
        (0..rng.gen_range(1..=2))
            .map(|_| *[W, U, B, R, G, C].choose(&mut rng).unwrap())
            .collect()
    } else {
        vec![]
    };
    let cost = random_cost(&mut rng);
    let x = if cost.contains(&Sym::X) {
        rng.gen_range(0..=2)
    } else {
        0
    };
    let mut colors = std::collections::BTreeSet::new();
    for s in &cost {
        match s {
            Sym::Colored(t) if *t != C => {
                colors.insert(letter(*t));
            }
            Sym::Hybrid(a, b) => {
                colors.insert(letter(*a));
                colors.insert(letter(*b));
            }
            Sym::TwoHybrid(t) | Sym::Phyrexian(t) => {
                colors.insert(letter(*t));
            }
            _ => {}
        }
    }
    let kind = SpellKind {
        creature: rng.gen_bool(0.5),
        artifact: rng.gen_bool(0.3),
        multicolored: colors.len() >= 2,
    };
    let mut life = *[1, 2, 3, 4, 20].choose(&mut rng).unwrap();
    // Half the boards: one or two things changing the cost or how mana may be spent.
    let mut modifiers = Vec::new();
    let mut subject = Subject::Spell;
    let mut alternative = Vec::new();
    let mut kind = kind;
    if rng.gen_bool(0.5) {
        let mut all: Vec<Modifier> = MODIFIERS.iter().map(|(m, _)| *m).collect();
        all.shuffle(&mut rng);
        all.truncate(rng.gen_range(1..=2));
        modifiers = all;
        subject = if modifiers.contains(&Modifier::TrainingGrounds) || rng.gen_bool(0.1) {
            Subject::Ability
        } else if modifiers.contains(&Modifier::FistOfSuns) && rng.gen_bool(0.7) {
            Subject::FistOfSuns
        } else if rng.gen_bool(0.35) {
            alternative = random_cost(&mut rng);
            Subject::OwnAlternative
        } else {
            Subject::Spell
        };
        // The modifiers that care what the spell is mostly meet one they apply to.
        kind.artifact |= modifiers.contains(&Modifier::EtheriumSculptor) && rng.gen_bool(0.7);
        kind.creature |= modifiers.contains(&Modifier::VizierOfTheMenagerie) && rng.gen_bool(0.7);
    }
    let x = if x == 0 && alternative.contains(&Sym::X) {
        rng.gen_range(0..=2)
    } else {
        x
    };
    // A quarter: life as part of the cost, with sources and effects that care about life.
    let mut life_cost = 0;
    if rng.gen_bool(0.25) {
        life_cost = rng.gen_range(1..=3);
        life = rng.gen_range(1..=6);
        sources.truncate(3);
        let more = rng.gen_range(0..=2);
        sources.extend((0..more).map(|_| rng.gen_range(first_life_source..cat.len())));
        if rng.gen_bool(0.4) {
            modifiers.push(LIFE_MODIFIERS.choose(&mut rng).unwrap().0);
        }
    }
    // An eighth: more mana as permanents are tapped for it.
    let added = rng
        .gen_bool(0.125)
        .then(|| ADDED.choose(&mut rng).unwrap().0);
    if added.is_some() {
        sources.truncate(4);
    }
    Case {
        seed,
        sources,
        pool,
        cost,
        x,
        kind,
        life,
        modifiers,
        subject,
        alternative,
        life_cost,
        added,
    }
}

/// What the activations chosen for the sources do to the player's life between them.
#[derive(Clone, Copy, Default)]
struct LifeSum {
    damage: u32,
    gains: u32,
    costs: u32,
    /// Any source is activated.
    any: bool,
}

impl LifeSum {
    fn with(mut self, o: &Option_, c: &Case) -> LifeSum {
        self.damage += if c.has(Modifier::GlacialChasm) {
            0
        } else if c.has(Modifier::FurnaceOfRath) {
            2 * o.damage
        } else {
            o.damage
        };
        self.gains += o.gains;
        self.costs += o.costs;
        self.any = true;
        self
    }

    /// Whether the player may activate the sources as they pay `t`: only if the total cost
    /// includes a mana payment (CR 601.2g).
    fn may_be_with(self, t: &Total) -> bool {
        !self.any || t.with_mana
    }

    /// The life left of `life` with the abilities activated in the best order (those that
    /// gain life, those that cost life, those that deal damage), or `None` if there isn't
    /// enough for what they cost (CR 119.4).
    fn left(self, c: &Case, life: u32) -> Option<u32> {
        let most = life + self.gains;
        let left = if c.has(Modifier::Ashiok) {
            // Each payment is replaced, so the same life is there for the next.
            (self.costs.min(1) <= most).then_some(most)?
        } else {
            most.checked_sub(self.costs)?
        };
        Some(left.saturating_sub(self.damage))
    }
}

/// Whether the oracle finds a payment for a case.
#[derive(Clone, Copy, Debug, Default)]
struct Payable {
    /// It finds one that the engine must find too.
    must: bool,
    /// It finds one, though perhaps only one that the engine needn't find:
    ///
    /// * with Ashiok, one for which the player has the life of each payment but not of all
    ///   together: the rules don't say whether life paid for several symbols and parts of a
    ///   cost is one payment;
    /// * one that pays only life and needs what mana abilities gain (CR 601.2g: then none can be
    ///   activated meanwhile). The player can activate those before they begin.
    may: bool,
}

fn oracle(c: &Case) -> Payable {
    let cat = catalog();
    let sources: Vec<Vec<Option_>> = c.sources.iter().map(|i| c.options(&cat[*i])).collect();
    let pool: Vec<Unit> = c.pool.iter().map(|t| unit(*t)).collect();
    let totals = totals(c);
    // Each source: not activated, or one of its options.
    fn rec(
        sources: &[Vec<Option_>],
        i: usize,
        units: &mut Vec<Unit>,
        sum: LifeSum,
        c: &Case,
        totals: &[Total],
        found: &mut Payable,
    ) {
        if i == sources.len() {
            let life = c.life.max(0) as u32;
            let Some(left) = sum.left(c, life) else {
                return;
            };
            for t in totals {
                let all = t.life + c.life_cost;
                let needed = if c.has(Modifier::Ashiok) {
                    c.life_cost.max(t.life.min(2))
                } else {
                    all
                };
                if needed <= left && pays(c, units, &t.mana) {
                    found.may = true;
                    found.must |= all <= left && sum.may_be_with(t);
                }
            }
            return;
        }
        rec(sources, i + 1, units, sum, c, totals, found);
        for o in &sources[i] {
            if found.must {
                return;
            }
            let n = units.len();
            units.extend(o.units.iter().copied());
            rec(sources, i + 1, units, sum.with(o, c), c, totals, found);
            units.truncate(n);
        }
    }
    let mut units = pool;
    let mut found = Payable::default();
    let none = LifeSum::default();
    rec(&sources, 0, &mut units, none, c, &totals, &mut found);
    found
}

/// What checking a case found.
#[derive(Clone, Debug, Default)]
pub struct Outcome {
    /// The oracle found a payment.
    pub payable: bool,
    /// The engine cast the spell.
    pub cast: bool,
    /// The spell was among the legal actions.
    pub listed: bool,
}

fn mana_cost(cost: &[Sym]) -> crate::mana::ManaCost {
    let text: String = cost.iter().map(|s| sym_text(*s)).collect();
    crate::mana::ManaCost::parse(&text).expect("a mana cost")
}

/// The spell of the case, or the creature whose ability is activated.
fn subject_def(c: &Case) -> CardDef {
    let ability = c.subject == Subject::Ability;
    let mut types = CardTypeSet::default();
    if c.kind.creature || ability {
        types.insert(CardType::Creature);
    }
    if c.kind.artifact {
        types.insert(CardType::Artifact);
    }
    if !c.kind.creature && !c.kind.artifact && !ability {
        types.insert(CardType::Sorcery);
    }
    let creature = types.contains(CardType::Creature);
    let cost = mana_cost(&c.cost);
    let life = Value::Const(c.life_cost as i32);
    let with_life = |cost: Cost| match c.life_cost {
        0 => cost,
        _ => cost.with(CostPart::PayLife(life.clone())),
    };
    let change = |change, text| {
        let of_this = StaticEffect::CostModifier(CostModifier {
            applies_to: CostTarget::ThisSpell,
            change,
            who: PlayerRel::You,
        });
        AbilityDef::new(AbilityKind::Static(StaticAbility::new(of_this)), text)
    };
    let mut abilities = vec![];
    if ability {
        abilities.push(AbilityDef::new(
            AbilityKind::Activated(ActivatedAbility::new(
                with_life(Cost::mana(cost.clone())),
                Body::effect(Effect::GainLife {
                    who: PlayerRef::You,
                    n: Value::Const(1),
                }),
            )),
            "{cost}: You gain 1 life.",
        ));
    } else if c.life_cost > 0 {
        abilities.push(change(
            CostChange::AdditionalCost(with_life(Cost::free())),
            "As an additional cost to cast this spell, pay [N] life.",
        ));
    }
    if c.subject == Subject::OwnAlternative {
        abilities.push(change(
            CostChange::AlternativeCost(Cost::mana(mana_cost(&c.alternative))),
            "You may pay [cost] rather than pay this spell's mana cost.",
        ));
    }
    CardDef::custom(Characteristics {
        name: "Payment Test".into(),
        colors: if ability {
            Default::default()
        } else {
            cost.colors()
        },
        mana_cost: (!ability).then_some(cost),
        card_types: types,
        power: creature.then_some(1),
        toughness: creature.then_some(1),
        abilities,
        rules_text: Arc::from(""),
        ..Default::default()
    })
}

/// Checks the case of `seed`: `Err` describes a violation.
pub fn check(seed: u64) -> Result<Outcome, String> {
    let c = case(seed);
    let fail = |what: String| Err(format!("{what}: {} (seed {seed})", c.describe()));
    let cat = catalog();
    let mut t = TestGame::new(2);
    t.g.logging = false;
    match c.added {
        Some(Added::HighTide) => {
            let tide = t.hand(P0, "High Tide");
            t.g.players[0].mana_pool.add_type(ManaType::U, 1);
            t.cast(P0, tide).go();
            t.resolve_all();
        }
        Some(Added::ManaFlare) => {
            t.battlefield(P1, "Mana Flare");
        }
        Some(Added::ElorenWilds) => {
            t.command(P0, "Eloren Wilds");
        }
        None => {}
    }
    t.g.players[0].life = c.life;
    let mut source_ids: Vec<(ObjectId, usize)> = Vec::new();
    for i in &c.sources {
        let m = &cat[*i];
        let id = if m.token {
            let before = t.g.objects.len();
            let mut ctx = crate::eval::Ctx::new(None, P0);
            t.g.exec(
                &Effect::CreateToken {
                    spec: crate::tokens::predefined(m.card).expect("a predefined token"),
                    count: Value::Const(1),
                    controller: PlayerRef::You,
                    tapped: false,
                    attacking: false,
                },
                &mut ctx,
            );
            let Some(id) =
                t.g.battlefield
                    .iter()
                    .copied()
                    .find(|id| id.0 as usize >= before)
            else {
                return fail("couldn't create the token".into());
            };
            t.g.objects[id.0 as usize].summoning_sick = false;
            id
        } else {
            t.battlefield(P0, m.card)
        };
        source_ids.push((id, *i));
    }
    for ty in &c.pool {
        t.g.players[0].mana_pool.add_type(*ty, 1);
    }
    t.g.recompute();
    for m in &c.modifiers {
        let id = t.battlefield(P0, modifier_name(*m));
        if *m == Modifier::ChromaticOrrery {
            t.g.objects[id.0 as usize].tapped = true;
        }
    }
    let ability = c.subject == Subject::Ability;
    let zone = if ability {
        Zone::Battlefield
    } else {
        Zone::Hand(P0)
    };
    let card = t.custom(P0, subject_def(&c), zone);
    t.g.recompute();
    // How the spell is cast: for its mana cost, or the way of casting it for the
    // alternative cost.
    let method = match c.subject {
        Subject::Spell | Subject::Ability => CastMethod::Normal,
        Subject::OwnAlternative | Subject::FistOfSuns => {
            match t
                .g
                .cast_options(P0, card)
                .iter()
                .find(|o| o.alt_cost.is_some())
            {
                Some(o) => o.method.clone(),
                None => return fail("there's no way to cast it for the alternative cost".into()),
            }
        }
    };
    let found = oracle(&c);
    let payable = found.must;
    let action = t.g.legal_actions(P0).into_iter().find(|a| match a {
        Action::Cast { card: x, method: m } => !ability && *x == card && *m == method,
        Action::Activate { source, .. } => ability && *source == card,
        _ => false,
    });
    let listed = action.is_some();
    let tapped_before: Vec<bool> = source_ids
        .iter()
        .map(|(id, _)| t.g.obj(*id).tapped)
        .collect();
    let life_before = t.g.player(P0).life;
    let library_before = t.g.player(P0).library.len();
    let mut by_default = crate::mana_abilities::looking_ahead(&t.g);
    by_default.special.tried_out = false;
    t.answer(
        P0,
        DecisionKind::X,
        crate::decision::Answer::Number(c.x as i64),
    );
    let r = if ability {
        t.activate(P0, card, 0, &[]).map(|id| id.unwrap_or(card))
    } else {
        t.cast(P0, card).method(method).try_go()
    };
    let mut out = Outcome {
        payable,
        cast: r.is_ok(),
        listed,
    };
    // Whatever X the payment is for: the player may announce it (CR 601.2b).
    if payable && !listed {
        return fail("the oracle finds a payment but it isn't a legal action".into());
    }
    // It goes through with every choice left to its default too, the X included, which is one
    // that can be paid (register `default-numbers`).
    if let Some(action) = action.filter(|_| payable) {
        if let Err(e) = by_default.perform_action(P0, action) {
            return fail(format!(
                "the oracle finds a payment but the default choices fail ({e:?})"
            ));
        }
    }
    // The values of X offered reach every one that can be paid.
    if payable && c.x_paid() > 0 {
        let offered = t.asked().into_iter().rev().find_map(|(_, d)| match d {
            Decision::ChooseX { max, .. } => Some(max),
            _ => None,
        });
        if offered.is_none_or(|max| max < c.x as i64) {
            return fail(format!(
                "the oracle finds a payment for an X above the greatest offered, {offered:?}"
            ));
        }
    }
    let spell = match r {
        Ok(s) => s,
        Err(e) => {
            if payable {
                return fail(format!(
                    "the oracle finds a payment but casting or activating it failed ({e:?})"
                ));
            }
            return Ok(out);
        }
    };
    if !found.may {
        return fail("the engine paid a cost the oracle can't pay".into());
    }
    // The payment must be legal: some activation of the sources it used makes the mana
    // spent plus what's left in the pool, and what was spent pays the cost.
    let si = t.g.obj(spell).stack.as_deref().cloned();
    let Some(si) = si else {
        return fail("it isn't on the stack".into());
    };
    let spent: Vec<ManaType> = si.cast.mana_spent.clone();
    let left: Vec<ManaType> = t.g.player(P0).mana_pool.mana.iter().map(|m| m.ty).collect();
    let used: Vec<usize> = source_ids
        .iter()
        .enumerate()
        .filter(|(k, (id, _))| {
            !t.g.is_live(*id)
                || t.g.obj(*id).zone != Zone::Battlefield
                || (t.g.obj(*id).tapped && !tapped_before[*k])
        })
        .map(|(_, (_, m))| *m)
        .collect();
    let life = LifeChange {
        lost: life_before - t.g.player(P0).life,
        exiled: library_before - t.g.player(P0).library.len(),
    };
    if !payment_is_legal(&c, &used, &spent, &left, life) {
        return fail(format!(
            "the engine's payment isn't legal: used [{}], spent {:?}, left in pool {:?}, {life:?}",
            used.iter()
                .map(|i| cat[*i].card)
                .collect::<Vec<_>>()
                .join(", "),
            spent,
            left
        ));
    }
    out.cast = true;
    Ok(out)
}

/// What a payment did to the player's life total, and the cards exiled from their library.
#[derive(Clone, Copy, Debug)]
struct LifeChange {
    lost: i32,
    exiled: usize,
}

impl LifeChange {
    /// Whether it's the change that activating the sources as `sum` says and paying `cost`
    /// life make.
    fn is_from(self, c: &Case, sum: LifeSum, cost: u32) -> bool {
        let paid = sum.costs + cost;
        let (paid, exiled) = if c.has(Modifier::Ashiok) {
            (0, paid)
        } else {
            (paid, 0)
        };
        self.lost == (paid + sum.damage) as i32 - sum.gains as i32 && self.exiled == exiled as usize
    }
}

/// Whether some activation of the `used` sources (each once) makes, with the starting
/// pool, exactly the mana `spent` plus the mana `left`, such that the spent units pay one
/// of the total costs, no more and no less, and those activations and the life that total
/// cost takes change the player's life as `life` says.
fn payment_is_legal(
    c: &Case,
    used: &[usize],
    spent: &[ManaType],
    left: &[ManaType],
    life: LifeChange,
) -> bool {
    let cat = catalog();
    let totals = totals(c);
    let mut want: Vec<ManaType> = spent.iter().chain(left).copied().collect();
    want.sort_by_key(|t| letter(*t));
    let sources: Vec<Vec<Option_>> = used.iter().map(|i| c.options(&cat[*i])).collect();
    fn rec(
        c: &Case,
        sources: &[Vec<Option_>],
        units: &mut Vec<Unit>,
        sum: LifeSum,
        f: &dyn Fn(&[Unit], LifeSum) -> bool,
    ) -> bool {
        let Some((options, rest)) = sources.split_first() else {
            return f(units, sum);
        };
        options.iter().any(|o| {
            let n = units.len();
            units.extend(o.units.iter().copied());
            let ok = rec(c, rest, units, sum.with(o, c), f);
            units.truncate(n);
            ok
        })
    }
    let check = |units: &[Unit], sum: LifeSum| -> bool {
        let mut have: Vec<ManaType> = units.iter().map(|u| u.ty).collect();
        have.sort_by_key(|t| letter(*t));
        if have != want {
            return false;
        }
        // Choose which units were spent: every subset with the spent types.
        let n = units.len();
        let mut spent_sorted: Vec<ManaType> = spent.to_vec();
        spent_sorted.sort_by_key(|t| letter(*t));
        (0u32..(1 << n)).any(|mask| {
            let sub: Vec<Unit> = (0..n)
                .filter(|j| mask & (1 << j) != 0)
                .map(|j| units[j])
                .collect();
            let mut tys: Vec<ManaType> = sub.iter().map(|u| u.ty).collect();
            tys.sort_by_key(|t| letter(*t));
            tys == spent_sorted
                && sub.len() == spent.len()
                && totals.iter().any(|t| {
                    sum.may_be_with(t)
                        && life.is_from(c, sum, t.life + c.life_cost)
                        && t.mana.len() == sub.len()
                        && pays(c, &sub, &t.mana)
                })
        })
    };
    let mut units: Vec<Unit> = c.pool.iter().map(|t| unit(*t)).collect();
    rec(c, &sources, &mut units, LifeSum::default(), &check)
}

/// Checks `n` cases from `seed` on: the number held, and the violations.
pub fn check_many(seed: u64, n: u64) -> (u64, u64, Vec<String>) {
    let mut held = 0;
    let mut payable = 0;
    let mut violations = Vec::new();
    for i in 0..n {
        let s = seed.wrapping_mul(1_000_003).wrapping_add(i);
        match std::panic::catch_unwind(|| check(s)) {
            Ok(Ok(o)) => {
                held += 1;
                payable += o.payable as u64;
            }
            Ok(Err(e)) => violations.push(e),
            Err(_) => violations.push(format!("panic: {} (seed {s})", case(s).describe())),
        }
    }
    (held, payable, violations)
}
