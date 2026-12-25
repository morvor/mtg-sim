//! The payment as a sequence of decisions, on a compact state.
//!
//! The game itself is never copied during the search. Each object (every permanent, the payer's
//! hand and graveyard) is an [`ObjState`]; what it can still do for the payment depends only on
//! that state and its class (objects alike for this cost share one), and [`Agg`] counts the
//! objects by it, so a state is checked in time that depends on the kinds of objects and mana,
//! not on their number. Choices are applied to the one state and undone.

use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::rc::Rc;

use super::assign::{
    add_units, needed, reduce, Alt, Group, Mask, Problem, Rep, Solver, Units, GENERIC,
};
use super::{ActivatedMana, PayError, Payment, PaymentShape, BUCKETS};
use crate::cost::{NonManaCost, TotalCost};
use crate::mana::{ManaCost, ManaType, Symbol, COLORS};
use crate::model::{Card, CardType, Chars, Filter, Game, ManaSource, ManaUnit, ObjId, Permanent};
use crate::policy::{Bucket, Choice, ConvokePays, Decision, DecisionKind, Policy, TraceEntry};

/// Index of the restricted generic bucket.
const RESTRICTED: usize = 7;
const ANY_GENERIC: Mask = 1 << RESTRICTED | 1 << GENERIC;
/// Decisions of one payment at most (a bound on the size of its trace).
const MAX_DECISIONS: usize = 250_000;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
enum Loc {
    Battlefield,
    Hand,
    Graveyard,
    /// Anywhere else: exile, another player's graveyard, a token gone.
    Gone,
}

#[derive(Clone, Copy, Debug)]
struct ObjState {
    loc: Loc,
    tapped: bool,
    /// How many of the steps it takes part in (`Searcher::own`) are behind it.
    stage: u32,
    /// Index in `Searcher::sigs` of what it can still do.
    sig: u32,
}

/// What one step of the payment means for one object.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
enum Own {
    /// A mana ability that taps or sacrifices its source.
    Mana {
        tap: bool,
        sacrifice: bool,
        life: u64,
        outs: Vec<Units>,
    },
    /// A mana ability activated as often as wanted (index in `Solver::reps`).
    Repeat(u32),
    TapSelf,
    UntapSelf,
    SacrificeSelf,
    /// Counters are removed or put on it: it has to be there.
    Counters,
    /// A candidate for the cost with this bucket.
    TapFor(usize),
    SacrificeFor(usize),
    DiscardFor(usize),
    ExileHandFor(usize),
    ExileGraveyardFor(usize),
    /// Convoke or improvise, for one of these buckets.
    TapToPay(Mask),
    Delve,
}

/// One step of the payment, in order. Objects are indices in `Searcher::objs`.
#[derive(Clone, Copy, Debug)]
enum Step {
    /// Index in `Searcher::abilities`.
    Mana(usize),
    TapSelf(u32),
    UntapSelf(u32),
    SacrificeSelf(u32),
    Counters,
    /// "Tap / sacrifice / discard / exile N ...": index in `TotalCost::other`, bucket.
    Choose(usize, usize),
    Convoke(u32),
    Improvise(u32),
    Life,
    Delve,
    Spend,
}

/// A mana ability of one of the payer's permanents.
struct Ability {
    obj: u32,
    index: usize,
    tap: bool,
    sacrifice: bool,
    life: u64,
    /// The different outputs: index in `ManaAbility::outputs`, the kinds of mana (indices in
    /// `Searcher::kinds`).
    outs: Vec<(usize, Vec<usize>)>,
}

impl Ability {
    /// An ability whose cost doesn't tap or sacrifice its source is offered again after each
    /// activation (CR 605.3c only forbids activating it again during its own activation).
    fn repeatable(&self) -> bool {
        !self.tap && !self.sacrifice
    }
}

/// The repeatable mana ability being decided on.
#[derive(Clone, Copy, Debug)]
struct Repeating {
    rep: u32,
    /// The first output still allowed: repeated activations take their outputs in the order
    /// listed, so each multiset of outputs is one payment, not one per order of activation.
    after: usize,
    times: u64,
}

/// Everything in a state but the single objects.
#[derive(Clone, Debug)]
struct Agg {
    pos: usize,
    /// Objects by what they can still do.
    sigs: Vec<u64>,
    /// Mana in the pool by kind.
    pool: Vec<u64>,
    /// Still required, per bucket.
    rem: Vec<u64>,
    life: i64,
    repeating: Option<Repeating>,
    /// The objects the current step chooses among, and the next one to decide on.
    cands: Option<Rc<Vec<u32>>>,
    next: usize,
    /// Spend: the current bucket and the lowest kind of mana allowed for it.
    bucket: usize,
    after: usize,
}

/// What has been done, in order.
#[derive(Clone, Copy, Debug)]
pub(super) enum Ev {
    /// Ability (index in `Searcher::abilities`), output (index in `Ability::outs`).
    Mana(u32, u32),
    Tap(u32),
    Untap(u32),
    Sacrifice(u32),
    Convoke(u32, ConvokePays),
    Improvise(u32),
    Discard(u32),
    ExileHand(u32),
    ExileGraveyard(u32),
    Delve(u32),
    /// Bucket, kind of mana.
    Spend(u32, u32),
}

/// An option of a decision.
#[derive(Clone, Copy, Debug)]
enum Opt {
    Skip,
    /// Index in `Ability::outs`.
    Activate(usize),
    Convoke(ConvokePays),
    Take,
    /// Index in `Agg::cands`.
    Object(usize),
    /// Kind of mana.
    Spend(usize),
}

enum Next {
    Decision(Vec<Opt>),
    Done,
    Fail,
}

/// A state to come back to.
struct Mark {
    agg: Agg,
    trail: usize,
    log: usize,
    arrived: usize,
}

pub(super) struct Searcher<'a> {
    game: &'a Game,
    tc: &'a TotalCost,
    solver: Solver,
    /// Some part of the cost can't be paid whatever is chosen.
    impossible: bool,
    /// The search can't represent the cost (more object costs than bits in a `Mask`).
    too_many: bool,
    steps: Vec<Step>,
    /// The objects a step matters to.
    members: Vec<Vec<u32>>,
    /// Per object, the steps that matter to it.
    own: Vec<Vec<u32>>,
    /// The position of `Step::Life`.
    life_step: usize,
    abilities: Vec<Ability>,
    /// The different kinds of mana there can be, sorted, and the buckets each can pay.
    kinds: Vec<ManaUnit>,
    masks: Vec<Mask>,
    /// The payer's hand begins at this object, then the graveyard.
    hand: usize,
    graveyard: usize,
    /// Per object: its class.
    class: Vec<u32>,
    /// Per class: its steps, and whether it goes to the payer's graveyard when it is sacrificed
    /// or discarded.
    classes: Vec<(Vec<Own>, bool)>,
    sig_of: HashMap<(u32, Loc, bool, u32), u32>,
    sigs: Vec<Rc<Vec<Alt>>>,
    sig_ids: HashMap<Rc<Vec<Alt>>, u32>,
    reduced: HashMap<(u32, Mask), Rc<Vec<Alt>>>,
    /// The source's counters after the payment, and the counters removed and added.
    counters: Option<BTreeMap<String, u64>>,
    removed: Vec<(ObjId, String, u64)>,
    added: Vec<(ObjId, String, u64)>,
    // The state.
    objs: Vec<ObjState>,
    agg: Agg,
    /// Cards put into the payer's graveyard, in order.
    arrived: Vec<u32>,
    pub log: Vec<Ev>,
    trail: Vec<(u32, ObjState)>,
}

