//! `merged-sweep`: every card of the pool played against merged and melded permanents (CR 713.8,
//! 731.3), to find where the engine treats the cards of one permanent differently.
//!
//! The permanent is made of "twins": creature cards alike in everything but their name. One card
//! at a time is played with it (cast on it, activated for or at the cost of it, attached to it,
//! watching it leave the battlefield in each way, or on the stack as it leaves in response) in
//! several games that differ only in what the permanent is made of ([`Shape`]), and what became of
//! everything is compared. In some of them Twin Beta's card is moved on by something else after the
//! permanent has left, while an ability about it is on the stack or waits ([`Taken`]).
//!
//!
//! * `order`: Twin Alpha on top of Twin Beta against Twin Beta on top of Twin Alpha. No rule
//!   tells the cards apart once the permanent has left, so they must be alike.
//! * `twins`: what became of Twin Alpha against what became of Twin Beta within one game.
//! * `one`: the merged permanent, without Twin Beta, against Twin Alpha alone: one permanent
//!   left, however many cards it was. Effects that count cards differ, rightly.
//! * `apart`: for cards that left earlier: once one permanent against always two.
//!
//! `--more` adds permanents of three cards, melded ones, with a token, a commander or a
//! face-down card among them, and two at once. `--own` makes the card itself a component (its
//! own abilities) over and under a plain creature.
//!
//! Most differences are right: an effect counts cards, or creatures that died, or takes the top
//! card of a library, or a player chose one of the two. Those already looked at are registered in
//! `docs/merged-sweep.tsv` (comparison and card; `--write` registers what was found) and are only
//! counted, like those of games that used random numbers or in which a player chose among the
//! twins. What is printed is a lead; the CR, the card and its rulings decide. `--all` prints
//! everything, and `--card NAME --scenario NAME --verbose` plays one scenario and shows it.
//!
//! `--dump FILE` writes a hash of each game, to compare two versions of the engine.

use mtg_engine::ability::*;
use mtg_engine::card::CardDef;
use mtg_engine::decision::*;
use mtg_engine::events::MoveCause;
use mtg_engine::game::*;
use mtg_engine::mana::{ManaCost, ManaType};
use mtg_engine::merge;
use mtg_engine::object::*;
use mtg_engine::replacement::{EtbInfo, MoveEv, TokenCreate};
use mtg_engine::testing::{place_card, TestGame};
use mtg_engine::turn::{Stage, Step, TurnState};
use mtg_engine::types::*;
use std::collections::{BTreeMap, BTreeSet, HashSet};
use std::fmt::Write as _;
use std::hash::{Hash, Hasher};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};

const P0: PlayerId = PlayerId(0);
const P1: PlayerId = PlayerId(1);

/// The differences that were looked at and are right: the comparison and the card.
const REGISTERED: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../docs/merged-sweep.tsv");

const ABOUT_REGISTERED: &str = "\
# mtg-tools merged-sweep: the comparisons that differ, rightly, for a card (see the head of
# crates/mtg-tools/src/merged_sweep.rs). `merged-sweep --write` replaces the rows of the cards
# swept: look at each new one first.
";

/// How often the players say yes in one game.
const MOST_YES: usize = 100;

const TWINS: [&str; 4] = ["Twin Alpha", "Twin Beta", "Twin Gamma", "Twin Delta"];
/// What Twin Alpha and Twin Beta meld into.
const OMEGA: &str = "Twin Omega";

// ---------------------------------------------------------------------------
// The cards
// ---------------------------------------------------------------------------

/// What the twins are: plain creatures, or creatures that are as much else as fits, for
/// effects that ask for it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
enum Kind {
    Plain,
    Rich,
}

const KINDS: [Kind; 2] = [Kind::Plain, Kind::Rich];

fn chars(name: &str, cost: &str, types: &[CardType], subtypes: &[&str]) -> Characteristics {
    let mut t = CardTypeSet::NONE;
    for x in types {
        t.insert(*x);
    }
    Characteristics {
        name: name.into(),
        mana_cost: ManaCost::parse(cost),
        card_types: t,
        subtypes: subtypes.iter().map(|s| (*s).into()).collect(),
        rules_text: Arc::from(""),
        ..Default::default()
    }
}

fn twin_chars(name: &str, kind: Kind) -> Characteristics {
    match kind {
        Kind::Plain => Characteristics {
            colors: ColorSet::single(Color::Green),
            power: Some(2),
            toughness: Some(2),
            ..chars(name, "{1}{G}", &[CardType::Creature], &["Bear"])
        },
        Kind::Rich => {
            let types = [
                CardType::Creature,
                CardType::Artifact,
                CardType::Enchantment,
                CardType::Land,
            ];
            let subtypes = [
                "Forest", "Island", "Swamp", "Mountain", "Plains", "Food", "Treasure", "Clue",
            ];
            let mut s = SupertypeSet::NONE;
            s.insert(Supertype::Legendary);
            Characteristics {
                colors: ColorSet::ALL,
                supertypes: s,
                power: Some(5),
                toughness: Some(5),
                all_creature_types: true,
                ..chars(name, "{W}{B}{G}", &types, &subtypes)
            }
        }
    }
}

/// Fixed cards, made once.
struct Pool {
    twins: BTreeMap<(usize, Kind), Arc<CardDef>>,
    omega: BTreeMap<Kind, Arc<CardDef>>,
    bear: Arc<CardDef>,
    relic: Arc<CardDef>,
    rune: Arc<CardDef>,
    bolt: Arc<CardDef>,
    cub: Arc<CardDef>,
    forest: Arc<CardDef>,
}

impl Pool {
    fn new() -> Pool {
        let def = |c: Characteristics| Arc::new(CardDef::custom(c));
        let mut twins = BTreeMap::new();
        let mut omega = BTreeMap::new();
        for kind in KINDS {
            for (i, n) in TWINS.iter().enumerate() {
                twins.insert((i, kind), def(twin_chars(n, kind)));
            }
            let mut o = CardDef::custom(twin_chars(OMEGA, kind));
            o.related = TWINS[..2]
                .iter()
                .map(|n| ("meld_part".to_string(), n.to_string()))
                .collect();
            omega.insert(kind, Arc::new(o));
        }
        let small = |name: &str, cost: &str, color: Color| Characteristics {
            colors: ColorSet::single(color),
            power: Some(1),
            toughness: Some(1),
            ..chars(name, cost, &[CardType::Creature], &["Human"])
        };
        Pool {
            twins,
            omega,
            bear: def(small("By Bear", "{W}", Color::White)),
            relic: def(chars("By Relic", "{1}", &[CardType::Artifact], &[])),
            rune: def(chars("By Rune", "{2}", &[CardType::Enchantment], &[])),
            bolt: def(Characteristics {
                colors: ColorSet::single(Color::Red),
                ..chars("By Bolt", "{R}", &[CardType::Instant], &[])
            }),
            cub: def(small("By Cub", "{U}", Color::Blue)),
            forest: mtg_engine::card::card("Forest"),
        }
    }
}

// ---------------------------------------------------------------------------
// The choices
// ---------------------------------------------------------------------------

/// What an agent saw being asked: whether another variant of its answers would differ.
#[derive(Default, Debug)]
struct Seen {
    yes_no: bool,
    optional: bool,
    option: bool,
    range: bool,
    modes: Vec<usize>,
    /// A choice offered a twin and not all of them were taken.
    among: bool,
    /// How often "yes" was said: not for ever ("You may repeat this process").
    yes: usize,
    log: Vec<String>,
}

/// Answers by rule, looking only at names, so that games that differ in what the permanent is
/// made of are played alike.
///
/// * Variant 0 says yes, pays no optional costs, takes all it may and the first option;
/// * variant 1 says no;
/// * variant 2 says yes, pays optional costs, takes one where it may and the last option.
#[derive(Clone, Default)]
struct Policy {
    variant: u8,
    mode: usize,
    seen: Arc<Mutex<Seen>>,
    verbose: bool,
    /// The card that is a component itself: it counts as the first twin.
    itself: Option<String>,
    /// The creature that attacks when it can, and the one that blocks it.
    attacker: Option<ObjectId>,
    blocker: Option<ObjectId>,
}

/// Which twin `id` is: its card, whatever it looks like. `None` for anything else.
fn twin_of(g: &Game, id: ObjectId) -> Option<usize> {
    let o = g.obj(id);
    let name = match (&o.card, o.kind) {
        (Some(c), ObjKind::Card) => c.name.clone(),
        _ => return None,
    };
    TWINS.iter().position(|t| *t == name.as_str())
}

/// Whether `id` is a merged permanent of twins.
fn is_twins(g: &Game, id: ObjectId) -> bool {
    let o = g.obj(id);
    o.merged_with.iter().any(|c| twin_of(g, *c).is_some())
}

impl Policy {
    /// Which twin `id` is, or the first for the card itself.
    fn twin(&self, g: &Game, id: ObjectId) -> Option<usize> {
        let o = g.obj(id);
        let card = o.card.as_ref().filter(|_| o.kind == ObjKind::Card);
        let itself = card.is_some_and(|c| self.itself.as_deref() == Some(c.name.as_str()));
        twin_of(g, id).or(itself.then_some(0))
    }

    /// How much a choice wants `e`: the twins' permanent, then the twins, then the rest by
    /// name.
    fn rank(&self, g: &Game, e: &Entity) -> (u8, String) {
        match e {
            Entity::Player(p) => {
                // The twins' owner first, then the other player.
                let first = if self.variant == 2 { P1 } else { P0 };
                (6 + u8::from(*p != first), String::new())
            }
            Entity::Object(o) => {
                let (ob, twin) = (g.obj(*o), self.twin(g, *o));
                match twin {
                    _ if is_twins(g, *o) => (0, String::new()),
                    Some(_) if ob.zone == Zone::Battlefield => (0, String::new()),
                    Some(i) => (1 + i as u8, String::new()),
                    None => (
                        8,
                        format!("{} {} {:?}", ob.chars.name, ob.controller.0, ob.zone),
                    ),
                }
            }
        }
    }

    fn pick(&self, g: &Game, candidates: &[Entity], min: u32, max: u32) -> Vec<Entity> {
        let mut v: Vec<(usize, Entity)> = candidates.iter().copied().enumerate().collect();
        v.sort_by_cached_key(|(i, e)| (self.rank(g, e), *i));
        let most = (max as usize).min(v.len());
        let n = match self.variant {
            2 => (min as usize).max(1).min(most),
            _ => most,
        };
        v.truncate(n.max((min as usize).min(v.len())));
        v.into_iter().map(|(_, e)| e).collect()
    }

    /// Items in the order of their texts without object numbers.
    fn order(items: &[String]) -> Vec<usize> {
        let mut v: Vec<usize> = (0..items.len()).collect();
        v.sort_by_cached_key(|i| (without_ids(&items[*i]), *i));
        v
    }

