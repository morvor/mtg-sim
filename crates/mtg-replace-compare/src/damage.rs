//! Random boards of permanents with effects on damage, shields and other effects of spells that
//! have resolved, on each of which one batch of damage is dealt at the same time. What becomes of
//! it can be compared with the reference, with choices at random ([`compared`]) or with all there
//! are ([`as_in_the_reference`]), and with what becomes of it if the same damage is dealt in
//! another order ([`in_another_order`]): the engine's order means nothing (CR 510.2, 616.1).

use mtg_engine::ability::{AbilityKind, ReplacementEvent, StaticEffect};
use mtg_engine::agents::RandomAgent;
use mtg_engine::decision::{Agent, Answer, Decision};
use mtg_engine::events::Event;
use mtg_engine::game::Game;
use mtg_engine::replace_log::{capture, EvSnap, Record};
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::types::*;
use mtg_engine::CardDb;
use mtg_replace_ref as r;
use std::collections::BTreeMap;
use std::sync::{Arc, Mutex};

use crate::compare::{self, Comparison, Status};
use crate::{compare_records, translate};

/// The most ways to choose that are tried on one board.
const WAYS: usize = 400;

/// The names, sorted, of the permanent cards with a static ability's effect on damage, or on what
/// reduces a life total (Enduring Angel), that are fully supported.
pub fn cards() -> Vec<String> {
    fn on_damage(e: &ReplacementEvent) -> bool {
        match e {
            ReplacementEvent::Damage { .. }
            | ReplacementEvent::NoncombatDamage { .. }
            | ReplacementEvent::LifeReducedTo { .. } => true,
            ReplacementEvent::Where { event, .. } => on_damage(event),
            _ => false,
        }
    }
    let db = CardDb::global();
    let mut out: Vec<String> = Vec::new();
    for c in mtg_data::cards().iter() {
        if !c.is_playable_card() || !c.is_legal_somewhere() || !c.is_paper() {
            continue;
        }
        // (Compiling every card takes a while.)
        let faces = c.card_faces.iter().flatten();
        let texts = faces
            .filter_map(|f| f.oracle_text.as_ref())
            .chain(&c.oracle_text);
        if !texts
            .into_iter()
            .any(|x| x.contains("damage") || x.contains("life total"))
        {
            continue;
        }
        let Some(def) = db.get(&c.name).filter(|d| d.is_fully_supported()) else {
            continue;
        };
        let front = &def.faces[0].chars;
        let effect = |a: &AbilityKind| match a {
            AbilityKind::Static(s) => {
                matches!(&s.effect, StaticEffect::Replacement(d) if on_damage(&d.event))
            }
            _ => false,
        };
        if front.is_permanent_type() && front.abilities.iter().any(|a| effect(&a.kind)) {
            out.push(c.name.clone());
        }
    }
    out.sort();
    out.dedup();
    out
}

/// Creatures without such an effect: with lifelink, deathtouch, infect and no such ability.
const CREATURES: [&str; 9] = [
    "Grizzly Bears",
    "Hill Giant",
    "Memnite",
    "Child of Night",
    "Typhoid Rats",
    "Glistener Elf",
    "Goblin Piker",
    "Serra Angel",
    "Phantom Warrior",
];

/// Creatures whose own prevention effect lasts while they have +1/+1 counters, of which there's
/// one on many boards: what it does as well can meet what another effect does.
const WITH_COUNTERS: [&str; 6] = [
    "Undergrowth Champion",
    "Oathsworn Knight",
    "Ugin's Conjurant",
    "Magma Pummeler",
    "Phantom Centaur",
    "Rock Hydra",
];

/// A sequence of numbers that depends on where it starts only (SplitMix64).
struct Numbers(u64);

impl Numbers {
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }

    fn below(&mut self, n: usize) -> usize {
        (self.next() % n.max(1) as u64) as usize
    }

    fn one_of<T: Clone>(&mut self, v: &[T]) -> T {
        v[self.below(v.len())].clone()
    }
}

/// The choices made so far.
type Made = Arc<Mutex<Vec<String>>>;

