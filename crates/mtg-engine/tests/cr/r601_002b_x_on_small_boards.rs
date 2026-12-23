//! CR 601.2b-c, 602.2b, 107.3a: on random small boards, a spell or ability whose targets
//! depend on its X is offered exactly when some X leaves it with a target, can be paid for
//! and isn't one an effect prohibits; and what's offered can be cast or activated with every
//! default choice. The targets each X gives and what it costs are written out by hand
//! ([`Item`], [`Board::works`]); nothing of the engine's own check is used.

use crate::r601_audit_common::*;
use mtg_engine::decision::Action;
use mtg_engine::object::CastMethod;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::*;

/// A card as something to target: its mana value, its power if it's a creature, whether
/// it's an artifact and whether it's black.
type Thing = (&'static str, i32, Option<i32>, bool, bool);

const THINGS: [Thing; 13] = [
    ("Ornithopter", 0, Some(0), true, false),
    ("Tormod's Crypt", 0, None, true, false),
    ("Elite Vanguard", 1, Some(2), false, false),
    ("Grizzly Bears", 2, Some(2), false, false),
    ("Black Knight", 2, Some(2), false, true),
    ("Millstone", 2, None, true, false),
    ("Wall of Stone", 3, Some(0), false, false),
    ("Bottle Gnomes", 3, Some(1), true, false),
    ("Hill Giant", 4, Some(3), false, false),
    ("Jayemdae Tome", 4, None, true, false),
    ("Serra Angel", 5, Some(4), false, false),
    ("Craw Wurm", 6, Some(6), false, false),
    ("Phyrexian Hulk", 6, Some(5), true, false),
];

/// Permanents that change what X can be or what it costs; P1 controls the last three.
const CHANGERS: [Thing; 7] = [
    ("Jet Medallion", 2, None, true, false),
    ("Sapphire Medallion", 2, None, true, false),
    ("Ruby Medallion", 2, None, true, false),
    // "Activated abilities of creatures you control cost {2} less to activate. This effect
    // can't reduce the mana in that cost to less than one mana."
    ("Training Grounds", 1, None, false, false),
    // "Noncreature spells cost {1} more to cast."
    ("Thalia, Guardian of Thraben", 2, Some(2), false, false),
    // "... each spell that would cost less than three mana to cast costs three mana to cast."
    ("Trinisphere", 3, None, true, false),
    // "Your opponents can't cast spells with even mana values."
    ("Void Winnower", 9, Some(11), false, false),
];

#[derive(Clone, Copy, PartialEq)]
enum Place {
    Battlefield,
    MyGraveyard,
    TheirGraveyard,
    AnyGraveyard,
}

/// A spell, or an activated ability of a permanent, with one target.
struct Item {
    /// The card, as a thing among the others once it's a permanent.
    card: Thing,
    /// Which of its activated abilities it is; none for a spell.
    ability: Option<usize>,
    /// Its mana: how many times X, the generic mana and the colored mana.
    mana: (i32, i32, i32),
    land: &'static str,
    from: Place,
    /// Whether a thing is a target for an X.
    target: fn(&Thing, i32) -> bool,
}

const fn item(
    card: Thing,
    ability: Option<usize>,
    mana: (i32, i32, i32),
    land: &'static str,
    from: Place,
    target: fn(&Thing, i32) -> bool,
) -> Item {
    Item {
        card,
        ability,
        mana,
        land,
        from,
        target,
    }
}

fn creature(t: &Thing) -> bool {
    t.2.is_some()
}

const fn spell(name: &'static str) -> Thing {
    (name, 0, None, false, false)
}

const ITEMS: [Item; 20] = {
    use Place::*;
    [
        // "Destroy target creature with power X or less."
        item(
            spell("Gang Up"),
            None,
            (1, 0, 1),
            "Swamp",
            Battlefield,
            |t, x| t.2.is_some_and(|p| p <= x),
        ),
        item(
            spell("Killing Glare"),
            None,
            (1, 0, 1),
            "Swamp",
            Battlefield,
            |t, x| t.2.is_some_and(|p| p <= x),
        ),
        // "Destroy target creature with mana value X."
        item(
            spell("Disembowel"),
            None,
            (1, 0, 1),
            "Swamp",
            Battlefield,
            |t, x| creature(t) && t.1 == x,
        ),
        // "Return target creature card with mana value X or less from your graveyard to the
        // battlefield."
        item(
            spell("Stir the Grave"),
            None,
            (1, 0, 1),
            "Swamp",
            MyGraveyard,
            |t, x| creature(t) && t.1 <= x,
        ),
        // "Return target nonland permanent with mana value X to its owner's hand."
        item(
            spell("Repeal"),
            None,
            (1, 0, 1),
            "Island",
            Battlefield,
            |t, x| t.1 == x,
        ),
        // "Gain control of target creature with mana value X or less."
        item(
            spell("Dominate"),
            None,
            (1, 1, 2),
            "Island",
            Battlefield,
            |t, x| creature(t) && t.1 <= x,
        ),
        // "Gain control of target creature with mana value X."
        item(
            spell("Entrancing Melody"),
            None,
            (1, 0, 2),
            "Island",
            Battlefield,
            |t, x| creature(t) && t.1 == x,
        ),
        // "Destroy target artifact with mana value X."
        item(
            spell("Detonate"),
            None,
            (1, 0, 1),
            "Mountain",
            Battlefield,
            |t, x| t.3 && t.1 == x,
        ),
        // "{X}{X}{1}: Destroy target noncreature artifact with mana value X."
        item(
            ("Gorilla Shaman", 1, Some(1), false, false),
            Some(0),
            (2, 1, 0),
            "Mountain",
            Battlefield,
            |t, x| t.3 && !creature(t) && t.1 == x,
        ),
        // "{X}{X}{1}: Destroy target artifact or creature with mana value X."
        item(
            ("Deepfire Elemental", 6, Some(4), false, true),
            Some(0),
            (2, 1, 0),
            "Mountain",
            Battlefield,
            |t, x| (t.3 || creature(t)) && t.1 == x,
        ),
        // "{X}{X}{B}: Destroy target nonblack creature with mana value X."
        item(
            ("Plaguebearer", 2, Some(1), false, true),
            Some(0),
            (2, 0, 1),
            "Swamp",
            Battlefield,
            |t, x| creature(t) && !t.4 && t.1 == x,
        ),
        // "{X}: Lazav becomes a copy of target creature card in your graveyard with mana
        // value X ..."
        item(
            ("Lazav, the Multifarious", 2, Some(1), false, true),
            Some(0),
            (1, 0, 0),
            "Island",
            MyGraveyard,
            |t, x| creature(t) && t.1 == x,
        ),
        // The second ability, after "{T}: Draw a card, then discard a card.": the same.
        item(
            ("Likeness Looter", 2, Some(1), false, true),
            Some(1),
            (1, 0, 0),
            "Island",
            MyGraveyard,
            |t, x| creature(t) && t.1 == x,
        ),
        // "{X}{B}: Put target artifact or creature card with mana value X from an opponent's
        // graveyard onto the battlefield tapped under your control."
        item(
            ("Geth, Lord of the Vault", 6, Some(5), false, true),
            Some(0),
            (1, 0, 1),
            "Swamp",
            TheirGraveyard,
            |t, x| t.1 == x,
        ),
        // "{X}, {T}: Tap target creature with power X or less."
        item(
            ("Entrancing Lyre", 3, None, true, false),
            Some(0),
            (1, 0, 0),
            "Forest",
            Battlefield,
            |t, x| t.2.is_some_and(|p| p <= x),
        ),
        // "{X}, {T}: Put a +1/+1 counter on target creature with power X."
        item(
            ("Ent-Draught Basin", 2, None, true, false),
            Some(0),
            (1, 0, 0),
            "Forest",
            Battlefield,
            |t, x| t.2 == Some(x),
        ),
        // "{X}{U}{U}, {T}: Return target creature with mana value X to its owner's hand."
        item(
            ("Linessa, Zephyr Mage", 4, Some(3), false, false),
            Some(0),
            (1, 0, 2),
            "Island",
            Battlefield,
            |t, x| creature(t) && t.1 == x,
        ),
        // "{X}, {T}: Exile target creature card with mana value X from a graveyard."
        item(
            ("Sequence Engine", 3, None, true, false),
            Some(0),
            (1, 0, 0),
            "Forest",
            AnyGraveyard,
            |t, x| creature(t) && t.1 == x,
        ),
        // "{X}, Sacrifice this creature: Destroy target artifact with mana value X."
        item(
            ("Hearth Kami", 2, Some(2), false, false),
            Some(0),
            (1, 0, 0),
            "Mountain",
            Battlefield,
            |t, x| t.3 && t.1 == x,
        ),
        // "−X: Return target creature card with mana value X from your graveyard to the
        // battlefield." With four loyalty counters.
        item(
            (SORIN, 4, None, false, false),
            Some(1),
            (0, 0, 0),
            "Swamp",
            MyGraveyard,
            |t, x| creature(t) && t.1 == x,
        ),
    ]
};
const SORIN: &str = "Sorin, Vengeful Bloodlord";
/// The items with {T} in their cost.
const TAPS: [&str; 4] = [
    "Entrancing Lyre",
    "Ent-Draught Basin",
    "Linessa, Zephyr Mage",
    "Sequence Engine",
];

/// A small deterministic generator (xorshift).
struct Rng(u64);

impl Rng {
    fn below(&mut self, n: usize) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        ((self.0 >> 11) % n as u64) as usize
    }
    fn one_in(&mut self, n: usize) -> bool {
        self.below(n) == 0
    }
}