    fn answer(&mut self, g: &Game, d: &Decision) -> Answer {
        let mut s = self.seen.lock().unwrap();
        let twin = |e: &Entity| matches!(e, Entity::Object(o) if self.twin(g, *o).is_some());
        match d {
            Decision::Priority { .. } => Answer::Action(Action::Pass),
            Decision::Mulligan { .. } => Answer::Bool(false),
            Decision::DeclareAttackers { options } => {
                let it = options.iter().find(|(o, _)| self.attacker == Some(*o));
                let at = it.and_then(|(o, at)| Some((*o, *at.first()?)));
                Answer::Attackers(at.into_iter().collect())
            }
            Decision::DeclareBlockers { options } => {
                let it = options.iter().find(|(o, _)| self.blocker == Some(*o));
                let of = it.and_then(|(o, of)| Some((*o, *of.first()?)));
                Answer::Blockers(of.into_iter().collect())
            }
            Decision::YesNo { .. } => {
                s.yes_no = true;
                s.yes += 1;
                Answer::Bool(self.variant != 1 && s.yes <= MOST_YES)
            }
            Decision::OptionalCost {
                repeatable, min, ..
            } => {
                s.optional = true;
                let pay = self.variant == 2 || *min > 0;
                match repeatable {
                    true => Answer::Number(i64::from((*min).max(u32::from(pay)))),
                    false => Answer::Bool(pay),
                }
            }
            Decision::ChooseX { min, max, .. } => {
                s.range = true;
                let n = if self.variant == 2 { 1 } else { 3 };
                Answer::Number((*max).min(n).max(*min))
            }
            Decision::ChooseNumber { min, max, .. } => {
                s.range = true;
                let n = if self.variant == 2 { 1 } else { 3 };
                Answer::Number((*max).min(n).max(*min))
            }
            Decision::ChooseModes {
                modes,
                min,
                max,
                available,
                ..
            } => {
                let open: Vec<usize> = match available.is_empty() {
                    true => (0..modes.len()).collect(),
                    false => available.clone(),
                };
                s.modes = open.clone();
                let n = (*min).max(1).min((*max).max(1)) as usize;
                let at = open.iter().position(|m| *m == self.mode).unwrap_or(0);
                let v = (0..n.min(open.len())).map(|i| open[(at + i) % open.len()]);
                let mut v: Vec<usize> = v.collect();
                v.sort_unstable();
                Answer::Indices(v)
            }
            Decision::ChooseCastingMethod { options, .. } => Answer::Index(match self.variant {
                2 => options.len().saturating_sub(1),
                _ => 0,
            }),
            Decision::ChooseOption { options, .. } => {
                s.option = true;
                // (Which twin is asked about by name: Twin Alpha first.)
                let by_name = options.iter().any(|o| o.contains("Twin "));
                Answer::Index(match (by_name, self.variant) {
                    (true, _) => Self::order(options).first().copied().unwrap_or(0),
                    (_, 2) => options.len().saturating_sub(1),
                    _ => 0,
                })
            }
            Decision::ChooseReplacement { options } => {
                Answer::Index(Self::order(options).first().copied().unwrap_or(0))
            }
            Decision::Order { items, .. } => Answer::Indices(Self::order(items)),
            Decision::ChooseTargets {
                candidates,
                min,
                max,
                ..
            }
            | Decision::ChooseEntities {
                candidates,
                min,
                max,
                ..
            } => {
                s.range |= max > min;
                let v = self.pick(g, candidates, *min, *max);
                s.among |=
                    candidates.iter().any(|e| twin(e) && !v.contains(e)) && v.iter().any(twin);
                Answer::Entities(v)
            }
            Decision::PutOnBottom { cards, n } => {
                let es: Vec<Entity> = cards.iter().map(|c| Entity::Object(*c)).collect();
                Answer::Entities(self.pick(g, &es, *n, *n))
            }
            Decision::Divide {
                total,
                recipients,
                min_each,
                ..
            } => {
                let mut order: Vec<usize> = (0..recipients.len()).collect();
                order.sort_by_cached_key(|i| (self.rank(g, &recipients[*i]), *i));
                let mut v = vec![i64::from(*min_each); recipients.len()];
                let rest = i64::from(*total) - v.iter().sum::<i64>();
                if let Some(first) = order.first() {
                    v[*first] += rest.max(0);
                }
                Answer::Numbers(v)
            }
            Decision::Scry { cards } => match self.variant {
                2 => Answer::Split(vec![], cards.clone()),
                _ => Answer::Split(cards.clone(), vec![]),
            },
            Decision::Surveil { cards } => match self.variant {
                2 => Answer::Split(cards.clone(), vec![]),
                _ => Answer::Split(vec![], cards.clone()),
            },
            Decision::NameCard { .. } => Answer::Text(TWINS[0].into()),
            Decision::AssignCombatDamage { .. } => Answer::Default,
        }
    }
}

impl Agent for Policy {
    fn decide(&mut self, g: &Game, p: PlayerId, d: &Decision) -> Answer {
        let a = self.answer(g, d);
        if self.verbose && !matches!(d, Decision::Priority { .. }) {
            let line = format!("P{} {d:?}\n      -> {a:?}", p.0);
            self.seen.lock().unwrap().log.push(line);
        }
        a
    }
}

/// `s` without "#12" object numbers.
fn without_ids(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut chars = s.chars().peekable();
    while let Some(c) = chars.next() {
        if c == '#' {
            while chars.peek().is_some_and(char::is_ascii_digit) {
                chars.next();
            }
        } else {
            out.push(c);
        }
    }
    out
}

// ---------------------------------------------------------------------------
// The boards
// ---------------------------------------------------------------------------

/// What the permanent is made of, the top card first.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
enum Shape {
    /// An ordinary permanent, the card Twin Alpha.
    One,
    AB,
    BA,
    /// Two permanents (only where both left earlier).
    Apart,
    ABC,
    /// Twin Alpha and Twin Beta melded.
    Meld,
    /// Twin Alpha on top of a token, and under one.
    OnToken,
    UnderToken,
    /// Twin Alpha is a commander: alone, on top of Twin Beta and under it.
    Commander,
    CommanderTop,
    CommanderBelow,
    /// Twin Alpha is face down: under Twin Beta, and on top of it.
    FaceDownBelow,
    FaceDownTop,
    /// Two permanents: Twin Alpha and Twin Gamma, and each with a card under it.
    Two,
    TwoMerged,
    /// The card itself, alone, on top of Twin Beta and under it.
    Own,
    OwnTop,
    OwnBelow,
}

/// One of the cards of a permanent.
#[derive(Clone, Copy, PartialEq)]
enum Part {
    Twin(usize),
    Token,
    Commander(usize),
    FaceDown(usize),
    Itself,
}

impl Shape {
    /// The permanents, each with its top card first.
    fn parts(self) -> &'static [&'static [Part]] {
        use Part::*;
        const A: Part = Twin(0);
        const B: Part = Twin(1);
        const C: Part = Twin(2);
        const D: Part = Twin(3);
        match self {
            Shape::One => &[&[A]],
            Shape::AB | Shape::Meld => &[&[A, B]],
            Shape::BA => &[&[B, A]],
            Shape::Apart => &[&[A], &[B]],
            Shape::ABC => &[&[A, B, C]],
            Shape::OnToken => &[&[A, Token]],
            Shape::UnderToken => &[&[Token, A]],
            Shape::Commander => &[&[Commander(0)]],
            Shape::CommanderTop => &[&[Commander(0), B]],
            Shape::CommanderBelow => &[&[B, Commander(0)]],
            Shape::FaceDownBelow => &[&[B, FaceDown(0)]],
            Shape::FaceDownTop => &[&[FaceDown(0), B]],
            Shape::Two => &[&[A], &[C]],
            Shape::TwoMerged => &[&[A, B], &[C, D]],
            Shape::Own => &[&[Itself]],
            Shape::OwnTop => &[&[Itself, B]],
            Shape::OwnBelow => &[&[B, Itself]],
        }
    }
}

/// Where the twins are as the card is played.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
enum Place {
    /// On the battlefield, under their owner's control.
    Play,
    /// On the battlefield under the other player's control.
    Stolen,
    /// They died, were exiled, returned to their owner's hand or put on top of the library
    /// earlier this turn, as one permanent.
    Died,
    Exiled,
    Returned,
    Tucked,
}

const PLACES: [Place; 6] = [
    Place::Play,
    Place::Stolen,
    Place::Died,
    Place::Exiled,
    Place::Returned,
    Place::Tucked,
];

impl Place {
    fn on_battlefield(self) -> bool {
        matches!(self, Place::Play | Place::Stolen)
    }
}

/// The ways of leaving the battlefield.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
enum Way {
    Destroy,
    Sacrifice,
    Exile,
    Return,
    Top,
    Shuffle,
    Damage,
}

/// A board and the twins on it.
#[derive(Clone)]
struct Board {
    g: Game,
    /// The permanents, as they were put on the battlefield.
    perm: Vec<ObjectId>,
}

struct Boards {
    pool: Pool,
    /// Without the twins.
    empty: Game,
    made: BTreeMap<(Kind, Shape, Place), Board>,
}

fn move_to(g: &mut Game, o: ObjectId, to: Zone, pos: LibraryPosition, cause: MoveCause) {
    g.move_object_ev(MoveEv {
        obj: o,
        to,
        pos,
        cause,
        by: Some(P0),
        etb: EtbInfo::default(),
        source: None,
    });
}

/// Makes the permanent leave the battlefield.
fn leave(g: &mut Game, o: ObjectId, way: Way) {
    let owner = g.obj(o).owner;
    let effect = MoveCause::Effect;
    match way {
        Way::Destroy => {
            g.destroy(o, None);
        }
        Way::Sacrifice => {
            let by = g.obj(o).controller;
            g.sacrifice(o, by);
        }
        Way::Exile => {
            g.exile_object(o, None);
        }
        Way::Return => move_to(g, o, Zone::Hand(owner), LibraryPosition::Top, effect),
        Way::Top => move_to(g, o, Zone::Library(owner), LibraryPosition::Top, effect),
        Way::Shuffle => {
            let pos = LibraryPosition::Shuffled;
            move_to(g, o, Zone::Library(owner), pos, effect);
        }
        Way::Damage => {
            g.recompute();
            let n = g.obj(o).toughness().max(0) as u32 + 20;
            g.objects[o.0 as usize].damage += n;
            g.dirty = true;
        }
    }
    g.flush_events();
}

impl Boards {
    fn new() -> Boards {
        let pool = Pool::new();
        let config = GameConfig {
            max_actions: 4_000,
            max_permanents: Some(300),
            seed: 7,
            ..Default::default()
        };
        let mut g = TestGame::with_config(2, config).g.clone();
        g.logging = false;
        let c = &pool;
        for p in [P0, P1] {
            // (The last one put there is the top card.)
            for d in [&c.rune, &c.cub, &c.bolt, &c.forest, &c.cub, &c.relic] {
                place_card(&mut g, p, d.clone(), Zone::Library(p));
            }
            for d in [&c.bear, &c.relic, &c.rune, &c.forest, &c.forest] {
                place_card(&mut g, p, d.clone(), Zone::Battlefield);
            }
            for d in [&c.cub, &c.bolt, &c.forest] {
                place_card(&mut g, p, d.clone(), Zone::Hand(p));
            }
            for d in [&c.cub, &c.bolt] {
                place_card(&mut g, p, d.clone(), Zone::Graveyard(p));
            }
        }
        Boards {
            pool,
            empty: g,
            made: BTreeMap::new(),
        }
    }

