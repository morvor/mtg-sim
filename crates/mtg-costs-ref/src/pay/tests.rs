//! The grouped search against the exhaustive one (`super::brute`) on random small boards, and
//! costs with a great X.

use std::time::{Duration, Instant};

use super::{assign, brute, can_pay, pay, payment_shapes, PayError, ShapeOptions};
use crate::cost::{ManaReq, NonManaCost, TotalCost};
use crate::mana::{Color, ManaType, COLORS};
use crate::model::*;
use crate::policy::{Bucket, Decision, Policy};

const P0: PlayerId = PlayerId(0);
const P1: PlayerId = PlayerId(1);

/// SplitMix64.
struct Rng(u64);

impl Rng {
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^ (z >> 31)
    }
    /// Below `n`.
    fn to(&mut self, n: u64) -> u64 {
        self.next() % n
    }
    /// True `p` times out of 100.
    fn pct(&mut self, p: u64) -> bool {
        self.to(100) < p
    }
    fn pick<T: Clone>(&mut self, from: &[T]) -> T {
        from[self.to(from.len() as u64) as usize].clone()
    }
}

const TYPES: [CardType; 3] = [CardType::Land, CardType::Artifact, CardType::Creature];

fn mana_type(r: &mut Rng) -> ManaType {
    r.pick(&[
        ManaType::W,
        ManaType::W,
        ManaType::U,
        ManaType::U,
        ManaType::R,
        ManaType::C,
    ])
}

fn filter(r: &mut Rng) -> Filter {
    let mut f = match r.to(4) {
        0 => Filter::any(),
        1 => Filter::types(&[CardType::Artifact]),
        2 => Filter::types(&[CardType::Creature]),
        _ => Filter::types(&[CardType::Land, CardType::Creature]),
    };
    if r.pct(10) {
        f.any_color = vec![Color::W];
    }
    if r.pct(10) {
        f.min_mana_value = Some(2);
    }
    f.nontoken = r.pct(10);
    f
}

fn restriction(r: &mut Rng) -> Option<SpendRestriction> {
    r.pct(15).then(|| SpendRestriction {
        spells: Some(FilterKey(r.pick(&["yes", "no"]).to_string())),
        abilities: None,
    })
}

fn types(r: &mut Rng) -> Vec<CardType> {
    let mut t = vec![r.pick(&TYPES)];
    let u = r.pick(&TYPES);
    if r.pct(40) && u != t[0] {
        t.push(u);
    }
    t
}

fn permanent(r: &mut Rng, id: u32) -> Permanent {
    let mut p = Permanent::new(id, P0, "P", &types(r));
    if r.pct(8) {
        p.controller = P1;
    }
    p.owner = match r.to(20) {
        0 => P1,
        1 => PlayerId(9),
        _ => P0,
    };
    p.colors = COLORS.into_iter().filter(|_| r.pct(25)).collect();
    p.snow = r.pct(20);
    p.token = r.pct(25);
    p.mana_value = r.to(4);
    p.tapped = r.pct(15);
    p.summoning_sick = r.pct(20);
    p.haste = r.pct(30);
    for kind in ["loyalty", "charge"] {
        if r.pct(50) {
            p.counters.insert(kind.into(), r.to(4));
        }
    }
    for _ in 0..r.pick(&[0, 1, 1, 1, 2]) {
        p.mana_abilities.push(ManaAbility {
            cost: ManaAbilityCost {
                tap: r.pct(75),
                sacrifice_self: r.pct(30),
                life: r.pick(&[0, 0, 0, 1, 2]),
            },
            outputs: (0..r.pick(&[1, 1, 2, 3]))
                .map(|_| {
                    (0..r.pick(&[1, 1, 1, 2, 2, 0]))
                        .map(|_| mana_type(r))
                        .collect()
                })
                .collect(),
            restriction: restriction(r),
        });
    }
    p
}

fn card(r: &mut Rng, id: u32) -> Card {
    let mut c = Card::new(id, P0, "C", None, &types(r));
    c.colors_override = Some(COLORS.into_iter().filter(|_| r.pct(25)).collect());
    c.discard_misses_graveyard = r.pct(25);
    c
}