fn note(made: &Made, p: PlayerId, d: &Decision, a: &Answer) {
    let mut made = made.lock().unwrap_or_else(|e| e.into_inner());
    made.push(format!("{p}: {d:?} -> {a:?}"));
}

/// Chooses at random among effects.
struct AtRandom {
    numbers: Numbers,
    others: RandomAgent,
    made: Made,
}

impl Agent for AtRandom {
    fn decide(&mut self, g: &Game, p: PlayerId, d: &Decision) -> Answer {
        let a = match d {
            Decision::ChooseReplacement { options } => {
                Answer::Index(self.numbers.below(options.len()))
            }
            _ => self.others.decide(g, p, d),
        };
        note(&self.made, p, d, &a);
        a
    }
}

/// The choices made while damage is dealt.
#[derive(Default)]
struct Choices {
    /// Each with the number of its options.
    made: Vec<(usize, usize)>,
    texts: Vec<String>,
    /// Whether there was one [`ByPath`] doesn't know the options of.
    other: bool,
}

/// Makes the choices of a path, then takes the first option each time.
struct ByPath {
    path: Vec<usize>,
    /// The damage a shield is divided among.
    shielded: Vec<(ObjectId, Entity, u32)>,
    choices: Arc<Mutex<Choices>>,
}

impl Agent for ByPath {
    fn decide(&mut self, _g: &Game, p: PlayerId, d: &Decision) -> Answer {
        let mut choices = self.choices.lock().unwrap_or_else(|e| e.into_inner());
        let mut one_of = |n: usize| {
            let i = self.path.get(choices.made.len()).map_or(0, |i| *i);
            choices.made.push((i, n));
            i
        };
        let a = match d {
            Decision::ChooseReplacement { options } | Decision::ChooseOption { options, .. } => {
                Answer::Index(one_of(options.len()))
            }
            Decision::Order { items, .. } if items.len() < 6 => {
                let orders = (1..=items.len()).product();
                Answer::Indices(nth_order(items.len(), one_of(orders)))
            }
            Decision::YesNo { .. } => Answer::Bool(one_of(2) == 0),
            Decision::Divide {
                total,
                recipients,
                min_each: 0,
                ..
            } => {
                let dealt = |r: &Entity| {
                    let to = self.shielded.iter().filter(|(_, to, _)| to == r);
                    to.map(|(_, _, n)| i64::from(*n)).sum::<i64>()
                };
                let most: Vec<i64> = recipients.iter().map(dealt).collect();
                let mut ways = divisions(i64::from(*total), recipients.len());
                ways.retain(|w| w.iter().zip(&most).all(|(n, most)| n <= most));
                match ways.len() {
                    0 => Answer::Default,
                    n => Answer::Numbers(ways.swap_remove(one_of(n))),
                }
            }
            _ => {
                choices.other = true;
                Answer::Default
            }
        };
        choices.texts.push(format!("{p}: {d:?} -> {a:?}"));
        a
    }
}

/// The `k`th of the orders `n` things can be put in.
fn nth_order(n: usize, mut k: usize) -> Vec<usize> {
    let mut left: Vec<usize> = (0..n).collect();
    let mut out = Vec::new();
    while !left.is_empty() {
        out.push(left.remove(k % left.len()));
        k /= left.len() + 1;
    }
    out
}

/// The ways to divide `total` among `n`.
fn divisions(total: i64, n: usize) -> Vec<Vec<i64>> {
    if n < 2 {
        return vec![vec![total; n]];
    }
    let first = |i: i64| {
        let rest = divisions(total - i, n - 1).into_iter();
        rest.map(move |v| [vec![i], v].concat())
    };
    (0..=total).flat_map(first).collect()
}

struct Board {
    t: TestGame,
    /// What's there beside the creatures.
    effects: Vec<String>,
    damage: Vec<(ObjectId, Entity, u32)>,
    combat: bool,
    /// The source whose damage a shield for several recipients is for, if it's for one's only.
    only_from: Option<ObjectId>,
    /// Whether there's a shield for several recipients.
    shares_a_shield: bool,
}