    fn prepare(&mut self, shapes: &[Shape]) {
        for kind in KINDS {
            for place in PLACES {
                for shape in shapes {
                    let board = self.make(kind, *shape, place, None);
                    self.made.insert((kind, *shape, place), board);
                }
            }
        }
    }

    /// The card of a part of a permanent. With the card itself in it, the others are as it
    /// is, without abilities.
    fn def(&self, kind: Kind, part: Part, itself: Option<&Arc<CardDef>>) -> Arc<CardDef> {
        let i = match part {
            Part::Twin(i) | Part::Commander(i) | Part::FaceDown(i) => i,
            Part::Token | Part::Itself => 1,
        };
        match (part, itself) {
            (Part::Itself, Some(d)) => d.clone(),
            (_, Some(d)) => Arc::new(CardDef::custom(Characteristics {
                name: TWINS[i].into(),
                abilities: vec![],
                rules_text: Arc::from(""),
                printed: None,
                ..d.front().chars.clone()
            })),
            _ => self.pool.twins[&(i, kind)].clone(),
        }
    }

    /// A part of a permanent, for merging with what's on the battlefield.
    fn part(
        &self,
        g: &mut Game,
        kind: Kind,
        part: Part,
        itself: Option<&Arc<CardDef>>,
    ) -> ObjectId {
        let o = g.create_card_object(self.def(kind, part, itself), P0, Zone::Nowhere);
        match part {
            Part::Token => {
                let o = &mut g.objects[o.0 as usize];
                o.kind = ObjKind::Token;
                o.card = None;
            }
            Part::Commander(_) => g.objects[o.0 as usize].is_commander = true,
            _ => {}
        }
        o
    }

    fn make(&self, kind: Kind, shape: Shape, place: Place, itself: Option<&Arc<CardDef>>) -> Board {
        let mut g = self.empty.clone();
        let c = &self.pool;
        if shape
            .parts()
            .concat()
            .iter()
            .any(|p| matches!(p, Part::Commander(_)))
        {
            g.config.variant = Variant::Commander;
        }
        let mut perm = Vec::new();
        for parts in shape.parts() {
            if shape == Shape::Meld {
                let [a, b] = [0, 1].map(|i| {
                    let d = c.twins[&(i, kind)].clone();
                    place_card(&mut g, P0, d, Zone::Exile)
                });
                let one = merge::meld(&mut g, a, b, c.omega[&kind].clone(), P0);
                let one = one.expect("the twins meld");
                g.objects[one.0 as usize].summoning_sick = false;
                perm.push(one);
                continue;
            }
            let mut below: Option<ObjectId> = None;
            for part in parts.iter().rev() {
                let on = match below {
                    None => {
                        let p = match part {
                            Part::Token => {
                                let spec = TokenCreate {
                                    chars: twin_chars(TWINS[1], kind),
                                    card: None,
                                    tapped: false,
                                    attacking: None,
                                    copy_of: None,
                                    copy_exceptions: vec![],
                                };
                                g.create_tokens(P0, spec, 1, None)[0]
                            }
                            _ => {
                                let d = self.def(kind, *part, itself);
                                place_card(&mut g, P0, d, Zone::Battlefield)
                            }
                        };
                        g.objects[p.0 as usize].summoning_sick = false;
                        match part {
                            Part::Commander(_) => g.objects[p.0 as usize].is_commander = true,
                            Part::FaceDown(_) => {
                                mtg_engine::facedown::turn_face_down(&mut g, p);
                            }
                            _ => {}
                        }
                        p
                    }
                    Some(p) => {
                        let o = self.part(&mut g, kind, *part, itself);
                        merge::merge(&mut g, o, p, true);
                        if matches!(part, Part::FaceDown(_)) {
                            mtg_engine::facedown::turn_face_down(&mut g, p);
                        }
                        p
                    }
                };
                below = Some(on);
            }
            perm.extend(below);
        }
        if place == Place::Stolen {
            for o in &perm {
                let o = &mut g.objects[o.0 as usize];
                o.controller = P1;
                o.base_controller = P1;
            }
            g.dirty = true;
        }
        g.recompute();
        g.flush_events();
        g.settle();
        // (They have been there for a while.)
        g.history = Default::default();
        g.turn_events.clear();
        g.game_events.clear();
        let way = match place {
            Place::Play | Place::Stolen => None,
            Place::Died => Some(Way::Destroy),
            Place::Exiled => Some(Way::Exile),
            Place::Returned => Some(Way::Return),
            Place::Tucked => Some(Way::Top),
        };
        if let Some(way) = way {
            set_policy(&mut g, &Policy::default());
            // (Twin Alpha is left on top.)
            for o in perm.iter().rev() {
                leave(&mut g, *o, way);
            }
            g.settle();
        }
        g.events.clear();
        Board { g, perm }
    }
}

fn set_policy(g: &mut Game, policy: &Policy) {
    let agents = (0..g.players.len()).map(|_| Box::new(policy.clone()) as Box<dyn Agent>);
    g.set_agents(agents.collect());
}

/// `active`'s first main phase, with priority.
fn main_phase(g: &mut Game, active: PlayerId) {
    g.turn.active = active;
    g.turn.step = Step::PrecombatMain;
    g.turn.stage = Stage::Priority;
    g.turn.priority = Some(active);
    g.turn.passes = 0;
    g.turn.main_phases = 1;
    g.turn.combat_phases = 0;
    let sched = TurnState::default_schedule();
    let at = sched.iter().position(|s| *s == Step::PrecombatMain);
    g.turn.schedule = sched[at.map_or(0, |i| i + 1)..].to_vec();
    g.dirty = true;
}

/// Mana for anything.
fn fill_mana(g: &mut Game, p: PlayerId) {
    let pool = &mut g.players[p.idx()].mana_pool;
    for ty in [
        ManaType::W,
        ManaType::U,
        ManaType::B,
        ManaType::R,
        ManaType::G,
        ManaType::C,
    ] {
        pool.add_type(ty, 8);
    }
}

fn resolve_all(g: &mut Game) {
    g.settle();
    let mut guard = 0;
    while !g.stack.is_empty() && guard < 60 && g.result.is_none() {
        g.resolve_top();
        g.settle();
        guard += 1;
    }
}

// ---------------------------------------------------------------------------
// What became of it
// ---------------------------------------------------------------------------

/// Which card a thing in the game is.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
enum Whose {
    /// The merged permanent.
    Merged,
    Twin(usize),
    /// The card of the pool that is a component itself.
    Itself,
    Other,
}

/// One thing in the game: what it is (its characteristics), and all the rest about it.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
struct Line {
    whose: Whose,
    state: String,
    chars: String,
}

type Lines = Vec<Line>;

fn other(state: String) -> Line {
    Line {
        whose: Whose::Other,
        state,
        chars: String::new(),
    }
}

/// `Twin Alpha`, `Twin Beta` ... as one name, for what is named after the permanent.
fn same_names(s: &str) -> String {
    let mut s = s.to_string();
    for t in TWINS.iter().chain([&OMEGA]) {
        s = s.replace(t, "Twin");
    }
    s
}

fn name_of(g: &Game, id: ObjectId) -> String {
    let o = g.obj(id);
    let name = match (&o.card, o.kind, o.zone) {
        (_, _, Zone::Battlefield | Zone::Stack) => o.chars.name.to_string(),
        (Some(c), ObjKind::Card, _) => c.name.to_string(),
        _ => o.chars.name.to_string(),
    };
    same_names(&name)
}

/// How many entries of what is waiting name `id`.
fn waiting(g: &Game, id: ObjectId) -> String {
    let needle = format!("ObjectId({})", id.0);
    let n = |v: Vec<String>| v.iter().filter(|s| s.contains(&needle)).count();
    let dbg = |v: &dyn std::fmt::Debug| format!("{v:?}");
    let mut out = String::new();
    let mut put = |what: &str, k: usize| {
        if k > 0 {
            let _ = write!(out, " {what}{k}");
        }
    };
    put(
        "delayed",
        n(g.delayed_triggers.iter().map(|x| dbg(x)).collect()),
    );
    put("effects", n(g.effects.iter().map(|x| dbg(x)).collect()));
    put(
        "replacements",
        n(g.replacements.iter().map(|x| dbg(x)).collect()),
    );
    put(
        "player_effects",
        n(g.player_effects.iter().map(|x| dbg(x)).collect()),
    );
    put(
        "rule_effects",
        n(g.rule_effects.iter().map(|x| dbg(x)).collect()),
    );
    out
}

fn status(g: &Game, id: ObjectId) -> String {
    let o = g.obj(id);
    let mut s = format!("own{} ctl{}", o.owner.0, o.controller.0);
    let flags = [
        (o.tapped, "tapped"),
        (o.flipped, "flipped"),
        (o.face_down, "facedown"),
        (o.phased_out, "phased"),
        (o.summoning_sick && o.zone == Zone::Battlefield, "sick"),
        (o.is_commander, "commander"),
        (o.monstrous, "monstrous"),
        (o.renowned, "renowned"),
        (o.suspected, "suspected"),
        (o.saddled, "saddled"),
        (o.exerted, "exerted"),
        (!o.goaded_by.is_empty(), "goaded"),
        (o.paired_with.is_some(), "paired"),
        (o.prepared.is_some(), "prepared"),
    ];
    for (f, n) in flags {
        if f {
            let _ = write!(s, " {n}");
        }
    }
    if !o.counters.is_empty() {
        let _ = write!(s, " counters{:?}", o.counters);
    }
    if o.damage > 0 {
        let _ = write!(s, " damage{}", o.damage);
    }
    match o.attached_to {
        Some(Entity::Object(h)) => {
            let _ = write!(s, " on[{}]", name_of(g, h));
        }
        Some(Entity::Player(p)) => {
            let _ = write!(s, " on[P{}]", p.0);
        }
        None => {}
    }
    s
}

fn characteristics(g: &Game, id: ObjectId) -> String {
    let c = &g.obj(id).chars;
    let mut st: Vec<&str> = c.subtypes.iter().map(|x| x.as_str()).collect();
    st.sort_unstable();
    let mut ab: Vec<String> = c
        .abilities
        .iter()
        .map(|a| a.text.chars().take(60).collect::<String>())
        .collect();
    ab.sort();
    let n = |x: Option<i32>| x.map_or("-".to_string(), |x| x.to_string());
    let mut s = format!("{}/{} {:?}", n(c.power), n(c.toughness), c.colors);
    let _ = write!(s, " {:?} {:?} {st:?}", c.supertypes, c.card_types);
    if c.all_creature_types {
        s.push('*');
    }
    if !ab.is_empty() {
        let _ = write!(s, " has{ab:?}");
    }
    s
}

/// The links of other objects still there to `id`: what it was exiled with, and so on.
fn linked_from(g: &Game, id: ObjectId) -> Vec<String> {
    let mut v = Vec::new();
    for o in &g.objects {
        let there = g.is_live(o.id) && twin_of(g, o.id).is_none() && !is_twins(g, o.id);
        for (l, ids) in &o.linked {
            if there && ids.contains(&id) {
                v.push(format!("{}~{}", same_names(&o.chars.name), l.min(&9)));
            }
        }
    }
    v.sort();
    v
}