struct Board {
    t: TestGame,
    item: &'static Item,
    source: ObjectId,
    lands: i32,
    tapped: bool,
    /// The things on the battlefield, in P0's graveyard and in P1's.
    battlefield: Vec<Thing>,
    graveyards: [Vec<Thing>; 2],
}

impl Board {
    fn random(seed: u64) -> Board {
        let mut r = Rng(seed.wrapping_mul(0x9e37_79b9_7f4a_7c15) | 1);
        for _ in 0..4 {
            r.below(2);
        }
        let item = &ITEMS[r.below(ITEMS.len())];
        let mut t = TestGame::new(2);
        let (mut battlefield, mut graveyards) = (Vec::new(), [Vec::new(), Vec::new()]);
        for _ in 0..r.below(3) {
            let thing = THINGS[r.below(THINGS.len())];
            t.battlefield(if r.one_in(3) { P0 } else { P1 }, thing.0);
            battlefield.push(thing);
        }
        for _ in 0..r.below(3) {
            let (thing, theirs) = (THINGS[r.below(THINGS.len())], r.one_in(2));
            t.graveyard(if theirs { P1 } else { P0 }, thing.0);
            graveyards[theirs as usize].push(thing);
        }
        if r.one_in(2) {
            let i = r.below(CHANGERS.len());
            t.battlefield(if i < 4 { P0 } else { P1 }, CHANGERS[i].0);
            battlefield.push(CHANGERS[i]);
        }
        let lands = r.below(9);
        t.lands(P0, item.land, lands);
        let mut tapped = false;
        let source = if item.ability.is_some() {
            battlefield.push(item.card);
            let id = t.battlefield(P0, item.card.0);
            tapped = r.one_in(8);
            // P0 has controlled it since the turn began.
            let o = &mut t.g.objects[id.0 as usize];
            (o.summoning_sick, o.tapped) = (false, tapped);
            id
        } else {
            t.hand(P0, item.card.0)
        };
        t.g.dirty = true;
        t.set_step(P0, Step::PrecombatMain);
        t.g.recompute();
        Board {
            t,
            item,
            source,
            lands: lands as i32,
            tapped,
            battlefield,
            graveyards,
        }
    }