impl Board {
    fn new(seed: u64, cards: &[String]) -> Board {
        let mut n = Numbers(seed);
        let mut t = TestGame::new(2);
        t.set_step(P1, Step::PrecombatMain);
        let mut creatures: Vec<ObjectId> = Vec::new();
        for _ in 0..2 + n.below(4) {
            let p = n.one_of(&[P0, P1]);
            creatures.push(t.battlefield(p, n.one_of(&CREATURES)));
        }
        let mut b = Board {
            t,
            effects: Vec::new(),
            damage: Vec::new(),
            combat: false,
            only_from: None,
            shares_a_shield: false,
        };
        let mut counters = Numbers(seed.rotate_left(32));
        let mut chosen: Vec<(PlayerId, String)> = (0..1 + n.below(4))
            // (More of P0's than of P1's: several one player chooses among.)
            .map(|_| (n.one_of(&[P0, P0, P1]), n.one_of(cards)))
            .collect();
        if counters.below(4) == 0 {
            let p = counters.one_of(&[P0, P0, P1]);
            chosen.push((p, counters.one_of(&WITH_COUNTERS).to_string()));
        }
        for (p, name) in chosen {
            let c = b.t.battlefield(p, &name);
            b.effects.push(format!("{p} {name}"));
            let chars = &b.t.g.obj(c).chars;
            let attaches = chars.has_subtype("Aura") || chars.has_subtype("Equipment");
            let creature = chars.is_creature();
            // The effects of many last while the creature has counters, which it enters with.
            let has_counters = creature && chars.rules_text.contains("+1/+1 counter");
            let needs_low_life = chars.rules_text.contains("life total would be reduced");
            if attaches {
                b.t.g.attach(c, Entity::Object(n.one_of(&creatures)));
            }
            if creature {
                creatures.push(c);
            }
            if has_counters {
                let k = 1 + counters.below(3) as u32;
                b.t.g.add_counters(Entity::Object(c), "+1/+1", k, None);
                b.effects.push(format!("{k} counters on it"));
            }
            if needs_low_life {
                let life = 1 + counters.below(8) as i32;
                b.t.g.player_mut(p).life = life;
                b.effects.push(format!("{p} at {life} life"));
            }
        }
        if n.below(4) == 0 {
            let c = n.one_of(&creatures);
            b.t.g.add_counters(Entity::Object(c), "shield", 1, None);
            b.effects.push(format!("shield on {}", b.t.g.describe(c)));
        }
        if n.below(2) == 0 {
            b.t.settle();
            creatures.retain(|c| b.t.g.is_live(*c));
            b.resolve_one(&mut n, &mut creatures);
        }
        let mut more = Numbers(!seed);
        if more.below(4) == 0 {
            b.t.settle();
            creatures.retain(|c| b.t.g.is_live(*c));
            b.resolve_another(&mut more, &creatures);
        }
        b.t.settle();
        creatures.retain(|c| b.t.g.is_live(*c));
        let mut recipients = vec![Entity::Player(P0), Entity::Player(P1)];
        recipients.extend((0..3).map(|_| Entity::Object(n.one_of(&creatures))));
        recipients.truncate(1 + n.below(5));
        let sources: Vec<ObjectId> = (0..1 + n.below(3)).map(|_| n.one_of(&creatures)).collect();
        for _ in 0..2 + n.below(4) {
            let (source, to) = (n.one_of(&sources), n.one_of(&recipients));
            if Entity::Object(source) != to {
                b.damage.push((source, to, 1 + n.below(4) as u32));
            }
        }
        b.combat = n.below(2) == 0;
        b
    }