/// Who may play the twins from where they are, and how.
fn ways_to_play(g: &Game, off: &[ObjectId]) -> BTreeMap<ObjectId, Vec<String>> {
    let mut ways: BTreeMap<ObjectId, Vec<String>> = BTreeMap::new();
    for p in [P0, P1] {
        let mut h = g.clone();
        main_phase(&mut h, p);
        fill_mana(&mut h, p);
        for a in h.legal_actions(p) {
            let (o, how) = match &a {
                Action::Cast { card, method } => (*card, format!("cast {method:?}")),
                Action::PlayLand { card } => (*card, "land".into()),
                Action::Activate { source, .. } => (*source, "activate".into()),
                Action::Special(s) => match s.object() {
                    Some(o) => (o, "special".into()),
                    None => continue,
                },
                _ => continue,
            };
            if off.contains(&o) {
                let how = match how.starts_with("cast Alternative") {
                    true => "cast Alternative".to_string(),
                    false => how,
                };
                ways.entry(o).or_default().push(format!("P{}:{how}", p.0));
            }
        }
    }
    ways
}

/// The whole board, one line for each thing. `play`: with who may play the twins from where
/// they are. `itself`: the name of the card that is a component itself.
fn lines(g: &mut Game, play: bool, itself: Option<&str>) -> Lines {
    g.recompute();
    let mut out: Lines = Vec::new();
    if let Some(r) = &g.result {
        out.push(other(format!("game over {r:?}")));
    }
    let is_itself = |g: &Game, id: ObjectId| {
        let o = g.obj(id);
        itself.is_some_and(|n| {
            o.kind == ObjKind::Card && o.card.as_ref().is_some_and(|c| c.name == n)
        })
    };
    let mut ways = BTreeMap::new();
    if play && g.result.is_none() && g.stack.is_empty() {
        let mut off: Vec<ObjectId> = g.exile.clone();
        off.extend(g.command.iter());
        for p in [P0, P1] {
            off.extend(g.player(p).graveyard.iter());
            off.extend(g.player(p).library.iter());
        }
        off.retain(|id| twin_of(g, *id).is_some() || is_itself(g, *id));
        if !off.is_empty() {
            ways = ways_to_play(g, &off);
        }
    }
    let describe = |g: &Game, id: ObjectId, zone: &str| -> Line {
        let whose = match twin_of(g, id) {
            _ if is_twins(g, id) => Whose::Merged,
            Some(i) => Whose::Twin(i),
            None if is_itself(g, id) => Whose::Itself,
            None => Whose::Other,
        };
        let name = match whose {
            Whose::Itself => "Twin".to_string(),
            Whose::Merged if itself.is_some() => "Twin".to_string(),
            _ => name_of(g, id),
        };
        let mut s = format!("{zone} {name} {}", status(g, id));
        if whose != Whose::Other {
            let links = linked_from(g, id);
            if !links.is_empty() {
                let _ = write!(s, " linked{links:?}");
            }
            for p in [P0, P1] {
                if g.obj(id).zone != Zone::Battlefield
                    && (mtg_engine::player_control::can_see(g, p, id)
                        || mtg_engine::reveal::is_revealed(g, id))
                {
                    let _ = write!(s, " seen{}", p.0);
                }
            }
            if let Some(w) = ways.get(&id) {
                let _ = write!(s, " may{w:?}");
            }
            s.push_str(&waiting(g, id));
        }
        Line {
            whose,
            state: s,
            chars: characteristics(g, id),
        }
    };
    for id in g.battlefield.clone() {
        out.push(describe(g, id, "battlefield"));
    }
    for id in g.exile.clone() {
        out.push(describe(g, id, "exile"));
    }
    for id in g.command.clone() {
        out.push(describe(g, id, "command"));
    }
    for id in g.stack.clone() {
        out.push(describe(g, id, "stack"));
    }
    for p in [P0, P1] {
        let pl = g.player(p).clone();
        for id in &pl.graveyard {
            out.push(describe(g, *id, "graveyard"));
        }
        for id in &pl.hand {
            out.push(describe(g, *id, "hand"));
        }
        let lib = &pl.library;
        let is_twin = |id: &ObjectId| twin_of(g, *id).is_some() || is_itself(g, *id);
        let n = lib.iter().filter(|id| !is_twin(id)).count();
        for (i, id) in lib.iter().enumerate() {
            if !is_twin(id) {
                continue;
            }
            let at = if lib[i..].iter().all(is_twin) {
                "top"
            } else if lib[..=i].iter().all(is_twin) {
                "bottom"
            } else {
                "within"
            };
            out.push(describe(g, *id, &format!("library {at}")));
        }
        out.push(other(format!(
            "P{} life{} {:?} library{n} pool{} lost{} lands{} speed{:?} ring{}",
            p.0,
            pl.life,
            pl.counters,
            pl.mana_pool.total(),
            pl.has_lost,
            pl.lands_played_this_turn,
            pl.speed,
            pl.ring_level,
        )));
    }
    out.push(other(format!(
        "waiting: delayed{} effects{} replacements{} player{} rule{} monarch{:?} initiative{:?} day{:?}",
        g.delayed_triggers.len(),
        g.effects.len(),
        g.replacements.len(),
        g.player_effects.len(),
        g.rule_effects.len(),
        g.monarch,
        g.initiative,
        g.day,
    )));
    out.sort();
    out
}

/// The states of one game at each point it's looked at.
#[derive(Clone, Debug, Default)]
struct Played {
    stages: Vec<(&'static str, Lines)>,
    random: bool,
    /// Someone chose some of the twins and not the others.
    among: bool,
    log: Vec<String>,
}

fn hash_of(r: &Played) -> u64 {
    let mut h = std::collections::hash_map::DefaultHasher::new();
    for (n, l) in &r.stages {
        n.hash(&mut h);
        l.hash(&mut h);
    }
    h.finish()
}

/// `a` without `b` and `b` without `a`, as multisets.
fn diff(a: &[Line], b: &[Line]) -> (Lines, Lines) {
    let mut only_a = Vec::new();
    let mut rest: Vec<Option<&Line>> = b.iter().map(Some).collect();
    for x in a {
        match rest.iter().position(|y| *y == Some(x)) {
            Some(i) => rest[i] = None,
            None => only_a.push(x.clone()),
        }
    }
    (only_a, rest.into_iter().flatten().cloned().collect())
}

/// The lines about `whose`, as about anything.
fn about(l: &[Line], whose: Whose) -> Lines {
    let of = l.iter().filter(|x| x.whose == whose);
    of.map(|x| Line {
        whose: Whose::Other,
        ..x.clone()
    })
    .collect()
}

/// `l` without the lines about `twins`.
fn without(l: &[Line], twins: &[usize]) -> Lines {
    let gone = |w: Whose| matches!(w, Whose::Twin(i) if twins.contains(&i));
    l.iter().filter(|x| !gone(x.whose)).cloned().collect()
}

/// The permanent, the twins and the card itself as if they were all Twin Alpha: which of
/// them something happened to is for the comparison within one game.
fn anonymous(l: Lines) -> Lines {
    let whose = |w: Whose| match w {
        Whose::Merged | Whose::Itself | Whose::Twin(_) => Whose::Twin(0),
        w => w,
    };
    let v = l.into_iter().map(|x| Line {
        whose: whose(x.whose),
        ..x
    });
    let mut v: Lines = v.collect();
    v.sort();
    v
}

/// `l` without what the things are.
fn states(l: Lines) -> Lines {
    let v = l.into_iter().map(|x| Line {
        chars: String::new(),
        ..x
    });
    v.collect()
}

// ---------------------------------------------------------------------------
// The games
// ---------------------------------------------------------------------------

/// Where the card is.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
enum Start {
    Hand,
    Battlefield,
    Attached,
    Graveyard,
    /// It's (part of) the permanent.
    Itself,
}

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
enum What {
    /// The `n`th action its controller may take with it (or with the twins' permanent), then
    /// each of its triggered abilities, as if it had triggered.
    Act { n: usize, variant: u8, mode: usize },
    /// It's there as the permanent leaves.
    Watch,
    /// It attacks and the permanent blocks it, or the other way around.
    Fight { attacks: bool },
    /// A whole turn of its controller.
    Turn,
    /// The chapters of a Saga, one after the other.
    Chapters,
}

/// Something done with the card.
#[derive(Clone)]
enum Deed {
    Action(Action),
    /// A triggered ability of it, put on the stack.
    Trigger(Ability),
}

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
struct Scenario {
    kind: Kind,
    place: Place,
    who: PlayerId,
    from: Start,
    what: What,
    /// The permanent leaves this way (after the action, for `Act`).
    way: Option<Way>,
    /// It leaves in response to the action: the spell or ability is on the stack still.
    response: bool,
    /// Twin Beta's card is moved on by something else after that.
    taken: Option<Taken>,
}

/// When Twin Beta's card is moved on by something else after the permanent has left: what is
/// about the permanent finds the other card all the same (CR 713.8c, 731.3c).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
enum Taken {
    /// In response to the spell or abilities on the stack then.
    InResponse,
    /// After they have resolved, while something waits.
    Later,
}

impl std::fmt::Display for Scenario {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "{:?}/{:?}/P{}/{:?}/",
            self.kind, self.place, self.who.0, self.from
        )?;
        match &self.what {
            What::Act { n, variant, mode } => write!(f, "act{n}.v{variant}.m{mode}")?,
            What::Watch => write!(f, "watch")?,
            What::Fight { attacks: true } => write!(f, "attacks")?,
            What::Fight { attacks: false } => write!(f, "blocks")?,
            What::Turn => write!(f, "turn")?,
            What::Chapters => write!(f, "chapters")?,
        }
        match self.way {
            Some(w) if self.response => write!(f, "/{w:?} in response")?,
            Some(w) => write!(f, "/{w:?}")?,
            None => {}
        }
        match self.taken {
            Some(Taken::InResponse) => write!(f, "/taken in response"),
            Some(Taken::Later) => write!(f, "/taken later"),
            None => Ok(()),
        }
    }
}

struct Options {
    verbose: bool,
    only: Option<String>,
    shapes: Vec<Shape>,
    more: bool,
}

/// A game being played for a scenario.
struct Play {
    b: Board,
    card: ObjectId,
    seen: Arc<Mutex<Seen>>,
    result: Played,
    word_pos: u128,
    itself: bool,
    policy: Policy,
}

/// What a card's text asks for.
struct Text {
    lower: String,
}