    fn has(&self, name: &str) -> bool {
        self.battlefield.iter().any(|t| t.0 == name)
    }

    /// Whether the item can be cast or activated with `x`: there's a target, nothing
    /// prohibits it and the lands pay for it.
    fn works(&self, x: i32) -> bool {
        let item = self.item;
        let target = |things: &[Thing]| things.iter().any(|t| (item.target)(t, x));
        let [mine, theirs] = &self.graveyards;
        let has_target = match item.from {
            Place::Battlefield => target(&self.battlefield),
            Place::MyGraveyard => target(mine),
            Place::TheirGraveyard => target(theirs),
            Place::AnyGraveyard => target(mine) || target(theirs),
        };
        let (xs, generic, colored) = item.mana;
        let mut generic = xs * x + generic;
        let mana = if item.ability.is_none() {
            if self.has("Void Winnower") && (generic + colored) % 2 == 0 {
                return false;
            }
            let medallion = match item.land {
                "Swamp" => "Jet Medallion",
                "Island" => "Sapphire Medallion",
                _ => "Ruby Medallion",
            };
            generic += self.has("Thalia, Guardian of Thraben") as i32;
            generic -= self.has(medallion) as i32;
            let mana = generic.max(0) + colored;
            if self.has("Trinisphere") {
                mana.max(3)
            } else {
                mana
            }
        } else if self.has("Training Grounds") && creature(&item.card) {
            let mana = generic + colored;
            (mana - generic.min(2)).max(mana.min(1))
        } else {
            generic + colored
        };
        has_target
            && mana <= self.lands
            && !(self.tapped && TAPS.contains(&item.card.0))
            && (item.card.0 != SORIN || x <= 4)
    }