    /// A spell or ability resolves whose effect is a shield, or lasts for the turn.
    fn resolve_one(&mut self, n: &mut Numbers, creatures: &mut Vec<ObjectId>) {
        let c = Entity::Object(n.one_of(creatures));
        let on = n.one_of(&[c, c, Entity::Player(P0), Entity::Player(P1)]);
        let p = n.one_of(&[P0, P1]);
        let t = &mut self.t;
        t.lands(p, "Plains", 8);
        t.lands(p, "Mountain", 8);
        t.g.turn.priority = Some(p);
        let name = n.one_of(&[
            "Mending Hands",
            "Mending Hands",
            "Chant of Vitu-Ghazi",
            "Captain's Maneuver",
            "Warrior en-Kor",
            "Warrior en-Kor",
        ]);
        if name == "Warrior en-Kor" {
            let kor = t.battlefield(p, name);
            let own = |c: &ObjectId| t.g.obj(*c).controller == p;
            let own: Vec<ObjectId> = creatures.iter().copied().filter(own).collect();
            creatures.push(kor);
            if own.is_empty() {
                return;
            }
            let (to, times) = (n.one_of(&own), 1 + n.below(4));
            for _ in 0..times {
                t.g.turn.priority = Some(p);
                let activated = t.activate(p, kor, 0, &[Entity::Object(to)]);
                activated.expect("it can be activated");
                t.resolve();
            }
            let to = t.g.describe(to);
            self.effects
                .push(format!("{p} {name} {times} times, to {to}"));
            return;
        }
        let card = t.hand(p, name);
        let spell = t.cast(p, card);
        let about = match name {
            "Mending Hands" => {
                spell.target(on).go();
                format!("on {on:?}")
            }
            "Chant of Vitu-Ghazi" => {
                spell.go();
                String::new()
            }
            _ => {
                let to = Entity::Object(n.one_of(creatures));
                if to == on {
                    return;
                }
                let x = 1 + n.below(4) as i64;
                spell.x(x).targets(&[on, to]).go();
                format!("{x} from {on:?} to {to:?}")
            }
        };
        t.resolve();
        self.effects.push(format!("{p} {name} {about}"));
    }

    /// A spell resolves whose effect is on the damage to a player, and to what they control.
    fn resolve_another(&mut self, n: &mut Numbers, creatures: &[ObjectId]) {
        let (p, on) = (n.one_of(&[P0, P1]), n.one_of(creatures));
        let to = n.one_of(&[on.into(), on.into(), Entity::Player(P0), Entity::Player(P1)]);
        let t = &mut self.t;
        t.lands(p, "Plains", 8);
        t.lands(p, "Mountain", 8);
        t.g.turn.priority = Some(p);
        let name = n.one_of(&[
            "Harm's Way",
            "Harm's Way",
            "Divine Deflection",
            "Divine Deflection",
            "Channel Harm",
            "Comeuppance",
            "Deflecting Palm",
        ]);
        let card = t.hand(p, name);
        let spell = t.cast(p, card);
        let mut about = String::new();
        match name {
            "Comeuppance" | "Deflecting Palm" => spell.go(),
            "Channel Harm" => spell.target(on).go(),
            "Divine Deflection" => {
                let x = 1 + n.below(4) as i64;
                about = format!("{x} ");
                spell.x(x).target(to).go()
            }
            _ => spell.target(to).go(),
        };
        self.shares_a_shield = ["Harm's Way", "Divine Deflection"].contains(&name);
        if ["Harm's Way", "Deflecting Palm"].contains(&name) {
            let source = n.one_of(creatures);
            t.answer_choose(p, &[Entity::Object(source)]);
            about = format!("from {} ", t.g.describe(source));
            self.only_from = Some(source);
        }
        t.resolve();
        let to = if name == "Channel Harm" {
            on.into()
        } else {
            to
        };
        self.effects.push(format!("{p} {name} {about}to {to:?}"));
    }

    fn describe(&self) -> String {
        let name = |e: Entity| match e {
            Entity::Object(o) => self.t.g.describe(o),
            Entity::Player(p) => p.to_string(),
        };
        let damage = |(source, to, n): &(ObjectId, Entity, u32)| {
            format!("{}->{} {n}", name(Entity::Object(*source)), name(*to))
        };
        let damage: Vec<String> = self.damage.iter().map(damage).collect();
        let kind = if self.combat { "combat " } else { "" };
        format!("{:?}, {kind}damage {damage:?}", self.effects)
    }
}

/// What the damage of a board can come to by its players' choices, each with the choices that lead
/// to it.
type Outcomes<O> = BTreeMap<O, Vec<String>>;