impl Text {
    fn of(def: &CardDef) -> Text {
        let mut lower = String::new();
        for f in &def.faces {
            lower.push_str(&f.chars.rules_text.to_lowercase());
            lower.push('\n');
        }
        Text { lower }
    }
    fn has(&self, words: &[&str]) -> bool {
        words.iter().any(|w| self.lower.contains(w))
    }
    /// Whether it may let someone play a card from elsewhere, or do something with it there.
    fn plays(&self) -> bool {
        self.has(&[
            "may cast",
            "may play",
            "can cast",
            "can play",
            "cast it",
            "cast that",
            "cast them",
            "cast those",
            "cast creature",
            "cast spells",
            "cast cards",
            "cast one",
            "cast a",
            "play it",
            "play that",
            "play them",
            "play those",
            "play lands",
            "play cards",
            "play one",
            "without paying",
            "from among",
            "flashback",
            "unearth",
            "escape",
            "embalm",
            "encore",
            "disturb",
            "suspend",
            "foretell",
            "plot",
            "cycling",
            "eternalize",
            "harness",
            "warp",
            "airbend",
            "madness",
            "jump-start",
            "retrace",
            "aftermath",
            "dredge",
            "scavenge",
            "mayhem",
            "collected",
            "from your graveyard",
            "from exile",
            "outside",
        ])
    }
    /// The ways of leaving worth playing.
    fn ways(&self) -> Vec<Way> {
        let mut v = vec![
            Way::Destroy,
            Way::Sacrifice,
            Way::Exile,
            Way::Return,
            Way::Top,
        ];
        if self.has(&["librar", "leave", "until", "exile"]) {
            v.push(Way::Shuffle);
        }
        if self.has(&["damage", "toughness", "-x/-x", "/-"]) {
            v.push(Way::Damage);
        }
        v
    }
    /// Whether anything may move, or matters if it did.
    fn moves(&self) -> bool {
        self.has(&[
            "dies",
            "die ",
            "died",
            "leave",
            "left",
            "exile",
            "return",
            "graveyard",
            "hand",
            "library",
            "sacrifice",
            "destroy",
            "until",
            "put",
            "enters",
            "discard",
            "draw",
            "cost",
            "damage",
            "blight",
            "flicker",
            "devour",
            "exploit",
            "emerge",
            "casualty",
            "bargain",
            "champion",
            "ninjutsu",
            "airbend",
            "-x/-x",
            "undying",
            "persist",
        ])
    }
    /// Whether plain creatures don't show all it does.
    fn wants_rich(&self) -> bool {
        self.has(&[
            "artifact",
            "enchantment",
            "land",
            "legendary",
            "historic",
            "food",
            "treasure",
            "clue",
            "white",
            "blue",
            "black",
            "red ",
            "color",
            "power",
            "toughness",
            "mana value",
            "vampire",
            "zombie",
            "human",
            "elf",
            "goblin",
            "dragon",
            "spirit",
            "angel",
            "demon",
            "wizard",
            "warrior",
            "soldier",
            "knight",
            "elemental",
            "beast",
            "cat",
            "dog",
            "dinosaur",
            "merfolk",
            "pirate",
            "rogue",
            "cleric",
            "shaman",
            "druid",
            "faerie",
            "giant",
            "sliver",
            "eldrazi",
            "artifact",
            "creature type",
            "outlaw",
            "party",
            "forest",
            "island",
            "swamp",
            "mountain",
            "plains",
            "aura",
            "equipment",
            "squirrel",
            "phyrexian",
        ]) || self.lower.contains("non")
    }
}

impl Play {
    fn new(boards: &Boards, def: &Arc<CardDef>, s: &Scenario, shape: Shape, o: &Options) -> Play {
        let itself = s.from == Start::Itself;
        let mut b = match itself {
            true => boards.make(s.kind, shape, s.place, Some(def)),
            false => boards.made[&(s.kind, shape, s.place)].clone(),
        };
        b.g.logging = o.verbose;
        let seen = Arc::new(Mutex::new(Seen::default()));
        let (variant, mode) = match s.what {
            What::Act { variant, mode, .. } => (variant, mode),
            _ => (0, 0),
        };
        let mut policy = Policy {
            variant,
            mode,
            seen: seen.clone(),
            verbose: o.verbose,
            itself: itself.then(|| def.name.to_string()),
            ..Default::default()
        };
        main_phase(&mut b.g, s.who);
        let zone = match s.from {
            Start::Hand => Some(Zone::Hand(s.who)),
            Start::Battlefield | Start::Attached => Some(Zone::Battlefield),
            Start::Graveyard => Some(Zone::Graveyard(s.who)),
            Start::Itself => None,
        };
        let card = match zone {
            Some(z) => place_card(&mut b.g, s.who, def.clone(), z),
            None => b.perm[0],
        };
        if s.from == Start::Attached {
            b.g.attach(card, Entity::Object(b.perm[0]));
        }
        if zone == Some(Zone::Battlefield) && def.front().chars.is(CardType::Planeswalker) {
            // (Enough for each of its abilities.)
            let o = &mut b.g.objects[card.0 as usize];
            *o.counters.entry("loyalty".into()).or_insert(0) += 12;
        }
        if let What::Fight { attacks } = s.what {
            // An Aura's or Equipment's fight is its creature's, with another creature.
            let mut it = card;
            let mut with = b.perm[0];
            if s.from == Start::Attached {
                it = b.perm[0];
                let other = 1 - b.g.obj(it).controller.0;
                let bears = b.g.battlefield.iter().copied();
                let mut bears = bears.filter(|o| {
                    let o = b.g.obj(*o);
                    o.chars.is_creature() && o.controller.0 == other
                });
                with = bears.next().unwrap_or(with);
            }
            let (a, b) = if attacks { (it, with) } else { (with, it) };
            (policy.attacker, policy.blocker) = (Some(a), Some(b));
        }
        set_policy(&mut b.g, &policy);
        b.g.events.clear();
        b.g.recompute();
        let word_pos = b.g.rng.get_word_pos();
        Play {
            b,
            card,
            seen,
            result: Played::default(),
            word_pos,
            itself,
            policy,
        }
    }

    /// The same game, to be played on differently.
    fn fork(&self) -> Play {
        let seen = Arc::new(Mutex::new(Seen::default()));
        let mut b = self.b.clone();
        let policy = Policy {
            seen: seen.clone(),
            ..self.policy.clone()
        };
        set_policy(&mut b.g, &policy);
        Play {
            b,
            card: self.card,
            seen,
            result: Played::default(),
            word_pos: self.word_pos,
            itself: self.itself,
            policy,
        }
    }

    fn look(&mut self, stage: &'static str, def: &CardDef, text: &Text) {
        let play = stage != "upkeep" && text.plays();
        let itself = self.itself.then_some(def.name.as_str());
        let l = lines(&mut self.b.g, play, itself);
        self.result.stages.push((stage, l));
    }

    /// What `who` may do with the card, or with the permanent if the card is on the
    /// battlefield, and the card's triggered abilities.
    fn deeds(&mut self, s: &Scenario) -> Vec<Deed> {
        let g = &mut self.b.g;
        fill_mana(g, s.who);
        g.turn.priority = Some(s.who);
        let on = matches!(s.from, Start::Battlefield | Start::Attached);
        let perm = self.b.perm.clone();
        let card = self.card;
        let of = |o: ObjectId| o == card || on && perm.contains(&o);
        let mut v: Vec<Action> = g
            .legal_actions(s.who)
            .into_iter()
            .filter(|a| {
                let o = match a {
                    Action::PlayLand { card } | Action::Cast { card, .. } => Some(*card),
                    Action::Activate { source, .. } => Some(*source),
                    Action::Special(s) => s.object(),
                    _ => None,
                };
                o.is_some_and(of)
            })
            .collect();
        // Mana abilities, but for "{T}: Add {G}." and the like.
        for (o, a) in g.activatable_abilities(s.who) {
            let plain = a.text.starts_with("{T}: Add {") && a.text.len() <= 13;
            if of(o) && a.is_mana_ability() && !plain {
                v.push(Action::Activate {
                    source: o,
                    ability: a.uid,
                });
            }
        }
        v.truncate(8);
        let mut v: Vec<Deed> = v.into_iter().map(Deed::Action).collect();
        if on || self.itself {
            let abilities = g.obj(card).chars.abilities.iter();
            let triggered = abilities.filter(|a| matches!(a.kind, AbilityKind::Triggered(_)));
            v.extend(triggered.take(6).cloned().map(Deed::Trigger));
        }
        v
    }

    /// Does it, if it can be done: a spell or ability is on the stack then, under what
    /// triggered.
    fn does(&mut self, s: &Scenario, d: Deed) -> bool {
        let g = &mut self.b.g;
        match d {
            Deed::Action(a) => {
                if g.perform_action(s.who, a).is_err() {
                    return false;
                }
            }
            Deed::Trigger(ability) => {
                // (Whatever it asks about is about the permanent.)
                let o = self.b.perm.first().copied();
                let o = o.filter(|_| s.place.on_battlefield());
                let event = EventInfo {
                    object: o,
                    lki: o,
                    other: o,
                    player: Some(if s.who == P0 { P1 } else { P0 }),
                    amount: 2,
                    objects: o.into_iter().collect(),
                    ..Default::default()
                };
                g.pending_triggers.push(PendingTrigger {
                    source: self.card,
                    controller: s.who,
                    ability,
                    event,
                    source_lki: None,
                    saved: None,
                    body: None,
                    order: 0,
                });
            }
        }
        g.settle();
        true
    }

    /// What may care about the permanent leaving: how many effects there are, and what's
    /// about the permanent and the card.
    fn waiting(&self) -> (Vec<usize>, String) {
        let g = &self.b.g;
        let effects = vec![
            g.delayed_triggers.len(),
            g.effects.len(),
            g.replacements.len(),
            g.player_effects.len(),
            g.rule_effects.len(),
            g.battlefield.iter().map(|o| g.obj(*o).linked.len()).sum(),
            g.battlefield.len(),
        ];
        let mut about = String::new();
        for o in self.b.perm.iter().chain([&self.card]) {
            let o = g.obj(g.current(*o));
            let abilities = o.chars.abilities.len();
            let _ = write!(about, "{:?} {abilities} {:?}", o.counters, o.attached_to);
            let _ = write!(about, " {:?} {};", o.zone, o.face_down);
        }
        (effects, about)
    }

    /// The permanents leave; what triggered is on the stack.
    fn leave(&mut self, way: Way) {
        for o in self.b.perm.clone().into_iter().rev() {
            if self.b.g.is_live(o) && self.b.g.obj(o).zone == Zone::Battlefield {
                leave(&mut self.b.g, o, way);
            }
        }
        self.b.g.settle();
    }

    /// Twin Beta's card, once the permanent has left, is exiled from where it was put, or
    /// put into its owner's graveyard if it was exiled.
    fn take(&mut self) {
        let g = &mut self.b.g;
        let is_beta = |o: &&GameObject| {
            let zone = o.zone != Zone::Battlefield && o.zone != Zone::Nowhere;
            zone && o.next.is_none() && twin_of(g, o.id) == Some(1)
        };
        let Some(o) = g.objects.iter().find(is_beta) else {
            return;
        };
        let (id, zone, owner) = (o.id, o.zone, o.owner);
        let to = match zone {
            Zone::Exile => Zone::Graveyard(owner),
            _ => Zone::Exile,
        };
        move_to(g, id, to, LibraryPosition::Top, MoveCause::Effect);
        g.flush_events();
        g.settle();
    }

    /// Whether something that's about the permanent may wait for later.
    fn waits_for_it(&self, text: &Text) -> bool {
        let until = text.has(&["until", "leaves the battlefield", "exile"]);
        !self.b.g.delayed_triggers.is_empty() || until && self.card_there().is_some()
    }