fn board(r: &mut Rng) -> Game {
    let mut g = Game::two_player();
    g.filters.insert("yes".into(), Filter::any());
    g.filters
        .insert("no".into(), Filter::types(&[CardType::Battle]));
    let mut id = 10;
    while g.battlefield.len() < 6 && r.pct(75) {
        let p = permanent(r, id);
        for _ in 0..r.pick(&[1, 1, 1, 2, 3]) {
            let mut p = p.clone();
            p.id = ObjId(id);
            id += 1;
            g.add_permanent(p);
        }
    }
    let pl = &mut g.players[0];
    pl.life = r.pick(&[20, 20, 3, 2, 1, 0, -1]);
    for _ in 0..r.to(4) {
        let mut u = ManaUnit::plain(mana_type(r));
        u.restriction = restriction(r);
        if r.pct(40) {
            u.source = Some(ManaSource {
                types: types(r),
                subtypes: vec![],
                snow: r.pct(50),
            });
        }
        pl.pool.push(u);
    }
    for i in 0..r.to(4) as u32 {
        pl.hand.push(card(r, 100 + i));
    }
    for i in 0..r.to(4) as u32 {
        pl.graveyard.push(card(r, 200 + i));
    }
    g
}

fn plain_cost(generic: u64) -> TotalCost {
    TotalCost {
        payer: P0,
        unpayable: false,
        mana: ManaReq {
            generic,
            ..ManaReq::default()
        },
        life: 0,
        other: vec![],
        loyalty: None,
        source: None,
        convoke: false,
        delve: false,
        improvise: false,
        any_type: false,
        mana_from: None,
        x_colors: None,
        paid_for: PaidFor::Spell(Card::new(1, P0, "Spell", None, &[]).chars(P0, 0)),
    }
}

fn cost(r: &mut Rng, g: &Game) -> TotalCost {
    let mut tc = plain_cost(r.pick(&[0, 0, 1, 2, 3, 4]));
    if r.pct(60) {
        tc.mana.colored[r.pick(&[0, 0, 1, 1, 3])] = 1 + r.to(2);
    }
    if r.pct(30) {
        tc.mana.colored[r.pick(&[0, 1, 3])] = 1;
    }
    tc.mana.colorless = r.pick(&[0, 0, 0, 0, 1]);
    tc.mana.snow = r.pick(&[0, 0, 0, 0, 1]);
    tc.mana.restricted = r.pick(&[0, 0, 0, 0, 1, 2]);
    if r.pct(12) {
        tc.mana = ManaReq::default();
    }
    if tc.mana.restricted > 0 && r.pct(70) {
        tc.x_colors = Some(vec![Color::U]);
    }
    tc.life = r.pick(&[0, 0, 0, 0, 1, 2]);
    tc.any_type = r.pct(8);
    if r.pct(8) {
        tc.mana_from = Some(Filter::types(&[r.pick(&TYPES)]));
    }
    tc.convoke = r.pct(25);
    tc.improvise = r.pct(25);
    tc.delve = r.pct(25);
    if !g.battlefield.is_empty() {
        let p = r.pick(&g.battlefield);
        if r.pct(90) {
            tc.source = Some(p.id);
        }
    }
    // Half of the costs are only mana (and perhaps life).
    if r.pct(50) {
        return tc;
    }
    for _ in 0..r.pick(&[1, 1, 2, 3]) {
        let filter = filter(r);
        let count = r.pick(&[1, 1, 1, 2, 2, 0, 3]);
        let kind = r.pick(&["loyalty", "charge"]).to_string();
        let c = match r.to(14) {
            0..=1 => NonManaCost::Sacrifice { filter, count },
            2..=3 => NonManaCost::Discard { filter, count },
            4 => NonManaCost::ExileFromHand { filter, count },
            5..=6 => NonManaCost::ExileFromGraveyard { filter, count },
            7..=8 => NonManaCost::TapUntapped { filter, count },
            9 => NonManaCost::TapSelf,
            // The exhaustive search's bound misses that {Q} makes a permanent able to convoke
            // or improvise again (no real cost has both).
            10 if !tc.convoke && !tc.improvise => NonManaCost::UntapSelf,
            10 | 11 => NonManaCost::SacrificeSelf,
            12 => match g.battlefield.first() {
                Some(p) => NonManaCost::SacrificeSpecific(p.id),
                None => NonManaCost::TapSelf,
            },
            _ => {
                let count = r.to(3);
                if r.pct(50) {
                    NonManaCost::RemoveCountersSelf { kind, count }
                } else {
                    NonManaCost::PutCountersSelf { kind, count }
                }
            }
        };
        tc.other.push(c);
    }
    if r.pct(8) {
        tc.loyalty = Some(r.pick(&[-2, -1, 0, 1]));
    }
    tc
}