/// Deals the damage of `b` once for each way its players can choose; `seen` says what it came to
/// from the game before and after, and its replacement log. `None` if there are more than
/// [`WAYS`], or a player is asked something else than which effect or damage comes first, or
/// whether one applies.
fn each_way<O: Ord>(
    b: &Board,
    mut seen: impl FnMut(&Game, &Game, &[Record]) -> Option<O>,
) -> Option<Outcomes<O>> {
    let mut out = Outcomes::new();
    let mut path: Vec<usize> = Vec::new();
    for _ in 0..WAYS {
        let choices: Arc<Mutex<Choices>> = Arc::default();
        let mut g = b.t.g.clone();
        let agent = |_| {
            let from = |(s, ..): &&(ObjectId, Entity, u32)| b.only_from.is_none_or(|x| x == *s);
            Box::new(ByPath {
                path: path.clone(),
                shielded: b.damage.iter().filter(from).copied().collect(),
                choices: choices.clone(),
            }) as Box<dyn Agent>
        };
        g.set_agents((0..g.players.len()).map(agent).collect());
        let ((), records) = capture("damage", || {
            g.deal_damage_batch(b.damage.clone(), b.combat);
        });
        let came_to = seen(&b.t.g, &g, &records)?;
        let choices = std::mem::take(&mut *choices.lock().unwrap_or_else(|e| e.into_inner()));
        if choices.other {
            return None;
        }
        out.entry(came_to).or_insert(choices.texts);
        // The next path: this one up to the last choice with another option left.
        let mut made = choices.made;
        while made.last().is_some_and(|(i, n)| i + 1 >= *n) {
            made.pop();
        }
        let Some(last) = made.last_mut() else {
            return Some(out);
        };
        last.0 += 1;
        path = made.into_iter().map(|(i, _)| i).collect();
    }
    None
}

/// The damage dealt since `before`, and the state of the board after it.
fn state(before: &Game, g: &Game) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    let events = g.turn_events.iter().chain(g.events.iter());
    for e in events.skip(before.turn_events.len() + before.events.len()) {
        if let Event::Damage {
            source,
            target,
            amount,
            combat,
            ..
        } = e
        {
            out.push(format!("{source:?}->{target:?} {amount} {combat}"));
        }
    }
    for (p, x) in g.players.iter().enumerate() {
        out.push(format!("player {p}: life {}, {:?}", x.life, x.counters));
    }
    for o in &g.battlefield {
        let x = g.obj(*o);
        let (damage, counters, tapped) = (x.damage, &x.counters, x.tapped);
        let name = g.describe(*o);
        out.push(format!(
            "{name}: damage {damage}, {counters:?}, tapped {tapped}"
        ));
    }
    out.sort();
    out
}

/// How what the damage of a board can come to by its players' choices compares.
pub enum Compared {
    Same,
    /// What differs.
    Different(Vec<String>),
    /// What differs on a board with a shield for several recipients (Harm's Way, Divine
    /// Deflection). Its player divides it before anyone chooses which effects come first, and only
    /// if it isn't enough for the damage as it is then: what they choose next may leave a part of
    /// it unused, or make the damage more (docs/agents/engine-gaps.md).
    SharesAShield(Vec<String>),
}

impl Compared {
    fn of(b: &Board, differs: Vec<String>) -> Self {
        match (differs.is_empty(), b.shares_a_shield) {
            (true, _) => Self::Same,
            (false, true) => Self::SharesAShield(differs),
            (false, false) => Self::Different(differs),
        }
    }
}

/// Whether what the damage of the board `seed` (with some of `cards`) can come to by its players'
/// choices is the same if the damage is given in another order. `None` if they can choose in too
/// many ways ([`each_way`]).
pub fn in_another_order(seed: u64, cards: &[String]) -> Option<Compared> {
    let mut b = Board::new(seed, cards);
    let seen = |before: &Game, after: &Game, _: &[Record]| Some(state(before, after));
    let (board, first) = (b.describe(), each_way(&b, seen)?);
    let last = b.damage.len().saturating_sub(1);
    let others: [fn(&mut Vec<_>, usize); 2] = [|d, _| d.reverse(), |d, last| d.rotate_left(last)];
    let mut found = Vec::new();
    for put in others {
        put(&mut b.damage, last);
        let other = each_way(&b, seen)?;
        for (one, another, order) in [(&first, &other, &board), (&other, &first, &b.describe())] {
            for (outcome, choices) in one.iter().filter(|(o, _)| !another.contains_key(*o)) {
                found.push(format!("only in the order of {order}: {outcome:?}"));
                found.extend(choices.iter().map(|c| format!("  {c}")));
            }
        }
        if !found.is_empty() {
            break;
        }
    }
    Some(Compared::of(&b, found))
}