    /// Whether one of the permanents is there still.
    fn still_there(&self) -> bool {
        let g = &self.b.g;
        let there = |o: &ObjectId| g.is_live(*o) && g.obj(*o).zone == Zone::Battlefield;
        self.b.perm.iter().any(there)
    }

    /// The turn goes on to `step`, or to the next turn's.
    fn on_to(&mut self, step: Step) {
        let g = &mut self.b.g;
        let turn = g.turn.number + u32::from(g.turn.step == Step::End);
        let ok = g.run_until(900, |g| {
            g.turn.number >= turn && g.turn.step == step && g.turn.stage == Stage::Priority
        });
        if ok {
            resolve_all(g);
        }
    }

    /// Combat between the card and the permanent.
    fn fight(&mut self, s: &Scenario, attacks: bool) {
        let other = if s.who == P0 { P1 } else { P0 };
        main_phase(&mut self.b.g, if attacks { s.who } else { other });
        self.on_to(Step::PostcombatMain);
    }

    /// The turn of `who`, from the end of the turn before.
    fn turn(&mut self, s: &Scenario, def: &CardDef, text: &Text) {
        let g = &mut self.b.g;
        main_phase(g, if s.who == P0 { P1 } else { P0 });
        g.turn.step = Step::End;
        g.turn.schedule = vec![Step::Cleanup];
        self.on_to(Step::PrecombatMain);
        self.look("main", def, text);
        self.on_to(Step::End);
    }

    fn chapters(&mut self, def: &CardDef, text: &Text) {
        for _ in 0..6 {
            let g = &mut self.b.g;
            let c = g.current(self.card);
            if !g.is_live(c) || g.obj(c).zone != Zone::Battlefield || g.result.is_some() {
                break;
            }
            g.add_counters(Entity::Object(c), "lore", 1, None);
            g.flush_events();
            resolve_all(g);
            self.look("chapter", def, text);
        }
    }

    /// The card, if it's on the battlefield.
    fn card_there(&self) -> Option<ObjectId> {
        let g = &self.b.g;
        let c = g.current(self.card);
        (g.is_live(c) && g.obj(c).zone == Zone::Battlefield).then_some(c)
    }

    /// Whether something may happen in the next end step or upkeep.
    fn waits(&self, text: &Text) -> bool {
        let g = &self.b.g;
        let soon = !g.delayed_triggers.is_empty() || !g.pending_triggers.is_empty();
        soon || self.card_there().is_some() && text.has(&["beginning of"])
    }

    /// The turn's end step.
    fn to_the_end_step(&mut self) {
        let g = &mut self.b.g;
        if g.result.is_some() {
            return;
        }
        g.turn.schedule = vec![Step::End, Step::Cleanup];
        g.turn.priority = Some(g.turn.active);
        g.turn.passes = 0;
        if g.run_until(400, |g| {
            g.turn.step == Step::End && g.turn.stage == Stage::Priority
        }) {
            resolve_all(g);
        }
    }

    /// The next turn's upkeep.
    fn to_the_upkeep(&mut self) {
        let g = &mut self.b.g;
        let turn = g.turn.number;
        if g.result.is_none()
            && g.run_until(400, |g| {
                g.turn.number > turn
                    && g.turn.step == Step::Upkeep
                    && g.turn.stage == Stage::Priority
            })
        {
            resolve_all(g);
        }
    }

    /// The card leaves the battlefield too.
    fn card_leaves(&mut self) {
        let card = self.card_there();
        let g = &mut self.b.g;
        if let Some(c) = card.filter(|_| g.result.is_none()) {
            g.exile_object(c, None);
            g.flush_events();
            resolve_all(g);
        }
    }

    fn finish(mut self) -> Played {
        let g = &self.b.g;
        self.result.random = g.rng.get_word_pos() != self.word_pos;
        let seen = self.seen.lock().unwrap();
        self.result.among = seen.among;
        self.result.log = seen.log.clone();
        self.result
            .log
            .extend(g.log.iter().map(|l| format!("[T{}] {}", l.turn, l.text)));
        drop(seen);
        self.result
    }
}

// ---------------------------------------------------------------------------
// The comparisons
// ---------------------------------------------------------------------------

/// A difference between two games, or between two cards in one game.
struct Found {
    card: String,
    scenario: String,
    kind: &'static str,
    stage: &'static str,
    /// The game used random numbers.
    random: bool,
    /// Someone chose some of the twins and not the others.
    among: bool,
    left: Lines,
    right: Lines,
}

impl Found {
    fn flags(&self) -> String {
        // One of two cards at the top of a library was taken from there.
        let library = |l: &Lines| l.iter().filter(|x| x.state.starts_with("library")).count();
        let library = library(&self.left) != library(&self.right);
        let flags = [
            (self.random, "random"),
            (self.among, "among"),
            (library, "library"),
        ];
        let on = flags.iter().filter(|(on, _)| *on).map(|(_, n)| *n);
        on.collect::<Vec<_>>().join(",")
    }
}

/// How a comparison of two games looks at one of them: more than one way, for the cards that
/// may be left out.
type How = fn(&[Line]) -> Vec<Lines>;

fn all_of_it(l: &[Line]) -> Vec<Lines> {
    vec![anonymous(l.to_vec())]
}

fn its_states(l: &[Line]) -> Vec<Lines> {
    vec![states(anonymous(l.to_vec()))]
}

/// Without one of the twins.
fn but_one(l: &[Line]) -> Vec<Lines> {
    let v = (0..3).map(|i| anonymous(without(l, &[i])));
    v.filter(|v| v.len() < l.len()).collect()
}

fn but_beta(l: &[Line]) -> Vec<Lines> {
    vec![anonymous(without(l, &[1]))]
}

/// Without two of the twins.
fn but_two(l: &[Line]) -> Vec<Lines> {
    let v = [[0, 1], [0, 2], [1, 2]].map(|two| anonymous(without(l, &two)));
    v.into_iter().collect()
}

/// Without a twin of each of the two permanents.
fn one_of_each(l: &[Line]) -> Vec<Lines> {
    let v = [[1, 3], [0, 3], [1, 2], [0, 2]].map(|two| anonymous(without(l, &two)));
    v.into_iter().collect()
}

fn beta(l: &[Line]) -> Vec<Lines> {
    vec![about(l, Whose::Twin(1))]
}

/// Collects what one card's games showed.
struct Report {
    found: Vec<Found>,
    dump: Vec<String>,
    games: usize,
    card: String,
}

type Results = BTreeMap<Shape, Played>;

impl Report {
    fn compare(&mut self, s: &Scenario, r: &Results, among: bool) {
        let name = s.to_string();
        let within = s.taken.is_none();
        for (shape, x) in r {
            let h = hash_of(x);
            self.dump
                .push(format!("{}\t{name}\t{shape:?}\t{h:016x}", self.card));
        }
        if within {
            self.within(&name, r, among);
        }
        self.between(&name, r, among);
    }

    fn add(
        &mut self,
        s: &str,
        kind: &'static str,
        stage: &'static str,
        d: (Lines, Lines),
        random: bool,
        among: bool,
    ) {
        if d.0.is_empty() && d.1.is_empty() {
            return;
        }
        self.found.push(Found {
            card: self.card.clone(),
            scenario: s.to_string(),
            kind,
            stage,
            random,
            among,
            left: d.0,
            right: d.1,
        });
    }

    /// The cards of one permanent within one game.
    fn within(&mut self, name: &str, r: &Results, among: bool) {
        use Whose::{Itself, Twin};
        let pairs: [(&'static str, Shape, Whose, Whose, bool); 7] = [
            ("twins", Shape::AB, Twin(0), Twin(1), true),
            ("three-first-second", Shape::ABC, Twin(0), Twin(1), true),
            ("three-first-third", Shape::ABC, Twin(0), Twin(2), true),
            (
                "face-down-twins",
                Shape::FaceDownTop,
                Twin(0),
                Twin(1),
                true,
            ),
            ("two-twins", Shape::TwoMerged, Twin(2), Twin(3), true),
            ("own-twins", Shape::OwnTop, Itself, Twin(1), false),
            ("own-twins", Shape::OwnBelow, Itself, Twin(1), false),
        ];
        for (kind, shape, a, b, with_chars) in pairs {
            let Some(x) = r.get(&shape) else { continue };
            for (stage, l) in &x.stages {
                let of = |w| match with_chars {
                    true => about(l, w),
                    false => states(about(l, w)),
                };
                self.add(name, kind, stage, diff(&of(a), &of(b)), x.random, among);
            }
        }
    }

    /// Games that differ in what the permanent is made of.
    fn between(&mut self, name: &str, r: &Results, among: bool) {
        let one: How = all_of_it;
        let pairs: [(&'static str, Shape, How, Shape, How); 14] = [
            ("order", Shape::AB, one, Shape::BA, one),
            ("one", Shape::AB, but_one, Shape::One, one),
            ("apart", Shape::AB, one, Shape::Apart, one),
            ("three", Shape::ABC, but_two, Shape::One, one),
            ("meld", Shape::AB, one, Shape::Meld, one),
            ("on-token", Shape::OnToken, one, Shape::One, one),
            ("under-token", Shape::UnderToken, one, Shape::BA, but_one),
            (
                "commander",
                Shape::CommanderTop,
                one,
                Shape::CommanderBelow,
                one,
            ),
            (
                "commander-alone",
                Shape::CommanderTop,
                but_beta,
                Shape::Commander,
                one,
            ),
            (
                "commander-other",
                Shape::CommanderTop,
                beta,
                Shape::AB,
                beta,
            ),
            ("face-down", Shape::FaceDownBelow, one, Shape::BA, one),
            ("two", Shape::TwoMerged, one_of_each, Shape::Two, one),
            ("own-one", Shape::OwnTop, but_one, Shape::Own, one),
            (
                "own-order",
                Shape::OwnTop,
                its_states,
                Shape::OwnBelow,
                its_states,
            ),
        ];
        for (kind, a, how_a, b, how_b) in pairs {
            let (Some(x), Some(y)) = (r.get(&a), r.get(&b)) else {
                continue;
            };
            if x.stages.len() != y.stages.len() {
                let n = |r: &Played| vec![other(format!("{} stages", r.stages.len()))];
                self.add(name, kind, "all", (n(x), n(y)), x.random, among);
            }
            for ((stage, l), (_, m)) in x.stages.iter().zip(&y.stages) {
                let (l, m) = (how_a(l), how_b(m));
                let each = l.iter().flat_map(|l| m.iter().map(move |m| diff(l, m)));
                let least = each.min_by_key(|(l, m)| l.len() + m.len());
                self.add(
                    name,
                    kind,
                    stage,
                    least.unwrap_or_default(),
                    x.random,
                    among,
                );
            }
        }
    }
}

// ---------------------------------------------------------------------------
// The sweeps
// ---------------------------------------------------------------------------

/// One card being swept.
struct Sweep<'a> {
    boards: &'a Boards,
    def: &'a Arc<CardDef>,
    text: Text,
    o: &'a Options,
    rep: Report,
}

impl Sweep<'_> {
    /// The shapes compared for each place.
    fn shapes(&self, base: &Scenario) -> Vec<Shape> {
        if base.from == Start::Itself {
            return vec![Shape::Own, Shape::OwnTop, Shape::OwnBelow];
        }
        let apart = |s: &Shape| matches!(s, Shape::Apart);
        // (There are other numbers of cards than two of them where they are.)
        let other = |s: &Shape| {
            let cards: usize = s.parts().iter().map(|p| p.len()).sum();
            cards != 2 || s.parts().iter().any(|p| p.contains(&Part::Token))
        };
        let there = base.place.on_battlefield();
        let all = self.o.shapes.iter().copied();
        all.filter(|s| if there { !apart(s) } else { !other(s) })
            .collect()
    }