/// How often the interesting outcomes came up.
#[derive(Debug, Default)]
struct Seen {
    payable: u32,
    unpayable: u32,
    asked: u32,
    skipped: u32,
}

/// Compares every entry point on the cases of `seeds`.
fn compare(seeds: std::ops::Range<u64>) -> Seen {
    let mut seen = Seen::default();
    for seed in seeds {
        let r = &mut Rng(seed);
        let g = board(r);
        let tc = cost(r, &g);
        let context = || format!("seed {seed}\n{tc:?}\n{g:?}");
        // The exhaustive search gives up on a few boards: nothing to compare.
        let opts = |minimal| ShapeOptions {
            minimal,
            budget: 1_000,
        };
        let shapes = match brute::payment_shapes(&g, &tc, opts(false)) {
            Err(PayError::Budget) => {
                seen.skipped += 1;
                continue;
            }
            s => s,
        };
        assert_eq!(
            payment_shapes(&g, &tc, opts(false)),
            shapes,
            "{}",
            context()
        );
        assert_eq!(
            payment_shapes(&g, &tc, opts(true)),
            brute::payment_shapes(&g, &tc, opts(true)),
            "{}",
            context()
        );
        let payable = brute::can_pay(&g, &tc);
        assert_eq!(can_pay(&g, &tc), payable, "{}", context());
        if payable == Ok(true) {
            seen.payable += 1;
        } else {
            seen.unpayable += 1;
        }
        for policy_seed in 0..3 {
            let policy = |rng: &'static mut Rng| match policy_seed {
                0 => Policy::First,
                _ => Policy::Callback(Box::new(move |d: &Decision| Some(rng.pick(&d.options)))),
            };
            let rng = || &mut *Box::leak(Box::new(Rng(policy_seed)));
            let new = pay(&g, &tc, &mut policy(rng()));
            let old = brute::pay(&g, &tc, &mut policy(rng()));
            match (new, old) {
                (Ok(new), Ok(old)) => {
                    assert_eq!(new.trace, old.trace, "{}", context());
                    assert_eq!(new.shape, old.shape, "{}", context());
                    assert_eq!(
                        format!("{:?}", new.game),
                        format!("{:?}", old.game),
                        "{}",
                        context()
                    );
                    seen.asked += u32::from(new.trace.iter().any(|t| !t.forced));
                }
                (new, old) => assert_eq!(new.err(), old.err(), "{}", context()),
            }
        }
    }
    seen
}

#[test]
fn same_results_as_the_exhaustive_search() {
    let seen = compare(0..400);
    println!("{seen:?}");
    assert!(seen.payable > 60, "{seen:?}");
    assert!(seen.unpayable > 80, "{seen:?}");
    assert!(seen.asked > 80, "{seen:?}");
    assert!(seen.skipped < 80, "{seen:?}");
}

/// More of the same, when the search changes: `MTG_COSTS_REF_SEEDS=1000000..1200000`.
#[test]
#[ignore]
fn same_results_as_the_exhaustive_search_on_these_seeds() {
    let range = std::env::var("MTG_COSTS_REF_SEEDS").unwrap_or("10000..60000".into());
    let (a, b) = range.split_once("..").unwrap();
    println!("{:?}", compare(a.parse().unwrap()..b.parse().unwrap()));
}