    fn describe(&self) -> String {
        let names = |v: &[Thing]| v.iter().map(|t| t.0).collect::<Vec<_>>();
        format!(
            "{} with {} lands{}, {:?} on the battlefield, {:?} and {:?} in the graveyards",
            self.item.card.0,
            self.lands,
            if self.tapped { " (tapped)" } else { "" },
            names(&self.battlefield),
            names(&self.graveyards[0]),
            names(&self.graveyards[1]),
        )
    }
}

#[test]
fn an_x_spell_or_ability_is_offered_exactly_when_some_x_works() {
    cr!("601.2b", "601.2c", "602.2b", "107.3a", "601.3a");
    interp!("castability-is-optimistic");
    interp!("default-numbers");
    for i in &ITEMS {
        supported(i.card.0);
    }
    let from_env = |k: &str| std::env::var(k).ok().and_then(|v| v.parse::<u64>().ok());
    let first = from_env("MTG_X_SEED").unwrap_or(1);
    let boards = from_env("MTG_X_BOARDS").unwrap_or(300);
    let mut offered_with = [0; 2];
    for seed in first..first + boards {
        let mut b = Board::random(seed);
        let on = format!("seed {seed}: {}", b.describe());
        let works: Vec<i32> = (0..=20).filter(|x| b.works(*x)).collect();
        let ability = b.item.ability.map(|i| {
            let o = b.t.obj(b.source);
            let activated =
                |a: &&ability::Ability| matches!(a.kind, ability::AbilityKind::Activated(_));
            o.chars
                .abilities
                .iter()
                .filter(activated)
                .nth(i)
                .unwrap()
                .uid
        });
        let offered = match ability {
            None => can_cast(&mut b.t, P0, b.source, CastMethod::Normal),
            Some(ability) => {
                b.t.g.turn.priority = Some(P0);
                b.t.g.legal_actions(P0).contains(&Action::Activate {
                    source: b.source,
                    ability,
                })
            }
        };
        assert_eq!(offered, !works.is_empty(), "{on}: X could be {works:?}");
        if !offered {
            continue;
        }
        offered_with[(works[0] > 0) as usize] += 1;
        // By default a spell takes the greatest X that works, an ability the least.
        let (stacked, x) = match b.item.ability {
            None => (
                b.t.cast_with(P0, b.source, &[]).ok(),
                works[works.len() - 1],
            ),
            Some(i) => (b.t.activate(P0, b.source, i, &[]).ok().flatten(), works[0]),
        };
        let Some(id) = stacked else {
            panic!("{on}: offered, but not with every default choice; X could be {works:?}");
        };
        assert_eq!(x_of(&b.t, id), Some(x), "{on}: X could be {works:?}");
    }
    eprintln!(
        "{boards} boards; offered with X = 0 on {}, only with others on {}",
        offered_with[0], offered_with[1]
    );
    assert!(offered_with.iter().all(|n| *n > 0));
    assert!(offered_with.iter().sum::<u64>() < boards);
}