/// Whether what the damage of the board `seed` (with some of `cards`) can come to by its players'
/// choices is what it can in the reference, but for what only dividing a shield between sources
/// comes to there ([`compare::Way::divides`]). `None` if they can choose in too many ways, an
/// effect isn't one the reference has, or none applies.
pub fn as_in_the_reference(seed: u64, cards: &[String]) -> Option<Compared> {
    let b = Board::new(seed, cards);
    let mut input: Option<r::Input> = None;
    let ours = each_way(&b, |_, _, records| {
        let records = &*translate::without_replaced_losses(records);
        let groups = translate::groups(records);
        let damage = |g: &&translate::Group| matches!(g.primary[0].event, EvSnap::Damage { .. });
        let c = compare::compare(groups.iter().find(damage)?, None);
        if matches!(c.status, Status::Skipped(_)) {
            return None;
        }
        // (The cards of a library it gets to are more in some ways than in others.)
        match (&mut input, c.input) {
            (Some(all), Some(this)) => {
                let known: Vec<u32> = all.state.objects.iter().map(|o| o.id).collect();
                let more = this.state.objects.into_iter();
                (all.state.objects).extend(more.filter(|o| !known.contains(&o.id)));
            }
            (all, this) => *all = all.take().or(this),
        }
        let mut events = c.ours;
        events.sort();
        Some(events)
    })?;
    let theirs = compare::all_it_comes_to(&input?)?;
    let mut found = Vec::new();
    for (outcome, choices) in ours.iter().filter(|(o, _)| !theirs.contains_key(*o)) {
        found.push(format!("only in ours: {outcome:?}"));
        found.extend(choices.iter().map(|c| format!("  {c}")));
    }
    let there = theirs
        .iter()
        .filter(|(o, way)| !ours.contains_key(*o) && !way.divides);
    for (outcome, way) in there {
        found.push(format!("only in the reference: {outcome:?}"));
        found.extend(way.choices.iter().map(|c| format!("  {c}")));
    }
    if !found.is_empty() {
        found.insert(0, b.describe());
    }
    Some(Compared::of(&b, found))
}

/// A board's damage, with the choices its players made.
pub struct Dealt {
    pub board: String,
    pub choices: Vec<String>,
}

/// What becomes of the damage of the board `seed` (with some of `cards`), whose players choose at
/// random, compared with the reference; and what was dealt and chosen. A difference on a board
/// with a shield its player divided among several recipients, in ours before any effect was chosen,
/// in the reference as the shield is applied, is at that registered reading.
pub fn compared(seed: u64, cards: &[String]) -> (Dealt, Vec<Comparison>) {
    let (dealt, records) = records(seed, cards);
    let mut out = compare_records(&records);
    let divided = dealt.choices.iter().any(|c| c.contains(": Divide {"));
    for c in out.iter_mut().filter(|_| divided) {
        if let (Status::Disagree(_), None) = (&c.status, c.reading) {
            c.reading = Some("shield-divided-among-recipients");
        }
    }
    (dealt, out)
}

/// The replacement log of the damage of the board `seed` (with some of `cards`), whose players
/// choose at random; and what was dealt and chosen.
fn records(seed: u64, cards: &[String]) -> (Dealt, Vec<Record>) {
    capture(&format!("damage {seed}"), || {
        let mut b = Board::new(seed, cards);
        let board = b.describe();
        let made = Made::default();
        let agent = |p: u64| {
            Box::new(AtRandom {
                numbers: Numbers(seed ^ (p + 77)),
                others: RandomAgent::new(seed ^ p),
                made: made.clone(),
            }) as Box<dyn Agent>
        };
        b.t.g.set_agents((0..2).map(agent).collect());
        b.t.g.deal_damage_batch(b.damage.clone(), b.combat);
        let choices = made.lock().map(|m| m.clone()).unwrap_or_default();
        Dealt { board, choices }
    })
}