/// Hall's condition for every set of buckets, for the flow in `assign::covers`.
#[test]
fn covers_is_halls_condition() {
    let r = &mut Rng(7);
    let mut yes = 0;
    for _ in 0..3_000 {
        let most = r.pick(&[3, 3_000]);
        let rem: Vec<u64> = (0..5).map(|_| r.to(most)).collect();
        let mut supply = assign::Units::new();
        for _ in 0..r.to(8) {
            assign::add_units(&mut supply, r.to(32).into(), r.to(2 * most));
        }
        let hall = (0u128..32).all(|set| {
            let need: u64 = (0..5).filter(|b| set & (1 << b) != 0).map(|b| rem[b]).sum();
            let have: u64 = supply
                .iter()
                .filter(|(m, _)| m & set != 0)
                .map(|(_, n)| n)
                .sum();
            need <= have
        });
        assert_eq!(assign::covers(&rem, &supply), hall, "{rem:?} {supply:?}");
        yes += u32::from(hall);
    }
    assert!((300..2_700).contains(&yes), "{yes}");
}

const X: u32 = 3_000;

/// Runs `f`, which took minutes when each mana was searched for on its own. The limit leaves
/// room for a busy machine: a debug build takes well under a second.
fn quickly<T>(what: &str, f: impl FnOnce() -> T) -> T {
    let start = Instant::now();
    let out = f();
    let t = start.elapsed();
    println!("{what}: {t:?}");
    assert!(t < Duration::from_secs(20), "{what}: {t:?}");
    out
}

/// `can_pay` and `pay` agree that the cost can be paid, and that it can't with one more generic
/// mana; returns the shape of the first payment.
fn exactly(what: &str, g: &Game, tc: &TotalCost) -> super::PaymentShape {
    let mut more = tc.clone();
    more.mana.generic += 1;
    quickly(&format!("{what}, can_pay"), || {
        assert_eq!(can_pay(g, tc), Ok(true));
    });
    quickly(&format!("{what}, can't pay one more"), || {
        assert_eq!(can_pay(g, &more), Ok(false));
        assert_eq!(
            payment_shapes(g, &more, ShapeOptions::default()),
            Ok(vec![])
        );
        assert_eq!(
            pay(g, &more, &mut Policy::First).err(),
            Some(PayError::Unpayable)
        );
    });
    quickly(&format!("{what}, pay"), || {
        pay(g, tc, &mut Policy::First).unwrap().shape
    })
}

/// `n` permanents of this type with this mana ability.
fn sources(g: &mut Game, first: u32, n: u32, ty: CardType, ab: &ManaAbility) {
    for i in 0..n {
        let mut p = Permanent::new(first + i, P0, "Source", &[ty]);
        p.mana_abilities.push(ab.clone());
        g.add_permanent(p);
    }
}

#[test]
fn great_x_paid_from_the_pool() {
    let mut g = Game::two_player();
    for i in 0..=X {
        g.players[0]
            .pool
            .push(ManaUnit::plain([ManaType::R, ManaType::C][i as usize % 2]));
    }
    let mut tc = plain_cost(X.into());
    tc.mana.colored[Color::R.index()] = 1;
    let s = exactly("pool", &g, &tc);
    assert_eq!(s.mana_spent.len(), X as usize + 1);
    assert!(s.mana_left.is_empty());
    assert!(s
        .mana_spent
        .contains(&(Bucket::Color(Color::R), ManaUnit::plain(ManaType::R))));
    quickly("pool, payment_shapes", || {
        let all = payment_shapes(&g, &tc, ShapeOptions::default()).unwrap();
        assert_eq!(all, [s]);
    });
}

#[test]
fn great_x_paid_with_lands() {
    let mut g = Game::two_player();
    sources(
        &mut g,
        10,
        X,
        CardType::Land,
        &ManaAbility::tap_for(&[ManaType::R]),
    );
    sources(
        &mut g,
        10_000,
        1,
        CardType::Land,
        &ManaAbility::tap_for(&[ManaType::U]),
    );
    let mut tc = plain_cost(X.into());
    tc.mana.colored[Color::U.index()] = 1;
    let s = exactly("lands", &g, &tc);
    assert_eq!(s.mana_abilities.len(), X as usize + 1);
    quickly("lands, payment_shapes", || {
        let all = payment_shapes(&g, &tc, ShapeOptions::default()).unwrap();
        assert_eq!(all, [s]);
    });
}

