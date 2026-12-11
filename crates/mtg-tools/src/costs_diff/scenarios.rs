//! (b) Scenarios: the reference's own test inputs (`crates/mtg-costs-ref/tests/costs`),
//! rebuilt in the engine with the real cards they model and played with `TestGame`; every
//! spell cast and ability activated is compared.

use super::{Opts, Tally};
use mtg_engine::decision::Answer;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::types::*;

type Build = fn(&mut TestGame);

fn o(x: ObjectId) -> Entity {
    Entity::Object(x)
}

fn pl(p: PlayerId) -> Entity {
    Entity::Player(p)
}

fn tap(t: &mut TestGame, id: ObjectId) {
    t.g.objects[id.0 as usize].tapped = true;
    t.g.dirty = true;
}

fn counters(t: &mut TestGame, id: ObjectId, kind: &str, n: u32) {
    t.g.objects[id.0 as usize].counters.insert(kind.into(), n);
    t.g.dirty = true;
}

fn main_phase(t: &mut TestGame, p: PlayerId) {
    t.set_step(p, Step::PrecombatMain);
}

fn cast(t: &mut TestGame, p: PlayerId, card: ObjectId, targets: &[Entity]) {
    let _ = t.cast(p, card).targets(targets).try_go();
}

/// The scenarios: (label, builder). Each sets up a board and casts or activates.
pub fn scenarios() -> Vec<(&'static str, Build)> {
    vec![
        // total_cost.rs: Thalia's increase on noncreature spells.
        ("Thalia, Guardian of Thraben taxes a Lightning Bolt", |t| {
            main_phase(t, P0);
            t.battlefield(P1, "Thalia, Guardian of Thraben");
            t.lands(P0, "Mountain", 2);
            let b = t.hand(P0, "Lightning Bolt");
            cast(t, P0, b, &[pl(P1)]);
        }),
        ("Thalia with too little mana", |t| {
            main_phase(t, P0);
            t.battlefield(P1, "Thalia, Guardian of Thraben");
            t.lands(P0, "Mountain", 1);
            let b = t.hand(P0, "Lightning Bolt");
            cast(t, P0, b, &[pl(P1)]);
        }),
        ("Sphere of Resistance on a creature spell", |t| {
            main_phase(t, P0);
            t.battlefield(P1, "Sphere of Resistance");
            t.lands(P0, "Forest", 3);
            let c = t.hand(P0, "Grizzly Bears");
            cast(t, P0, c, &[]);
        }),
        // Trinisphere (reading 9): {R} becomes {2}{R}.
        ("Trinisphere and a one-mana spell", |t| {
            main_phase(t, P0);
            t.battlefield(P1, "Trinisphere");
            t.lands(P0, "Mountain", 3);
            let b = t.hand(P0, "Lightning Bolt");
            cast(t, P0, b, &[pl(P1)]);
        }),
        ("Trinisphere tapped", |t| {
            main_phase(t, P0);
            let s = t.battlefield(P1, "Trinisphere");
            tap(t, s);
            t.lands(P0, "Mountain", 1);
            let b = t.hand(P0, "Lightning Bolt");
            cast(t, P0, b, &[pl(P1)]);
        }),
        ("Trinisphere and Thalia on a two-mana spell", |t| {
            main_phase(t, P0);
            t.battlefield(P1, "Trinisphere");
            t.battlefield(P1, "Thalia, Guardian of Thraben");
            t.lands(P0, "Island", 3);
            let c = t.hand(P0, "Counterspell");
            let _ = c;
            let d = t.hand(P0, "Divination");
            cast(t, P0, d, &[]);
        }),
        // Goblin Electromancer's reduction can't reduce colored mana.
        ("Goblin Electromancer on a Lightning Bolt", |t| {
            main_phase(t, P0);
            t.battlefield(P0, "Goblin Electromancer");
            t.lands(P0, "Mountain", 1);
            let b = t.hand(P0, "Lightning Bolt");
            cast(t, P0, b, &[pl(P1)]);
        }),
        (
            "Goblin Electromancer on Lava Spike's neighbour: Divination",
            |t| {
                main_phase(t, P0);
                t.battlefield(P0, "Goblin Electromancer");
                t.lands(P0, "Island", 2);
                let d = t.hand(P0, "Divination");
                cast(t, P0, d, &[]);
            },
        ),
        ("Helm of Awakening", |t| {
            main_phase(t, P0);
            t.battlefield(P1, "Helm of Awakening");
            t.lands(P0, "Forest", 1);
            let c = t.hand(P0, "Grizzly Bears");
            cast(t, P0, c, &[]);
        }),
        // Lodestone Golem's ruling: the increase is added before the reduction.
        ("Lodestone Golem and Helm of Awakening", |t| {
            main_phase(t, P0);
            t.battlefield(P1, "Lodestone Golem");
            t.battlefield(P1, "Helm of Awakening");
            t.lands(P0, "Forest", 2);
            let c = t.hand(P0, "Grizzly Bears");
            cast(t, P0, c, &[]);
        }),
        ("Defense Grid on the opponent's turn", |t| {
            main_phase(t, P1);
            t.battlefield(P1, "Defense Grid");
            t.lands(P0, "Mountain", 4);
            let b = t.hand(P0, "Lightning Bolt");
            cast(t, P0, b, &[pl(P1)]);
        }),
        // Delve (Treasure Cruise).
        ("Treasure Cruise with delve", |t| {
            main_phase(t, P0);
            for _ in 0..5 {
                t.graveyard(P0, "Grizzly Bears");
            }
            t.lands(P0, "Island", 3);
            let c = t.hand(P0, "Treasure Cruise");
            cast(t, P0, c, &[]);
        }),
        // Convoke (Stoke the Flames), a summoning-sick creature included (its ruling).
        ("Stoke the Flames with convoke", |t| {
            main_phase(t, P0);
            t.battlefield(P0, "Raging Goblin");
            t.battlefield_sick(P0, "Grizzly Bears");
            t.battlefield(P0, "Hill Giant");
            t.lands(P0, "Mountain", 1);
            let c = t.hand(P0, "Stoke the Flames");
            cast(t, P0, c, &[pl(P1)]);
        }),
        // Improvise (Whir of Invention's kind: Reverse Engineer).
        ("Reverse Engineer with improvise", |t| {
            main_phase(t, P0);
            t.battlefield(P0, "Ornithopter");
            t.battlefield(P0, "Ornithopter");
            t.lands(P0, "Island", 3);
            let c = t.hand(P0, "Reverse Engineer");
            cast(t, P0, c, &[]);
        }),
        // Affinity (Thoughtcast).
        ("Thoughtcast with affinity for artifacts", |t| {
            main_phase(t, P0);
            t.battlefield(P0, "Ornithopter");
            t.battlefield(P0, "Ornithopter");
            t.battlefield(P0, "Ornithopter");
            t.lands(P0, "Island", 1);
            let c = t.hand(P0, "Thoughtcast");
            cast(t, P0, c, &[]);
        }),
        // Phyrexian mana (Gitaxian Probe): paid with life.
        ("Gitaxian Probe with no mana", |t| {
            main_phase(t, P0);
            let c = t.hand(P0, "Gitaxian Probe");
            cast(t, P0, c, &[pl(P1)]);
        }),
        ("Gitaxian Probe with an Island", |t| {
            main_phase(t, P0);
            t.lands(P0, "Island", 1);
            let c = t.hand(P0, "Gitaxian Probe");
            cast(t, P0, c, &[pl(P1)]);
        }),
        // Hybrid (Kitchen Finks) and monocolored hybrid (Spectral Procession).
        ("Kitchen Finks paid with Plains and Forests", |t| {
            main_phase(t, P0);
            t.lands(P0, "Plains", 1);
            t.lands(P0, "Forest", 2);
            let c = t.hand(P0, "Kitchen Finks");
            cast(t, P0, c, &[]);
        }),
        ("Spectral Procession with six Mountains", |t| {
            main_phase(t, P0);
            t.lands(P0, "Mountain", 6);
            let c = t.hand(P0, "Spectral Procession");
            cast(t, P0, c, &[]);
        }),
        ("Spectral Procession with three Plains", |t| {
            main_phase(t, P0);
            t.lands(P0, "Plains", 3);
            let c = t.hand(P0, "Spectral Procession");
            cast(t, P0, c, &[]);
        }),
        // X (Fireball), the greatest X offered.
        ("Fireball with five Mountains", |t| {
            main_phase(t, P0);
            t.lands(P0, "Mountain", 5);
            let c = t.hand(P0, "Fireball");
            cast(t, P0, c, &[pl(P1)]);
        }),
        ("Fireball with two targets", |t| {
            main_phase(t, P0);
            t.lands(P0, "Mountain", 6);
            let a = t.battlefield(P1, "Grizzly Bears");
            let c = t.hand(P0, "Fireball");
            let _ = t.cast(P0, c).targets(&[pl(P1), o(a)]).x(3).try_go();
        }),
        // Ghalta's reduction by total power.
        ("Ghalta, Primal Hunger", |t| {
            main_phase(t, P0);
            t.battlefield(P0, "Craw Wurm");
            t.battlefield(P0, "Grizzly Bears");
            t.lands(P0, "Forest", 6);
            let c = t.hand(P0, "Ghalta, Primal Hunger");
            cast(t, P0, c, &[]);
        }),
        // Blasphemous Act counts creatures on the battlefield.
        ("Blasphemous Act", |t| {
            main_phase(t, P0);
            for _ in 0..4 {
                t.battlefield(P1, "Grizzly Bears");
            }
            t.lands(P0, "Mountain", 5);
            let c = t.hand(P0, "Blasphemous Act");
            cast(t, P0, c, &[]);
        }),
        // Kicker (Kavu Titan) and multikicker (Everflowing Chalice).
        ("Kavu Titan kicked", |t| {
            main_phase(t, P0);
            t.lands(P0, "Forest", 5);
            let c = t.hand(P0, "Kavu Titan");
            let _ = t.cast(P0, c).kicked(true).try_go();
        }),
        ("Everflowing Chalice multikicked twice", |t| {
            main_phase(t, P0);
            t.lands(P0, "Plains", 6);
            let c = t.hand(P0, "Everflowing Chalice");
            t.answer(P0, DecisionKind::OptionalCost, Answer::Number(2));
            cast(t, P0, c, &[]);
        }),
        // Additional costs: discard (Tormenting Voice), sacrifice (Altar's Reap).
        ("Tormenting Voice discards a card", |t| {
            main_phase(t, P0);
            t.hand(P0, "Grizzly Bears");
            t.lands(P0, "Mountain", 2);
            let c = t.hand(P0, "Tormenting Voice");
            cast(t, P0, c, &[]);
        }),
        ("Altar's Reap sacrifices a creature", |t| {
            main_phase(t, P0);
            t.battlefield(P0, "Grizzly Bears");
            t.lands(P0, "Swamp", 2);
            let c = t.hand(P0, "Altar's Reap");
            cast(t, P0, c, &[]);
        }),
        // Mana abilities: Treasonous Ogre's "Pay 3 life: Add {R}" (reading 8).
        ("Treasonous Ogre pays life for mana", |t| {
            main_phase(t, P0);
            t.battlefield(P0, "Treasonous Ogre");
            let b = t.hand(P0, "Lightning Bolt");
            cast(t, P0, b, &[pl(P1)]);
        }),
        // A summoning-sick mana creature can't tap for mana (reading 22).
        ("Llanowar Elves summoning sick", |t| {
            main_phase(t, P0);
            t.battlefield_sick(P0, "Llanowar Elves");
            t.lands(P0, "Forest", 1);
            let c = t.hand(P0, "Grizzly Bears");
            cast(t, P0, c, &[]);
        }),
        ("Llanowar Elves able to tap", |t| {
            main_phase(t, P0);
            t.battlefield(P0, "Llanowar Elves");
            t.lands(P0, "Forest", 1);
            let c = t.hand(P0, "Grizzly Bears");
            cast(t, P0, c, &[]);
        }),
        // Snow mana (Icehide Troll's {S}).
        ("Icehide Troll's {S}{G} ability with snow lands", |t| {
            main_phase(t, P0);
            let tr = t.battlefield(P0, "Icehide Troll");
            t.lands(P0, "Snow-Covered Forest", 2);
            let _ = t.activate(P0, tr, 0, &[]);
        }),
        // Activated abilities: Training Grounds' one-mana floor.
        ("Training Grounds and Crimson Hellkite", |t| {
            main_phase(t, P0);
            t.battlefield(P0, "Training Grounds");
            let h = t.battlefield(P0, "Crimson Hellkite");
            let a = t.battlefield(P1, "Grizzly Bears");
            t.lands(P0, "Mountain", 3);
            t.answer(P0, DecisionKind::X, Answer::Number(2));
            let _ = t.activate(P0, h, 0, &[o(a)]);
        }),
        // Loyalty abilities (Carth's and Eidolon of Obstruction's effects aside).
        ("Ajani Goldmane's +1", |t| {
            main_phase(t, P0);
            let a = t.battlefield(P0, "Ajani Goldmane");
            counters(t, a, "loyalty", 4);
            let _ = t.activate(P0, a, 0, &[]);
        }),
        // Equip cost reduction depending on the target (Ghostfire Blade).
        ("Ghostfire Blade equips a colorless creature", |t| {
            main_phase(t, P0);
            let b = t.battlefield(P0, "Ghostfire Blade");
            let c = t.battlefield(P0, "Ornithopter");
            t.lands(P0, "Plains", 3);
            let _ = t.activate(P0, b, 0, &[o(c)]);
        }),
        ("Ghostfire Blade equips a green creature", |t| {
            main_phase(t, P0);
            let b = t.battlefield(P0, "Ghostfire Blade");
            let c = t.battlefield(P0, "Grizzly Bears");
            t.lands(P0, "Plains", 3);
            let _ = t.activate(P0, b, 0, &[o(c)]);
        }),
        // Sacrifice this as a cost (Mind Stone's draw ability).
        ("Mind Stone's sacrifice ability", |t| {
            main_phase(t, P0);
            let m = t.battlefield(P0, "Mind Stone");
            t.lands(P0, "Island", 1);
            let _ = t.activate(P0, m, 1, &[]);
        }),
    ]
}