fn source_matches(f: &Filter, s: &Option<ManaSource>) -> bool {
    let Some(s) = s else { return false };
    (f.any_type.is_empty() || f.any_type.iter().any(|t| s.types.contains(t)))
        && !f.not_type.iter().any(|t| s.types.contains(t))
        && (f.any_subtype.is_empty() || f.any_subtype.iter().any(|x| s.subtypes.contains(x)))
        && f.snow.is_none_or(|v| v == s.snow)
}

/// Whether a unit of mana may be spent on this cost at all.
fn spendable(g: &Game, tc: &TotalCost, u: &ManaUnit) -> bool {
    u.restriction
        .as_ref()
        .is_none_or(|r| g.restriction_allows(r, &tc.paid_for, tc.payer))
        && tc
            .mana_from
            .as_ref()
            .is_none_or(|f| source_matches(f, &u.source))
}

fn pays(tc: &TotalCost, u: &ManaUnit, b: Bucket) -> bool {
    match b {
        Bucket::Color(c) => tc.any_type || u.ty == ManaType::Color(c),
        Bucket::Colorless => tc.any_type || u.ty == ManaType::Colorless,
        Bucket::Snow => u.is_snow(),
        Bucket::RestrictedGeneric => {
            tc.any_type
                || match (u.ty, &tc.x_colors) {
                    (ManaType::Color(c), Some(cs)) => cs.contains(&c),
                    (ManaType::Color(_), None) => true,
                    (ManaType::Colorless, _) => false,
                }
        }
        Bucket::Generic => true,
    }
}

/// The buckets a unit of mana could pay.
fn unit_mask(g: &Game, tc: &TotalCost, u: &ManaUnit) -> Mask {
    if !spendable(g, tc, u) {
        return 0;
    }
    BUCKETS
        .iter()
        .enumerate()
        .filter(|(_, b)| pays(tc, u, **b))
        .fold(0, |m, (k, _)| m | 1 << k)
}

/// The card of a sacrificed nontoken permanent. The model keeps the object's id for it (CR 400.7
/// would make it a new object), and the permanent's mana value as a generic mana cost (its colors
/// are kept separately), so graveyard costs filtering by mana value see it.
fn sacrificed_card(p: &Permanent) -> Card {
    let cost = (p.mana_value > 0).then(|| ManaCost {
        symbols: vec![Symbol::Generic(p.mana_value)],
    });
    let mut c = Card::new(p.id.0, p.owner, &p.name, cost, &p.types);
    c.subtypes = p.subtypes.clone();
    c.colors_override = Some(p.colors.clone());
    c.snow = p.snow;
    c.power = p.power;
    c
}

