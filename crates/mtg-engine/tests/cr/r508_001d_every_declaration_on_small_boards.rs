//! CR 508.1c–d: on random small boards, the engine accepts exactly the declarations of
//! attackers the rules allow, judged here by trying every declaration against every other
//! one, with each card's restriction, requirement or cost written out by hand (nothing of
//! the engine's search or of its lists of requirements is used).

use mtg_engine::combat::{
    attack_declaration_legal, attack_options, attack_requirements, best_attack,
};
use mtg_engine::game::GameConfig;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::*;
use std::collections::BTreeSet;

/// The creatures of the attacking player: what each card says about attacking is in
/// [`Board::allowed_together`], [`Board::unconditional`], [`Board::in_force`] and
/// [`Board::costs`].
const CREATURES: [&str; 10] = [
    "Grizzly Bears",
    "Hill Giant",
    // "This creature attacks each combat if able."
    "Crazed Goblin",
    // "If a creature you control attacks, this creature also attacks if able."
    "Ekundu Cyclops",
    // "If this creature attacks, all creatures you control attack if able."
    "Viashino Bey",
    // "This creature can't attack or block alone."
    "Mogg Flunkies",
    // "This creature can't attack unless at least two other creatures attack."
    "Orcish Conscripts",
    // "This creature can't attack unless a black or green creature also attacks."
    "Scarred Puma",
    // "This creature can only attack alone."
    "Master of Cruelties",
    // "This creature can't attack or block unless you pay {2}."
    "Qal Sisma Behemoth",
];

/// A small deterministic generator (xorshift).
struct Rng(u64);

impl Rng {
    fn below(&mut self, n: u64) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 >> 11) % n
    }
    fn one_in(&mut self, n: u64) -> bool {
        self.below(n) == 0
    }
}

struct Creature {
    id: ObjectId,
    name: &'static str,
    magnet: bool,
    /// Goaded by P1 (CR 701.15b).
    goaded: bool,
}

/// What each creature attacks, if it does (in the order of `Board::creatures`).
type Declaration = Vec<Option<PlayerId>>;

struct Board {
    t: TestGame,
    creatures: Vec<Creature>,
    defenders: Vec<PlayerId>,
    /// The numbers of Magnetic Webs ("If a creature with a magnet counter on it attacks,
    /// all creatures with magnet counters on them attack if able.") and War's Tolls ("If a
    /// creature an opponent controls attacks, all creatures that opponent controls attack
    /// if able.").
    webs: u32,
    tolls: u32,
    /// Silent Arbiter: "No more than one creature can attack each combat."
    arbiter: bool,
    /// The players who control a Crawlspace ("No more than two creatures can attack you
    /// each combat."), a Propaganda ("Creatures can't attack you unless their controller
    /// pays {2} for each creature they control that's attacking you."), a Trove of
    /// Temptation ("Each opponent must attack you or a planeswalker you control with at
    /// least one creature each combat if able.").
    crawlspace: Vec<PlayerId>,
    propaganda: Vec<PlayerId>,
    trove: Vec<PlayerId>,
}