    fn play(&self, s: &Scenario, shape: Shape) -> Play {
        Play::new(self.boards, self.def, s, shape, self.o)
    }

    fn wanted(&self, s: &Scenario) -> bool {
        let only = self.o.only.as_ref();
        only.is_none_or(|only| s.to_string().contains(only.as_str()))
    }

    /// Every action with the card from `base.from`, then the permanent leaving each way.
    fn actions(&mut self, base: &Scenario) {
        let shapes = self.shapes(base);
        let count = |s: &Shape| self.play(base, *s).deeds(base).len();
        let counts: Vec<usize> = shapes.iter().map(count).collect();
        let count = counts.iter().max().copied().unwrap_or(0);
        if counts.iter().any(|n| *n != count) {
            let l = vec![other(format!("actions {counts:?}"))];
            let name = base.to_string();
            self.rep
                .add(&name, "actions", "start", (l, vec![]), false, false);
        }
        for n in 0..count {
            let mut todo = vec![(0u8, 0usize)];
            let mut done: HashSet<(u8, usize)> = HashSet::new();
            while let Some((variant, mode)) = todo.pop() {
                if !done.insert((variant, mode)) {
                    continue;
                }
                let s = Scenario {
                    what: What::Act { n, variant, mode },
                    ..base.clone()
                };
                todo.extend(self.act(&s, n, &shapes));
            }
        }
    }

    /// The `n`th action in each game. Returns the variants of its choices worth playing.
    fn act(&mut self, s: &Scenario, n: usize, shapes: &[Shape]) -> Vec<(u8, usize)> {
        let mut more = Vec::new();
        let mut plays = BTreeMap::new();
        let mut on_stack = BTreeMap::new();
        let mut paid = BTreeMap::new();
        let mut among = false;
        let mut waits = false;
        for shape in shapes {
            let mut p = self.play(s, *shape);
            let deeds = p.deeds(s);
            self.rep.games += 1;
            let Some(d) = deeds.get(n).cloned() else {
                continue;
            };
            let before = p.waiting();
            if !p.does(s, d) {
                continue;
            }
            if !p.b.g.stack.is_empty() {
                let there = p.still_there();
                let to = if there { &mut on_stack } else { &mut paid };
                to.insert(*shape, p.fork());
            }
            resolve_all(&mut p.b.g);
            waits |= p.waiting() != before;
            p.look("done", self.def, &self.text);
            {
                let seen = p.seen.lock().unwrap();
                among |= seen.among;
                let first = matches!(
                    s.what,
                    What::Act {
                        variant: 0,
                        mode: 0,
                        ..
                    }
                );
                if first && more.is_empty() {
                    if seen.yes_no {
                        more.push((1, 0));
                    }
                    if seen.optional || seen.option || seen.range {
                        more.push((2, 0));
                    }
                    more.extend(seen.modes.iter().take(8).map(|m| (0, *m)));
                }
            }
            plays.insert(*shape, p);
        }
        // The permanent leaves in response: the spell or ability finds none of its cards (CR 400.7).
        for way in [Way::Destroy, Way::Exile, Way::Return] {
            let s = Scenario {
                way: Some(way),
                response: true,
                ..s.clone()
            };
            if on_stack.is_empty() || !self.wanted(&s) {
                continue;
            }
            self.leaving(&s, &on_stack, way, among);
        }
        // It left as a cost was paid, or as what's on the stack triggered.
        if s.place.on_battlefield() {
            self.taking(s, &paid, Taken::InResponse, among);
            let gone = |p: &Play| !p.still_there();
            if !plays.is_empty() && plays.values().all(gone) {
                self.taking(s, &plays, Taken::Later, among);
            }
        }
        // The permanent leaves later, if something may wait for it.
        let stays = !plays.is_empty() && plays.values().all(Play::still_there);
        let ways = match stays && s.from != Start::Itself && waits {
            true => self.text.ways(),
            false => vec![],
        };
        for way in ways {
            let s = Scenario {
                way: Some(way),
                ..s.clone()
            };
            self.leaving(&s, &plays, way, among);
        }
        if self.wanted(s) {
            let r = self.play_on(plays);
            self.judge(s, &r, among);
        }
        more
    }

    /// The same games with the permanent leaving, and everything resolved after that.
    fn leaving(&mut self, s: &Scenario, plays: &BTreeMap<Shape, Play>, way: Way, among: bool) {
        let mut left = BTreeMap::new();
        for (shape, p) in plays {
            let mut q = p.fork();
            self.rep.games += 1;
            q.leave(way);
            left.insert(*shape, q);
        }
        self.after_leaving(s, left, among);
    }

    /// The permanent has left, and what triggered is on the stack: everything resolves; also with
    /// Twin Beta's card moved on before that, or after it if something waits still.
    fn after_leaving(&mut self, s: &Scenario, mut left: BTreeMap<Shape, Play>, among: bool) {
        self.taking(s, &left, Taken::InResponse, among);
        for q in left.values_mut() {
            resolve_all(&mut q.b.g);
            q.look("left", self.def, &self.text);
        }
        self.taking(s, &left, Taken::Later, among);
        if self.wanted(s) {
            let r = self.play_on(left);
            self.judge(s, &r, among);
        }
    }

    /// The same games with Twin Beta's card moved on by something else, if anything about the
    /// permanent is on the stack or waits.
    fn taking(&mut self, s: &Scenario, plays: &BTreeMap<Shape, Play>, when: Taken, among: bool) {
        let s = Scenario {
            taken: Some(when),
            ..s.clone()
        };
        let waits = |p: &Play| match when {
            Taken::InResponse => !p.b.g.stack.is_empty(),
            Taken::Later => p.waits_for_it(&self.text),
        };
        if s.from == Start::Itself || !plays.values().any(waits) || !self.wanted(&s) {
            return;
        }
        let mut taken = BTreeMap::new();
        for (shape, p) in plays {
            let mut q = p.fork();
            self.rep.games += 1;
            q.take();
            resolve_all(&mut q.b.g);
            q.look("taken", self.def, &self.text);
            taken.insert(*shape, q);
        }
        let r = self.play_on(taken);
        self.judge(&s, &r, among);
    }

    /// Plays all the games on in the same way: to the end step and the next upkeep, if in one of
    /// them something waits for that, and until the card has left the battlefield too.
    fn play_on(&self, mut plays: BTreeMap<Shape, Play>) -> Results {
        if plays.values().any(|p| p.waits(&self.text)) {
            for p in plays.values_mut() {
                p.to_the_end_step();
                p.look("end", self.def, &self.text);
                p.to_the_upkeep();
                p.look("upkeep", self.def, &self.text);
            }
        }
        let words = ["until", "leaves the battlefield", "as long as", "exile"];
        let there = |p: &Play| !p.itself && p.card_there().is_some();
        if self.text.has(&words) && plays.values().any(there) {
            for p in plays.values_mut() {
                p.card_leaves();
                p.look("gone", self.def, &self.text);
            }
        }
        plays.into_iter().map(|(s, p)| (s, p.finish())).collect()
    }

    /// The permanent leaving each way with the card on the battlefield.
    fn watching(&mut self, base: &Scenario) {
        for way in self.text.ways() {
            let s = Scenario {
                what: What::Watch,
                way: Some(way),
                ..base.clone()
            };
            if !self.wanted(&s) {
                continue;
            }
            let mut plays = BTreeMap::new();
            for shape in self.shapes(base) {
                let mut p = self.play(&s, shape);
                self.rep.games += 1;
                // What its abilities do to the permanent first (state triggers, a creature it
                // makes 0/0).
                resolve_all(&mut p.b.g);
                p.leave(way);
                plays.insert(shape, p);
            }
            self.after_leaving(&s, plays, false);
        }
    }

    /// One game without choices of what to do: a fight, a turn, a Saga's chapters.
    fn once(&mut self, base: &Scenario, what: What) {
        let s = Scenario {
            what,
            ..base.clone()
        };
        if !self.wanted(&s) {
            return;
        }
        let mut plays = BTreeMap::new();
        for shape in self.shapes(base) {
            let mut p = self.play(&s, shape);
            self.rep.games += 1;
            resolve_all(&mut p.b.g);
            match s.what {
                What::Fight { attacks } => p.fight(&s, attacks),
                What::Turn => p.turn(&s, self.def, &self.text),
                What::Chapters => p.chapters(self.def, &self.text),
                What::Act { .. } | What::Watch => {}
            }
            p.look("done", self.def, &self.text);
            plays.insert(shape, p);
        }
        let r = self.play_on(plays);
        self.judge(&s, &r, false);
    }

    /// `among`: someone chose some of the twins and not the others before the games went on.
    fn judge(&mut self, s: &Scenario, r: &Results, among: bool) {
        if self.o.verbose {
            show(s, r);
        }
        let among = among || r.values().any(|x| x.among);
        self.rep.compare(s, r, among);
    }

    /// Every game with the card beside the permanent.
    fn beside(&mut self) {
        let f = self.def.front();
        let permanent = f.chars.is_permanent_type();
        let attaches = f
            .chars
            .subtypes
            .iter()
            .any(|s| matches!(s.as_str(), "Aura" | "Equipment"));
        let any = |want: &dyn Fn(&AbilityKind) -> bool| {
            let mut faces = self.def.faces.iter();
            faces.any(|f| f.chars.abilities.iter().any(|a| want(&a.kind)))
        };
        let watches = any(&|k| matches!(k, AbilityKind::Triggered(_) | AbilityKind::Static(_)));
        let activated = any(&|k| matches!(k, AbilityKind::Activated(_)));
        let rich = self.text.wants_rich();
        if self.o.more && !self.text.moves() {
            return;
        }
        for kind in KINDS {
            let wanted = match kind {
                Kind::Rich => rich,
                // (With more shapes, only where the others don't do.)
                Kind::Plain => !self.o.more || !rich || self.text.has(&["non"]),
            };
            if !wanted {
                continue;
            }
            for place in PLACES {
                let there = place.on_battlefield();
                let asked = match place {
                    Place::Play | Place::Stolen => true,
                    Place::Died => self.text.has(&["graveyard", "die"]),
                    Place::Exiled => self.text.has(&["exile"]),
                    Place::Returned => self.text.has(&["hand", "discard", "card"]),
                    Place::Tucked => self.text.has(&["library", "top "]),
                };
                if !asked {
                    continue;
                }
                for who in [P0, P1] {
                    if place == Place::Stolen && who == P0 && !self.text.has(&["own"]) {
                        continue;
                    }
                    let base = |from: Start| Scenario {
                        kind,
                        place,
                        who,
                        from,
                        what: What::Watch,
                        way: None,
                        response: false,
                        taken: None,
                    };
                    // Cast or played from the hand, and what else it does from there.
                    self.actions(&base(Start::Hand));
                    if permanent {
                        if attaches && there {
                            self.actions(&base(Start::Attached));
                            self.watching(&base(Start::Attached));
                        }
                        if activated || watches {
                            self.actions(&base(Start::Battlefield));
                        }
                        if watches && there {
                            self.watching(&base(Start::Battlefield));
                        }
                        if watches && self.text.has(&["beginning of"]) {
                            self.once(&base(Start::Battlefield), What::Turn);
                        }
                        if f.chars.has_subtype("Saga") {
                            self.once(&base(Start::Battlefield), What::Chapters);
                        }
                        self.fights(&base, place, who, attaches);
                    }
                    if self.text.has(&["graveyard"]) {
                        self.actions(&base(Start::Graveyard));
                    }
                }
            }
        }
    }