impl<'a> Searcher<'a> {
    pub fn new(game: &'a Game, tc: &'a TotalCost, budget: usize) -> Searcher<'a> {
        let payer = tc.payer;
        let empty = (vec![], vec![], vec![], 0);
        let (hand, graveyard, pool, life) = game.player(payer).map_or(empty, |p| {
            (
                p.hand.iter().collect::<Vec<_>>(),
                p.graveyard.iter().collect::<Vec<_>>(),
                p.pool.iter().collect::<Vec<_>>(),
                p.life,
            )
        });
        let first_hand = game.battlefield.len();
        let first_graveyard = first_hand + hand.len();
        let n = first_graveyard + graveyard.len();
        let mut rem: Vec<u64> = tc.mana.colored.to_vec();
        rem.extend([
            tc.mana.colorless,
            tc.mana.snow,
            tc.mana.restricted,
            tc.mana.generic,
        ]);
        let mut objs = vec![
            ObjState {
                loc: Loc::Battlefield,
                tapped: false,
                stage: 0,
                sig: 0,
            };
            n
        ];
        for (o, p) in objs.iter_mut().zip(&game.battlefield) {
            o.tapped = p.tapped;
        }
        for o in &mut objs[first_hand..first_graveyard] {
            o.loc = Loc::Hand;
        }
        for o in &mut objs[first_graveyard..] {
            o.loc = Loc::Graveyard;
        }
        let nothing = Rc::new(vec![Alt::default()]);
        let mut s = Searcher {
            game,
            tc,
            solver: Solver::new(vec![], tc.mana.total(), budget),
            impossible: false,
            too_many: false,
            steps: vec![],
            members: vec![],
            own: vec![vec![]; n],
            life_step: 0,
            abilities: vec![],
            kinds: vec![],
            masks: vec![],
            hand: first_hand,
            graveyard: first_graveyard,
            class: vec![0; n],
            classes: vec![],
            sig_of: HashMap::new(),
            sigs: vec![nothing.clone()],
            sig_ids: HashMap::from([(nothing, 0)]),
            reduced: HashMap::new(),
            counters: None,
            removed: vec![],
            added: vec![],
            objs,
            agg: Agg {
                pos: 0,
                sigs: vec![n as u64],
                pool: vec![],
                rem,
                life,
                repeating: None,
                cands: None,
                next: 0,
                bucket: 0,
                after: 0,
            },
            arrived: vec![],
            log: vec![],
            trail: vec![],
        };
        s.plan(&pool, &hand, &graveyard);
        for o in 0..n {
            s.refresh(o as u32);
        }
        s
    }

    /// Lists the steps, and what each means for each object.
    fn plan(&mut self, pool: &[&ManaUnit], hand: &[&Card], graveyard: &[&Card]) {
        let (game, tc) = (self.game, self.tc);
        let payer = tc.payer;
        let mine = |p: &&Permanent| p.controller == payer;
        let mut own: Vec<Vec<Own>> = vec![vec![]; self.objs.len()];

        // 601.2g: "If the total cost includes a mana payment, the player then has a chance to
        // activate mana abilities." {0} is none (README, reading 29).
        let mana_abilities = !tc.mana.is_zero();
        let mut kinds: BTreeSet<ManaUnit> = pool.iter().map(|u| (*u).clone()).collect();
        // Per ability: its source, its index, and per different output its index and mana.
        type Output = (usize, Vec<ManaUnit>);
        let mut listed: Vec<(usize, usize, Vec<Output>)> = vec![];
        for (o, p) in game.battlefield.iter().enumerate() {
            if !mana_abilities || !mine(&p) {
                continue;
            }
            // CR 302.6.
            let sick = p.is(CardType::Creature) && p.summoning_sick && !p.haste;
            for (i, ab) in p.mana_abilities.iter().enumerate() {
                if (ab.cost.tap && sick) || ab.outputs.is_empty() {
                    continue;
                }
                let mut seen: BTreeSet<Vec<ManaType>> = BTreeSet::new();
                let mut outs = vec![];
                for (oi, out) in ab.outputs.iter().enumerate() {
                    let mut key = out.clone();
                    key.sort();
                    if seen.insert(key) {
                        let unit = |t: &ManaType| ManaUnit {
                            ty: *t,
                            source: Some(p.source_info()),
                            restriction: ab.restriction.clone(),
                        };
                        let units: Vec<ManaUnit> = out.iter().map(unit).collect();
                        for u in &units {
                            if !kinds.contains(u) {
                                kinds.insert(u.clone());
                            }
                        }
                        outs.push((oi, units));
                    }
                }
                listed.push((o, i, outs));
            }
        }
        self.kinds = kinds.into_iter().collect();
        self.masks = self.kinds.iter().map(|u| unit_mask(game, tc, u)).collect();
        self.agg.pool = vec![0; self.kinds.len()];
        for u in pool {
            let k = self.kind(u);
            self.agg.pool[k] += 1;
        }
        for (o, i, outs) in listed {
            let cost = &game.battlefield[o].mana_abilities[i].cost;
            let outs: Vec<(usize, Vec<usize>)> = outs
                .into_iter()
                .map(|(oi, us)| (oi, us.iter().map(|u| self.kind(u)).collect()))
                .collect();
            let masks: Vec<Units> = outs
                .iter()
                .map(|(_, ks)| {
                    let mut u = Units::new();
                    for k in ks {
                        add_units(&mut u, self.masks[*k], 1);
                    }
                    u
                })
                .collect();
            let ab = Ability {
                obj: o as u32,
                index: i,
                tap: cost.tap,
                sacrifice: cost.sacrifice_self,
                life: cost.life,
                outs,
            };
            let what = if ab.repeatable() {
                let r = Rep {
                    life: cost.life,
                    outs: masks,
                };
                let reps = &mut self.solver.reps;
                let id = reps.iter().position(|x| *x == r).unwrap_or_else(|| {
                    reps.push(r);
                    reps.len() - 1
                });
                Own::Repeat(id as u32)
            } else {
                Own::Mana {
                    tap: ab.tap,
                    sacrifice: ab.sacrifice,
                    life: ab.life,
                    outs: masks,
                }
            };
            self.abilities.push(ab);
            self.push(
                &mut own,
                Step::Mana(self.abilities.len() - 1),
                [(o as u32, what)],
            );
        }

        // Taps, then convoke and improvise (a permanent tapped first can still be sacrificed).
        let stage_a = |c: &NonManaCost| {
            matches!(
                c,
                NonManaCost::TapSelf | NonManaCost::UntapSelf | NonManaCost::TapUntapped { .. }
            )
        };
        let from_graveyard = |c: &NonManaCost| matches!(c, NonManaCost::ExileFromGraveyard { .. });
        let source = tc
            .source
            .and_then(|s| game.battlefield.iter().position(|p| p.id == s));
        let mut counters = source.map(|o| game.battlefield[o].counters.clone());
        let mut discarded: Vec<bool> = vec![false; hand.len()];
        for (i, c) in tc.other.iter().enumerate().filter(|(_, c)| stage_a(c)) {
            self.cost(&mut own, i, c, source, &mut counters, hand, &mut discarded);
        }
        for (o, p) in game.battlefield.iter().enumerate() {
            if tc.convoke && mine(&p) && p.is(CardType::Creature) {
                let colors = p.colors.iter().fold(0, |m, c| m | 1 << c.index());
                let what = Own::TapToPay(ANY_GENERIC | colors);
                self.push(&mut own, Step::Convoke(o as u32), [(o as u32, what)]);
            }
        }
        for (o, p) in game.battlefield.iter().enumerate() {
            if tc.improvise && mine(&p) && p.is(CardType::Artifact) {
                let what = Own::TapToPay(ANY_GENERIC);
                self.push(&mut own, Step::Improvise(o as u32), [(o as u32, what)]);
            }
        }

        // Sacrifices, discards, exiling from the hand, counters, loyalty.
        for (i, c) in tc.other.iter().enumerate() {
            if !stage_a(c) && !from_graveyard(c) {
                self.cost(&mut own, i, c, source, &mut counters, hand, &mut discarded);
            }
        }
        match (tc.loyalty, source) {
            // [0]: no counters, but the permanent has to be there.
            (Some(0), Some(o)) => {
                self.push(&mut own, Step::Counters, [(o as u32, Own::Counters)]);
            }
            (Some(l), _) => {
                let n = l.unsigned_abs();
                self.count(&mut own, source, &mut counters, "loyalty", n, l < 0);
            }
            (None, _) => {}
        }

        // The graveyard, with the cards that got there while paying.
        let reaches: Vec<Option<Chars>> = {
            let dies = |w: &Own| {
                matches!(
                    w,
                    Own::Mana {
                        sacrifice: true,
                        ..
                    } | Own::SacrificeSelf
                        | Own::SacrificeFor(_)
                )
            };
            let matter = tc.delve || tc.other.iter().any(from_graveyard);
            let permanents = game.battlefield.iter().enumerate().map(|(o, p)| {
                (matter && p.owner == payer && !p.token && own[o].iter().any(dies))
                    .then(|| sacrificed_card(p).chars(payer, 0))
            });
            let hand = hand.iter().enumerate().map(|(i, c)| {
                (matter && discarded[i] && !c.discard_misses_graveyard).then(|| c.chars(payer, 0))
            });
            let there = graveyard.iter().map(|c| matter.then(|| c.chars(payer, 0)));
            permanents.chain(hand).chain(there).collect()
        };
        for (i, c) in tc.other.iter().enumerate() {
            if let NonManaCost::ExileFromGraveyard { filter, count } = c {
                let b = self.bucket(*count);
                let who: Vec<(u32, Own)> = reaches
                    .iter()
                    .enumerate()
                    .filter(|(_, c)| c.as_ref().is_some_and(|c| filter.matches(c, payer)))
                    .map(|(o, _)| (o as u32, Own::ExileGraveyardFor(b)))
                    .collect();
                self.push(&mut own, Step::Choose(i, b), who);
            }
        }
        self.life_step = self.steps.len();
        self.push(&mut own, Step::Life, []);
        if tc.delve {
            let who: Vec<(u32, Own)> = reaches
                .iter()
                .enumerate()
                .filter(|(_, c)| c.is_some())
                .map(|(o, _)| (o as u32, Own::Delve))
                .collect();
            self.push(&mut own, Step::Delve, who);
        }
        self.push(&mut own, Step::Spend, []);
        self.counters = counters;

        let mut ids: HashMap<(Vec<Own>, bool), u32> = HashMap::new();
        for (o, w) in own.into_iter().enumerate() {
            let next = ids.len() as u32;
            let id = *ids.entry((w, reaches[o].is_some())).or_insert(next);
            self.class[o] = id;
        }
        let mut classes: Vec<_> = ids.into_iter().collect();
        classes.sort_by_key(|(_, id)| *id);
        self.classes = classes.into_iter().map(|(c, _)| c).collect();
    }

    fn kind(&self, u: &ManaUnit) -> usize {
        self.kinds.binary_search(u).unwrap_or(0)
    }

    /// Adds a step that matters to these objects.
    fn push(
        &mut self,
        own: &mut [Vec<Own>],
        step: Step,
        who: impl IntoIterator<Item = (u32, Own)>,
    ) {
        let at = self.steps.len() as u32;
        self.steps.push(step);
        let mut members = vec![];
        for (o, what) in who {
            own[o as usize].push(what);
            self.own[o as usize].push(at);
            members.push(o);
        }
        self.members.push(members);
    }

    /// A new bucket for a cost that takes `count` objects.
    fn bucket(&mut self, count: u32) -> usize {
        self.agg.rem.push(u64::from(count));
        if self.agg.rem.len() > Mask::BITS as usize {
            self.too_many = true;
            self.agg.rem.pop();
        }
        self.agg.rem.len() - 1
    }

    /// Adds the step of a non-mana cost other than exiling from the graveyard.
    #[allow(clippy::too_many_arguments)]
    fn cost(
        &mut self,
        own: &mut [Vec<Own>],
        ci: usize,
        cost: &NonManaCost,
        source: Option<usize>,
        counters: &mut Option<BTreeMap<String, u64>>,
        hand: &[&Card],
        discarded: &mut [bool],
    ) {
        let payer = self.tc.payer;
        let game = self.game;
        let permanents = |filter: &Filter, what: Own| -> Vec<(u32, Own)> {
            game.battlefield
                .iter()
                .enumerate()
                .filter(|(_, p)| p.controller == payer && filter.matches(&p.chars(), payer))
                .map(|(o, _)| (o as u32, what.clone()))
                .collect()
        };
        let cards = |filter: &Filter| -> Vec<usize> {
            (0..hand.len())
                .filter(|i| filter.matches(&hand[*i].chars(payer, 0), payer))
                .collect()
        };
        match cost {
            NonManaCost::TapSelf | NonManaCost::UntapSelf => {
                let Some(o) = source else {
                    self.impossible = true;
                    return;
                };
                let o = o as u32;
                if matches!(cost, NonManaCost::TapSelf) {
                    self.push(own, Step::TapSelf(o), [(o, Own::TapSelf)]);
                } else {
                    self.push(own, Step::UntapSelf(o), [(o, Own::UntapSelf)]);
                }
            }
            NonManaCost::SacrificeSelf | NonManaCost::SacrificeSpecific(_) => {
                let o = match cost {
                    NonManaCost::SacrificeSpecific(id) => {
                        game.battlefield.iter().position(|p| p.id == *id)
                    }
                    _ => source,
                };
                match o.filter(|o| game.battlefield[*o].controller == payer) {
                    Some(o) => {
                        let o = o as u32;
                        self.push(own, Step::SacrificeSelf(o), [(o, Own::SacrificeSelf)]);
                    }
                    None => self.impossible = true,
                }
            }
            NonManaCost::RemoveCountersSelf { kind, count } => {
                self.count(own, source, counters, kind, *count, true);
            }
            NonManaCost::PutCountersSelf { kind, count } => {
                self.count(own, source, counters, kind, *count, false);
            }
            NonManaCost::TapUntapped { filter, count } => {
                let b = self.bucket(*count);
                let who = permanents(filter, Own::TapFor(b));
                self.push(own, Step::Choose(ci, b), who);
            }
            NonManaCost::Sacrifice { filter, count } => {
                let b = self.bucket(*count);
                let who = permanents(filter, Own::SacrificeFor(b));
                self.push(own, Step::Choose(ci, b), who);
            }
            NonManaCost::Discard { filter, count }
            | NonManaCost::ExileFromHand { filter, count } => {
                let b = self.bucket(*count);
                let discard = matches!(cost, NonManaCost::Discard { .. });
                let first = self.hand;
                let who = cards(filter);
                if discard {
                    who.iter().for_each(|i| discarded[*i] = true);
                }
                let what = if discard {
                    Own::DiscardFor(b)
                } else {
                    Own::ExileHandFor(b)
                };
                let who: Vec<(u32, Own)> = who
                    .into_iter()
                    .map(|i| ((first + i) as u32, what.clone()))
                    .collect();
                self.push(own, Step::Choose(ci, b), who);
            }
            NonManaCost::ExileFromGraveyard { .. } => {}
        }
    }

    /// Adds the step of removing counters from the source or putting counters on it. Nothing
    /// else changes its counters, so whether there are enough is known now.
    fn count(
        &mut self,
        own: &mut [Vec<Own>],
        source: Option<usize>,
        counters: &mut Option<BTreeMap<String, u64>>,
        kind: &str,
        n: u64,
        remove: bool,
    ) {
        let (Some(o), Some(cs)) = (source, counters.as_mut()) else {
            self.impossible = true;
            return;
        };
        let id = self.game.battlefield[o].id;
        let have = cs.get(kind).copied().unwrap_or(0);
        if remove {
            let Some(left) = have.checked_sub(n) else {
                self.impossible = true;
                return;
            };
            cs.insert(kind.into(), left);
            self.removed.push((id, kind.into(), n));
        } else {
            cs.insert(kind.into(), have.saturating_add(n));
            self.added.push((id, kind.into(), n));
        }
        self.push(own, Step::Counters, [(o as u32, Own::Counters)]);
    }

    // ---- What an object can still do.

    /// Sets the object's `sig` from the rest of its state.
    fn refresh(&mut self, o: u32) {
        let st = self.objs[o as usize];
        let class = self.class[o as usize];
        let key = (class, st.loc, st.tapped, st.stage);
        let sig = match self.sig_of.get(&key) {
            Some(s) => *s,
            None => {
                let (steps, to_graveyard) = &self.classes[class as usize];
                let mut out = vec![];
                uses(
                    &steps[st.stage as usize..],
                    *to_graveyard,
                    st.loc,
                    st.tapped,
                    Alt::default(),
                    &mut out,
                );
                out.sort();
                out.dedup();
                let next = self.sigs.len() as u32;
                let out = Rc::new(out);
                let sig = *self.sig_ids.entry(out.clone()).or_insert(next);
                if sig == next {
                    self.sigs.push(out);
                }
                self.sig_of.insert(key, sig);
                sig
            }
        };
        if sig != st.sig {
            self.agg.sigs[st.sig as usize] -= 1;
            if self.agg.sigs.len() <= sig as usize {
                self.agg.sigs.resize(self.sigs.len(), 0);
            }
            self.agg.sigs[sig as usize] += 1;
            self.objs[o as usize].sig = sig;
        }
    }

    fn change(&mut self, o: u32, f: impl FnOnce(&mut ObjState)) {
        self.trail.push((o, self.objs[o as usize]));
        f(&mut self.objs[o as usize]);
        self.refresh(o);
    }

    /// How many of the object's steps are behind it after the current one.
    fn stage_after(&self, o: u32) -> u32 {
        let own = &self.own[o as usize];
        own.partition_point(|s| *s <= self.agg.pos as u32) as u32
    }

    /// The object is done with the current step, changed by `f`.
    fn done_with(&mut self, o: u32, f: impl FnOnce(&mut ObjState)) {
        let stage = self.stage_after(o);
        self.change(o, |s| {
            s.stage = stage;
            f(s);
        });
    }

    /// Moves on to the next step.
    fn advance(&mut self) {
        for i in 0..self.members[self.agg.pos].len() {
            let o = self.members[self.agg.pos][i];
            if self.objs[o as usize].stage < self.stage_after(o) {
                self.done_with(o, |_| {});
            }
        }
        self.agg.pos += 1;
        self.agg.repeating = None;
        self.agg.cands = None;
        self.agg.next = 0;
        self.agg.bucket = 0;
        self.agg.after = 0;
    }

    fn mark(&self) -> Mark {
        Mark {
            agg: self.agg.clone(),
            trail: self.trail.len(),
            log: self.log.len(),
            arrived: self.arrived.len(),
        }
    }

    fn undo(&mut self, m: &Mark) {
        self.agg = m.agg.clone();
        while self.trail.len() > m.trail {
            if let Some((o, s)) = self.trail.pop() {
                self.objs[o as usize] = s;
            }
        }
        self.log.truncate(m.log);
        self.arrived.truncate(m.arrived);
    }

    /// The object goes where a sacrificed permanent or a discarded card goes.
    fn dies(&mut self, o: u32, tapped: bool) {
        let to_graveyard = self.classes[self.class[o as usize] as usize].1;
        if to_graveyard {
            self.arrived.push(o);
        }
        self.done_with(o, |s| {
            s.loc = if to_graveyard {
                Loc::Graveyard
            } else {
                Loc::Gone
            };
            s.tapped |= tapped;
        });
    }

    /// Pays one generic (restricted first: convoke, improvise and delve aren't mana, so the X
    /// restriction doesn't limit them, and leaving unrestricted generic is never worse).
    fn pay_generic(&mut self) {
        let b = if self.agg.rem[RESTRICTED] > 0 {
            RESTRICTED
        } else {
            GENERIC
        };
        self.agg.rem[b] -= 1;
    }

    fn any_generic(&self) -> bool {
        self.agg.rem[RESTRICTED] > 0 || self.agg.rem[GENERIC] > 0
    }

    // ---- Can the payment be completed?

    fn feasible(&mut self) -> Result<bool, PayError> {
        if self.impossible {
            return Ok(false);
        }
        if self.too_many {
            return Err(PayError::Budget);
        }
        let a = &self.agg;
        // Life: what the total cost still takes isn't there for mana abilities.
        let life = u64::try_from(a.life).unwrap_or(0);
        let due = if a.pos <= self.life_step {
            self.tc.life
        } else {
            0
        };
        let Some(life) = life.checked_sub(due) else {
            return Ok(false);
        };
        let need = needed(&a.rem);
        let spending = matches!(self.steps.get(a.pos), Some(Step::Spend));
        let mut supply = Units::new();
        for (k, n) in a.pool.iter().enumerate() {
            let mut m = self.masks[k] & need;
            if spending && k < a.after {
                m &= !(1 << a.bucket);
            }
            add_units(&mut supply, m, *n);
        }
        let mut groups: Vec<Group> = vec![];
        for (sig, n) in a.sigs.iter().enumerate().filter(|(_, n)| **n > 0) {
            let alts = self
                .reduced
                .entry((sig as u32, need))
                .or_insert_with(|| Rc::new(reduce(&self.sigs[sig], need)));
            if let [a] = &alts[..] {
                if a.forced == 0 && a.life == 0 && a.reps.is_empty() {
                    for (m, k) in &a.units {
                        add_units(&mut supply, *m, k.saturating_mul(*n));
                    }
                    continue;
                }
            }
            match groups.iter_mut().find(|g| g.alts == *alts) {
                Some(g) => g.n += n,
                None => groups.push(Group {
                    n: *n,
                    alts: alts.clone(),
                }),
            }
        }
        if let Some(r) = a.repeating {
            groups.push(Group {
                n: r.times,
                alts: Rc::new(reduce(
                    &self.solver.reps[r.rep as usize].alts(r.after),
                    need,
                )),
            });
        }
        let rem = a.rem.clone();
        self.solver.solve(Problem {
            rem,
            supply,
            groups,
            life,
        })
    }

    // ---- The decisions.

    fn can_pay_life(&self, n: u64) -> bool {
        n == 0 || u64::try_from(self.agg.life).is_ok_and(|l| l >= n)
    }

    /// Runs automatic steps until a decision, the end, or a failure.
    fn next(&mut self) -> Next {
        loop {
            let Some(step) = self.steps.get(self.agg.pos).copied() else {
                return if self.agg.rem.iter().all(|r| *r == 0) {
                    Next::Done
                } else {
                    Next::Fail
                };
            };
            match step {
                Step::Mana(i) => {
                    let ab = &self.abilities[i];
                    let (o, outs, repeatable) = (ab.obj, ab.outs.len(), ab.repeatable());
                    let st = self.objs[o as usize];
                    let mut usable = st.loc == Loc::Battlefield
                        && !(ab.tap && st.tapped)
                        && self.can_pay_life(ab.life);
                    let mut first = 0;
                    if repeatable {
                        if usable && self.agg.repeating.is_none() {
                            let k = self.own[o as usize]
                                .iter()
                                .position(|s| *s == self.agg.pos as u32);
                            let class = &self.classes[self.class[o as usize] as usize].0;
                            if let Some(Own::Repeat(rep)) = k.and_then(|k| class.get(k)) {
                                self.agg.repeating = Some(Repeating {
                                    rep: *rep,
                                    after: 0,
                                    times: self.solver.cap,
                                });
                            }
                            // Activating it changes nothing else its source can do.
                            self.done_with(o, |_| {});
                        }
                        let r = self.agg.repeating;
                        usable &= r.is_some_and(|r| r.times > 0);
                        first = r.map_or(0, |r| r.after);
                    }
                    if !usable {
                        self.advance();
                        continue;
                    }
                    let mut opts = vec![Opt::Skip];
                    opts.extend((first..outs).map(Opt::Activate));
                    return Next::Decision(opts);
                }
                Step::TapSelf(o) => {
                    let st = self.objs[o as usize];
                    if st.loc != Loc::Battlefield || st.tapped {
                        return Next::Fail;
                    }
                    self.done_with(o, |s| s.tapped = true);
                    self.log.push(Ev::Tap(o));
                    self.advance();
                }
                Step::UntapSelf(o) => {
                    let st = self.objs[o as usize];
                    if st.loc != Loc::Battlefield || !st.tapped {
                        return Next::Fail;
                    }
                    self.done_with(o, |s| s.tapped = false);
                    self.log.push(Ev::Untap(o));
                    self.advance();
                }
                Step::SacrificeSelf(o) => {
                    if self.objs[o as usize].loc != Loc::Battlefield {
                        return Next::Fail;
                    }
                    self.dies(o, false);
                    self.log.push(Ev::Sacrifice(o));
                    self.advance();
                }
                Step::Counters => {
                    let o = self.members[self.agg.pos][0];
                    if self.objs[o as usize].loc != Loc::Battlefield {
                        return Next::Fail;
                    }
                    self.advance();
                }
                Step::Choose(ci, b) => {
                    if self.agg.rem[b] == 0 {
                        self.advance();
                        continue;
                    }
                    let taps = matches!(self.tc.other[ci], NonManaCost::TapUntapped { .. });
                    let cands = self.candidates();
                    let opts: Vec<Opt> = (self.agg.next..cands.len())
                        .filter(|j| !(taps && self.objs[cands[*j] as usize].tapped))
                        .map(Opt::Object)
                        .collect();
                    if (opts.len() as u64) < self.agg.rem[b] {
                        return Next::Fail;
                    }
                    return Next::Decision(opts);
                }
                Step::Convoke(o) => {
                    let st = self.objs[o as usize];
                    let mut opts = vec![];
                    if st.loc == Loc::Battlefield && !st.tapped {
                        let colors = &self.game.battlefield[o as usize].colors;
                        for c in COLORS {
                            if colors.contains(&c) && self.agg.rem[c.index()] > 0 {
                                opts.push(Opt::Convoke(ConvokePays::Color(c)));
                            }
                        }
                        if self.any_generic() {
                            opts.push(Opt::Convoke(ConvokePays::Generic));
                        }
                    }
                    if opts.is_empty() {
                        self.advance();
                        continue;
                    }
                    opts.insert(0, Opt::Skip);
                    return Next::Decision(opts);
                }
                Step::Improvise(o) => {
                    let st = self.objs[o as usize];
                    if st.loc != Loc::Battlefield || st.tapped || !self.any_generic() {
                        self.advance();
                        continue;
                    }
                    return Next::Decision(vec![Opt::Skip, Opt::Take]);
                }
                Step::Life => {
                    // CR 118.3, 119.4.
                    if !self.can_pay_life(self.tc.life) {
                        return Next::Fail;
                    }
                    self.agg.life -= self.tc.life as i64;
                    self.advance();
                }
                Step::Delve => {
                    let cands = self.candidates();
                    if self.agg.next >= cands.len() || !self.any_generic() {
                        self.advance();
                        continue;
                    }
                    return Next::Decision(vec![Opt::Skip, Opt::Take]);
                }
                Step::Spend => {
                    while self.agg.bucket < BUCKETS.len() && self.agg.rem[self.agg.bucket] == 0 {
                        self.agg.bucket += 1;
                        self.agg.after = 0;
                    }
                    let b = self.agg.bucket;
                    if b >= BUCKETS.len() {
                        self.advance();
                        continue;
                    }
                    let opts: Vec<Opt> = (self.agg.after..self.kinds.len())
                        .filter(|k| self.agg.pool[*k] > 0 && self.masks[*k] & (1 << b) != 0)
                        .map(Opt::Spend)
                        .collect();
                    if opts.is_empty() {
                        return Next::Fail;
                    }
                    return Next::Decision(opts);
                }
            }
        }
    }

    /// The objects the current step chooses among: permanents in battlefield order, or cards in
    /// the order of their zone.
    fn candidates(&mut self) -> Rc<Vec<u32>> {
        if let Some(c) = &self.agg.cands {
            return c.clone();
        }
        let pos = self.agg.pos as u32;
        let zone = match self.steps[self.agg.pos] {
            Step::Delve => Loc::Graveyard,
            Step::Choose(ci, _) => match self.tc.other[ci] {
                NonManaCost::ExileFromGraveyard { .. } => Loc::Graveyard,
                NonManaCost::Discard { .. } | NonManaCost::ExileFromHand { .. } => Loc::Hand,
                _ => Loc::Battlefield,
            },
            _ => Loc::Gone,
        };
        let mut v: Vec<u32> = if zone == Loc::Graveyard {
            (self.graveyard as u32..self.objs.len() as u32)
                .chain(self.arrived.iter().copied())
                .filter(|o| self.own[*o as usize].binary_search(&pos).is_ok())
                .collect()
        } else {
            self.members[self.agg.pos].clone()
        };
        v.retain(|o| self.objs[*o as usize].loc == zone);
        let v = Rc::new(v);
        self.agg.cands = Some(v.clone());
        v
    }

    fn apply(&mut self, opt: Opt) {
        match (self.steps[self.agg.pos], opt) {
            (Step::Mana(i), Opt::Activate(out)) => {
                let ab = &self.abilities[i];
                let (o, tap, sacrifice, life) = (ab.obj, ab.tap, ab.sacrifice, ab.life);
                for k in &ab.outs[out].1 {
                    self.agg.pool[*k] += 1;
                }
                self.log.push(Ev::Mana(i as u32, out as u32));
                self.agg.life -= life as i64;
                if let Some(r) = &mut self.agg.repeating {
                    r.after = out;
                    r.times -= 1;
                    return;
                }
                if sacrifice {
                    self.dies(o, tap);
                } else {
                    self.done_with(o, |s| s.tapped |= tap);
                }
                self.advance();
            }
            (Step::Convoke(o), Opt::Convoke(pays)) => {
                match pays {
                    ConvokePays::Color(c) => self.agg.rem[c.index()] -= 1,
                    ConvokePays::Generic => self.pay_generic(),
                }
                self.done_with(o, |s| s.tapped = true);
                self.log.push(Ev::Convoke(o, pays));
                self.advance();
            }
            (Step::Improvise(o), Opt::Take) => {
                self.pay_generic();
                self.done_with(o, |s| s.tapped = true);
                self.log.push(Ev::Improvise(o));
                self.advance();
            }
            (Step::Choose(..), Opt::Object(j)) => {
                let cands = self.candidates();
                for i in self.agg.next..j {
                    self.done_with(cands[i], |_| {});
                }
                self.choose(cands[j]);
                self.agg.next = j + 1;
            }
            (Step::Delve, Opt::Skip | Opt::Take) => {
                let o = self.candidates()[self.agg.next];
                self.agg.next += 1;
                if matches!(opt, Opt::Take) {
                    self.pay_generic();
                    self.done_with(o, |s| s.loc = Loc::Gone);
                    self.log.push(Ev::Delve(o));
                } else {
                    self.done_with(o, |_| {});
                }
            }
            (Step::Spend, Opt::Spend(k)) => {
                self.agg.pool[k] -= 1;
                self.agg.rem[self.agg.bucket] -= 1;
                self.agg.after = k;
                self.log.push(Ev::Spend(self.agg.bucket as u32, k as u32));
            }
            _ => self.advance(),
        }
    }

    /// Takes the object for the current "tap / sacrifice / discard / exile N ..." cost.
    fn choose(&mut self, o: u32) {
        let Step::Choose(ci, b) = self.steps[self.agg.pos] else {
            return;
        };
        self.agg.rem[b] -= 1;
        let ev = match self.tc.other[ci] {
            NonManaCost::TapUntapped { .. } => {
                self.done_with(o, |s| s.tapped = true);
                Ev::Tap(o)
            }
            NonManaCost::Sacrifice { .. } => {
                self.dies(o, false);
                Ev::Sacrifice(o)
            }
            NonManaCost::Discard { .. } => {
                self.dies(o, false);
                Ev::Discard(o)
            }
            NonManaCost::ExileFromHand { .. } => {
                self.done_with(o, |s| s.loc = Loc::Gone);
                Ev::ExileHand(o)
            }
            _ => {
                self.done_with(o, |s| s.loc = Loc::Gone);
                Ev::ExileGraveyard(o)
            }
        };
        self.log.push(ev);
    }

    /// The options from which the payment can still be completed. The state is one from which
    /// it can, so one of them always is.
    fn legal(&mut self, opts: Vec<Opt>) -> Result<Vec<Opt>, PayError> {
        if opts.len() <= 1 {
            return Ok(opts);
        }
        let start = self.mark();
        let mut legal = vec![];
        let last = opts.len() - 1;
        for (i, opt) in opts.into_iter().enumerate() {
            if i == last && legal.is_empty() {
                legal.push(opt);
                break;
            }
            let ok = if let Opt::Object(j) = opt {
                // The objects before this one are passed over once, not once per option.
                let cands = self.candidates();
                while self.agg.next < j {
                    self.done_with(cands[self.agg.next], |_| {});
                    self.agg.next += 1;
                }
                let here = self.mark();
                self.choose(cands[j]);
                let ok = self.feasible();
                self.undo(&here);
                ok
            } else {
                self.apply(opt);
                let ok = self.feasible();
                self.undo(&start);
                ok
            };
            if ok? {
                legal.push(opt);
            }
        }
        self.undo(&start);
        Ok(legal)
    }

    // ---- The entry points.

    pub fn exists(&mut self) -> Result<bool, PayError> {
        self.feasible()
    }

    /// The logs of all payments.
    pub fn all(&mut self) -> Result<Vec<Vec<Ev>>, PayError> {
        struct Frame {
            at: Mark,
            opts: Vec<Opt>,
            next: usize,
        }
        let mut found = vec![];
        if !self.feasible()? {
            return Ok(found);
        }
        let mut used = 0;
        let mut frames: Vec<Frame> = vec![];
        loop {
            used += 1;
            if used > self.solver.budget {
                return Err(PayError::Budget);
            }
            match self.next() {
                Next::Done => found.push(self.log.clone()),
                Next::Fail => {}
                Next::Decision(opts) => {
                    let opts = self.legal(opts)?;
                    frames.push(Frame {
                        at: self.mark(),
                        opts,
                        next: 0,
                    });
                }
            }
            // The next option of the latest decision that has one.
            loop {
                let Some(f) = frames.last_mut() else {
                    return Ok(found);
                };
                if let Some(opt) = f.opts.get(f.next).copied() {
                    f.next += 1;
                    self.undo(&frames[frames.len() - 1].at);
                    self.apply(opt);
                    break;
                }
                frames.pop();
            }
        }
    }

    /// Pays, answering each decision with `policy`.
    pub fn follow(&mut self, policy: &mut Policy<'_>) -> Result<Payment, PayError> {
        if !self.feasible()? {
            return Err(PayError::Unpayable);
        }
        let mut trace = vec![];
        loop {
            // Nothing is undone past this point.
            self.trail.clear();
            let opts = match self.next() {
                Next::Done => break,
                Next::Fail => return Err(PayError::Unpayable),
                Next::Decision(opts) => self.legal(opts)?,
            };
            let d = Decision {
                kind: self.decision(),
                options: opts.iter().map(|o| self.choice(*o)).collect(),
            };
            let (i, forced) = if opts.len() == 1 {
                (0, true)
            } else {
                (policy.decide(&d)?, false)
            };
            trace.push(TraceEntry {
                choice: d.options[i].clone(),
                decision: d,
                forced,
            });
            if trace.len() > MAX_DECISIONS {
                return Err(PayError::Budget);
            }
            self.apply(opts[i]);
        }
        Ok(Payment {
            shape: self.shape(&self.log),
            game: self.after(&self.log),
            trace,
        })
    }

    fn id(&self, o: u32) -> ObjId {
        let o = o as usize;
        let card = |i: usize, hand: bool| {
            self.game.player(self.tc.payer).and_then(|p| {
                let zone = if hand { &p.hand } else { &p.graveyard };
                zone.get(i).map(|c| c.id)
            })
        };
        if o < self.hand {
            self.game.battlefield[o].id
        } else if o < self.graveyard {
            card(o - self.hand, true).unwrap_or(ObjId(0))
        } else {
            card(o - self.graveyard, false).unwrap_or(ObjId(0))
        }
    }

    /// The current step's decision.
    fn decision(&self) -> DecisionKind {
        match self.steps[self.agg.pos] {
            Step::Mana(i) => DecisionKind::ManaAbility {
                source: self.id(self.abilities[i].obj),
                ability: self.abilities[i].index,
            },
            Step::Convoke(o) => DecisionKind::Convoke {
                creature: self.id(o),
            },
            Step::Improvise(o) => DecisionKind::Improvise {
                artifact: self.id(o),
            },
            Step::Choose(ci, b) => {
                let cost = match self.tc.other[ci] {
                    NonManaCost::TapUntapped { .. } => "tap",
                    NonManaCost::Sacrifice { .. } => "sacrifice",
                    NonManaCost::Discard { .. } => "discard",
                    NonManaCost::ExileFromHand { .. } => "exile from hand",
                    _ => "exile from graveyard",
                };
                DecisionKind::ChooseObject {
                    cost: cost.to_string(),
                    remaining: self.agg.rem[b] as u32,
                }
            }
            Step::Delve => DecisionKind::Delve {
                card: self.id(self.candidate(self.agg.next)),
            },
            _ => DecisionKind::SpendMana {
                bucket: BUCKETS[self.agg.bucket],
            },
        }
    }

    fn candidate(&self, j: usize) -> u32 {
        self.agg.cands.as_ref().map_or(0, |c| c[j])
    }

    fn choice(&self, opt: Opt) -> Choice {
        match (self.steps[self.agg.pos], opt) {
            (Step::Mana(i), Opt::Activate(out)) => {
                let ab = &self.abilities[i];
                let p = &self.game.battlefield[ab.obj as usize];
                Choice::ActivateManaAbility {
                    source: p.id,
                    ability: ab.index,
                    output: p.mana_abilities[ab.index].outputs[ab.outs[out].0].clone(),
                }
            }
            (Step::Convoke(o), Opt::Convoke(pays)) => Choice::Convoke {
                creature: self.id(o),
                pays,
            },
            (Step::Convoke(_), _) => Choice::SkipConvoke,
            (Step::Improvise(o), Opt::Take) => Choice::Improvise {
                artifact: self.id(o),
            },
            (Step::Improvise(_), _) => Choice::SkipImprovise,
            (Step::Delve, Opt::Take) => Choice::Delve(self.id(self.candidate(self.agg.next))),
            (Step::Delve, _) => Choice::SkipDelve,
            (_, Opt::Object(j)) => Choice::Object(self.id(self.candidate(j))),
            (_, Opt::Spend(k)) => Choice::Spend {
                unit: self.kinds[k].clone(),
                bucket: BUCKETS[self.agg.bucket],
            },
            _ => Choice::SkipManaAbility,
        }
    }

    // ---- The result.

    /// The kinds of mana an activation adds.
    fn produced(&self, ab: u32, out: u32) -> &[usize] {
        &self.abilities[ab as usize].outs[out as usize].1
    }

    /// The mana in the pool before the payment, by kind.
    fn floating(&self) -> Vec<usize> {
        let pool = self.game.player(self.tc.payer).map_or(&[][..], |p| &p.pool);
        pool.iter().map(|u| self.kind(u)).collect()
    }

    pub fn shape(&self, log: &[Ev]) -> PaymentShape {
        let mut s = PaymentShape {
            counters_removed: self.removed.clone(),
            counters_added: self.added.clone(),
            life_paid: self.tc.life,
            ..PaymentShape::default()
        };
        let mut left = vec![0u64; self.kinds.len()];
        for k in self.floating() {
            left[k] += 1;
        }
        for ev in log {
            match *ev {
                Ev::Mana(i, out) => {
                    let ab = &self.abilities[i as usize];
                    let ks = self.produced(i, out);
                    ks.iter().for_each(|k| left[*k] += 1);
                    s.mana_abilities.push(ActivatedMana {
                        source: self.id(ab.obj),
                        ability: ab.index,
                        produced: ks.iter().map(|k| self.kinds[*k].clone()).collect(),
                    });
                }
                Ev::Tap(o) => s.tapped.push(self.id(o)),
                Ev::Untap(o) => s.untapped.push(self.id(o)),
                Ev::Sacrifice(o) => s.sacrificed.push(self.id(o)),
                Ev::Convoke(o, pays) => s.convoked.push((self.id(o), pays)),
                Ev::Improvise(o) => s.improvised.push(self.id(o)),
                Ev::Discard(o) => s.discarded.push(self.id(o)),
                Ev::ExileHand(o) => s.exiled_from_hand.push(self.id(o)),
                Ev::ExileGraveyard(o) => s.exiled_from_graveyard.push(self.id(o)),
                Ev::Delve(o) => s.delved.push(self.id(o)),
                Ev::Spend(b, k) => {
                    left[k as usize] -= 1;
                    s.mana_spent
                        .push((BUCKETS[b as usize], self.kinds[k as usize].clone()));
                }
            }
        }
        for (u, n) in self.kinds.iter().zip(left) {
            s.mana_left.extend((0..n).map(|_| u.clone()));
        }
        s.mana_spent.sort();
        s.convoked.sort();
        for v in [
            &mut s.tapped,
            &mut s.untapped,
            &mut s.improvised,
            &mut s.sacrificed,
            &mut s.discarded,
            &mut s.exiled_from_hand,
            &mut s.exiled_from_graveyard,
            &mut s.delved,
        ] {
            v.sort();
        }
        s
    }

    /// The game after the payment.
    fn after(&self, log: &[Ev]) -> Game {
        let mut g = self.game.clone();
        let payer = self.tc.payer;
        if let (Some(id), Some(cs)) = (self.tc.source, &self.counters) {
            if let Some(p) = g.permanent_mut(id) {
                p.counters = cs.clone();
            }
        }
        // The payer's graveyard with the cards that arrive, `None` where one has left again.
        let mut graveyard: Vec<Option<Card>> = vec![];
        let mut at: HashMap<u32, usize> = HashMap::new();
        let mut hand: Vec<Option<Card>> = vec![];
        let mut life = 0;
        if let Some(pl) = g.player_mut(payer) {
            for c in std::mem::take(&mut pl.graveyard) {
                at.insert((self.graveyard + graveyard.len()) as u32, graveyard.len());
                graveyard.push(Some(c));
            }
            hand = std::mem::take(&mut pl.hand).into_iter().map(Some).collect();
            life = pl.life;
        }
        let mut exiled: Vec<Card> = vec![];
        let mut gone = vec![false; g.battlefield.len()];
        let mut others: Vec<Card> = vec![];
        let mut mana = self.floating();
        let mut spent = vec![0u64; self.kinds.len()];
        for ev in log {
            let mut dies = |g: &Game, o: u32| {
                let p = &g.battlefield[o as usize];
                gone[o as usize] = true;
                if p.token {
                    return;
                }
                if p.owner == payer {
                    at.insert(o, graveyard.len());
                    graveyard.push(Some(sacrificed_card(p)));
                } else {
                    others.push(sacrificed_card(p));
                }
            };
            match *ev {
                Ev::Mana(i, out) => {
                    let ab = &self.abilities[i as usize];
                    mana.extend(self.produced(i, out));
                    life -= ab.life as i64;
                    g.battlefield[ab.obj as usize].tapped |= ab.tap;
                    if ab.sacrifice {
                        dies(&g, ab.obj);
                    }
                }
                Ev::Tap(o) | Ev::Convoke(o, _) | Ev::Improvise(o) => {
                    g.battlefield[o as usize].tapped = true;
                }
                Ev::Untap(o) => g.battlefield[o as usize].tapped = false,
                Ev::Sacrifice(o) => dies(&g, o),
                Ev::Discard(o) => {
                    let c = hand[o as usize - self.hand].take();
                    // Otherwise it was discarded, but to a zone the model isn't told (CR 614.6,
                    // 702.35a): it leaves the model.
                    if let Some(c) = c.filter(|c| !c.discard_misses_graveyard) {
                        at.insert(o, graveyard.len());
                        graveyard.push(Some(c));
                    }
                }
                Ev::ExileHand(o) => exiled.extend(hand[o as usize - self.hand].take()),
                Ev::ExileGraveyard(o) | Ev::Delve(o) => {
                    exiled.extend(at.get(&o).and_then(|i| graveyard[*i].take()));
                }
                Ev::Spend(_, k) => spent[k as usize] += 1,
            }
        }
        let mut gone = gone.into_iter();
        g.battlefield.retain(|_| gone.next() != Some(true));
        for c in others {
            if let Some(pl) = g.player_mut(c.owner) {
                pl.graveyard.push(c);
            }
        }
        if let Some(pl) = g.player_mut(payer) {
            pl.life = life - self.tc.life as i64;
            pl.hand = hand.into_iter().flatten().collect();
            pl.graveyard = graveyard.into_iter().flatten().collect();
            pl.exile.extend(exiled);
            // Of equal mana, the first is spent.
            mana.retain(|k| match spent[*k].checked_sub(1) {
                Some(n) => {
                    spent[*k] = n;
                    false
                }
                None => true,
            });
            pl.pool = mana.into_iter().map(|k| self.kinds[k].clone()).collect();
        }
        g
    }
}