impl Board {
    fn random(seed: u64) -> Board {
        let mut r = Rng(seed.wrapping_mul(0x9e37_79b9_7f4a_7c15) | 1);
        for _ in 0..4 {
            r.below(2);
        }
        let players = 2 + r.below(2) as usize;
        let mut t = TestGame::with_config(
            players,
            GameConfig {
                attack_multiple_players: true,
                ..Default::default()
            },
        );
        let defenders: Vec<PlayerId> = [P1, P2][..players - 1].to_vec();
        let mut board = |r: &mut Rng, name: &str, odds: u64| -> Vec<PlayerId> {
            defenders
                .iter()
                .copied()
                .filter(|p| r.one_in(odds) && t.battlefield(*p, name).0 > 0)
                .collect()
        };
        let tolls = board(&mut r, "War's Toll", 4).len() as u32;
        let arbiter = !board(&mut r, "Silent Arbiter", 8).is_empty();
        let webs = board(&mut r, "Magnetic Web", 3).len() as u32;
        let crawlspace = board(&mut r, "Crawlspace", 3);
        let propaganda = board(&mut r, "Propaganda", 5);
        let trove = board(&mut r, "Trove of Temptation", 6);
        let n = if players == 2 {
            3 + r.below(4)
        } else {
            2 + r.below(3)
        };
        let mut creatures = Vec::new();
        for _ in 0..n {
            let name = CREATURES[r.below(CREATURES.len() as u64) as usize];
            let id = t.battlefield(P0, name);
            let magnet = webs > 0 && r.one_in(2);
            let goaded = players > 2 && r.one_in(5);
            let o = &mut t.g.objects[id.0 as usize];
            if magnet {
                o.counters.insert("magnet".into(), 1);
            }
            if goaded {
                o.goaded_by = vec![P1];
            }
            creatures.push(Creature {
                id,
                name,
                magnet,
                goaded,
            });
        }
        t.g.dirty = true;
        t.set_step(P0, Step::BeginningOfCombat);
        t.g.recompute();
        Board {
            t,
            creatures,
            defenders,
            webs,
            tolls,
            arbiter,
            crawlspace,
            propaganda,
            trove,
        }
    }

    fn every_declaration(&self) -> Vec<Declaration> {
        let mut all: Vec<Declaration> = vec![vec![]];
        for _ in &self.creatures {
            all = all
                .into_iter()
                .flat_map(|d| {
                    std::iter::once(None)
                        .chain(self.defenders.iter().copied().map(Some))
                        .map(move |t| {
                            let mut d = d.clone();
                            d.push(t);
                            d
                        })
                })
                .collect();
        }
        all
    }

    /// CR 508.1c: whether no restriction is disobeyed.
    fn allowed_together(&self, d: &Declaration) -> bool {
        let attackers = d.iter().flatten().count();
        let against = |p: &PlayerId| d.iter().flatten().filter(|t| *t == p).count();
        (!self.arbiter || attackers <= 1)
            && self.crawlspace.iter().all(|p| against(p) <= 2)
            && d.iter().zip(&self.creatures).all(|(t, c)| {
                t.is_none()
                    || match c.name {
                        "Mogg Flunkies" => attackers >= 2,
                        "Orcish Conscripts" => attackers >= 3,
                        "Master of Cruelties" => attackers == 1,
                        "Scarred Puma" => d.iter().zip(&self.creatures).any(|(t, o)| {
                            t.is_some()
                                && ["Grizzly Bears", "Master of Cruelties"].contains(&o.name)
                        }),
                        _ => true,
                    }
            })
    }

    /// The unconditional requirements `d` obeys.
    fn unconditional(&self, d: &Declaration) -> u32 {
        let own: u32 = d
            .iter()
            .zip(&self.creatures)
            .map(|(t, c)| {
                (c.name == "Crazed Goblin" && t.is_some()) as u32
                    + (c.goaded && t.is_some()) as u32
                    + (c.goaded && t.is_some_and(|p| p != P1)) as u32
            })
            .sum();
        let whole = |p: &&PlayerId| d.contains(&Some(**p));
        own + self.trove.iter().filter(whole).count() as u32
    }

    /// The conditional requirements whose condition `d` meets: for each creature, how many
    /// require it to attack.
    fn in_force(&self, d: &Declaration) -> Vec<u32> {
        let attacks = |f: &dyn Fn(&Creature) -> bool| {
            d.iter()
                .zip(&self.creatures)
                .filter(|(t, c)| t.is_some() && f(c))
                .count() as u32
        };
        let any = (attacks(&|_| true) > 0) as u32;
        let beys = attacks(&|c| c.name == "Viashino Bey");
        let magnet = (attacks(&|c| c.magnet) > 0) as u32;
        self.creatures
            .iter()
            .map(|c| {
                any * (self.tolls + (c.name == "Ekundu Cyclops") as u32)
                    + beys
                    + magnet * c.magnet as u32 * self.webs
            })
            .collect()
    }