pub fn run(opts: &Opts) -> Tally {
    let mut total = Tally::default();
    for (label, build) in scenarios() {
        mtg_engine::costs_export::start();
        let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            let mut t = TestGame::new(2);
            build(&mut t);
        }));
        let records = mtg_engine::costs_export::finish();
        if r.is_err() {
            total.error(&format!("scenario panicked: {label}"));
            continue;
        }
        if records.is_empty() {
            total.error(&format!("scenario recorded nothing: {label}"));
        }
        for (k, rec) in records.iter().enumerate() {
            total.record(&format!("{label} #{k}"), rec, opts);
        }
    }
    total
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every scenario is recorded and the engine agrees with the reference on it, except
    /// where a registered reading explains the difference (the nversion-costs-2 report).
    #[test]
    fn scenarios_agree() {
        let opts = Opts {
            show: 50,
            dump: None,
            quiet: false,
            show_known: false,
        };
        let t = run(&opts);
        for r in &t.reports {
            eprintln!("{r}");
        }
        assert!(t.errors.is_empty(), "{:?}", t.errors);
        assert!(t.skipped.is_empty(), "{:?}", t.skipped);
        assert_eq!(t.disagreed, 0, "{:?}", t.groups.keys().collect::<Vec<_>>());
        assert!(t.total_compared() >= scenarios().len());
    }
}