/// Lands with a choice of colors, lands that make two mana of one color, and life to pay.
#[test]
fn great_x_paid_with_choices() {
    let mut g = Game::two_player();
    let n = X / 3;
    let any = ManaAbility::tap_any_color();
    sources(&mut g, 10, n - 2, CardType::Land, &any);
    let mut two = any.clone();
    two.outputs = COLORS
        .iter()
        .map(|c| vec![ManaType::Color(*c), ManaType::Color(*c)])
        .collect();
    sources(&mut g, 10_000, n / 2, CardType::Land, &two);
    let mut life = any.clone();
    life.cost.life = 2;
    sources(&mut g, 20_000, n, CardType::Artifact, &life);
    g.players[0].life = 2 * i64::from(n);
    // {X - 5}{W}{U}{U} from X - 2 mana.
    let mut tc = plain_cost(u64::from(X) - 5);
    tc.mana.colored[0] = 1;
    tc.mana.colored[1] = 2;
    let s = exactly("choices", &g, &tc);
    assert_eq!(s.mana_abilities.len(), (n - 2 + n / 2 + n) as usize);
    // One life less, one artifact less.
    g.players[0].life -= 1;
    assert_eq!(quickly("choices, life", || can_pay(&g, &tc)), Ok(false));
}

/// "Pay 1 life: Add {R}" activated again and again.
#[test]
fn great_x_paid_with_life() {
    let mut g = Game::two_player();
    let mut ab = ManaAbility::tap_for(&[ManaType::R]);
    ab.cost = ManaAbilityCost {
        life: 1,
        ..ManaAbilityCost::default()
    };
    sources(&mut g, 10, 1, CardType::Creature, &ab);
    g.players[0].life = X.into();
    let s = exactly("life", &g, &plain_cost(X.into()));
    assert_eq!(s.mana_abilities.len(), X as usize);
}

/// Convoke, improvise and delve, with cards that are in the graveyard only once they have been
/// sacrificed for mana.
#[test]
fn great_x_paid_with_permanents_and_cards() {
    let mut g = Game::two_player();
    let n = X / 5;
    for i in 0..n {
        g.add_permanent(Permanent::new(10_000 + i, P0, "C", &[CardType::Creature]));
        g.add_permanent(Permanent::new(20_000 + i, P0, "A", &[CardType::Artifact]));
        let c = Card::new(30_000 + i, P0, "Card", None, &[CardType::Land]);
        g.players[0].graveyard.push(c);
    }
    // Each gives a mana and a card to exile.
    let mut petal = ManaAbility::tap_any_color();
    petal.cost.sacrifice_self = true;
    sources(&mut g, 40_000, n, CardType::Enchantment, &petal);
    let mut tc = plain_cost(X.into());
    (tc.convoke, tc.improvise, tc.delve) = (true, true, true);
    let s = exactly("permanents and cards", &g, &tc);
    assert_eq!(
        (s.convoked.len(), s.improvised.len(), s.delved.len()),
        (n as usize, n as usize, 2 * n as usize)
    );
    assert_eq!(s.mana_spent.len(), n as usize);
}

/// A great X beside another cost: any of 3,000 lands can be sacrificed.
#[test]
fn great_x_and_a_sacrifice() {
    let mut g = Game::two_player();
    let ab = ManaAbility::tap_for(&[ManaType::R]);
    sources(&mut g, 10, X, CardType::Land, &ab);
    let mut tc = plain_cost(X.into());
    tc.other.push(NonManaCost::Sacrifice {
        filter: Filter::types(&[CardType::Land]),
        count: 1,
    });
    let s = exactly("sacrifice", &g, &tc);
    assert_eq!(s.sacrificed, vec![ObjId(10)]);
}