    /// The costs for creature `i` to attack `p` (CR 508.1h).
    fn costs(&self, i: usize, p: PlayerId) -> BTreeSet<String> {
        let mut v = BTreeSet::new();
        if self.creatures[i].name == "Qal Sisma Behemoth" {
            v.insert("Behemoth".to_string());
        }
        if self.propaganda.contains(&p) {
            v.insert(format!("Propaganda {p:?}"));
        }
        v
    }

    /// Whether `other` pays no cost that `d` doesn't (CR 508.1d): a creature attacking in
    /// `d` may make that attack, or one with no cost beyond its costs to attack at all
    /// (register `attack-requirements-once-a-cost-is-paid`); another, only a free one.
    fn pays_no_more(&self, other: &Declaration, d: &Declaration) -> bool {
        (0..d.len()).all(|i| {
            let Some(t) = other[i] else {
                return true;
            };
            let cost = self.costs(i, t);
            let at_all = |c: &String| self.defenders.iter().all(|p| self.costs(i, *p).contains(c));
            cost.is_empty() || d[i] == Some(t) || (d[i].is_some() && cost.iter().all(at_all))
        })
    }

    /// CR 508.1c–d. `all` is every declaration that disobeys no restriction.
    fn legal(&self, d: &Declaration, all: &[Declaration]) -> bool {
        let judged_by = self.in_force(d);
        let conditional = |x: &Declaration| -> u32 {
            let attacking = x.iter().zip(&judged_by).filter(|(t, _)| t.is_some());
            attacking.map(|(_, n)| n).sum()
        };
        let count = |x: &Declaration| (self.unconditional(x), conditional(x));
        self.allowed_together(d)
            && all
                .iter()
                .filter(|x| self.pays_no_more(x, d))
                .all(|x| count(x) <= count(d))
    }

    /// Isaac King's procedure for these requirements ("Step By Step: Declaring Attackers",
    /// https://outsidetheasylum.blog/declaring-attackers/): from no attackers, choose
    /// again and again a declaration that obeys the most requirements in force for the last
    /// one chosen, among those that obey no fewer of the requirements of any earlier check;
    /// one chosen again is legal. Each check leaves some of the declarations the check
    /// before left, so a declaration can end a branch if and only if, among those left by
    /// some checks, itself included, none obeys more of the requirements in force for it.
    fn ends_a_branch(&self, d: &Declaration, all: &[Declaration]) -> bool {
        let free: Vec<&Declaration> = all.iter().filter(|x| self.pays_no_more(x, d)).collect();
        let checked = |left: &[&Declaration], by: &Declaration| -> Vec<Declaration> {
            let in_force = self.in_force(by);
            let obeyed = |x: &Declaration| {
                let attacking = x.iter().zip(&in_force).filter(|(t, _)| t.is_some());
                self.unconditional(x) + attacking.map(|(_, n)| n).sum::<u32>()
            };
            let most = left.iter().map(|x| obeyed(x)).max();
            let most = left.iter().filter(|x| Some(obeyed(x)) == most);
            most.map(|x| (*x).clone()).collect()
        };
        let mut seen: BTreeSet<Vec<Declaration>> = BTreeSet::new();
        let mut to_do = vec![checked(&free, &vec![None; d.len()])];
        while let Some(left) = to_do.pop() {
            if !left.contains(d) || !seen.insert(left.clone()) {
                continue;
            }
            let refs: Vec<&Declaration> = left.iter().collect();
            if checked(&refs, d).contains(d) {
                return true;
            }
            to_do.extend(left.iter().map(|e| checked(&refs, e)));
        }
        false
    }

