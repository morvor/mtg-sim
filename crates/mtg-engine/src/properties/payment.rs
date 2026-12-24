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
//! The halves of hybrid and Phyrexian symbols are announced before the total is determined
//! (CR 601.2b, 601.2f), so {2/W} announced as {2} is generic mana, which reductions reduce.
//!
//! * Whenever the search finds a payment, the spell must be among the player's legal
//!   actions and casting it must succeed.
//! * Every payment the engine makes must be legal: the sources it activated must be able
//!   to make the mana that was spent plus what's left in the pool, and the mana spent (with
//!   its snow status and restrictions) and the life paid must pay the cost.

use crate::ability::*;
use crate::card::CardDef;
use crate::decision::Action;
use crate::mana::ManaType;
use crate::object::*;
use crate::testing::{DecisionKind, TestGame, P0};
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

/// One way to activate a source: the mana it adds and the damage it deals to its
/// controller as it does.
#[derive(Clone, Debug)]
struct Option_ {
    units: Vec<Unit>,
    damage: u32,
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
        damage: 0,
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
            damage: 0,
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
            damage: 0,
        }],
    };
    let pain = |card, a, b| Model {
        card,
        token: false,
        options: vec![
            one(C),
            Option_ {
                units: vec![unit(a)],
                damage: 1,
            },
            Option_ {
                units: vec![unit(b)],
                damage: 1,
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
                damage: 0,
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
                damage: 0,
            }],
        },
    ]
}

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

fn modifier_name(m: Modifier) -> &'static str {
    MODIFIERS
        .iter()
        .find(|(x, _)| *x == m)
        .map(|(_, n)| *n)
        .unwrap_or("?")
}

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
/// two types, snow or any mana, and the life for the Phyrexian symbols announced as life.
#[derive(Clone, Debug, PartialEq, Eq)]
struct Total {
    mana: Vec<Sym>,
    life: u32,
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
        let t = Total { mana, life };
        if !out.contains(&t) {
            out.push(t);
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
}

impl Case {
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
    let sources: Vec<usize> = (0..n_sources)
        .map(|_| rng.gen_range(0..cat.len()))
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
    let life = *[1, 2, 3, 4, 20].choose(&mut rng).unwrap();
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
    }
}

/// Whether the oracle finds a payment for the case.
fn oracle(c: &Case) -> bool {
    let cat = catalog();
    let models: Vec<&Model> = c.sources.iter().map(|i| &cat[*i]).collect();
    let pool: Vec<Unit> = c.pool.iter().map(|t| unit(*t)).collect();
    let totals = totals(c);
    // Each source: not activated, or one of its options.
    fn rec(
        models: &[&Model],
        i: usize,
        units: &mut Vec<Unit>,
        damage: u32,
        c: &Case,
        totals: &[Total],
    ) -> bool {
        if i == models.len() {
            let life = (c.life.max(0) as u32).saturating_sub(damage);
            return totals
                .iter()
                .any(|t| t.life <= life && pays(c, units, &t.mana));
        }
        if rec(models, i + 1, units, damage, c, totals) {
            return true;
        }
        for o in &models[i].options {
            let n = units.len();
            units.extend(o.units.iter().copied());
            let ok = rec(models, i + 1, units, damage + o.damage, c, totals);
            units.truncate(n);
            if ok {
                return true;
            }
        }
        false
    }
    let mut units = pool;
    rec(&models, 0, &mut units, 0, c, &totals)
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
    let abilities = match c.subject {
        Subject::Ability => vec![AbilityDef::new(
            AbilityKind::Activated(ActivatedAbility::new(
                Cost::mana(cost.clone()),
                Body::effect(Effect::GainLife {
                    who: PlayerRef::You,
                    n: Value::Const(1),
                }),
            )),
            "{cost}: You gain 1 life.",
        )],
        Subject::OwnAlternative => vec![AbilityDef::new(
            AbilityKind::Static(StaticAbility::new(StaticEffect::CostModifier(
                CostModifier {
                    applies_to: CostTarget::ThisSpell,
                    change: CostChange::AlternativeCost(Cost::mana(mana_cost(&c.alternative))),
                    who: PlayerRel::You,
                },
            ))),
            "You may pay [cost] rather than pay this spell's mana cost.",
        )],
        _ => vec![],
    };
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
    let payable = oracle(&c);
    let listed = t.g.legal_actions(P0).iter().any(|a| match a {
        Action::Cast { card: x, method: m } => !ability && *x == card && *m == method,
        Action::Activate { source, .. } => ability && *source == card,
        _ => false,
    });
    let tapped_before: Vec<bool> = source_ids
        .iter()
        .map(|(id, _)| t.g.obj(*id).tapped)
        .collect();
    let life_before = t.g.player(P0).life;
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
    // With X = 0 only: whether it's listed doesn't depend on the X chosen later.
    if payable && !listed && c.x_paid() == 0 {
        return fail("the oracle finds a payment but it isn't a legal action".into());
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
    if !payable {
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
    let life_paid = (life_before - t.g.player(P0).life).max(0) as u32;
    let legal = payment_is_legal(&c, &used, &spent, &left, life_paid);
    if !legal {
        return fail(format!(
            "the engine's payment isn't legal: used [{}], spent {:?}, left in pool {:?}, life lost {life_paid}",
            used.iter().map(|i| cat[*i].card).collect::<Vec<_>>().join(", "),
            spent,
            left
        ));
    }
    out.cast = true;
    Ok(out)
}

/// Whether some activation of the `used` sources (each once) makes, with the starting
/// pool, exactly the mana `spent` plus the mana `left`, such that the spent units pay one
/// of the total costs, no more and no less, with the life lost beyond the sources' damage
/// paying its Phyrexian symbols.
fn payment_is_legal(
    c: &Case,
    used: &[usize],
    spent: &[ManaType],
    left: &[ManaType],
    life_lost: u32,
) -> bool {
    let cat = catalog();
    let totals = totals(c);
    let mut want: Vec<ManaType> = spent.iter().chain(left).copied().collect();
    want.sort_by_key(|t| letter(*t));
    fn rec(
        cat: &[Model],
        used: &[usize],
        i: usize,
        units: &mut Vec<Unit>,
        damage: u32,
        f: &dyn Fn(&[Unit], u32) -> bool,
    ) -> bool {
        if i == used.len() {
            return f(units, damage);
        }
        for o in &cat[used[i]].options {
            let n = units.len();
            units.extend(o.units.iter().copied());
            let ok = rec(cat, used, i + 1, units, damage + o.damage, f);
            units.truncate(n);
            if ok {
                return true;
            }
        }
        false
    }
    let check = |units: &[Unit], damage: u32| -> bool {
        let mut have: Vec<ManaType> = units.iter().map(|u| u.ty).collect();
        have.sort_by_key(|t| letter(*t));
        if have != want || life_lost < damage {
            return false;
        }
        let life = life_lost - damage;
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
                && totals
                    .iter()
                    .any(|t| t.life == life && t.mana.len() == sub.len() && pays(c, &sub, &t.mana))
        })
    };
    let mut units: Vec<Unit> = c.pool.iter().map(|t| unit(*t)).collect();
    rec(&cat, used, 0, &mut units, 0, &check)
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