/// Every way an object can be used in the steps left to it, from `loc` and `tapped`. A step it
/// has to take part in (`{T}`, "sacrifice this", counters) and can't leaves no way.
fn uses(steps: &[Own], to_graveyard: bool, loc: Loc, tapped: bool, a: Alt, out: &mut Vec<Alt>) {
    let Some((step, rest)) = steps.split_first() else {
        out.push(a);
        return;
    };
    let here = loc == Loc::Battlefield;
    let dead = if to_graveyard {
        Loc::Graveyard
    } else {
        Loc::Gone
    };
    let mut go = |loc: Loc, tapped: bool, a: Alt| uses(rest, to_graveyard, loc, tapped, a, out);
    let forced = |b: &usize| Alt {
        forced: a.forced | 1 << b,
        ..a.clone()
    };
    let unit = |m: Mask| {
        let mut b = a.clone();
        add_units(&mut b.units, m, 1);
        b
    };
    match step {
        Own::Mana {
            tap,
            sacrifice,
            life,
            outs,
        } => {
            if here && !(*tap && tapped) {
                for units in outs {
                    let mut b = a.clone();
                    for (m, n) in units {
                        add_units(&mut b.units, *m, *n);
                    }
                    b.life = b.life.saturating_add(*life);
                    go(if *sacrifice { dead } else { loc }, tapped || *tap, b);
                }
            }
        }
        Own::Repeat(r) => {
            let mut b = a;
            if here {
                if let Err(i) = b.reps.binary_search(r) {
                    b.reps.insert(i, *r);
                }
            }
            return go(loc, tapped, b);
        }
        Own::TapSelf => {
            if here && !tapped {
                go(loc, true, a);
            }
            return;
        }
        Own::UntapSelf => {
            if here && tapped {
                go(loc, false, a);
            }
            return;
        }
        Own::SacrificeSelf => {
            if here {
                go(dead, tapped, a);
            }
            return;
        }
        Own::Counters => {
            if here {
                go(loc, tapped, a);
            }
            return;
        }
        Own::TapFor(b) if here && !tapped => go(loc, true, forced(b)),
        Own::SacrificeFor(b) if here => go(dead, tapped, forced(b)),
        Own::DiscardFor(b) if loc == Loc::Hand => go(dead, tapped, forced(b)),
        Own::ExileHandFor(b) if loc == Loc::Hand => go(Loc::Gone, tapped, forced(b)),
        Own::ExileGraveyardFor(b) if loc == Loc::Graveyard => go(Loc::Gone, tapped, forced(b)),
        Own::TapToPay(m) if here && !tapped => go(loc, true, unit(*m)),
        Own::Delve if loc == Loc::Graveyard => go(Loc::Gone, tapped, unit(ANY_GENERIC)),
        _ => {}
    }
    go(loc, tapped, a);
}