    fn describe(&self, d: &Declaration) -> String {
        d.iter()
            .zip(&self.creatures)
            .map(|(t, c)| {
                let marks = [(c.magnet, "+magnet"), (c.goaded, "+goaded by P1")];
                let marks = marks.iter().filter(|(b, _)| *b).map(|(_, s)| *s);
                let at = t.map(|p| format!(" -> {p:?}")).unwrap_or_default();
                format!("{}{}{at}", c.name, marks.collect::<String>())
            })
            .collect::<Vec<_>>()
            .join(", ")
    }

    fn decl(&self, d: &Declaration) -> Vec<(ObjectId, Entity)> {
        d.iter()
            .zip(&self.creatures)
            .filter_map(|(t, c)| t.map(|p| (c.id, Entity::Player(p))))
            .collect()
    }
}

#[test]
fn exactly_the_legal_declarations_are_accepted_on_random_small_boards() {
    cr!("508.1c", "508.1d");
    interp!("conditional-attack-requirements-in-force");
    interp!("required-attacker-takes-a-limited-place");
    interp!("attack-requirements-once-a-cost-is-paid");
    let from_env = |k: &str| std::env::var(k).ok().and_then(|v| v.parse::<u64>().ok());
    let first = from_env("MTG_ATTACK_SEED").unwrap_or(1);
    let boards = from_env("MTG_ATTACK_BOARDS").unwrap_or(60);
    let (mut declarations, mut legal, mut conditional, mut wider) = (0, 0, 0, 0);
    for seed in first..first + boards {
        let b = Board::random(seed);
        let g = &b.t.g;
        let on = format!(
            "seed {seed}: tolls {}, webs {}, arbiter {}, crawlspace {:?}, propaganda {:?}, trove {:?}",
            b.tolls, b.webs, b.arbiter, b.crawlspace, b.propaganda, b.trove
        );
        let options = attack_options(g);
        assert_eq!(options.len(), b.creatures.len(), "{on}");
        let all = b.every_declaration();
        let obeying: Vec<Declaration> = all
            .iter()
            .filter(|d| b.allowed_together(d))
            .cloned()
            .collect();
        for d in &all {
            let expected = b.legal(d, &obeying);
            assert_eq!(
                attack_declaration_legal(g, &options, &b.decl(d)),
                expected,
                "{on}: {}",
                b.describe(d)
            );
            // The engine allows nothing King's procedure doesn't, and doesn't allow
            // something it does only where two Magnetic Webs outweigh a requirement that an
            // earlier check obeyed.
            let king = b.allowed_together(d) && b.ends_a_branch(d, &obeying);
            assert!(
                if expected { king } else { !king || b.webs > 1 },
                "{on}: {}",
                b.describe(d)
            );
            wider += (king && !expected) as u32;
            declarations += 1;
            legal += expected as u32;
            conditional += (expected && b.in_force(d).iter().any(|n| *n > 0)) as u32;
        }
        // What the engine declares when the player's own declaration is illegal: legal, and
        // free.
        let (_, best) = best_attack(g, &options, &attack_requirements(g));
        let d: Declaration = b
            .creatures
            .iter()
            .map(|c| {
                let t = best.iter().find(|(a, _)| *a == c.id)?.1;
                b.defenders
                    .iter()
                    .copied()
                    .find(|p| Entity::Player(*p) == t)
            })
            .collect();
        assert_eq!(b.decl(&d).len(), best.len(), "{on}");
        assert!(b.legal(&d, &obeying), "{on}: default {}", b.describe(&d));
        assert!(b.pays_no_more(&d, &vec![None; d.len()]), "{on}");
    }
    eprintln!("{boards} boards, {declarations} declarations, {legal} legal, {conditional} of them with a conditional requirement in force; {wider} more end a branch of King's procedure");
    assert!(legal > 0 && conditional > 0);
}