    /// The card's fights with the permanent, or the permanent's with the card attached.
    fn fights(&mut self, base: &dyn Fn(Start) -> Scenario, place: Place, who: PlayerId, on: bool) {
        let words = ["combat", "block", "attack", "deals damage", "dealt damage"];
        if !place.on_battlefield() || !self.text.has(&words) {
            return;
        }
        let its_controller = if place == Place::Stolen { P1 } else { P0 };
        let creature = self.def.front().chars.is_creature();
        let from = match (on, creature) {
            (true, _) if who == its_controller => Start::Attached,
            (false, true) if who != its_controller => Start::Battlefield,
            _ => return,
        };
        for attacks in [true, false] {
            self.once(&base(from), What::Fight { attacks });
        }
    }

    /// Every game with the card as a component of the permanent.
    fn itself(&mut self) {
        let front = &self.def.front().chars;
        if !front.is_creature() || front.abilities.is_empty() {
            return;
        }
        for place in [Place::Play, Place::Stolen] {
            let who = if place == Place::Play { P0 } else { P1 };
            let base = Scenario {
                kind: Kind::Plain,
                place,
                who,
                from: Start::Itself,
                what: What::Watch,
                way: None,
                response: false,
                taken: None,
            };
            self.actions(&base);
            self.watching(&base);
        }
    }
}

fn show(s: &Scenario, r: &Results) {
    println!("######## {s}");
    for (shape, x) in r {
        println!("=== {shape:?}{}", if x.random { " (random)" } else { "" });
        for l in &x.log {
            println!("    {l}");
        }
        for (n, l) in &x.stages {
            println!("  -- {n}");
            for l in l {
                println!("    {:?} {} | {}", l.whose, l.state, l.chars);
            }
        }
    }
}

fn printed(l: &Lines) -> String {
    let plain = "2/2 G [] [Creature] [\"Bear\"]";
    let rich = "5/5 WUBRG [Legendary] [Artifact, Creature, Enchantment, Land] [\"Clue\", \"Food\", \"Forest\", \"Island\", \"Mountain\", \"Plains\", \"Swamp\", \"Treasure\"]* has[\"{T}: Add {B}.\", \"{T}: Add {G}.\", \"{T}: Add {R}.\", \"{T}: Add {U}.\", \"{T}: Add {W}.\"]";
    let line = |x: &Line| {
        let c = x.chars.replace(rich, "RICH").replace(plain, "PLAIN");
        format!("{:?} {} | {c}", x.whose, x.state)
    };
    l.iter().map(line).collect::<Vec<_>>().join(" ;; ")
}

/// The registered differences ([`REGISTERED`]).
fn registered() -> BTreeSet<(String, String)> {
    let text = std::fs::read_to_string(REGISTERED).unwrap_or_default();
    let rows = text.lines().filter(|l| !l.starts_with('#'));
    let rows = rows.filter_map(|l| l.split_once('\t'));
    rows.map(|(k, c)| (k.to_string(), c.to_string())).collect()
}

pub fn run(args: &[String]) {
    let mut names: Option<Vec<String>> = None;
    let mut out: Option<String> = None;
    let mut dump: Option<String> = None;
    let (mut write, mut everything) = (false, false);
    let mut threads = 2;
    let (mut from, mut count, mut step) = (0, usize::MAX, 1);
    let (mut own, mut beside) = (false, true);
    let mut o = Options {
        verbose: false,
        only: None,
        shapes: vec![Shape::One, Shape::AB, Shape::BA, Shape::Apart],
        more: false,
    };
    let mut it = args.iter();
    while let Some(a) = it.next() {
        let mut value = || it.next().cloned().unwrap_or_default();
        let mut number = || value().parse::<usize>().expect("a number");
        match a.as_str() {
            "--card" => names = Some(vec![value()]),
            "--names" => {
                let text = std::fs::read_to_string(value()).expect("names file");
                names = Some(text.lines().map(str::to_string).collect());
            }
            "--out" => out = Some(value()),
            "--dump" => dump = Some(value()),
            "--threads" => threads = number(),
            "--from" => from = number(),
            "--count" => count = number(),
            "--step" => step = number(),
            "--verbose" => o.verbose = true,
            "--write" => write = true,
            "--all" => everything = true,
            "--scenario" => o.only = Some(value()),
            "--own" => (own, beside) = (true, false),
            "--more" => {
                o.more = true;
                o.shapes = vec![
                    Shape::One,
                    Shape::AB,
                    Shape::BA,
                    Shape::Apart,
                    Shape::ABC,
                    Shape::Meld,
                    Shape::OnToken,
                    Shape::UnderToken,
                    Shape::Commander,
                    Shape::CommanderTop,
                    Shape::CommanderBelow,
                    Shape::FaceDownBelow,
                    Shape::FaceDownTop,
                    Shape::Two,
                    Shape::TwoMerged,
                ];
            }
            unknown => {
                eprintln!("merged-sweep: unknown option {unknown}");
                eprintln!(
                    "usage: merged-sweep [--own] [--more] [--card NAME] [--names FILE] [--from N] \
                     [--count N] [--step N] [--threads N] [--all] [--write] [--out FILE] \
                     [--dump FILE] [--scenario NAME] [--verbose]"
                );
                std::process::exit(2);
            }
        }
    }
    if write && o.only.is_some() {
        eprintln!("merged-sweep: --write needs all the scenarios of a card, not --scenario");
        std::process::exit(2);
    }
    let mut seen = HashSet::new();
    let wanted: Option<HashSet<String>> =
        names.map(|v| v.iter().map(|n| n.to_lowercase()).collect());
    let named = |n: &str| {
        wanted
            .as_ref()
            .is_none_or(|w| w.contains(&n.to_lowercase()))
    };
    let cards: Vec<&mtg_data::scryfall::ScryfallCard> = mtg_data::cards()
        .iter()
        .filter(|c| c.is_playable_card() && c.is_paper())
        .filter(|c| seen.insert(c.name.to_lowercase()))
        .filter(|c| named(&c.name))
        .skip(from)
        .step_by(step)
        .take(count)
        .collect();
    let mut boards = Boards::new();
    boards.prepare(&o.shapes);
    let next = AtomicUsize::new(0);
    let all: Mutex<Vec<(usize, Report)>> = Mutex::new(vec![]);
    let panics: Mutex<Vec<String>> = Mutex::new(vec![]);
    let started = std::time::Instant::now();
    std::thread::scope(|sc| {
        for _ in 0..threads {
            sc.spawn(|| loop {
                let i = next.fetch_add(1, Ordering::Relaxed);
                let Some(c) = cards.get(i) else { break };
                let def = Arc::new(CardDef::from_scryfall(c));
                if !def.is_fully_supported() {
                    continue;
                }
                let began = std::time::Instant::now();
                let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                    let mut s = Sweep {
                        boards: &boards,
                        def: &def,
                        text: Text::of(&def),
                        o: &o,
                        rep: Report {
                            found: vec![],
                            dump: vec![],
                            games: 0,
                            card: def.name.to_string(),
                        },
                    };
                    if beside {
                        s.beside();
                    }
                    if own {
                        s.itself();
                    }
                    s.rep
                }));
                if began.elapsed().as_secs() >= 2 {
                    let games = r.as_ref().map_or(0, |r| r.games);
                    eprintln!("{}: {games} games in {:?}", def.name, began.elapsed());
                }
                match r {
                    Ok(rep) => all.lock().unwrap().push((i, rep)),
                    Err(_) => panics.lock().unwrap().push(def.name.to_string()),
                }
                if i % 1000 == 999 {
                    eprintln!("{} cards, {:?}", i + 1, started.elapsed());
                }
            });
        }
    });
    let mut all = all.into_inner().unwrap();
    all.sort_by_key(|(i, _)| *i);
    let mut registered = registered();
    let mut text = String::new();
    let mut kinds: BTreeMap<&str, (usize, HashSet<&str>, usize)> = BTreeMap::new();
    let mut leads: BTreeSet<(String, String)> = BTreeSet::new();
    for f in all.iter().flat_map(|(_, r)| &r.found) {
        let e = kinds.entry(f.kind).or_default();
        e.0 += 1;
        e.1.insert(&f.card);
        let row = (f.kind.to_string(), f.card.clone());
        let known = registered.contains(&row);
        if f.flags().is_empty() {
            leads.insert(row);
        }
        if !everything && (known || !f.flags().is_empty()) {
            continue;
        }
        e.2 += 1;
        let _ = writeln!(
            text,
            "{}\t{}\t{}\t{}\t{}\t{}\t{}",
            f.card,
            f.scenario,
            f.kind,
            f.stage,
            f.flags(),
            printed(&f.left),
            printed(&f.right),
        );
    }
    if write {
        // (With `--more` or `--own` only what they add is compared for all that a card does.)
        let compared = |kind: &str| match kind {
            "order" | "one" | "apart" | "twins" | "actions" => beside && !o.more,
            _ => own == kind.starts_with("own"),
        };
        let swept: HashSet<&str> = all.iter().map(|(_, r)| r.card.as_str()).collect();
        registered.retain(|(kind, card)| !compared(kind) || !swept.contains(card.as_str()));
        registered.extend(leads.into_iter().filter(|(kind, _)| compared(kind)));
        let rows = registered.iter().map(|(k, c)| format!("{k}\t{c}\n"));
        let rows: String = rows.collect();
        std::fs::write(REGISTERED, format!("{ABOUT_REGISTERED}{rows}")).expect("write");
    }
    match out {
        Some(p) => std::fs::write(p, &text).expect("write"),
        None => print!("{text}"),
    }
    if let Some(p) = dump {
        let lines: Vec<&str> = all
            .iter()
            .flat_map(|(_, r)| r.dump.iter().map(String::as_str))
            .collect();
        std::fs::write(p, lines.join("\n")).expect("write");
    }
    let games: usize = all.iter().map(|(_, r)| r.games).sum();
    let played = all.iter().filter(|(_, r)| r.games > 0).count();
    println!(
        "{} cards, {played} of them played, {games} games in {:?}",
        all.len(),
        started.elapsed()
    );
    for (k, (n, c, shown)) in &kinds {
        println!(
            "  {k}: {n} differences on {} cards, {shown} printed",
            c.len()
        );
    }
    let panics = panics.into_inner().unwrap();
    if !panics.is_empty() {
        println!("  panicked: {}", panics.join(" | "));
    }
}
